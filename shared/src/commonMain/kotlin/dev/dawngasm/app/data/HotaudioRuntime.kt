package dev.dawngasm.app.data

import dev.dawngasm.app.util.PlatformLog
import kotlin.concurrent.Volatile

object HotaudioRuntime {
    @Volatile
    var tlsError: Throwable? = null

    @Volatile
    var tlsReady: Boolean = false

    @Volatile
    private var lastCookie: String? = null

    @Volatile
    private var lastUserAgent: String? = null

    @Volatile
    private var lastFamily: String? = null

    var onInitialize: ((Any?) -> Unit)? = null

    fun initialize(context: Any? = null) {
        onInitialize?.invoke(context)
        val prefs = when (context) {
            is AppPreferences -> context
            else -> null
        }
        applyClearance(prefs)
    }

    fun invalidateClearanceCache() {
        lastCookie = null
        lastUserAgent = null
        lastFamily = null
    }

    fun applyClearance(prefs: AppPreferences?, force: Boolean = false) {
        if (prefs == null) {
            PlatformLog.w("HotaudioRuntime", "applyClearance: no preferences")
            return
        }

        val clearance = prefs.hotaudioClearance()
        if (clearance == null) {
            lastCookie = null
            lastUserAgent = null
            PlatformLog.i("HotaudioRuntime", "applyClearance: no saved cf_clearance")
        } else if (force || clearance.first != lastCookie || clearance.second != lastUserAgent) {
            try {
                HotaudioBridgeProvider.bridge?.setClearance(clearance.first, clearance.second)
                lastCookie = clearance.first
                lastUserAgent = clearance.second
                PlatformLog.i(
                    "HotaudioRuntime",
                    "applyClearance: OK cookieLen=${clearance.first.length} " +
                        "ua=${clearance.second.take(80)}",
                )
            } catch (error: Throwable) {
                PlatformLog.e("HotaudioRuntime", "applyClearance: setClearance failed", error)
            }
        }

        val family = prefs.hotaudioIpFamily()
        if (family != null && (force || family != lastFamily)) {
            try {
                HotaudioBridgeProvider.bridge?.setIpFamily(family)
                lastFamily = family
            } catch (error: Throwable) {
                PlatformLog.e("HotaudioRuntime", "applyClearance: setIpFamily failed", error)
            }
        }
        PlatformLog.i("HotaudioRuntime", "applyClearance: saved IP-family hint=$family")
    }

    fun isTlsReady(): Boolean = tlsReady
}
