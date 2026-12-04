package dev.dawngasm.app.crypto

internal expect fun platformDeflateCompress(input: ByteArray): ByteArray?

internal expect fun platformDeflateDecompress(input: ByteArray, maxOutputBytes: Int): ByteArray?
