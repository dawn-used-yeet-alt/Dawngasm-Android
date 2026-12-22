package dev.dawngasm.app.data

/**
 * Helpers for parsing, merging, and inspecting HTTP Cookie header strings.
 */
object CookieUtils {

    /**
     * Merges multiple Cookie header strings, deduplicating individual `name=value` pairs.
     * When duplicate keys exist, the last occurrence takes precedence.
     */
    fun mergeCookies(vararg cookieHeaders: String?): String {
        val cookieMap = linkedMapOf<String, String>()
        for (header in cookieHeaders) {
            if (header.isNullOrBlank()) continue
            var start = 0
            while (start <= header.length) {
                val end = header.indexOf(';', start).let { if (it < 0) header.length else it }
                val eq = header.indexOf('=', start)
                if (eq in start until end) {
                    val name = header.substring(start, eq).trim()
                    val value = header.substring(eq + 1, end).trim()
                    if (name.isNotEmpty()) {
                        cookieMap[name] = value
                    }
                }
                start = end + 1
            }
        }
        if (cookieMap.isEmpty()) return ""
        return buildString {
            var first = true
            for ((name, value) in cookieMap) {
                if (!first) append("; ")
                first = false
                append(name).append('=').append(value)
            }
        }
    }

    /**
     * Checks whether a raw cookie header contains a specific cookie name.
     */
    fun hasCookie(cookieHeader: String?, cookieName: String): Boolean =
        !extractCookieValue(cookieHeader, cookieName).isNullOrEmpty()

    /**
     * Extracts the value of a specific cookie from a cookie header string.
     */
    fun extractCookieValue(cookieHeader: String?, cookieName: String): String? {
        if (cookieHeader.isNullOrBlank() || cookieName.isBlank()) return null
        val prefix = "$cookieName="
        var start = 0
        while (start <= cookieHeader.length) {
            val end = cookieHeader.indexOf(';', start).let { if (it < 0) cookieHeader.length else it }
            var trimmedStart = start
            while (trimmedStart < end && cookieHeader[trimmedStart].isWhitespace()) trimmedStart++
            if (end - trimmedStart >= prefix.length &&
                cookieHeader.regionMatches(trimmedStart, prefix, 0, prefix.length, ignoreCase = true)
            ) {
                return cookieHeader.substring(trimmedStart + prefix.length, end).trim()
            }
            start = end + 1
        }
        return null
    }
}
