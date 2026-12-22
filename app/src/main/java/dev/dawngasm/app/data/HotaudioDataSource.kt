package dev.dawngasm.app.data

import android.content.Context
import android.net.Uri
import androidx.annotation.OptIn
import androidx.media3.common.C
import androidx.media3.common.util.UnstableApi
import androidx.media3.datasource.DataSource
import androidx.media3.datasource.DataSpec
import androidx.media3.datasource.TransferListener
import java.io.File
import java.io.IOException
import java.io.RandomAccessFile
import java.util.concurrent.TimeUnit
import java.util.concurrent.locks.ReentrantLock
import kotlin.concurrent.withLock

/**
 * Reads the growing hotaudio file while [HotaudioStreamer] appends fragments.
 *
 * The upstream output is fragmented MP4, so ExoPlayer can start after the first
 * fragment. When a read reaches the current end of the file, this source waits
 * for the downloader to append more instead of reporting end-of-input.
 */
@OptIn(UnstableApi::class)
class HotaudioDataSource(context: Context) : DataSource {
    private val context: Context = context.applicationContext
    private var state: HotaudioStreamState? = null
    private var file: RandomAccessFile? = null
    private var cachedFile: File? = null
    private var cachedPath: String? = null
    private var dataSpec: DataSpec? = null
    private var uri: Uri? = null
    private var position = 0L
    private var filePosition = 0L
    private var openedGeneration = -1
    private val listeners = mutableListOf<TransferListener>()
    private val wakeLock = ReentrantLock()
    private val wakeCondition = wakeLock.newCondition()

    override fun addTransferListener(transferListener: TransferListener) {
        listeners += transferListener
    }

    private fun currentStreamFile(stream: HotaudioStreamState): File {
        val path = stream.filePath
        val existing = cachedFile
        if (existing != null && cachedPath == path) return existing
        return File(path).also {
            cachedFile = it
            cachedPath = path
        }
    }

    override fun open(dataSpec: DataSpec): Long {
        this.dataSpec = dataSpec
        uri = dataSpec.uri

        // DataSource#open may be called again without close after a seek/retry.
        file?.let { runCatching { it.close() } }
        file = null
        filePosition = 0L

        val trackId = HotaudioStreamer.trackIdFrom(dataSpec.uri)
            ?: throw IOException("not a hotaudio stream URI: ${dataSpec.uri}")
        val stream = HotaudioStreamer.stateFor(trackId, context)
            ?: throw IOException("hotaudio stream $trackId is not available")

        state = stream
        position = dataSpec.position
        stream.wakeCallback = {
            wakeLock.withLock {
                wakeCondition.signalAll()
            }
        }

        try {
            // A retry can truncate the file while the next attempt starts.
            var waitedMs = 0L
            while (!currentStreamFile(stream).exists()) {
                stream.error?.let { failure ->
                    if (position > 0L) {
                        // Part of the track already played; end it cleanly instead of
                        // surfacing a source error to the player.
                        HotaudioLog.w(
                            "datasource open after failure track=$trackId position=$position; " +
                                "ending playback: ${failure.message}",
                        )
                        listeners.forEach { it.onTransferStart(this, dataSpec, false) }
                        return C.LENGTH_UNSET.toLong()
                    }
                    throw IOException("hotaudio stream failed: ${failure.message}", failure)
                }
                if (stream.done) {
                    throw IOException("hotaudio stream $trackId finished without a file")
                }
                if (waitedMs >= 120_000L) {
                    throw IOException("timed out waiting for hotaudio file $trackId")
                }
                waitedMs += waitOrThrow(waitedMs, 200L)
            }

            file = RandomAccessFile(currentStreamFile(stream), "r")
            openedGeneration = stream.generation

            HotaudioLog.i(
                "datasource open track=$trackId position=$position bytes=${stream.bytesWritten} " +
                    "done=${stream.done} family=${stream.family} generation=${stream.generation} " +
                    "error=${stream.error?.message}",
            )
            listeners.forEach { it.onTransferStart(this, dataSpec, false) }
            return C.LENGTH_UNSET.toLong()
        } catch (t: Throwable) {
            stream.wakeCallback = null
            state = null
            throw t
        }
    }

    override fun read(buffer: ByteArray, offset: Int, length: Int): Int {
        val stream = state ?: return C.RESULT_END_OF_INPUT
        val spec = dataSpec
        var waitedMs = 0L

        while (true) {
            if (state == null) {
                HotaudioLog.d("datasource read after close track=${stream.spec.trackId}")
                return C.RESULT_END_OF_INPUT
            }

            // The downloader truncates the file when a new attempt starts, so
            // reopen whenever the generation changes.
            if (file == null || openedGeneration != stream.generation) {
                file?.let { runCatching { it.close() } }
                file = null
                filePosition = 0L
                val streamFile = currentStreamFile(stream)
                if (streamFile.exists()) {
                    try {
                        file = RandomAccessFile(streamFile, "r")
                        openedGeneration = stream.generation
                        HotaudioLog.i(
                            "datasource reopened track=${stream.spec.trackId} " +
                                "generation=${stream.generation}",
                        )
                    } catch (error: IOException) {
                        HotaudioLog.w(
                            "datasource reopen failed track=${stream.spec.trackId}: " +
                                "${error.message}",
                        )
                    }
                }
            }

            val handle = file
            val available = stream.bytesWritten
            if (handle != null && position < available) {
                if (filePosition != position) {
                    handle.seek(position)
                    filePosition = position
                }
                val read = handle.read(buffer, offset, length)
                if (read > 0) {
                    position += read
                    filePosition += read
                    if (spec != null) {
                        listeners.forEach { it.onBytesTransferred(this, spec, false, read) }
                    }
                    if (position == available && !stream.done) {
                        HotaudioLog.d(
                            "datasource caught up track=${stream.spec.trackId} " +
                                "position=$position bytes=$available",
                        )
                    }
                    return read
                }
            }

            stream.error?.let { failure ->
                if (position > 0L) {
                    // The download died mid-track. Treat it as a clean end so the
                    // player stops instead of reporting a source error.
                    HotaudioLog.w(
                        "datasource ending playback after failure " +
                            "track=${stream.spec.trackId} position=$position bytes=$available: " +
                            "${failure.message}",
                    )
                    return C.RESULT_END_OF_INPUT
                }
                throw IOException("hotaudio stream failed: ${failure.message}", failure)
            }
            if (stream.done) {
                HotaudioLog.i(
                    "datasource EOF track=${stream.spec.trackId} position=$position " +
                        "bytes=$available",
                )
                return C.RESULT_END_OF_INPUT
            }

            if (waitedMs % 5_000L == 0L) {
                HotaudioLog.d(
                    "datasource waiting track=${stream.spec.trackId} position=$position " +
                        "bytes=$available generation=${stream.generation} " +
                        "phase=${stream.progressPhase} " +
                        "${stream.progressLoaded}/${stream.progressTotal}",
                )
            }
            waitedMs += waitOrThrow(waitedMs, 250L)
        }
    }

    private fun waitOrThrow(waitedMs: Long, maxWaitMs: Long): Long {
        val before = System.currentTimeMillis()
        try {
            wakeLock.withLock {
                wakeCondition.await(maxWaitMs, TimeUnit.MILLISECONDS)
            }
        } catch (interrupted: InterruptedException) {
            Thread.currentThread().interrupt()
            throw IOException("hotaudio read interrupted after ${waitedMs}ms", interrupted)
        }
        return (System.currentTimeMillis() - before).coerceAtLeast(1L)
    }

    override fun close() {
        val spec = dataSpec
        val stream = state
        stream?.wakeCallback = null
        try {
            file?.close()
        } finally {
            file = null
            cachedFile = null
            cachedPath = null
            filePosition = 0L
            state = null
            wakeLock.withLock {
                wakeCondition.signalAll()
            }
            if (spec != null) {
                listeners.forEach { it.onTransferEnd(this, spec, false) }
            }
            HotaudioLog.i(
                "datasource close track=${stream?.spec?.trackId} position=$position",
            )
        }
    }

    override fun getUri(): Uri? = uri

    override fun getResponseHeaders(): Map<String, List<String>> = emptyMap()
}
