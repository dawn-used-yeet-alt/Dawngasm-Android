package dev.dawngasm.app.data

import kotlin.experimental.ExperimentalNativeApi
import kotlin.native.Platform as KonanPlatform
import kotlinx.cinterop.ExperimentalForeignApi
import kotlinx.cinterop.toKString

@OptIn(ExperimentalNativeApi::class, ExperimentalForeignApi::class)
object DesktopPlatform {
    enum class Os {
        LINUX,
        WINDOWS,
        MACOS,
    }

    private val osFamilyName: String = KonanPlatform.osFamily.name.lowercase()

    val os: Os = when {
        osFamilyName.contains("macos") || osFamilyName.contains("osx") -> Os.MACOS
        osFamilyName.contains("windows") || osFamilyName.contains("mingw") -> Os.WINDOWS
        else -> Os.LINUX
    }

    val arch: String = when (val a = KonanPlatform.cpuArchitecture.name.lowercase()) {
        "arm64", "aarch64" -> "arm64"
        "x64", "x86_64", "amd64" -> "x64"
        "x86", "i386", "i686" -> "x86"
        else -> a
    }

    val platformKey: String = when (os) {
        Os.LINUX -> "linux"
        Os.WINDOWS -> "windows"
        Os.MACOS -> "macos"
    }

    val nativePlatformDir: String = "$platformKey-$arch"

    val displayName: String = when (os) {
        Os.LINUX -> "Linux ($arch)"
        Os.WINDOWS -> "Windows ($arch)"
        Os.MACOS -> "macOS ($arch)"
    }

    fun env(name: String): String? =
        platform.posix.getenv(name)?.toKString()?.takeIf { it.isNotBlank() }

    private val home: String =
        env("HOME") ?: env("USERPROFILE") ?: "."

    private val xdgConfigHome: String =
        env("XDG_CONFIG_HOME") ?: "$home/.config"

    val configDir: String = env("DAWNGASM_CONFIG_DIR")
        ?: when (os) {
            Os.LINUX -> "$xdgConfigHome/dawngasm"
            Os.WINDOWS -> (env("APPDATA") ?: "$home/AppData/Roaming") + "/Dawngasm"
            Os.MACOS -> "$home/Library/Application Support/Dawngasm"
        }

    val cacheDir: String = env("DAWNGASM_CACHE_DIR")
        ?: when (os) {
            Os.LINUX -> (env("XDG_CACHE_HOME") ?: "$home/.cache") + "/dawngasm"
            Os.WINDOWS -> (env("LOCALAPPDATA") ?: "$home/AppData/Local") + "/Dawngasm/cache"
            Os.MACOS -> "$home/Library/Caches/Dawngasm"
        }

    private fun resolveLinuxMusicDir(): String {
        env("XDG_MUSIC_DIR")?.let { return it }
        val userDirs = PlatformFileOps.readText("$xdgConfigHome/user-dirs.dirs")
        if (!userDirs.isNullOrBlank()) {
            for (rawLine in userDirs.lineSequence()) {
                val line = rawLine.trim()
                if (!line.startsWith("XDG_MUSIC_DIR=")) continue
                val value = line.substringAfter('=').trim().trim('"').trim('\'')
                if (value.isNotEmpty()) {
                    return value
                        .replace("\$HOME", home)
                        .replace("\${HOME}", home)
                }
            }
        }
        return "$home/Music"
    }

    val musicDir: String by lazy {
        env("DAWNGASM_MUSIC_DIR")
            ?: when (os) {
                Os.LINUX -> "${resolveLinuxMusicDir()}/Dawngasm"
                Os.WINDOWS, Os.MACOS -> "$home/Music/Dawngasm"
            }
    }

    val nativeDir: String = "$configDir/native"
    val nativePlatformPath: String = "$nativeDir/$nativePlatformDir"
    val logsDir: String = "$configDir/logs"
    val settingsFile: String = "$configDir/settings.json"
    val downloadDir: String get() = musicDir

    fun ensureDirectories() {
        PlatformFileOps.ensureDir(configDir)
        PlatformFileOps.ensureDir(cacheDir)
        PlatformFileOps.ensureDir(logsDir)
    }

    fun shellQuote(value: String): String =
        "'" + value.replace("'", "'\\''") + "'"

    /**
     * When running inside an AppImage or wrapper script that overrides LD_LIBRARY_PATH,
     * external system binaries (xdg-open, zenity, WebKitGTK helper) should inherit the
     * host's library path rather than bundled AppImage libraries.
     */
    fun linuxHostEnvPrefix(): String {
        if (os != Os.LINUX) return ""
        val originalLd = env("ORIGINAL_LD_LIBRARY_PATH")
        return when {
            originalLd != null -> "LD_LIBRARY_PATH=${shellQuote(originalLd)} "
            !env("APPDIR").isNullOrBlank() || !env("APPIMAGE").isNullOrBlank() -> "env -u LD_LIBRARY_PATH "
            else -> ""
        }
    }

    fun openDirectory(directory: String): Boolean {
        PlatformFileOps.ensureDir(directory)
        return when (os) {
            Os.MACOS -> platform.posix.system("open ${shellQuote(directory)} &") == 0
            Os.WINDOWS -> platform.posix.system("explorer \"${directory.replace("\"", "\\\"")}\"") == 0
            Os.LINUX -> platform.posix.system("${linuxHostEnvPrefix()}xdg-open ${shellQuote(directory)} >/dev/null 2>&1 &") == 0
        }
    }
}
