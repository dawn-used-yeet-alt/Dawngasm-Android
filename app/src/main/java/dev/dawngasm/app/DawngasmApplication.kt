package dev.dawngasm.app

import android.app.Application
import dev.dawngasm.app.data.AndroidHotaudioBridge
import dev.dawngasm.app.data.AppPreferences
import dev.dawngasm.app.data.HotaudioBridgeProvider
import dev.dawngasm.app.data.HotaudioLog
import dev.dawngasm.app.data.HotaudioRuntime
import dev.dawngasm.app.data.Network
import dev.dawngasm.app.data.PlatformFileOps
import dev.dawngasm.app.data.PlatformSecureStorage
import dev.dawngasm.app.data.UpdatePlatformSupport
import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch

/**
 * Initializes the hotaudio native runtime before any Activity or network call.
 * The upstream bindings require `initAndroidTls` exactly once, early.
 */
class DawngasmApplication : Application() {
    private val initScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val tlsInitStarted = AtomicBoolean(false)
    private val tlsInitLock = Any()

    override fun onCreate() {
        super.onCreate()
        HotaudioLog.i("Application.onCreate: initializing hotaudio runtime")
        PlatformFileOps.setCacheDir(cacheDir.absolutePath)
        PlatformFileOps.setDataDir(filesDir.absolutePath)
        PlatformSecureStorage.init(this)
        UpdatePlatformSupport.init(this)
        if (HotaudioBridgeProvider.bridge == null) {
            HotaudioBridgeProvider.bridge = AndroidHotaudioBridge()
        }
        HotaudioRuntime.onInitialize = {
            if (!HotaudioRuntime.tlsReady) {
                synchronized(tlsInitLock) {
                    if (!HotaudioRuntime.tlsReady && tlsInitStarted.compareAndSet(false, true)) {
                        try {
                            net.hotaudio.extractor.Hotaudio.initAndroidTls(this)
                            HotaudioRuntime.tlsReady = true
                            HotaudioRuntime.tlsError = null
                        } catch (t: Throwable) {
                            HotaudioRuntime.tlsError = t
                            tlsInitStarted.set(false)
                            HotaudioLog.e("initAndroidTls failed", t)
                        }
                    }
                }
            }
        }
        // Run native library load, TLS verifier setup, and initial cookie sync off the main thread.
        initScope.launch {
            val prefs = AppPreferences(this@DawngasmApplication)
            HotaudioRuntime.initialize(prefs)
            val audiochanClearance = prefs.audiochanClearance()
            if (audiochanClearance != null) {
                Network.syncCookie("https://audiochan.com/", audiochanClearance.first)
                Network.syncCookie("https://api.audiochan.com/", audiochanClearance.first)
            }
        }
    }
}
