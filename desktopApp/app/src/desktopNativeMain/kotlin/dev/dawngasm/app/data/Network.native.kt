package dev.dawngasm.app.data

import io.ktor.client.HttpClient
import io.ktor.client.plugins.HttpTimeout
import io.ktor.client.plugins.cookies.AcceptAllCookiesStorage
import io.ktor.client.plugins.cookies.CookiesStorage
import io.ktor.client.plugins.cookies.HttpCookies
import io.ktor.http.Cookie
import io.ktor.http.Url
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch

actual object Network {
    actual val APP_USER_AGENT: String = "dawngasm-desktop/1.0"

    actual val BROWSER_USER_AGENT: String by lazy {
        val (platform, chromeOs) = when (DesktopPlatform.os) {
            DesktopPlatform.Os.MACOS -> "Macintosh; Intel Mac OS X 10_15_7" to "Mac OS X 10_15_7"
            DesktopPlatform.Os.WINDOWS -> "Windows NT 10.0; Win64; x64" to "Windows NT 10.0; Win64; x64"
            DesktopPlatform.Os.LINUX -> "X11; Linux x86_64" to "Linux x86_64"
        }
        "Mozilla/5.0 ($platform) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36 ($chromeOs)"
    }

    val cookieStorage: CookiesStorage = AcceptAllCookiesStorage()
    private val scope = CoroutineScope(Dispatchers.Default + SupervisorJob())

    actual val httpClient: HttpClient by lazy {
        HttpClient {
            install(HttpCookies) {
                this.storage = cookieStorage
            }
            install(HttpTimeout) {
                requestTimeoutMillis = 90_000
                connectTimeoutMillis = 20_000
                socketTimeoutMillis = 45_000
            }
            followRedirects = true
        }
    }

    actual fun syncCookie(url: String, cookieHeader: String) {
        if (cookieHeader.isBlank()) return
        val parsedUrl = runCatching { Url(url) }.getOrNull() ?: return
        val domain = parsedUrl.host.removePrefix("api.").removePrefix("stream.")
        val cookies = buildList {
            var start = 0
            while (start <= cookieHeader.length) {
                val end = cookieHeader.indexOf(';', start).let { if (it < 0) cookieHeader.length else it }
                val eq = cookieHeader.indexOf('=', start)
                if (eq in start until end) {
                    val name = cookieHeader.substring(start, eq).trim()
                    val value = cookieHeader.substring(eq + 1, end).trim()
                    if (name.isNotEmpty()) {
                        add(
                            Cookie(
                                name = name,
                                value = value,
                                domain = domain,
                                path = "/",
                                secure = true,
                            ),
                        )
                    }
                }
                start = end + 1
            }
        }
        if (cookies.isEmpty()) return
        scope.launch {
            for (cookie in cookies) {
                cookieStorage.addCookie(parsedUrl, cookie)
            }
        }
    }
}
