package dev.dawngasm.app.player

import dev.brahmkshatriya.kmplayer.KMMediaSource
import dev.brahmkshatriya.kmplayer.KMMediaStatus
import dev.brahmkshatriya.kmplayer.KMPlayer
import dev.brahmkshatriya.kmplayer.KMPlayerConfig
import dev.brahmkshatriya.kmplayer.KMPlayerEvent
import dev.brahmkshatriya.kmplayer.KMResult
import dev.brahmkshatriya.kmedianotification.KMediaNotification
import dev.brahmkshatriya.kmedianotification.MediaPlatform
import dev.brahmkshatriya.kmedianotification.MediaSession
import dev.brahmkshatriya.kmedianotification.MediaSessionState
import dev.brahmkshatriya.kmedianotification.NowPlayingItem
import dev.brahmkshatriya.kmedianotification.PlaybackState as NotificationPlaybackState
import dev.brahmkshatriya.kmedianotification.desktop
import dev.dawngasm.app.data.AudioUrlResolver
import dev.dawngasm.app.data.CommonAudioResolver
import dev.dawngasm.app.data.HotaudioStreamer
import dev.dawngasm.app.data.Network
import dev.dawngasm.app.data.PlaybackQueue
import dev.dawngasm.app.model.AudioHost
import dev.dawngasm.app.model.Track
import dev.dawngasm.app.util.PlatformLog
import dev.dawngasm.app.util.currentTimeMillis
import kotlin.concurrent.Volatile
import kotlin.math.abs
import kotlin.time.Duration.Companion.milliseconds
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

class NativeAudioPlayer(
    private val resolver: AudioUrlResolver,
    initializeEagerly: Boolean = true,
    initialVolume: Float = 1f,
    initialMuted: Boolean = false,
) : AudioPlayer {
    private val scope = CoroutineScope(Dispatchers.Default + SupervisorJob())
    private val queue = PlaybackQueue()
    private val _state = MutableStateFlow(
        PlaybackState(
            volume = initialVolume.coerceIn(0f, PlaybackState.MAX_VOLUME),
            isMuted = initialMuted,
        ),
    )
    override val state: StateFlow<PlaybackState> = _state.asStateFlow()

    private val initMutex = Mutex()
    @Volatile
    private var backendsInitialized: Boolean = false
    private var player: KMPlayer? = null
    private var session: MediaSession? = null
    private var playJob: Job? = null
    private var seekJob: Job? = null

    @Volatile
    private var playbackGeneration: Long = 0L

    @Volatile
    private var isMediaLoading: Boolean = false

    @Volatile
    private var isMediaReady: Boolean = false

    @Volatile
    private var activeMediaUri: String? = null

    @Volatile
    private var pendingSeekMs: Long? = null

    @Volatile
    private var pendingSeekAtMs: Long = 0L

    @Volatile
    private var lastNotificationPublishMs: Long = 0L

    @Volatile
    private var lastNotificationPlaying: Boolean? = null

    @Volatile
    private var lastNotificationTrackId: String? = null

    @Volatile
    private var notificationActivated: Boolean = false

    init {
        if (initializeEagerly) {
            backendsInitialized = true
            initPlayer()
            initNotifications()
        }
    }

    fun ensureInitializedAsync() {
        if (backendsInitialized) return
        scope.launch { ensureInitialized() }
    }

    private suspend fun ensureInitialized() {
        if (backendsInitialized) return
        initMutex.withLock {
            if (backendsInitialized) return
            initPlayer()
            initNotifications()
            backendsInitialized = true
        }
    }

    private fun initPlayer() {
        try {
            when (val res = KMPlayer.create(KMPlayerConfig(requireHls = false, audioOnly = true))) {
                is KMResult.Success -> {
                    player = res.value
                    val initialState = _state.value
                    runCatching { res.value.setVolume((initialState.volume * 100.0)) }
                    runCatching { res.value.setMuted(initialState.isMuted) }
                    val caps = res.value.capabilities
                    PlatformLog.i(
                        "NativeAudioPlayer",
                        "KMPlayer ready backend=${caps.backend} audio=${caps.audio} seeking=${caps.seeking}",
                    )
                    scope.launch {
                        res.value.state.collect { kmState ->
                            // Ignore stale state updates from a previous track while resolving/stopping.
                            if (isMediaLoading) return@collect
                            val expectedUri = activeMediaUri
                            if (expectedUri != null && kmState.uri != null && kmState.uri != expectedUri) {
                                return@collect
                            }

                            val readyNow = kmState.mediaStatus == KMMediaStatus.Ready
                            if (readyNow && !isMediaReady) {
                                isMediaReady = true
                                val deferredSeek = pendingSeekMs
                                if (deferredSeek != null) {
                                    dispatchSeek(res.value, deferredSeek, playbackGeneration)
                                }
                            }

                            val kmPosMs = kmState.position.inWholeMilliseconds.coerceAtLeast(0L)
                            val now = currentTimeMillis()
                            val activePending = pendingSeekMs
                            val resolvedPositionMs = when {
                                activePending != null -> {
                                    val elapsed = now - pendingSeekAtMs
                                    val caughtUp = !kmState.isBuffering && abs(kmPosMs - activePending) <= 1_500L
                                    if (caughtUp || elapsed >= 2_500L) {
                                        pendingSeekMs = null
                                        kmPosMs
                                    } else {
                                        activePending
                                    }
                                }
                                // GStreamer flushing seeks/buffering transiently report 0ms; keep current position.
                                kmPosMs == 0L && kmState.isBuffering && _state.value.positionMs > 1_000L -> {
                                    _state.value.positionMs
                                }
                                else -> kmPosMs
                            }

                            val nextLoading = kmState.isBuffering || !readyNow
                            val nextDurationMs = kmState.duration?.inWholeMilliseconds
                            val nextError = kmState.error?.message
                            var changed = false
                            _state.update { current ->
                                val dur = nextDurationMs ?: current.durationMs
                                val err = nextError ?: current.error
                                val posChanged = (resolvedPositionMs / 1_000L) != (current.positionMs / 1_000L) ||
                                    activePending != null
                                if (current.isPlaying == kmState.isPlaying &&
                                    current.isLoading == nextLoading &&
                                    current.durationMs == dur &&
                                    current.error == err &&
                                    !posChanged
                                ) {
                                    current
                                } else {
                                    changed = true
                                    current.copy(
                                        isPlaying = kmState.isPlaying,
                                        isLoading = nextLoading,
                                        positionMs = resolvedPositionMs,
                                        durationMs = dur,
                                        error = err,
                                    )
                                }
                            }
                            if (changed) {
                                maybeUpdateNotification()
                            }
                        }
                    }
                    scope.launch {
                        runCatching {
                            res.value.events.collect { event ->
                                when (event) {
                                    is KMPlayerEvent.MediaEnded -> {
                                        if (!isMediaLoading && isMediaReady) {
                                            nextTrack()
                                        }
                                    }
                                    is KMPlayerEvent.PlaybackError -> {
                                        if (isMediaLoading) return@collect
                                        PlatformLog.e("NativeAudioPlayer", "Playback error: ${event.error.message}")
                                        val currentId = _state.value.currentTrack?.id
                                        if (currentId != null) {
                                            (resolver as? CommonAudioResolver)?.evictCache(currentId)
                                        }
                                        _state.update {
                                            it.copy(
                                                isLoading = false,
                                                isPlaying = false,
                                                error = event.error.message,
                                            )
                                        }
                                    }
                                    else -> {}
                                }
                            }
                        }
                    }
                }
                is KMResult.Failure -> {
                    PlatformLog.w("NativeAudioPlayer", "KMPlayer init failed: ${res.error.message}")
                }
            }
        } catch (e: Throwable) {
            PlatformLog.w("NativeAudioPlayer", "KMPlayer init exception: ${e.message}")
        }
    }

    private fun initNotifications() {
        try {
            val platform = MediaPlatform.desktop {
                linuxBusName = "org.mpris.MediaPlayer2.dawngasm"
                linuxDesktopEntry = "dev.dawngasm.app"
            }
            session = KMediaNotification.create(
                platform = platform,
                scope = scope,
                id = "dawngasm",
                displayName = "Dawngasm",
            ) {
                onPlay { resume() }
                onPause { pause() }
                onTogglePlayPause { togglePlayPause() }
                onNext { nextTrack() }
                onPrevious { previousTrack() }
                onSeekTo { req -> seekTo(req.position.inWholeMilliseconds) }
                onStop { stop() }
            }
            PlatformLog.i("NativeAudioPlayer", "MediaNotification created status=${session?.status?.value}")
        } catch (e: Throwable) {
            PlatformLog.w("NativeAudioPlayer", "KMediaNotification init exception: ${e.message}")
        }
    }

    private fun maybeUpdateNotification(force: Boolean = false) {
        val currentTrack = _state.value.currentTrack ?: return
        val isPlaying = _state.value.isPlaying
        val now = currentTimeMillis()
        val stateChanged = force ||
            lastNotificationPlaying != isPlaying ||
            lastNotificationTrackId != currentTrack.id
        if (!stateChanged && now - lastNotificationPublishMs < 1_000L) {
            return
        }
        lastNotificationPublishMs = now
        lastNotificationPlaying = isPlaying
        lastNotificationTrackId = currentTrack.id
        updateNotification()
    }

    private fun updateNotification() {
        val currentTrack = _state.value.currentTrack ?: return
        val isPlaying = _state.value.isPlaying
        val pos = _state.value.positionMs.milliseconds
        val dur = _state.value.durationMs.milliseconds

        try {
            if (!notificationActivated) {
                session?.activate()
                notificationActivated = true
            }
            session?.publish(
                MediaSessionState(
                    item = NowPlayingItem(
                        mediaId = currentTrack.id,
                        entryId = currentTrack.id,
                        title = currentTrack.title,
                        artists = listOf(currentTrack.author),
                    ),
                    playback = if (isPlaying) {
                        NotificationPlaybackState.playing(position = pos, duration = dur)
                    } else {
                        NotificationPlaybackState.paused(position = pos, duration = dur)
                    },
                )
            )
        } catch (e: Throwable) {
            PlatformLog.w("NativeAudioPlayer", "updateNotification exception: ${e.message}")
        }
    }

    override fun play(track: Track, queue: List<Track>?) {
        val activeQueue = queue ?: listOf(track)
        val previous = _state.value.currentTrack
        this.queue.setQueue(activeQueue, track)

        if (previous != null && previous.id != track.id) {
            HotaudioStreamer.cancel(previous.id)
        }

        val generation = ++playbackGeneration
        isMediaLoading = true
        isMediaReady = false
        activeMediaUri = null
        pendingSeekMs = null
        playJob?.cancel()
        seekJob?.cancel()

        _state.update {
            it.copy(
                currentTrack = track,
                isPlaying = false,
                isLoading = true,
                positionMs = 0L,
                durationMs = 0L,
                error = null,
            )
        }
        maybeUpdateNotification(force = true)

        playJob = scope.launch {
            try {
                ensureInitialized()
                if (generation != playbackGeneration) return@launch
                // Immediately silence the previous track so skipping feels instant and
                // stale MediaEnded/progress events cannot race with the new track.
                player?.let { runCatching { it.stop() } }

                PlatformLog.i("NativeAudioPlayer", "Resolving track ${track.id}")
                val resolved = resolver.resolve(track)
                if (generation != playbackGeneration) return@launch

                val p = player
                if (p == null) {
                    PlatformLog.w("NativeAudioPlayer", "No player backend available")
                    isMediaLoading = false
                    _state.update { it.copy(isLoading = false, isPlaying = true) }
                    return@launch
                }

                val mediaSource: KMMediaSource = when {
                    !track.localUri.isNullOrBlank() -> KMMediaSource(uri = track.localUri)
                    resolved.url.startsWith("${HotaudioStreamer.SCHEME}:", ignoreCase = true) -> {
                        val trackId = HotaudioStreamer.trackIdFrom(resolved.url) ?: track.id
                        val spec = HotaudioStreamer.spec(trackId, track.pageUrl)
                        val streamState = HotaudioStreamer.awaitFirstBytes(spec)
                        if (streamState.done && streamState.error == null) {
                            KMMediaSource(uri = "file://${streamState.filePath}", mimeType = "audio/mp4")
                        } else {
                            KMMediaSource.raw(
                                stream = HotaudioByteStream(streamState),
                                mimeType = "audio/mp4",
                                uri = "kmplayer-raw://hotaudio/$trackId",
                            )
                        }
                    }
                    else -> {
                        val headers = buildMediaHeaders(resolved.headers, includeBrowserUa = track.host == AudioHost.AUDIOCHAN)
                        KMMediaSource(uri = resolved.url, headers = headers)
                    }
                }
                if (generation != playbackGeneration) return@launch

                activeMediaUri = mediaSource.uri
                PlatformLog.i(
                    "NativeAudioPlayer",
                    "Loading media uri=${mediaSource.uri} raw=${mediaSource.isRaw} " +
                        "headers=${mediaSource.headers.size} for track ${track.id}",
                )
                val loadResult = p.load(mediaSource, playWhenReady = true)
                if (loadResult is KMResult.Failure) {
                    throw IllegalStateException(loadResult.error.message)
                }
                if (generation == playbackGeneration) {
                    isMediaLoading = false
                }
            } catch (ce: CancellationException) {
                throw ce
            } catch (e: Throwable) {
                if (generation != playbackGeneration) return@launch
                isMediaLoading = false
                PlatformLog.e("NativeAudioPlayer", "Playback failed for track ${track.id}", e)
                (resolver as? CommonAudioResolver)?.evictCache(track.id)
                _state.update {
                    it.copy(
                        isLoading = false,
                        isPlaying = false,
                        error = e.message ?: "Failed to play audio",
                    )
                }
            }
        }
    }

    override fun togglePlayPause() {
        val p = player
        if (p != null) {
            scope.launch {
                if (_state.value.isPlaying) {
                    p.pause()
                } else {
                    p.play()
                }
            }
        } else {
            _state.update { it.copy(isPlaying = !it.isPlaying) }
        }
    }

    override fun pause() {
        val p = player
        if (p != null) {
            scope.launch { p.pause() }
        } else {
            _state.update { it.copy(isPlaying = false) }
        }
    }

    override fun resume() {
        val p = player
        if (p != null) {
            scope.launch { p.play() }
        } else {
            _state.update { it.copy(isPlaying = true) }
        }
    }

    private fun dispatchSeek(p: KMPlayer, targetMs: Long, generation: Long) {
        seekJob?.cancel()
        seekJob = scope.launch {
            if (generation != playbackGeneration) return@launch
            PlatformLog.d("NativeAudioPlayer", "Dispatching seek to ${targetMs}ms")
            val result = p.seekTo(targetMs.milliseconds)
            if (result is KMResult.Failure && generation == playbackGeneration && pendingSeekMs == targetMs) {
                PlatformLog.w("NativeAudioPlayer", "Seek to ${targetMs}ms failed (${result.error.message}); retrying")
                // GStreamer may still be transitioning states right after load; retry once.
                delay(150L)
                if (generation == playbackGeneration && pendingSeekMs == targetMs) {
                    val retry = p.seekTo(targetMs.milliseconds)
                    if (retry is KMResult.Failure) {
                        PlatformLog.w("NativeAudioPlayer", "Seek retry to ${targetMs}ms failed: ${retry.error.message}")
                    }
                }
            }
        }
    }

    override fun seekTo(positionMs: Long) {
        val targetMs = positionMs.coerceAtLeast(0L)
        pendingSeekMs = targetMs
        pendingSeekAtMs = currentTimeMillis()
        _state.update { it.copy(positionMs = targetMs) }
        maybeUpdateNotification(force = true)

        val p = player ?: return
        if (isMediaReady && !isMediaLoading) {
            dispatchSeek(p, targetMs, playbackGeneration)
        } else {
            PlatformLog.d("NativeAudioPlayer", "Deferring seek to ${targetMs}ms until media is ready")
        }
        // Otherwise initPlayer's Ready listener will dispatch pendingSeekMs once prerolled.
    }

    override fun setVolume(volume: Float) {
        val clamped = volume.coerceIn(0f, PlaybackState.MAX_VOLUME)
        val shouldUnmute = clamped > 0f && _state.value.isMuted
        _state.update {
            it.copy(
                volume = clamped,
                isMuted = if (shouldUnmute) false else it.isMuted,
            )
        }
        val p = player ?: return
        scope.launch {
            runCatching {
                val res = p.setVolume(clamped * 100.0)
                if (res is KMResult.Failure) {
                    PlatformLog.w("NativeAudioPlayer", "setVolume($clamped) failed: ${res.error.message}")
                }
                if (shouldUnmute) {
                    val muteRes = p.setMuted(false)
                    if (muteRes is KMResult.Failure) {
                        PlatformLog.w("NativeAudioPlayer", "setMuted(false) failed: ${muteRes.error.message}")
                    }
                }
            }
        }
    }

    override fun setMuted(muted: Boolean) {
        _state.update { it.copy(isMuted = muted) }
        val p = player ?: return
        scope.launch {
            runCatching {
                val res = p.setMuted(muted)
                if (res is KMResult.Failure) {
                    PlatformLog.w("NativeAudioPlayer", "setMuted($muted) failed: ${res.error.message}")
                }
            }
        }
    }

    override fun nextTrack() {
        val next = queue.getNextTrack() ?: return
        PlatformLog.i("NativeAudioPlayer", "Skipping to next track=${next.id} (${next.title})")
        play(next, queue.tracks)
    }

    override fun previousTrack() {
        val (prev, seekOnly) = queue.getPreviousTrack(_state.value.positionMs)
        if (seekOnly || prev == null) {
            PlatformLog.i("NativeAudioPlayer", "Previous track: restarting current track")
            seekTo(0L)
        } else {
            PlatformLog.i("NativeAudioPlayer", "Skipping to previous track=${prev.id} (${prev.title})")
            play(prev, queue.tracks)
        }
    }

    override fun stop() {
        playbackGeneration++
        isMediaLoading = false
        isMediaReady = false
        activeMediaUri = null
        pendingSeekMs = null
        playJob?.cancel()
        seekJob?.cancel()
        val p = player
        if (p != null) {
            scope.launch { p.stop() }
        }
        _state.update {
            it.copy(isPlaying = false, isLoading = false, positionMs = 0L)
        }
    }

    override fun release() {
        stop()
        player?.close()
        player = null
        session?.close()
        session = null
    }

    private fun buildMediaHeaders(
        rawHeaders: Map<String, String>,
        includeBrowserUa: Boolean,
    ): Map<String, String> {
        val sanitized = linkedMapOf<String, String>()
        var hasUserAgent = false
        rawHeaders.forEach { (key, value) ->
            val trimmedKey = key.trim()
            if (trimmedKey.isBlank()) return@forEach
            if (trimmedKey.any { it == ':' || it == '\r' || it == '\n' || it == '\u0000' || it.code <= 0x20 || it.code >= 0x7f }) {
                return@forEach
            }
            if (value.any { it == '\r' || it == '\n' || it == '\u0000' }) return@forEach
            if (trimmedKey.equals("User-Agent", ignoreCase = true)) {
                hasUserAgent = true
            }
            sanitized[trimmedKey] = value
        }
        if ((includeBrowserUa || sanitized.isNotEmpty()) && !hasUserAgent) {
            sanitized["User-Agent"] = Network.BROWSER_USER_AGENT
        }
        return sanitized
    }
}
