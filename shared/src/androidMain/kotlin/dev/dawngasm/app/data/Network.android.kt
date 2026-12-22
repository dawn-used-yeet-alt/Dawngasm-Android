package dev.dawngasm.app.data

import io.ktor.client.HttpClient
import io.ktor.client.engine.okhttp.OkHttp
import io.ktor.client.plugins.HttpTimeout
import java.util.concurrent.TimeUnit
import okhttp3.CookieJar
import okhttp3.HttpUrl
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull
import okhttp3.OkHttpClient
import okhttp3.Cookie as OkCookie

actual object Network {
    actual val APP_USER_AGENT: String = "dawngasm-android/1.0"
    actual val BROWSER_USER_AGENT: String =
        "Mozilla/5.0 (Linux; Android 14; Dawngasm) AppleWebKit/537.36 " +
            "(KHTML, like Gecko) Chrome/124.0 Mobile Safari/537.36"

    val client: OkHttpClient by lazy {
        OkHttpClient.Builder()
            .cookieJar(MemoryCookieJar)
            .connectTimeout(20, TimeUnit.SECONDS)
            .readTimeout(90, TimeUnit.SECONDS)
            .writeTimeout(45, TimeUnit.SECONDS)
            .callTimeout(120, TimeUnit.SECONDS)
            .retryOnConnectionFailure(true)
            .followRedirects(true)
            .followSslRedirects(true)
            .build()
    }

    actual val httpClient: HttpClient by lazy {
        HttpClient(OkHttp) {
            engine {
                preconfigured = client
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
        val httpUrl = url.toHttpUrlOrNull() ?: return
        MemoryCookieJar.syncCookie(httpUrl, cookieHeader)
    }
}

/** Thread-safe in-memory cookie jar for OkHttp. */
object MemoryCookieJar : CookieJar {
    private val cookies = mutableListOf<OkCookie>()

    fun syncCookie(url: HttpUrl, rawCookieHeader: String) {
        if (rawCookieHeader.isBlank()) return
        val domain = url.host.removePrefix("api.")
        synchronized(cookies) {
            val now = System.currentTimeMillis()
            cookies.removeAll { it.expiresAt <= now }
            var start = 0
            while (start <= rawCookieHeader.length) {
                val end = rawCookieHeader.indexOf(';', start).let { if (it < 0) rawCookieHeader.length else it }
                val eq = rawCookieHeader.indexOf('=', start)
                if (eq in start until end) {
                    val name = rawCookieHeader.substring(start, eq).trim()
                    val value = rawCookieHeader.substring(eq + 1, end).trim()
                    if (name.isNotEmpty()) {
                        try {
                            val cookie = OkCookie.Builder()
                                .name(name)
                                .value(value)
                                .domain(domain)
                                .path("/")
                                .secure()
                                .build()
                            cookies.removeAll {
                                it.name == cookie.name && it.domain == cookie.domain && it.path == cookie.path
                            }
                            cookies.add(cookie)
                        } catch (_: Exception) {}
                    }
                }
                start = end + 1
            }
        }
    }

    override fun saveFromResponse(url: HttpUrl, cookies: List<OkCookie>) {
        synchronized(this.cookies) {
            val now = System.currentTimeMillis()
            this.cookies.removeAll { it.expiresAt <= now }
            for (cookie in cookies) {
                this.cookies.removeAll {
                    it.name == cookie.name && it.domain == cookie.domain && it.path == cookie.path
                }
                this.cookies.add(cookie)
            }
        }
    }

    override fun loadForRequest(url: HttpUrl): List<OkCookie> {
        synchronized(cookies) {
            if (cookies.isEmpty()) return emptyList()
            val now = System.currentTimeMillis()
            cookies.removeAll { it.expiresAt <= now }
            return cookies.filter { it.matches(url) }
        }
    }
}
