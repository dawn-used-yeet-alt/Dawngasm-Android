package dev.dawngasm.app.crypto

import java.io.ByteArrayOutputStream
import java.util.zip.DataFormatException
import java.util.zip.Deflater
import java.util.zip.Inflater

internal actual fun platformDeflateCompress(input: ByteArray): ByteArray? {
    val deflater = Deflater(Deflater.DEFAULT_COMPRESSION, true)
    return try {
        deflater.setInput(input)
        deflater.finish()
        val out = ByteArrayOutputStream(maxOf(64, input.size / 2))
        val buf = ByteArray(8192)
        while (!deflater.finished()) {
            val count = deflater.deflate(buf)
            if (count > 0) {
                out.write(buf, 0, count)
            }
        }
        out.toByteArray()
    } finally {
        deflater.end()
    }
}

internal actual fun platformDeflateDecompress(input: ByteArray, maxOutputBytes: Int): ByteArray? {
    val inflater = Inflater(true)
    return try {
        inflater.setInput(input)
        val out = ByteArrayOutputStream(minOf(maxOutputBytes, maxOf(64, input.size * 2)))
        val buf = ByteArray(8192)
        var total = 0
        while (!inflater.finished()) {
            val maxToRead = minOf(buf.size, maxOutputBytes - total + 1)
            val count = inflater.inflate(buf, 0, maxToRead)
            if (count > 0) {
                total += count
                if (total > maxOutputBytes) {
                    throw IllegalArgumentException("Decompressed payload exceeds size limit")
                }
                out.write(buf, 0, count)
            } else if (inflater.needsInput() || inflater.needsDictionary()) {
                throw IllegalArgumentException("Truncated or invalid DEFLATE stream")
            }
        }
        out.toByteArray()
    } catch (e: DataFormatException) {
        throw IllegalArgumentException("Corrupt DEFLATE stream: ${e.message}", e)
    } finally {
        inflater.end()
    }
}
