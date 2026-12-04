package dev.dawngasm.app.data

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.content.FileProvider
import java.io.BufferedOutputStream
import java.io.File
import java.io.FileOutputStream
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

actual class UpdateFileSink(private val output: BufferedOutputStream) {
    actual fun write(bytes: ByteArray, length: Int) {
        output.write(bytes, 0, length)
    }

    actual fun close() {
        output.flush()
        output.close()
    }
}

actual object UpdatePlatformSupport {
    @Volatile
    private var appContext: Context? = null

    fun init(context: Context) {
        appContext = context.applicationContext
    }

    actual fun detectTarget(): UpdateTargetInfo {
        val abis = Build.SUPPORTED_ABIS?.toList().orEmpty()
        val arch = AppUpdater.normalizeArch(abis.firstOrNull() ?: "arm64-v8a")
        return UpdateTargetInfo(
            platform = UpdatePlatformKind.ANDROID,
            arch = arch,
            androidAbis = abis,
            targetLabel = "Android ($arch, APK)",
        )
    }

    actual fun updatesDirectory(): String {
        val base = appContext?.cacheDir?.absolutePath ?: PlatformFileOps.getCacheDir()
        return "$base/updates"
    }

    actual fun openFileSink(path: String): UpdateFileSink {
        val file = File(path)
        file.parentFile?.mkdirs()
        return UpdateFileSink(BufferedOutputStream(FileOutputStream(file), 32 * 1024))
    }

    actual suspend fun installUpdate(
        downloadedFilePath: String?,
        release: UpdateInfo,
    ): Result<String> = withContext(Dispatchers.Main) {
        runCatching {
            val context = appContext
                ?: error("Android application context is not initialized")
            val filePath = downloadedFilePath
                ?: error("Missing downloaded APK path")
            val apkFile = File(filePath)
            if (!apkFile.exists() || apkFile.length() <= 0L) {
                error("Downloaded APK could not be found")
            }

            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O &&
                !context.packageManager.canRequestPackageInstalls()
            ) {
                val settingsIntent = Intent(
                    Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                    Uri.parse("package:${context.packageName}"),
                ).apply {
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                }
                context.startActivity(settingsIntent)
                return@runCatching "Allow 'Install unknown apps' for Dawngasm, then tap Update again."
            }

            val uri = FileProvider.getUriForFile(
                context,
                "${context.packageName}.fileprovider",
                apkFile,
            )
            val installIntent = Intent(Intent.ACTION_VIEW).apply {
                setDataAndType(uri, "application/vnd.android.package-archive")
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
            context.startActivity(installIntent)
            "Opened Android package installer for ${apkFile.name}."
        }
    }
}
