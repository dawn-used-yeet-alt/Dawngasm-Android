@file:OptIn(kotlin.native.runtime.NativeRuntimeApi::class)

package dev.dawngasm.desktop

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.Surface
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.isSpecified
import androidx.compose.ui.window.Window
import androidx.compose.ui.window.WindowPlacement
import androidx.compose.ui.window.WindowPosition
import androidx.compose.ui.window.application
import androidx.compose.ui.window.rememberWindowState
import dev.dawngasm.app.AppPresenter
import dev.dawngasm.app.DawngasmApp
import dev.dawngasm.app.data.AppPreferences
import dev.dawngasm.app.data.AudioResolver
import dev.dawngasm.app.data.DesktopPlatform
import dev.dawngasm.app.data.NativeFileSaver
import dev.dawngasm.app.data.NativeSettings
import dev.dawngasm.app.data.Network
import dev.dawngasm.app.platform.NativeSettingsPlatformActions
import dev.dawngasm.app.player.NativeAudioPlayer
import dev.dawngasm.app.ui.theme.DawngasmTheme
import dev.dawngasm.app.util.PlatformLog
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeoutOrNull
import kotlin.math.roundToInt
import kotlin.native.runtime.GC
import kotlin.native.runtime.NativeRuntimeApi
import kotlin.system.exitProcess

internal expect fun configurePlatformEnvironment()

private fun configureNativeRuntime() {
    GC.autotune = true
    GC.targetHeapUtilization = 0.5
    GC.heapTriggerCoefficient = 0.85
    configurePlatformEnvironment()
}

fun main(args: Array<String>) {
    configureNativeRuntime()
    if (args.any { it == "--self-test" || it == "--version" }) {
        val skipAudio = args.contains("--skip-audio-probe")
        runSelfTest(skipAudio = skipAudio)
        return
    }

    DesktopPlatform.ensureDirectories()
    PlatformLog.i(
        "Startup",
        "Dawngasm ${DesktopInfo.VERSION} (${DesktopInfo.osName}/${DesktopInfo.archName})",
    )
    if (DesktopPlatform.os == DesktopPlatform.Os.LINUX) {
        val session = DesktopPlatform.env("XDG_SESSION_TYPE") ?: "unknown"
        val wayland = DesktopPlatform.env("WAYLAND_DISPLAY") ?: "unset"
        val x11 = DesktopPlatform.env("DISPLAY") ?: "unset"
        PlatformLog.i("Startup", "Linux session=$session wayland=$wayland display=$x11")
    }
    PlatformLog.i(
        "Startup",
        "Paths config=${DesktopPlatform.configDir} cache=${DesktopPlatform.cacheDir} downloads=${DesktopPlatform.downloadDir}",
    )
    val settings = NativeSettings()
    val prefs = AppPreferences(settings)
    val resolver = AudioResolver(prefs)
    val fileSaver = NativeFileSaver()
    val player = NativeAudioPlayer(
        resolver = resolver,
        initializeEagerly = false,
        initialVolume = prefs.playerVolume(),
        initialMuted = prefs.playerMuted(),
    )
    val presenter = AppPresenter(
        prefs = prefs,
        resolver = resolver,
        fileSaver = fileSaver,
        player = player,
        coroutineDispatcher = Dispatchers.Default,
    )
    application {
        val savedWidth = prefs.windowWidth()
        val savedHeight = prefs.windowHeight()
        val isDefaultOrNull = savedWidth == null || savedHeight == null ||
            (savedWidth == 800 && savedHeight == 600)
        val initialSize = if (!isDefaultOrNull && savedWidth!! > 0 && savedHeight!! > 0) {
            DpSize(savedWidth.dp, savedHeight.dp)
        } else {
            // Open wide enough for the desktop shell; resizing below the
            // breakpoint animates back to the compact, touch-first layout.
            DpSize(1280.dp, 820.dp)
        }
        val initialPlacement = if (prefs.windowMaximized()) {
            WindowPlacement.Maximized
        } else {
            WindowPlacement.Floating
        }
        val windowState = rememberWindowState(size = initialSize, placement = initialPlacement)
        PlatformLog.i(
            "Startup",
            "Opening window size=${initialSize.width.value.roundToInt()}x${initialSize.height.value.roundToInt()} " +
                "placement=$initialPlacement inverseScroll=${prefs.inverseDesktopScroll()}",
        )

        fun persistWindowState() {
            val width = windowState.size.width
            val height = windowState.size.height
            if (width.isSpecified && height.isSpecified && width.value > 0 && height.value > 0) {
                val position = windowState.position
                val x = (position as? WindowPosition.Absolute)?.x?.value?.roundToInt() ?: 0
                val y = (position as? WindowPosition.Absolute)?.y?.value?.roundToInt() ?: 0
                val isMaximized = windowState.placement == WindowPlacement.Maximized
                val saveW = if (isMaximized) prefs.windowWidth() ?: width.value.roundToInt() else width.value.roundToInt()
                val saveH = if (isMaximized) prefs.windowHeight() ?: height.value.roundToInt() else height.value.roundToInt()
                settings.batch {
                    prefs.saveWindowBounds(
                        x = x,
                        y = y,
                        width = saveW,
                        height = saveH,
                        maximized = isMaximized,
                    )
                }
            }
        }

        Window(
            onCloseRequest = {
                PlatformLog.i("Startup", "Window close requested; saving state and shutting down")
                persistWindowState()
                runBlocking {
                    withTimeoutOrNull(1_500L) {
                        runCatching { presenter.flushSync() }
                    }
                }
                player.release()
                exitApplication()
            },
            state = windowState,
            title = "Dawngasm",
        ) {
            LaunchedEffect(Unit) {
                // Warm up audio/MPRIS backends after the first window frame is scheduled
                // so cold startup paints the UI without blocking on GStreamer/D-Bus init.
                player.ensureInitializedAsync()
                while (true) {
                    delay(60_000)
                    GC.schedule()
                }
            }
            LaunchedEffect(windowState.size, windowState.placement) {
                delay(400L)
                persistWindowState()
            }
            val uiState by presenter.uiState.collectAsState()
            val progressState = presenter.progress.collectAsState()
            var clearanceTarget by remember { mutableStateOf<ClearanceTarget?>(null) }
            val settingsActions = remember(presenter) {
                NativeSettingsPlatformActions(
                    prefs = prefs,
                    onOpenHotaudio = { clearanceTarget = ClearanceTarget.HOTAUDIO },
                    onOpenAudiochan = { clearanceTarget = ClearanceTarget.AUDIOCHAN },
                    onDownloadFolderSelected = { uri -> presenter.setDownloadTree(uri) },
                )
            }

            DawngasmTheme(theme = uiState.theme, darkTheme = true) {
                Surface(modifier = Modifier.fillMaxSize()) {
                    DawngasmApp(
                        state = uiState,
                        progressProvider = { progressState.value },
                        messages = presenter.messages,
                        actions = presenter,
                        settingsPlatform = settingsActions,
                        appVersion = DesktopInfo.VERSION,
                        isDesktop = true,
                    )
                }

                clearanceTarget?.let { target ->
                    DesktopClearanceFlow(
                        target = target,
                        presenter = presenter,
                        onDismiss = {
                            clearanceTarget = null
                            GC.schedule()
                        },
                    )
                }
            }
        }
    }
}

private fun runSelfTest(skipAudio: Boolean = false) {
    println("dawngasm desktop ${DesktopInfo.VERSION}")
    println("os=${DesktopInfo.osName} arch=${DesktopInfo.archName}")

    DesktopPlatform.ensureDirectories()
    PlatformLog.i(
        "Startup",
        "Dawngasm ${DesktopInfo.VERSION} (${DesktopInfo.osName}/${DesktopInfo.archName})",
    )
    if (DesktopPlatform.os == DesktopPlatform.Os.LINUX) {
        val session = DesktopPlatform.env("XDG_SESSION_TYPE") ?: "unknown"
        val wayland = DesktopPlatform.env("WAYLAND_DISPLAY") ?: "unset"
        val x11 = DesktopPlatform.env("DISPLAY") ?: "unset"
        PlatformLog.i("Startup", "Linux session=$session wayland=$wayland display=$x11")
    }
    PlatformLog.i(
        "Startup",
        "Paths config=${DesktopPlatform.configDir} cache=${DesktopPlatform.cacheDir} downloads=${DesktopPlatform.downloadDir}",
    )
    val settings = NativeSettings()
    val prefs = AppPreferences(settings)
    println("native storage: initialized (${DesktopPlatform.configDir})")

    val resolver = AudioResolver(prefs)
    val fileSaver = NativeFileSaver()
    val player = NativeAudioPlayer(resolver)
    val presenter = AppPresenter(
        prefs = prefs,
        resolver = resolver,
        fileSaver = fileSaver,
        player = player,
        coroutineDispatcher = Dispatchers.Default,
    )
    val settingsActions = NativeSettingsPlatformActions(prefs)
    val client = Network.httpClient
    println("presenter & audio player: initialized")
    println("network: ok engine=${client.engine::class.simpleName}")

    val playerReady = if (skipAudio) {
        println("kmplayer: audio probe skipped (--skip-audio-probe)")
        true
    } else {
        probePlayer()
    }
    probeNotifications()

    player.release()

    if (!playerReady) {
        println("self-test: failed")
        exitProcess(1)
    }
    println("self-test: ok")
}
