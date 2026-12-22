package dev.dawngasm.app.player

import dev.brahmkshatriya.kmplayer.KMByteReader
import dev.brahmkshatriya.kmplayer.KMByteStream
import dev.dawngasm.app.data.HotaudioStreamState
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.withTimeoutOrNull
import okio.FileHandle
import okio.FileSystem
import okio.Path.Companion.toPath

/**
 * Progressive [KMByteStream] backed by a growing file managed by [HotaudioStreamer].
 *
 * Allows KMPlayer to start decoding fragmented MP4 audio as soon as the first chunk
 * is written instead of blocking playback until the entire track download finishes.
 */
internal class HotaudioByteStream(
    private val state: HotaudioStreamState,
) : KMByteStream {
    override val contentLength: Long?
        get() = if (state.done && state.error == null) state.bytesWritten.takeIf { it > 0L } else null

    override val seekable: Boolean = true

    override suspend fun open(offset: Long, length: Long?): KMByteReader {
        val start = offset.coerceAtLeast(0L)
        val end = length?.takeIf { it >= 0L }?.let { start + it }
        return Reader(state, start, end)
    }

    private class Reader(
        private val state: HotaudioStreamState,
        private var position: Long,
        private val endExclusive: Long?,
    ) : KMByteReader {
        private var handle: FileHandle? = null
        private var openedPath: String? = null
        private var openedGeneration: Int = -1
        private var closed: Boolean = false

        override suspend fun read(maxBytes: Int): ByteArray? {
            if (closed) return null
            val limit = endExclusive
            if (limit != null && position >= limit) return null

            val requested = maxBytes.coerceAtLeast(1)
            val maxToRead = if (limit != null) {
                minOf(requested.toLong(), limit - position).toInt()
            } else {
                requested
            }
            if (maxToRead <= 0) return null

            while (!closed) {
                val activeHandle = ensureHandle()
                if (activeHandle != null) {
                    val buf = ByteArray(maxToRead)
                    val bytesRead = activeHandle.read(position, buf, 0, maxToRead)
                    if (bytesRead > 0) {
                        position += bytesRead
                        return if (bytesRead == buf.size) buf else buf.copyOf(bytesRead)
                    }
                }

                // Reached current end of file. Return EOF/error if download has finished.
                if (state.done) {
                    state.error?.let { throw it }
                    return null
                }

                val currentRev = state.revision.value
                val currentPath = state.filePath
                val currentGen = state.generation
                val updated = withTimeoutOrNull(READ_WAIT_MS) {
                    state.revision.first {
                        closed ||
                            state.done ||
                            state.error != null ||
                            state.revision.value != currentRev ||
                            state.filePath != currentPath ||
                            state.generation != currentGen
                    }
                }
                if (closed) return null
                if (updated == null && state.done) {
                    state.error?.let { throw it }
                    return null
                }
            }
            return null
        }

        private fun ensureHandle(): FileHandle? {
            val path = state.filePath
            val gen = state.generation
            if (handle != null && openedPath == path && openedGeneration == gen) {
                return handle
            }
            runCatching { handle?.close() }
            handle = null
            openedPath = null
            openedGeneration = -1

            val okioPath = path.toPath()
            if (!FileSystem.SYSTEM.exists(okioPath)) {
                return null
            }
            return runCatching {
                FileSystem.SYSTEM.openReadOnly(okioPath).also {
                    handle = it
                    openedPath = path
                    openedGeneration = gen
                }
            }.getOrNull()
        }

        override suspend fun close() {
            closed = true
            runCatching { handle?.close() }
            handle = null
            openedPath = null
        }
    }

    private companion object {
        private const val READ_WAIT_MS = 500L
    }
}
