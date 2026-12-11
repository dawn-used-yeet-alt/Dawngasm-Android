@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package dev.dawngasm.app.platform

import dev.dawngasm.app.data.AppPreferences
import dev.dawngasm.app.data.DesktopPlatform
import dev.dawngasm.app.data.PlatformFileOps
import dev.dawngasm.app.util.currentTimeMillis
import okio.FileSystem
import okio.Path.Companion.toPath

class NativeSettingsPlatformActions(
    private val prefs: AppPreferences,
    private val onOpenHotaudio: () -> Unit = {},
    private val onOpenAudiochan: () -> Unit = {},
    private val onDownloadFolderSelected: (String) -> Unit = {},
) : SettingsPlatformActions {
    private val linuxPickerTool: String? by lazy {
        if (DesktopPlatform.os != DesktopPlatform.Os.LINUX) return@lazy null
        when {
            commandExists("zenity") -> "zenity"
            commandExists("kdialog") -> "kdialog"
            else -> null
        }
    }

    override fun chooseDownloadFolder() {
        val tool = linuxPickerTool ?: return
        val initial = prefs.downloadTreeUri()?.removePrefix("file://") ?: DesktopPlatform.downloadDir
        val qInitial = DesktopPlatform.shellQuote(initial)
        val cmd = when (tool) {
            "zenity" -> "${DesktopPlatform.linuxHostEnvPrefix()}zenity --file-selection --directory --title='Choose Download Folder' --filename=$qInitial/"
            "kdialog" -> "${DesktopPlatform.linuxHostEnvPrefix()}kdialog --getexistingdirectory $qInitial --title 'Choose Download Folder'"
            else -> return
        }
        val selected = runPickerCommand(cmd)?.trim()?.takeIf { it.isNotEmpty() } ?: return
        PlatformFileOps.ensureDir(selected)
        onDownloadFolderSelected("file://$selected")
    }

    override fun openHotaudioClearance() = onOpenHotaudio()

    override fun openAudiochanClearance() = onOpenAudiochan()

    override fun hotaudioClearanceDetail(): String? =
        prefs.hotaudioIpFamily()?.let { "Family: $it" }

    override fun canOpenDownloadFolder(): Boolean = true

    override fun openDownloadFolder() {
        val dir = prefs.downloadTreeUri()?.removePrefix("file://") ?: DesktopPlatform.downloadDir
        DesktopPlatform.openDirectory(dir)
    }

    override fun canPickBackupFiles(): Boolean = linuxPickerTool != null

    override fun pickBackupFile(onResult: (Result<String>) -> Unit) {
        val tool = linuxPickerTool
        if (tool == null) {
            onResult(Result.failure(UnsupportedOperationException("No native file picker available")))
            return
        }
        val initial = prefs.downloadTreeUri()?.removePrefix("file://") ?: DesktopPlatform.downloadDir
        val qInitial = DesktopPlatform.shellQuote(initial)
        val cmd = when (tool) {
            "zenity" -> "${DesktopPlatform.linuxHostEnvPrefix()}zenity --file-selection --title='Import Dawngasm Backup' --filename=$qInitial/"
            "kdialog" -> "${DesktopPlatform.linuxHostEnvPrefix()}kdialog --getopenfilename $qInitial '*.dgbackup *.json *.*|Dawngasm Backup' --title 'Import Dawngasm Backup'"
            else -> {
                onResult(Result.failure(UnsupportedOperationException("No native file picker available")))
                return
            }
        }
        val path = runPickerCommand(cmd)?.trim()
        if (path.isNullOrEmpty()) {
            onResult(Result.failure(IllegalStateException("File selection cancelled")))
            return
        }
        val content = PlatformFileOps.readText(path)
        if (content == null) {
            onResult(Result.failure(IllegalStateException("Could not read $path")))
        } else {
            onResult(Result.success(content))
        }
    }

    override fun saveBackupFile(
        suggestedName: String,
        content: String,
        onResult: (Result<String>) -> Unit,
    ) {
        val dir = prefs.downloadTreeUri()?.removePrefix("file://") ?: DesktopPlatform.downloadDir
        val path = "$dir/$suggestedName"
        val result = runCatching {
            PlatformFileOps.writeText(path, content)
            "Saved to $path"
        }
        onResult(result)
    }

    private fun commandExists(cmd: String): Boolean =
        platform.posix.system("command -v $cmd >/dev/null 2>&1") == 0

    private fun runPickerCommand(command: String): String? {
        val outPath = "${DesktopPlatform.cacheDir}/picker_${currentTimeMillis()}.txt".toPath()
        return try {
            outPath.parent?.let { FileSystem.SYSTEM.createDirectories(it) }
            val rc = platform.posix.system("$command > ${DesktopPlatform.shellQuote(outPath.toString())} 2>/dev/null")
            if (rc == 0 && FileSystem.SYSTEM.exists(outPath)) {
                FileSystem.SYSTEM.read(outPath) { readUtf8() }
            } else {
                null
            }
        } finally {
            runCatching { FileSystem.SYSTEM.delete(outPath) }
        }
    }
}
