@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package dev.dawngasm.desktop

import dev.dawngasm.app.data.DesktopPlatform
import dev.dawngasm.app.data.PlatformFileOps
import dev.dawngasm.app.util.PlatformLog
import platform.posix.setenv

internal actual fun configurePlatformEnvironment() {
    val existingCurl = DesktopPlatform.env("CURL_CA_BUNDLE")
    val existingSsl = DesktopPlatform.env("SSL_CERT_FILE")
    if (existingCurl != null && existingSsl != null) {
        PlatformLog.d("Startup", "Using existing CA bundle CURL_CA_BUNDLE=$existingCurl")
        return
    }

    val candidates = listOf(
        "/etc/ssl/certs/ca-certificates.crt",                  // Debian, Ubuntu, Arch, Alpine
        "/etc/pki/tls/certs/ca-bundle.crt",                    // Fedora, RHEL, CentOS
        "/etc/pki/ca-trust/extracted/pem/tls-ca-bundle.pem",   // Fedora/RHEL ca-trust
        "/etc/ssl/ca-bundle.pem",                              // openSUSE
        "/etc/ssl/cert.pem",                                   // Void, macOS-style Linux
    )
    val found = candidates.firstOrNull { PlatformFileOps.fileExists(it) }
    if (found == null) {
        PlatformLog.w("Startup", "No system CA bundle found in standard Linux paths")
        return
    }
    if (existingCurl == null) setenv("CURL_CA_BUNDLE", found, 0)
    if (existingSsl == null) setenv("SSL_CERT_FILE", found, 0)
    PlatformLog.i("Startup", "Configured Linux CA bundle: $found")
}
