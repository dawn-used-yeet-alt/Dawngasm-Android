package dev.dawngasm.app.data

import com.russhwolf.settings.MapSettings
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class AppUpdaterTest {

    private val sampleReleaseAssets = listOf(
        GitHubAssetDto(
            name = "Dawngasm-2.2.0-linux-x86_64.AppImage",
            browserDownloadUrl = "https://example.com/Dawngasm-2.2.0-linux-x86_64.AppImage",
            size = 50_000_000L,
        ),
        GitHubAssetDto(
            name = "Dawngasm-2.2.0-linux-x86_64.deb",
            browserDownloadUrl = "https://example.com/Dawngasm-2.2.0-linux-x86_64.deb",
            size = 42_000_000L,
        ),
        GitHubAssetDto(
            name = "Dawngasm-2.2.0-linux-x86_64.pkg.tar.zst",
            browserDownloadUrl = "https://example.com/Dawngasm-2.2.0-linux-x86_64.pkg.tar.zst",
            size = 40_000_000L,
        ),
        GitHubAssetDto(
            name = "Dawngasm-2.2.0-linux-x86_64.rpm",
            browserDownloadUrl = "https://example.com/Dawngasm-2.2.0-linux-x86_64.rpm",
            size = 43_000_000L,
        ),
        GitHubAssetDto(
            name = "Dawngasm-2.2.0-macos-arm64.dmg",
            browserDownloadUrl = "https://example.com/Dawngasm-2.2.0-macos-arm64.dmg",
            size = 45_000_000L,
        ),
        GitHubAssetDto(
            name = "Dawngasm-2.2.0-macos-x86_64.dmg",
            browserDownloadUrl = "https://example.com/Dawngasm-2.2.0-macos-x86_64.dmg",
            size = 46_000_000L,
        ),
        GitHubAssetDto(
            name = "Dawngasm-2.2.0-windows-x86_64.zip",
            browserDownloadUrl = "https://example.com/Dawngasm-2.2.0-windows-x86_64.zip",
            size = 44_000_000L,
        ),
        GitHubAssetDto(
            name = "Dawngasm-2.2.0.apk",
            browserDownloadUrl = "https://example.com/Dawngasm-2.2.0.apk",
            size = 28_000_000L,
        ),
        GitHubAssetDto(
            name = "Dawngasm.ipa",
            browserDownloadUrl = "https://example.com/Dawngasm.ipa",
            size = 30_000_000L,
        ),
        GitHubAssetDto(
            name = "SHA256SUMS.txt",
            browserDownloadUrl = "https://example.com/SHA256SUMS.txt",
            size = 1024L,
        ),
    )

    @Test
    fun versionComparisonHandlesTagsDebugAndMultiDigitSegments() {
        assertTrue(AppUpdater.isNewerVersion("2.1.1", "v2.2.0"))
        assertTrue(AppUpdater.isNewerVersion("2.1.2", "v2.1.10"))
        assertTrue(AppUpdater.isNewerVersion("1.0.224-debug", "v2.1.1"))
        assertFalse(AppUpdater.isNewerVersion("2.1.1-debug", "v2.1.1"))
        assertFalse(AppUpdater.isNewerVersion("2.2.0", "v2.1.1"))
        assertFalse(AppUpdater.isNewerVersion("2.2.0", "2.2.0"))
    }

    @Test
    fun selectsExpectedLinuxPackageForEachDistroAndArch() {
        val archAsset = AppUpdater.selectAssetForTarget(
            sampleReleaseAssets,
            UpdateTargetInfo(UpdatePlatformKind.LINUX, "x64", LinuxPackageKind.ARCH_PKG),
        )
        assertEquals("Dawngasm-2.2.0-linux-x86_64.pkg.tar.zst", archAsset?.name)

        val debAsset = AppUpdater.selectAssetForTarget(
            sampleReleaseAssets,
            UpdateTargetInfo(UpdatePlatformKind.LINUX, "amd64", LinuxPackageKind.DEB),
        )
        assertEquals("Dawngasm-2.2.0-linux-x86_64.deb", debAsset?.name)

        val rpmAsset = AppUpdater.selectAssetForTarget(
            sampleReleaseAssets,
            UpdateTargetInfo(UpdatePlatformKind.LINUX, "x86_64", LinuxPackageKind.RPM),
        )
        assertEquals("Dawngasm-2.2.0-linux-x86_64.rpm", rpmAsset?.name)

        val appImageAsset = AppUpdater.selectAssetForTarget(
            sampleReleaseAssets,
            UpdateTargetInfo(UpdatePlatformKind.LINUX, "x86_64", LinuxPackageKind.APP_IMAGE),
        )
        assertEquals("Dawngasm-2.2.0-linux-x86_64.AppImage", appImageAsset?.name)

        val linuxArm64 = AppUpdater.selectAssetForTarget(
            sampleReleaseAssets,
            UpdateTargetInfo(UpdatePlatformKind.LINUX, "arm64", LinuxPackageKind.APP_IMAGE),
        )
        assertNull(linuxArm64)
    }

    @Test
    fun selectsExpectedAssetsForMacWindowsAndroidAndIos() {
        val macArm = AppUpdater.selectAssetForTarget(
            sampleReleaseAssets,
            UpdateTargetInfo(UpdatePlatformKind.MACOS, "arm64"),
        )
        assertEquals("Dawngasm-2.2.0-macos-arm64.dmg", macArm?.name)

        val macIntel = AppUpdater.selectAssetForTarget(
            sampleReleaseAssets,
            UpdateTargetInfo(UpdatePlatformKind.MACOS, "x64"),
        )
        assertEquals("Dawngasm-2.2.0-macos-x86_64.dmg", macIntel?.name)

        val windows = AppUpdater.selectAssetForTarget(
            sampleReleaseAssets,
            UpdateTargetInfo(UpdatePlatformKind.WINDOWS, "x64"),
        )
        assertEquals("Dawngasm-2.2.0-windows-x86_64.zip", windows?.name)

        val android = AppUpdater.selectAssetForTarget(
            sampleReleaseAssets,
            UpdateTargetInfo(UpdatePlatformKind.ANDROID, "arm64", androidAbis = listOf("arm64-v8a")),
        )
        assertEquals("Dawngasm-2.2.0.apk", android?.name)

        val splitApk = AppUpdater.selectAssetForTarget(
            listOf(
                GitHubAssetDto("Dawngasm-2.2.0-x86_64.apk", "https://example.com/x86_64.apk"),
                GitHubAssetDto("Dawngasm-2.2.0-arm64-v8a.apk", "https://example.com/arm64.apk"),
            ),
            UpdateTargetInfo(UpdatePlatformKind.ANDROID, "arm64", androidAbis = listOf("arm64-v8a", "armeabi-v7a")),
        )
        assertEquals("Dawngasm-2.2.0-arm64-v8a.apk", splitApk?.name)

        val ios = AppUpdater.selectAssetForTarget(
            sampleReleaseAssets,
            UpdateTargetInfo(UpdatePlatformKind.IOS, "arm64"),
        )
        assertNotNull(ios)
        assertEquals("Dawngasm.ipa", ios.name)
    }

    @Test
    fun linuxPackageHeuristicPrioritizesAppImageAndInstalledManagers() {
        assertEquals(
            LinuxPackageKind.APP_IMAGE,
            AppUpdater.inferLinuxPackageKind(
                appImageEnv = "/home/user/Applications/Dawngasm.AppImage",
                pacmanInstalled = true,
                dpkgInstalled = false,
                rpmInstalled = false,
                osReleaseContent = "ID=arch",
                hasPacman = true,
            ),
        )
        assertEquals(
            LinuxPackageKind.ARCH_PKG,
            AppUpdater.inferLinuxPackageKind(
                appImageEnv = null,
                pacmanInstalled = true,
                dpkgInstalled = false,
                rpmInstalled = false,
                osReleaseContent = null,
            ),
        )
        assertEquals(
            LinuxPackageKind.DEB,
            AppUpdater.inferLinuxPackageKind(
                appImageEnv = null,
                pacmanInstalled = false,
                dpkgInstalled = false,
                rpmInstalled = false,
                osReleaseContent = "ID=ubuntu\nID_LIKE=debian",
                hasDpkg = true,
            ),
        )
        assertEquals(
            LinuxPackageKind.RPM,
            AppUpdater.inferLinuxPackageKind(
                appImageEnv = null,
                pacmanInstalled = false,
                dpkgInstalled = false,
                rpmInstalled = false,
                osReleaseContent = "ID=fedora",
                hasRpm = true,
            ),
        )
        assertEquals(
            LinuxPackageKind.APP_IMAGE,
            AppUpdater.inferLinuxPackageKind(
                appImageEnv = null,
                pacmanInstalled = false,
                dpkgInstalled = false,
                rpmInstalled = false,
                osReleaseContent = "ID=nixos",
            ),
        )
    }

    @Test
    fun updaterPreferencesPersistToggleAndDismissedRelease() {
        val prefs = AppPreferences(MapSettings())
        assertTrue(prefs.autoUpdateCheckEnabled())
        assertNull(prefs.dismissedUpdateVersion())

        prefs.saveAutoUpdateCheckEnabled(false)
        prefs.saveDismissedUpdateVersion("2.2.0")
        assertFalse(prefs.autoUpdateCheckEnabled())
        assertEquals("2.2.0", prefs.dismissedUpdateVersion())

        prefs.saveDismissedUpdateVersion(null)
        assertNull(prefs.dismissedUpdateVersion())
    }
}
