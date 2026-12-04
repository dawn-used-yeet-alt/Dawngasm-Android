package dev.dawngasm.app.data

import java.io.BufferedOutputStream
import java.io.File
import java.io.FileOutputStream
import java.nio.file.Files
import java.nio.file.Paths
import java.nio.file.StandardCopyOption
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

    actual fun updatesDirectory(): String =
        DesktopPlatform.cacheDir.resolve("updates").toString()

    actual fun openFileSink(path: String): UpdateFileSink {
        val file = File(path)
        file.parentFile?.mkdirs()
        return UpdateFileSink(BufferedOutputStream(FileOutputStream(file), 32 * 1024))
    }

    actual suspend fun installUpdate(
        downloadedFilePath: String?,
        release: UpdateInfo,
    ): Result<String> = withContext(Dispatchers.IO) {
        runCatching {
            val filePath = downloadedFilePath
                ?: error("Missing downloaded update file path")
            val file = File(filePath)
            if (!file.exists() || file.length() <= 0L) {
                error("Downloaded update file does not exist")
            }

            when (DesktopPlatform.os) {
                DesktopPlatform.Os.LINUX -> installLinux(file, detectLinuxPackageKind())
                DesktopPlatform.Os.MACOS -> {
                    ProcessBuilder("open", file.absolutePath).start()
                    "Opened ${file.name} in macOS Finder."
                }

                DesktopPlatform.Os.WINDOWS -> {
                    val lower = file.name.lowercase()
                    when {
                        lower.endsWith(".msi") -> {
                            ProcessBuilder("msiexec", "/i", file.absolutePath).start()
                            "Started installer for ${file.name}."
                        }
                        lower.endsWith(".exe") -> {
                            ProcessBuilder(file.absolutePath).start()
                            "Launched ${file.name}."
                        }
                        else -> {
                            runCatching {
                                ProcessBuilder("explorer.exe", "/select,${file.absolutePath}").start()
                            }.onFailure {
                                DesktopPlatform.openDirectory(file.parentFile.toPath())
                            }
                            "Downloaded ${file.name} to ${file.parent}. Extract to update."
                        }
                    }
                }
            }
        }
    }

    private fun detectLinuxPackageKind(): LinuxPackageKind {
        val appImageEnv = System.getenv("APPIMAGE")
        val osRelease = runCatching { File("/etc/os-release").takeIf { it.exists() }?.readText() }.getOrNull()
        return AppUpdater.inferLinuxPackageKind(
            appImageEnv = appImageEnv,
            pacmanInstalled = commandSucceeds("pacman", "-Q", "dawngasm"),
            dpkgInstalled = commandSucceeds("dpkg", "-s", "dawngasm"),
            rpmInstalled = commandSucceeds("rpm", "-q", "dawngasm"),
            osReleaseContent = osRelease,
            hasPacman = commandExists("pacman"),
            hasDpkg = commandExists("dpkg") || commandExists("apt-get"),
            hasRpm = commandExists("rpm") || commandExists("dnf") || commandExists("zypper"),
        )
    }

    private fun installLinux(file: File, kind: LinuxPackageKind): String {
        val lower = file.name.lowercase()
        val effectiveKind = when {
            lower.endsWith(".appimage") -> LinuxPackageKind.APP_IMAGE
            lower.endsWith(".pkg.tar.zst") -> LinuxPackageKind.ARCH_PKG
            lower.endsWith(".deb") -> LinuxPackageKind.DEB
            lower.endsWith(".rpm") -> LinuxPackageKind.RPM
            else -> kind
        }

        if (effectiveKind == LinuxPackageKind.APP_IMAGE) {
            file.setExecutable(true, false)
            val runningAppImage = System.getenv("APPIMAGE")?.takeIf { it.isNotBlank() }
            if (runningAppImage != null) {
                val targetPath = Paths.get(runningAppImage)
                val updated = runCatching {
                    val tmp = targetPath.resolveSibling("${targetPath.fileName}.update.tmp")
                    Files.copy(file.toPath(), tmp, StandardCopyOption.REPLACE_EXISTING)
                    tmp.toFile().setExecutable(true, false)
                    Files.move(tmp, targetPath, StandardCopyOption.REPLACE_EXISTING)
                    targetPath.toFile().setExecutable(true, false)
                    ProcessBuilder(runningAppImage).start()
                    true
                }.getOrDefault(false)
                if (updated) {
                    return "Replaced AppImage at $runningAppImage and launched the new version."
                }
            }
            val launched = runCatching { ProcessBuilder(file.absolutePath).start() }.isSuccess
            if (launched) {
                return "Launched updated AppImage from ${file.absolutePath}."
            }
            DesktopPlatform.openDirectory(file.parentFile.toPath())
            return "Downloaded ${file.name} to ${file.parent}."
        }

        val installAttempt: Pair<Boolean, String> = when (effectiveKind) {
            LinuxPackageKind.ARCH_PKG -> {
                val ok = commandExists("pkexec") && commandExists("pacman") &&
                    commandSucceeds("pkexec", "pacman", "-U", "--noconfirm", file.absolutePath)
                ok to "sudo pacman -U '${file.absolutePath}'"
            }

            LinuxPackageKind.DEB -> {
                val ok = commandExists("pkexec") && (
                    (commandExists("apt-get") && commandSucceeds("pkexec", "apt-get", "install", "-y", file.absolutePath)) ||
                        (commandExists("dpkg") && commandSucceeds("pkexec", "dpkg", "-i", file.absolutePath))
                    )
                ok to "sudo apt install '${file.absolutePath}'"
            }

            LinuxPackageKind.RPM -> {
                val ok = commandExists("pkexec") && (
                    (commandExists("dnf") && commandSucceeds("pkexec", "dnf", "install", "-y", file.absolutePath)) ||
                        (commandExists("zypper") && commandSucceeds("pkexec", "zypper", "install", "-y", "--allow-unsigned-rpm", file.absolutePath)) ||
                        (commandExists("rpm") && commandSucceeds("pkexec", "rpm", "-Uvh", file.absolutePath))
                    )
                ok to "sudo dnf install '${file.absolutePath}'"
            }

            LinuxPackageKind.APP_IMAGE -> false to file.absolutePath
        }

        if (installAttempt.first) {
            return "Installed ${file.name}. Restart Dawngasm to switch to the updated version."
        }
        runCatching { ProcessBuilder("xdg-open", file.absolutePath).start() }
        DesktopPlatform.openDirectory(file.parentFile.toPath())
        return "Saved ${file.name} to ${file.parent}. Install with: ${installAttempt.second}"
    }

    private fun commandExists(cmd: String): Boolean =
        commandSucceeds("sh", "-c", "command -v $cmd >/dev/null 2>&1")

    private fun commandSucceeds(vararg args: String): Boolean = runCatching {
        val process = ProcessBuilder(*args)
            .redirectErrorStream(true)
            .start()
        process.waitFor() == 0
    }.getOrDefault(false)
}
