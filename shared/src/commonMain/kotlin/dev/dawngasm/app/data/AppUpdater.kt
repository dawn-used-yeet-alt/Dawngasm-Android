package dev.dawngasm.app.data

import io.ktor.client.plugins.timeout
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.request.prepareGet
import io.ktor.client.statement.bodyAsChannel
import io.ktor.client.statement.bodyAsText
import io.ktor.http.isSuccess
import io.ktor.utils.io.readAvailable
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
data class GitHubReleaseDto(
    @SerialName("tag_name") val tagName: String = "",
    val name: String = "",
    val body: String = "",
    val draft: Boolean = false,
    val prerelease: Boolean = false,
    @SerialName("html_url") val htmlUrl: String = "",
    val assets: List<GitHubAssetDto> = emptyList(),
)

@Serializable
data class GitHubAssetDto(
    val name: String = "",
    @SerialName("browser_download_url") val browserDownloadUrl: String = "",
    val size: Long = 0L,
)

enum class UpdatePlatformKind {
    ANDROID,
    LINUX,
    MACOS,
    WINDOWS,
    IOS,
}

enum class LinuxPackageKind {
    APP_IMAGE,
    DEB,
    RPM,
    ARCH_PKG,
}

data class UpdateTargetInfo(
    val platform: UpdatePlatformKind,
    val arch: String,
    val linuxPackageKind: LinuxPackageKind = LinuxPackageKind.APP_IMAGE,
    val androidAbis: List<String> = emptyList(),
    val targetLabel: String = "",
)

data class UpdateInfo(
    val version: String,
    val tagName: String,
    val title: String,
    val changelog: String,
    val releaseUrl: String,
    val assetName: String?,
    val assetUrl: String?,
    val assetSizeBytes: Long,
    val targetLabel: String,
    val canDirectDownload: Boolean,
)

sealed interface UpdateDownloadState {
    data object Idle : UpdateDownloadState
    data class Downloading(val bytesRead: Long, val totalBytes: Long?) : UpdateDownloadState
    data object Installing : UpdateDownloadState
    data class Completed(val message: String) : UpdateDownloadState
    data class Failed(val error: String) : UpdateDownloadState
}

data class UpdaterState(
    val autoCheckEnabled: Boolean = true,
    val isChecking: Boolean = false,
    val availableUpdate: UpdateInfo? = null,
    val downloadState: UpdateDownloadState = UpdateDownloadState.Idle,
)

/**
 * Coordinates launch/manual release checks, downloads, and dismissal across
 * [AppViewModel] and [AppPresenter] without duplicating coroutine state logic.
 */
class UpdateCoordinator(
    private val prefs: AppPreferences,
    private val scope: CoroutineScope,
    private val onStateChanged: (UpdaterState) -> Unit,
    private val onMessage: (text: String, isError: Boolean) -> Unit,
) {
    private val _state = MutableStateFlow(
        UpdaterState(autoCheckEnabled = prefs.autoUpdateCheckEnabled()),
    )
    val state: StateFlow<UpdaterState> = _state.asStateFlow()

    private var checkJob: Job? = null
    private var downloadJob: Job? = null
    private var launchCheckAttempted: Boolean = false

    private fun updateState(transform: (UpdaterState) -> UpdaterState) {
        _state.update(transform)
        onStateChanged(_state.value)
    }

    fun toggleAutoCheck(enabled: Boolean) {
        prefs.saveAutoUpdateCheckEnabled(enabled)
        updateState { it.copy(autoCheckEnabled = enabled) }
    }

    fun checkForUpdates(currentVersion: String, manual: Boolean) {
        if (!manual) {
            if (launchCheckAttempted) return
            launchCheckAttempted = true
            if (!prefs.autoUpdateCheckEnabled()) return
        }
        if (checkJob?.isActive == true) return
        if (manual && currentVersion.isBlank()) {
            onMessage("App version unavailable for update check.", true)
            return
        }

        checkJob = scope.launch {
            updateState { it.copy(isChecking = true) }
            val result = withContext(Dispatchers.Default) {
                AppUpdater.fetchLatestRelease(currentVersion = currentVersion)
            }
            updateState { it.copy(isChecking = false) }
            result.onSuccess { release ->
                if (release == null) {
                    if (manual) {
                        onMessage("You're up to date (v${AppUpdater.normalizeVersion(currentVersion)}).", false)
                    }
                    return@onSuccess
                }
                val dismissed = prefs.dismissedUpdateVersion()
                if (!manual && dismissed != null &&
                    AppUpdater.normalizeVersion(dismissed) == release.version
                ) {
                    return@onSuccess
                }
                updateState {
                    it.copy(
                        availableUpdate = release,
                        downloadState = UpdateDownloadState.Idle,
                    )
                }
            }.onFailure { err ->
                if (manual) {
                    onMessage("Update check failed: ${err.message ?: "network error"}", true)
                }
            }
        }
    }

    fun startDownloadAndInstall() {
        val release = _state.value.availableUpdate ?: return
        if (downloadJob?.isActive == true) return

        downloadJob = scope.launch {
            if (!release.canDirectDownload) {
                updateState { it.copy(downloadState = UpdateDownloadState.Installing) }
                val res = UpdatePlatformSupport.installUpdate(null, release)
                res.onSuccess { msg ->
                    updateState { it.copy(downloadState = UpdateDownloadState.Completed(msg)) }
                }.onFailure { err ->
                    val msg = err.message ?: "Could not open release page"
                    updateState { it.copy(downloadState = UpdateDownloadState.Failed(msg)) }
                    onMessage(msg, true)
                }
                return@launch
            }

            updateState {
                it.copy(
                    downloadState = UpdateDownloadState.Downloading(
                        bytesRead = 0L,
                        totalBytes = release.assetSizeBytes.takeIf { s -> s > 0L },
                    ),
                )
            }
            var lastReported = -1L
            val downloadResult = withContext(Dispatchers.Default) {
                AppUpdater.downloadUpdateAsset(release) { bytesRead, totalBytes ->
                    val shouldEmit = bytesRead == 0L ||
                        (totalBytes != null && bytesRead >= totalBytes) ||
                        bytesRead - lastReported >= 64 * 1024L
                    if (shouldEmit) {
                        lastReported = bytesRead
                        updateState {
                            it.copy(downloadState = UpdateDownloadState.Downloading(bytesRead, totalBytes))
                        }
                    }
                }
            }

            downloadResult.onFailure { err ->
                val msg = err.message ?: "Download failed"
                updateState { it.copy(downloadState = UpdateDownloadState.Failed(msg)) }
                onMessage("Update download failed: $msg", true)
                return@launch
            }

            val filePath = downloadResult.getOrNull() ?: return@launch
            updateState { it.copy(downloadState = UpdateDownloadState.Installing) }
            val installResult = UpdatePlatformSupport.installUpdate(filePath, release)
            installResult.onSuccess { msg ->
                updateState { it.copy(downloadState = UpdateDownloadState.Completed(msg)) }
                onMessage(msg, false)
            }.onFailure { err ->
                val msg = err.message ?: "Install failed"
                updateState { it.copy(downloadState = UpdateDownloadState.Failed(msg)) }
                onMessage("Update install failed: $msg", true)
            }
        }
    }

    fun dismissPrompt(suppressForRelease: Boolean) {
        val current = _state.value.availableUpdate
        if (suppressForRelease && current != null) {
            prefs.saveDismissedUpdateVersion(current.version)
        }
        downloadJob?.cancel()
        downloadJob = null
        updateState {
            it.copy(
                availableUpdate = null,
                downloadState = UpdateDownloadState.Idle,
            )
        }
    }
}

expect class UpdateFileSink {
    fun write(bytes: ByteArray, length: Int)
    fun close()
}

expect object UpdatePlatformSupport {
    fun detectTarget(): UpdateTargetInfo
    fun updatesDirectory(): String
    fun openFileSink(path: String): UpdateFileSink
    suspend fun installUpdate(downloadedFilePath: String?, release: UpdateInfo): Result<String>
}

object AppUpdater {
    const val LATEST_RELEASE_API_URL =
        "https://api.github.com/repos/dawn-used-yeet-alt/Dawngasm-Android/releases/latest"
    const val RELEASES_PAGE_URL =
        "https://github.com/dawn-used-yeet-alt/Dawngasm-Android/releases/latest"

    private val json: Json get() = dev.dawngasm.app.model.TrackJson.json
    private val X64_TOKEN_REGEX = Regex("(^|[^a-z0-9])x64($|[^a-z0-9])")
    private val X86_TOKEN_REGEX = Regex("(^|[^a-z0-9])x86($|[^a-z0-9])")
    private val X86_64_TOKENS = listOf("x86_64", "amd64", "x64")
    private val ARM64_TOKENS = listOf("arm64", "aarch64")
    private val X86_TOKENS = listOf("x86", "i386", "i686")
    private val ARMV7_TOKENS = listOf("armeabi-v7a", "armv7")
    private val ALL_ARCH_TOKENS = listOf("x86_64", "amd64", "x64", "arm64", "aarch64", "i386", "i686", "armeabi-v7a", "armv7")

    fun normalizeVersion(raw: String): String =
        raw.trim().removePrefix("v").removePrefix("V")

    /**
     * Parses the numeric core tuple (`major.minor.patch...`) from strings such as
     * `"v2.1.1"`, `"2.1.1-debug"`, or `"1.0.224-debug"`.
     */
    fun parseCoreVersion(raw: String): List<Int>? {
        val core = normalizeVersion(raw)
            .substringBefore('-')
            .substringBefore('+')
            .trim()
        if (core.isEmpty()) return null
        val parts = core.split('.')
        if (parts.isEmpty()) return null
        val numbers = ArrayList<Int>(parts.size)
        for (part in parts) {
            val digits = part.trim()
            if (digits.isEmpty() || !digits.all { it.isDigit() }) return null
            numbers += digits.toIntOrNull() ?: return null
        }
        return numbers
    }

    fun compareVersions(a: String, b: String): Int {
        val parsedA = parseCoreVersion(a)
        val parsedB = parseCoreVersion(b)
        if (parsedA != null && parsedB != null) {
            val maxLen = maxOf(parsedA.size, parsedB.size)
            for (i in 0 until maxLen) {
                val va = parsedA.getOrElse(i) { 0 }
                val vb = parsedB.getOrElse(i) { 0 }
                if (va != vb) return va.compareTo(vb)
            }
            return 0
        }
        return normalizeVersion(a).compareTo(normalizeVersion(b))
    }

    fun isNewerVersion(currentVersion: String, remoteVersion: String): Boolean =
        compareVersions(remoteVersion, currentVersion) > 0

    fun normalizeArch(raw: String): String = when (raw.trim().lowercase()) {
        "x64", "x86_64", "amd64" -> "x86_64"
        "arm64", "aarch64", "arm64-v8a" -> "arm64"
        "x86", "i386", "i686" -> "x86"
        "armeabi-v7a", "arm" -> "armeabi-v7a"
        else -> raw.trim().lowercase()
    }

    private fun archTokensFor(arch: String): List<String> = when (normalizeArch(arch)) {
        "x86_64" -> X86_64_TOKENS
        "arm64" -> ARM64_TOKENS
        "x86" -> X86_TOKENS
        "armeabi-v7a" -> ARMV7_TOKENS
        else -> listOf(arch.trim().lowercase()).filter { it.isNotEmpty() }
    }

    private fun containsToken(nameLower: String, token: String): Boolean = when (token) {
        "x64" -> X64_TOKEN_REGEX.containsMatchIn(nameLower)
        "x86" -> X86_TOKEN_REGEX.containsMatchIn(nameLower)
        else -> nameLower.contains(token)
    }

    private fun matchesTargetArch(assetNameLower: String, targetArch: String): Boolean =
        archTokensFor(targetArch).any { containsToken(assetNameLower, it) }

    private fun matchesConflictingArch(assetNameLower: String, targetArch: String): Boolean {
        val ownTokens = archTokensFor(targetArch)
        return ALL_ARCH_TOKENS.any { token ->
            token !in ownTokens && containsToken(assetNameLower, token)
        }
    }

    fun selectAssetForTarget(
        assets: List<GitHubAssetDto>,
        target: UpdateTargetInfo,
    ): GitHubAssetDto? {
        if (assets.isEmpty()) return null
        val arch = normalizeArch(target.arch)

        return when (target.platform) {
            UpdatePlatformKind.ANDROID -> {
                val apks = assets.filter { it.name.lowercase().endsWith(".apk") }
                if (apks.isEmpty()) return null
                for (abi in target.androidAbis) {
                    val abiMatch = apks.firstOrNull { it.name.lowercase().contains(abi.lowercase()) }
                    if (abiMatch != null) return abiMatch
                }
                apks.firstOrNull { it.name.lowercase().contains("universal") }
                    ?: apks.firstOrNull { asset ->
                        val lower = asset.name.lowercase()
                        ALL_ARCH_TOKENS.none { containsToken(lower, it) }
                    }
                    ?: apks.firstOrNull()
            }

            UpdatePlatformKind.LINUX -> {
                val linuxAssets = assets.filter { asset ->
                    val lower = asset.name.lowercase()
                    lower.contains("linux") ||
                        lower.endsWith(".appimage") ||
                        lower.endsWith(".deb") ||
                        lower.endsWith(".rpm") ||
                        lower.endsWith(".pkg.tar.zst")
                }.filter { !matchesConflictingArch(it.name.lowercase(), arch) }

                val archPool = linuxAssets.filter { matchesTargetArch(it.name.lowercase(), arch) }
                    .ifEmpty { linuxAssets }
                if (archPool.isEmpty()) return null

                val preferredSuffixes = when (target.linuxPackageKind) {
                    LinuxPackageKind.ARCH_PKG -> listOf(".pkg.tar.zst", ".appimage", ".tar.gz", ".deb", ".rpm")
                    LinuxPackageKind.DEB -> listOf(".deb", ".appimage", ".tar.gz", ".rpm", ".pkg.tar.zst")
                    LinuxPackageKind.RPM -> listOf(".rpm", ".appimage", ".tar.gz", ".deb", ".pkg.tar.zst")
                    LinuxPackageKind.APP_IMAGE -> listOf(".appimage", ".tar.gz", ".deb", ".rpm", ".pkg.tar.zst")
                }

                for (suffix in preferredSuffixes) {
                    val found = archPool.firstOrNull { it.name.lowercase().endsWith(suffix) }
                    if (found != null) return found
                }
                archPool.firstOrNull()
            }

            UpdatePlatformKind.MACOS -> {
                val macAssets = assets.filter { asset ->
                    val lower = asset.name.lowercase()
                    lower.contains("macos") || lower.contains("darwin") ||
                        lower.endsWith(".dmg") || lower.endsWith(".pkg")
                }.filter { !matchesConflictingArch(it.name.lowercase(), arch) }

                val archPool = macAssets.filter { matchesTargetArch(it.name.lowercase(), arch) }
                    .ifEmpty { macAssets }
                archPool.firstOrNull { it.name.lowercase().endsWith(".dmg") }
                    ?: archPool.firstOrNull { it.name.lowercase().endsWith(".pkg") }
                    ?: archPool.firstOrNull()
            }

            UpdatePlatformKind.WINDOWS -> {
                val winAssets = assets.filter { asset ->
                    val lower = asset.name.lowercase()
                    lower.contains("windows") || lower.contains("win64") ||
                        lower.endsWith(".msi") || lower.endsWith(".exe") ||
                        (lower.endsWith(".zip") && lower.contains("win"))
                }.filter { !matchesConflictingArch(it.name.lowercase(), arch) }

                val archPool = winAssets.filter { matchesTargetArch(it.name.lowercase(), arch) }
                    .ifEmpty { winAssets }
                archPool.firstOrNull { it.name.lowercase().endsWith(".msi") }
                    ?: archPool.firstOrNull { it.name.lowercase().endsWith(".exe") }
                    ?: archPool.firstOrNull { it.name.lowercase().endsWith(".zip") }
                    ?: archPool.firstOrNull()
            }

            UpdatePlatformKind.IOS -> {
                assets.firstOrNull { it.name.lowercase().endsWith(".ipa") }
            }
        }
    }

    suspend fun fetchLatestRelease(
        currentVersion: String,
        target: UpdateTargetInfo = UpdatePlatformSupport.detectTarget(),
    ): Result<UpdateInfo?> = runCatching {
        val response = BackupHttpClient.client.get(LATEST_RELEASE_API_URL) {
            header("Accept", "application/vnd.github+json")
            header("User-Agent", Network.APP_USER_AGENT)
            timeout {
                requestTimeoutMillis = 15_000
                socketTimeoutMillis = 15_000
            }
        }
        if (!response.status.isSuccess()) {
            error("GitHub API returned HTTP ${response.status.value}")
        }
        val dto = json.decodeFromString(GitHubReleaseDto.serializer(), response.bodyAsText())
        if (dto.draft || dto.tagName.isBlank()) return@runCatching null

        val remoteVersion = normalizeVersion(dto.tagName)
        if (!isNewerVersion(currentVersion = currentVersion, remoteVersion = remoteVersion)) {
            return@runCatching null
        }

        val asset = selectAssetForTarget(dto.assets, target)
        UpdateInfo(
            version = remoteVersion,
            tagName = dto.tagName,
            title = dto.name.ifBlank { dto.tagName },
            changelog = dto.body.trim().ifBlank { "No changelog notes were provided for this release." },
            releaseUrl = dto.htmlUrl.ifBlank { RELEASES_PAGE_URL },
            assetName = asset?.name,
            assetUrl = asset?.browserDownloadUrl,
            assetSizeBytes = asset?.size ?: 0L,
            targetLabel = target.targetLabel,
            canDirectDownload = target.platform != UpdatePlatformKind.IOS && asset != null,
        )
    }.onFailure { if (it is CancellationException) throw it }

    suspend fun downloadUpdateAsset(
        release: UpdateInfo,
        onProgress: (bytesRead: Long, totalBytes: Long?) -> Unit = { _, _ -> },
    ): Result<String> {
        val assetUrl = release.assetUrl
            ?: return Result.failure(IllegalStateException("No downloadable package found for ${release.targetLabel}."))
        val assetName = release.assetName?.takeIf { it.isNotBlank() }
            ?: "dawngasm-update-${release.version}"
        val dir = UpdatePlatformSupport.updatesDirectory()
        PlatformFileOps.ensureDir(dir)
        val destPath = "$dir/$assetName"
        PlatformFileOps.deleteFile(destPath)

        return runCatching {
            BackupHttpClient.client.prepareGet(assetUrl) {
                header("User-Agent", Network.APP_USER_AGENT)
                timeout {
                    requestTimeoutMillis = 600_000
                    socketTimeoutMillis = 60_000
                }
            }.execute { response ->
                if (!response.status.isSuccess()) {
                    error("Download failed: HTTP ${response.status.value}")
                }
                val totalBytes = response.headers["Content-Length"]?.toLongOrNull()
                    ?: release.assetSizeBytes.takeIf { it > 0L }
                val channel = response.bodyAsChannel()
                val buffer = ByteArray(32 * 1024)
                var bytesRead = 0L
                onProgress(0L, totalBytes)
                val sink = UpdatePlatformSupport.openFileSink(destPath)
                try {
                    while (!channel.isClosedForRead) {
                        val read = channel.readAvailable(buffer, 0, buffer.size)
                        if (read < 0) break
                        if (read > 0) {
                            sink.write(buffer, read)
                            bytesRead += read
                            onProgress(bytesRead, totalBytes)
                        }
                    }
                } finally {
                    sink.close()
                }
            }
            if (!PlatformFileOps.fileExists(destPath) || PlatformFileOps.fileLength(destPath) <= 0L) {
                error("Downloaded update file was empty")
            }
            destPath
        }.onFailure { t ->
            if (t is CancellationException) throw t
            PlatformFileOps.deleteFile(destPath)
        }
    }

    fun formatByteSize(bytes: Long): String {
        if (bytes <= 0L) return ""
        val mb = bytes / (1024.0 * 1024.0)
        if (mb >= 1.0) {
            val tenths = kotlin.math.round(mb * 10.0).toLong()
            return "${tenths / 10}.${tenths % 10} MB"
        }
        val kb = kotlin.math.max(1L, bytes / 1024L)
        return "$kb KB"
    }

    fun inferLinuxPackageKind(
        appImageEnv: String?,
        pacmanInstalled: Boolean,
        dpkgInstalled: Boolean,
        rpmInstalled: Boolean,
        osReleaseContent: String?,
        hasPacman: Boolean = false,
        hasDpkg: Boolean = false,
        hasRpm: Boolean = false,
    ): LinuxPackageKind {
        if (!appImageEnv.isNullOrBlank()) return LinuxPackageKind.APP_IMAGE
        if (pacmanInstalled) return LinuxPackageKind.ARCH_PKG
        if (dpkgInstalled) return LinuxPackageKind.DEB
        if (rpmInstalled) return LinuxPackageKind.RPM
        val lower = osReleaseContent?.lowercase().orEmpty()
        val looksArch = lower.contains("arch") || lower.contains("cachyos") ||
            lower.contains("endeavouros") || lower.contains("manjaro") || lower.contains("garuda")
        val looksDeb = lower.contains("debian") || lower.contains("ubuntu") ||
            lower.contains("linuxmint") || lower.contains("pop")
        val looksRpm = lower.contains("fedora") || lower.contains("rhel") ||
            lower.contains("centos") || lower.contains("opensuse") || lower.contains("suse")
        return when {
            looksArch && hasPacman -> LinuxPackageKind.ARCH_PKG
            looksDeb && hasDpkg -> LinuxPackageKind.DEB
            looksRpm && hasRpm -> LinuxPackageKind.RPM
            else -> LinuxPackageKind.APP_IMAGE
        }
    }

    fun linuxPackageLabel(kind: LinuxPackageKind): String = when (kind) {
        LinuxPackageKind.APP_IMAGE -> "AppImage"
        LinuxPackageKind.DEB -> ".deb package"
        LinuxPackageKind.RPM -> ".rpm package"
        LinuxPackageKind.ARCH_PKG -> "Arch .pkg.tar.zst"
    }
}
