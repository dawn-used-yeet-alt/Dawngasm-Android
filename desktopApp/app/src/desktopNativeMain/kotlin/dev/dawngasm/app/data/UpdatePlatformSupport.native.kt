package dev.dawngasm.app.data

import kotlinx.cinterop.ExperimentalForeignApi
import kotlinx.cinterop.convert
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import okio.BufferedSink
import okio.FileSystem
import okio.Path.Companion.toPath
import okio.buffer

actual class UpdateFileSink(private val sink: BufferedSink) {
    actual fun write(bytes: ByteArray, length: Int) {
        if (length > 0) {
            sink.write(bytes, 0, length)
        }
    }

    actual fun close() {
        sink.flush()
        sink.close()
    }
}

@OptIn(ExperimentalForeignApi::class)
actual object UpdatePlatformSupport {
    actual fun detectTarget(): UpdateTargetInfo {
        val arch = AppUpdater.normalizeArch(DesktopPlatform.arch)
        return when (DesktopPlatform.os) {
            DesktopPlatform.Os.LINUX -> {
                val linuxKind = detectLinuxPackageKind()
                val label = AppUpdater.linuxPackageLabel(linuxKind)
                UpdateTargetInfo(
                    platform = UpdatePlatformKind.LINUX,
                    arch = arch,
                    linuxPackageKind = linuxKind,
                    targetLabel = "Linux ($arch, $label)",
                )
            }

            DesktopPlatform.Os.MACOS -> UpdateTargetInfo(
                platform = UpdatePlatformKind.MACOS,
                arch = arch,
                targetLabel = "macOS ($arch, .dmg)",
            )

            DesktopPlatform.Os.WINDOWS -> UpdateTargetInfo(
                platform = UpdatePlatformKind.WINDOWS,
                arch = arch,
                targetLabel = "Windows ($arch, .zip)",
            )
        }
    }

    actual fun updatesDirectory(): String = "${DesktopPlatform.cacheDir}/updates"

    actual fun openFileSink(path: String): UpdateFileSink {
        val p = path.toPath()
        p.parent?.let { FileSystem.SYSTEM.createDirectories(it) }
        return UpdateFileSink(FileSystem.SYSTEM.sink(p).buffer())
    }

    actual suspend fun installUpdate(
        downloadedFilePath: String?,
        release: UpdateInfo,
    ): Result<String> = withContext(Dispatchers.Default) {
        runCatching {
            val filePath = downloadedFilePath
                ?: error("Missing downloaded update file path")
            if (!PlatformFileOps.fileExists(filePath) || PlatformFileOps.fileLength(filePath) <= 0L) {
                error("Downloaded update file does not exist")
            }
            val fileName = filePath.substringAfterLast('/').substringAfterLast('\\')
            val parentDir = filePath.substringBeforeLast('/').ifBlank { updatesDirectory() }

            when (DesktopPlatform.os) {
                DesktopPlatform.Os.LINUX -> installLinux(filePath, fileName, parentDir, detectLinuxPackageKind())
                DesktopPlatform.Os.MACOS -> {
                    platform.posix.system("open ${shellQuote(filePath)} &")
                    "Opened $fileName."
                }

                DesktopPlatform.Os.WINDOWS -> {
                    val winPath = filePath.replace('/', '\\')
                    val winDir = parentDir.replace('/', '\\')
                    val lower = fileName.lowercase()
                    when {
                        lower.endsWith(".msi") -> {
                            platform.posix.system("msiexec /i \"$winPath\"")
                            "Started installer for $fileName."
                        }
                        lower.endsWith(".exe") -> {
                            platform.posix.system("start \"\" \"$winPath\"")
                            "Launched $fileName."
                        }
                        else -> {
                            platform.posix.system("explorer /select,\"$winPath\"")
                            "Downloaded $fileName to $winDir. Extract the archive to update."
                        }
                    }
                }
            }
        }
    }

    private fun detectLinuxPackageKind(): LinuxPackageKind {
        val appImageEnv = DesktopPlatform.env("APPIMAGE")
        val osRelease = PlatformFileOps.readText("/etc/os-release")
        return AppUpdater.inferLinuxPackageKind(
            appImageEnv = appImageEnv,
            pacmanInstalled = platform.posix.system("pacman -Q dawngasm >/dev/null 2>&1") == 0,
            dpkgInstalled = platform.posix.system("dpkg -s dawngasm >/dev/null 2>&1") == 0,
            rpmInstalled = platform.posix.system("rpm -q dawngasm >/dev/null 2>&1") == 0,
            osReleaseContent = osRelease,
            hasPacman = commandExists("pacman"),
            hasDpkg = commandExists("dpkg") || commandExists("apt-get"),
            hasRpm = commandExists("rpm") || commandExists("dnf") || commandExists("zypper"),
        )
    }

    private fun installLinux(
        filePath: String,
        fileName: String,
        parentDir: String,
        detectedKind: LinuxPackageKind,
    ): String {
        val lower = fileName.lowercase()
        val effectiveKind = when {
            lower.endsWith(".appimage") -> LinuxPackageKind.APP_IMAGE
            lower.endsWith(".pkg.tar.zst") -> LinuxPackageKind.ARCH_PKG
            lower.endsWith(".deb") -> LinuxPackageKind.DEB
            lower.endsWith(".rpm") -> LinuxPackageKind.RPM
            else -> detectedKind
        }

        if (effectiveKind == LinuxPackageKind.APP_IMAGE) {
            runCatching {
                platform.posix.chmod(filePath, 493.convert()) // 0755
            }
            val runningAppImage = DesktopPlatform.env("APPIMAGE")
            if (runningAppImage != null) {
                val replaced = runCatching {
                    val tmp = "$runningAppImage.update.tmp".toPath()
                    val src = filePath.toPath()
                    val dst = runningAppImage.toPath()
                    FileSystem.SYSTEM.copy(src, tmp)
                    platform.posix.chmod(tmp.toString(), 493.convert())
                    FileSystem.SYSTEM.atomicMove(tmp, dst)
                    platform.posix.chmod(runningAppImage, 493.convert())
                    platform.posix.system("${shellQuote(runningAppImage)} >/dev/null 2>&1 &")
                    true
                }.getOrDefault(false)
                if (replaced) {
                    return "Replaced AppImage at $runningAppImage and launched the new version."
                }
            }
            val launched = platform.posix.system("${shellQuote(filePath)} >/dev/null 2>&1 &") == 0
            if (launched) {
                return "Launched updated AppImage from $filePath."
            }
            DesktopPlatform.openDirectory(parentDir)
            return "Downloaded $fileName to $parentDir."
        }

        val qPath = shellQuote(filePath)
        val hasPkexec = commandExists("pkexec")
        val (installed, manualCmd) = when (effectiveKind) {
            LinuxPackageKind.ARCH_PKG -> {
                val ok = hasPkexec && commandExists("pacman") &&
                    platform.posix.system("pkexec pacman -U --noconfirm $qPath >/dev/null 2>&1") == 0
                ok to "sudo pacman -U $qPath"
            }

            LinuxPackageKind.DEB -> {
                val ok = hasPkexec && (
                    (commandExists("apt-get") && platform.posix.system("pkexec apt-get install -y $qPath >/dev/null 2>&1") == 0) ||
                        (commandExists("dpkg") && platform.posix.system("pkexec dpkg -i $qPath >/dev/null 2>&1") == 0)
                    )
                ok to "sudo apt install $qPath"
            }

            LinuxPackageKind.RPM -> {
                val ok = hasPkexec && (
                    (commandExists("dnf") && platform.posix.system("pkexec dnf install -y $qPath >/dev/null 2>&1") == 0) ||
                        (commandExists("zypper") && platform.posix.system("pkexec zypper install -y --allow-unsigned-rpm $qPath >/dev/null 2>&1") == 0) ||
                        (commandExists("rpm") && platform.posix.system("pkexec rpm -Uvh $qPath >/dev/null 2>&1") == 0)
                    )
                ok to "sudo dnf install $qPath"
            }

            LinuxPackageKind.APP_IMAGE -> false to qPath
        }

        if (installed) {
            return "Installed $fileName. Restart Dawngasm to switch to the updated version."
        }
        platform.posix.system("xdg-open $qPath >/dev/null 2>&1 &")
        DesktopPlatform.openDirectory(parentDir)
        return "Saved $fileName to $parentDir. Install with: $manualCmd"
    }

    private fun commandExists(cmd: String): Boolean =
        platform.posix.system("command -v $cmd >/dev/null 2>&1") == 0

    private fun shellQuote(value: String): String =
        "'" + value.replace("'", "'\\''") + "'"
}
