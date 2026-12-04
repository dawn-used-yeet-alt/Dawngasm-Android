package dev.dawngasm.app.data

import kotlinx.cinterop.CPointer
import kotlinx.cinterop.ExperimentalForeignApi
import kotlinx.cinterop.addressOf
import kotlinx.cinterop.convert
import kotlinx.cinterop.usePinned
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import platform.Foundation.NSURL
import platform.UIKit.UIApplication
import platform.posix.FILE
import platform.posix.fclose
import platform.posix.fopen
import platform.posix.fwrite

@OptIn(ExperimentalForeignApi::class)
actual class UpdateFileSink(private val file: CPointer<FILE>) {
    actual fun write(bytes: ByteArray, length: Int) {
        if (length <= 0) return
        bytes.usePinned { pinned ->
            fwrite(pinned.addressOf(0), 1.convert(), length.convert(), file)
        }
    }

    actual fun close() {
        fclose(file)
    }
}

@OptIn(ExperimentalForeignApi::class)
actual object UpdatePlatformSupport {
    actual fun detectTarget(): UpdateTargetInfo = UpdateTargetInfo(
        platform = UpdatePlatformKind.IOS,
        arch = "arm64",
        targetLabel = "iOS (.ipa / GitHub Release)",
    )

    actual fun updatesDirectory(): String = "${PlatformFileOps.getCacheDir()}/updates"

    actual fun openFileSink(path: String): UpdateFileSink {
        val parent = path.substringBeforeLast('/', "")
        if (parent.isNotEmpty()) {
            PlatformFileOps.ensureDir(parent)
        }
        val file = fopen(path, "wb") ?: error("Failed to open update output file: $path")
        return UpdateFileSink(file)
    }

    actual suspend fun installUpdate(
        downloadedFilePath: String?,
        release: UpdateInfo,
    ): Result<String> = withContext(Dispatchers.Main) {
        runCatching {
            val targetUrl = release.assetUrl ?: release.releaseUrl
            val nsUrl = NSURL.URLWithString(targetUrl)
                ?: error("Invalid release URL: $targetUrl")
            UIApplication.sharedApplication.openURL(
                url = nsUrl,
                options = emptyMap<Any?, Any>(),
                completionHandler = null,
            )
            "Opened ${release.tagName} in Safari."
        }
    }
}
