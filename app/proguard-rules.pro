# Media3 / ExoPlayer (consumer rules shipped by media3 artifacts handle reflection keeps)
-dontwarn androidx.media3.**

# OkHttp
-dontwarn okhttp3.**
-dontwarn okio.**
-dontwarn org.conscrypt.**
-dontwarn org.bouncycastle.**
-dontwarn org.openjsse.**

# JNA
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { *; }
-dontwarn com.sun.jna.**

# hotaudio native bindings
-keep class net.hotaudio.extractor.** { *; }
-keepclassmembers class net.hotaudio.extractor.** { *; }

# rustls-platform-verifier
-keep,includedescriptorclasses class org.rustls.platformverifier.** { *; }

# Strip verbose and debug logging calls in release builds.
-assumenosideeffects class android.util.Log {
    public static int d(...);
    public static int v(...);
}

# Keep line numbers for crash reports without exposing the full mapping in logs.
-keepattributes SourceFile,LineNumberTable
-renamesourcefileattribute SourceFile
