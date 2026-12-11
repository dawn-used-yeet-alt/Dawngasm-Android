@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package dev.dawngasm.app.util

actual object PlatformLog {
    actual fun d(tag: String, message: String) {
        println("[D/$tag] $message")
        platform.posix.fflush(null)
    }

    actual fun i(tag: String, message: String) {
        println("[I/$tag] $message")
        platform.posix.fflush(null)
    }

    actual fun w(tag: String, message: String, throwable: Throwable?) {
        val detail = throwable?.let { " - ${it::class.simpleName}: ${it.message}" } ?: ""
        println("[W/$tag] $message$detail")
        platform.posix.fflush(null)
    }

    actual fun e(tag: String, message: String, throwable: Throwable?) {
        val detail = throwable?.let { " - ${it::class.simpleName}: ${it.message}" } ?: ""
        println("[E/$tag] $message$detail")
        if (throwable != null) {
            throwable.stackTraceToString()
                .lineSequence()
                .drop(1)
                .take(4)
                .forEach { line -> println("[E/$tag]   $line") }
        }
        platform.posix.fflush(null)
    }
}
