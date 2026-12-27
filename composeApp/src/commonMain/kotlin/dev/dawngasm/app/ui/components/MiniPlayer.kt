package dev.dawngasm.app.ui.components

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animate
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Favorite
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.SkipNext
import androidx.compose.material.icons.outlined.FavoriteBorder
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.VolumeDown
import androidx.compose.material.icons.rounded.VolumeOff
import androidx.compose.material.icons.rounded.VolumeUp
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import dev.dawngasm.app.model.Track
import dev.dawngasm.app.state.PlaybackProgress
import dev.dawngasm.app.state.PlayerUiState
import dev.dawngasm.app.ui.theme.Dimens
import dev.dawngasm.app.ui.theme.LocalDawngasmVisualStyle
import dev.dawngasm.app.util.formatDuration
import kotlinx.coroutines.launch
import kotlin.math.roundToInt

@Composable
fun MiniPlayer(
    player: PlayerUiState,
    progress: PlaybackProgress = PlaybackProgress(),
    isSaved: Boolean,
    onTogglePlayPause: () -> Unit,
    onToggleSave: () -> Unit,
    onNextTrack: () -> Unit,
    onDismiss: () -> Unit,
    onSeek: (Long) -> Unit = {},
    showVolumeControls: Boolean = false,
    onVolumeChange: (Float) -> Unit = {},
    onToggleMute: () -> Unit = {},
    isExpanded: Boolean? = null,
    onExpandedChange: ((Boolean) -> Unit)? = null,
    modifier: Modifier = Modifier,
    progressProvider: () -> PlaybackProgress = { progress },
) {
    var internalExpanded by remember { mutableStateOf(false) }
    val expanded = isExpanded ?: internalExpanded
    val setExpanded: (Boolean) -> Unit = { next ->
        if (isExpanded == null) {
            internalExpanded = next
        }
        onExpandedChange?.invoke(next)
    }

    LaunchedEffect(player.currentTrack == null) {
        if (player.currentTrack == null && isExpanded == null) {
            internalExpanded = false
        }
    }

    AnimatedVisibility(
        visible = player.currentTrack != null,
        enter = slideInVertically(
            animationSpec = spring(
                dampingRatio = Spring.DampingRatioLowBouncy,
                stiffness = Spring.StiffnessMediumLow,
            ),
            initialOffsetY = { it },
        ) + fadeIn(animationSpec = tween(160)),
        exit = slideOutVertically(
            animationSpec = spring(
                dampingRatio = 0.85f,
                stiffness = 700f,
            ),
            targetOffsetY = { it },
        ) + fadeOut(animationSpec = tween(120)),
        modifier = modifier,
    ) {
        player.currentTrack?.let { track ->
            MiniPlayerBody(
                track = track,
                player = player,
                progressProvider = progressProvider,
                isSaved = isSaved,
                isExpanded = expanded,
                onExpandedChange = setExpanded,
                onTogglePlayPause = onTogglePlayPause,
                onToggleSave = onToggleSave,
                onNextTrack = onNextTrack,
                onDismiss = onDismiss,
                onSeek = onSeek,
                showVolumeControls = showVolumeControls,
                onVolumeChange = onVolumeChange,
                onToggleMute = onToggleMute,
            )
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun MiniPlayerBody(
    track: Track,
    player: PlayerUiState,
    progressProvider: () -> PlaybackProgress,
    isSaved: Boolean,
    isExpanded: Boolean,
    onExpandedChange: (Boolean) -> Unit,
    onTogglePlayPause: () -> Unit,
    onToggleSave: () -> Unit,
    onNextTrack: () -> Unit,
    onDismiss: () -> Unit,
    onSeek: (Long) -> Unit,
    showVolumeControls: Boolean,
    onVolumeChange: (Float) -> Unit,
    onToggleMute: () -> Unit,
) {
    val style = LocalDawngasmVisualStyle.current
    val scope = rememberCoroutineScope()
    var isScrubbing by remember { mutableStateOf(false) }
    var scrubFraction by remember { mutableFloatStateOf(0f) }
    var dragOffsetY by remember { mutableFloatStateOf(0f) }
    val density = LocalDensity.current
    val dismissThresholdPx = with(density) { 40.dp.toPx() }

    val cornerRadius = animateDpAsState(
        targetValue = if (isExpanded) Dimens.CardCornerRadiusLarge else Dimens.MiniPlayerHeight / 2,
        animationSpec = spring(
            dampingRatio = 0.6f,
            stiffness = 900f,
        ),
        label = "miniPlayerCornerRadius",
    )
    val cardShape = remember(cornerRadius) {
        RoundedCornerShape(
            object : CornerSize {
                override fun toPx(shapeSize: Size, density: Density): Float =
                    with(density) { cornerRadius.value.toPx() }
            },
        )
    }

    LaunchedEffect(track.id) {
        dragOffsetY = 0f
        isScrubbing = false
    }

    Surface(
        modifier = Modifier
            .fillMaxWidth()
            .padding(
                horizontal = Dimens.MiniPlayerHorizontalMargin,
                vertical = Dimens.MiniPlayerBottomMargin,
            )
            .offset { IntOffset(0, dragOffsetY.roundToInt()) }
            .clip(cardShape)
            .pointerInput(track.id) {
                detectVerticalDragGestures(
                    onDragEnd = {
                        if (dragOffsetY > dismissThresholdPx) {
                            if (isExpanded) {
                                onExpandedChange(false)
                            } else {
                                onDismiss()
                            }
                            dragOffsetY = 0f
                        } else {
                            scope.launch {
                                animate(
                                    initialValue = dragOffsetY,
                                    targetValue = 0f,
                                    animationSpec = spring(
                                        dampingRatio = Spring.DampingRatioLowBouncy,
                                        stiffness = Spring.StiffnessMedium,
                                    ),
                                ) { value, _ -> dragOffsetY = value }
                            }
                        }
                    },
                    onVerticalDrag = { change, dragAmount ->
                        if (!isScrubbing) {
                            change.consume()
                            dragOffsetY = (dragOffsetY + dragAmount).coerceAtLeast(0f)
                        }
                    },
                )
            }
            .testTag("mini_player"),
        shape = cardShape,
        color = if (style.isPrototype) {
            style.miniPlayerBackground
        } else {
            MaterialTheme.colorScheme.surfaceContainerHigh
        },
        border = if (style.isPrototype) {
            BorderStroke(1.dp, style.miniPlayerBorder)
        } else {
            null
        },
        shadowElevation = if (style.isPrototype) 10.dp else Dimens.MiniPlayerElevation,
    ) {
        Column(modifier = Modifier.fillMaxWidth()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(Dimens.MiniPlayerHeight)
                    .padding(
                        start = Dimens.MiniPlayerStartPadding,
                        end = Dimens.MiniPlayerEndPadding,
                    ),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                AnimatedContent(
                    targetState = track,
                    transitionSpec = {
                        fadeIn(tween(170)) togetherWith fadeOut(tween(90))
                    },
                    label = "playerTrackTransition",
                    modifier = Modifier
                        .weight(1f)
                        .clip(RoundedCornerShape(12.dp))
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = ripple(),
                            role = Role.Button,
                            onClickLabel = if (isExpanded) "Retract player" else "Expand player",
                            onClick = { onExpandedChange(!isExpanded) },
                        )
                        .padding(vertical = 4.dp, horizontal = 2.dp)
                        .testTag("mini_player_text_toggle"),
                ) { current ->
                    Column {
                        Text(
                            text = current.title,
                            style = MaterialTheme.typography.titleSmall,
                            fontWeight = if (style.isPrototype) FontWeight.Medium else null,
                            color = MaterialTheme.colorScheme.onSurface,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        MiniPlayerSubtitle(
                            displayAuthor = current.displayAuthor,
                            isExpanded = isExpanded,
                            progressProvider = progressProvider,
                        )
                    }
                }

                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(Dimens.MiniPlayerActionsGap),
                ) {
                    if (showVolumeControls) {
                        MiniPlayerVolumeControl(
                            volume = player.volume,
                            isMuted = player.isMuted,
                            onVolumeChange = onVolumeChange,
                            onToggleMute = onToggleMute,
                        )
                    }

                    val heartTint by animateColorAsState(
                        targetValue = if (isSaved) {
                            MaterialTheme.colorScheme.primary
                        } else {
                            MaterialTheme.colorScheme.onSurfaceVariant
                        },
                        animationSpec = tween(160),
                        label = "miniPlayerHeartTint",
                    )
                    val heartScale by animateFloatAsState(
                        targetValue = if (isSaved) 1.14f else 1f,
                        animationSpec = spring(
                            dampingRatio = Spring.DampingRatioMediumBouncy,
                            stiffness = Spring.StiffnessMedium,
                        ),
                        label = "miniPlayerHeartScale",
                    )
                    Box(
                        modifier = Modifier
                            .size(Dimens.MiniPlayerHeartSize)
                            .clip(CircleShape)
                            .background(
                                if (style.isPrototype) {
                                    style.hoverTint
                                } else {
                                    MaterialTheme.colorScheme.onSurface.copy(alpha = 0.07f)
                                },
                            )
                            .clickable(role = Role.Button, onClick = onToggleSave)
                            .testTag("mini_player_save"),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            imageVector = if (isSaved) {
                                Icons.Filled.Favorite
                            } else {
                                Icons.Outlined.FavoriteBorder
                            },
                            contentDescription = if (isSaved) "Saved" else "Save",
                            tint = heartTint,
                            modifier = Modifier
                                .size(Dimens.MiniPlayerHeartIconSize)
                                .scale(heartScale),
                        )
                    }

                    MiniPlayerProgressButton(
                        progressProvider = progressProvider,
                        isScrubbing = isScrubbing,
                        scrubFraction = scrubFraction,
                        isLoading = player.isLoading,
                        onTogglePlayPause = onTogglePlayPause,
                        backgroundColor = if (style.isPrototype) {
                            MaterialTheme.colorScheme.primary.copy(alpha = 0.12f)
                        } else {
                            MaterialTheme.colorScheme.onPrimaryContainer.copy(alpha = 0.1f)
                        },
                        progressColor = MaterialTheme.colorScheme.primary,
                        buttonColor = MaterialTheme.colorScheme.primary,
                    ) {
                        AnimatedContent(
                            targetState = player.isPlaying,
                            transitionSpec = {
                                (fadeIn(tween(140)) + scaleIn(
                                    initialScale = 0.75f,
                                    animationSpec = spring(
                                        dampingRatio = 0.6f,
                                        stiffness = 800f,
                                    ),
                                )) togetherWith (fadeOut(tween(90)) + scaleOut(targetScale = 0.75f))
                            },
                            label = "playPauseIcon",
                        ) { playing ->
                            Icon(
                                imageVector = if (playing) Icons.Filled.Pause else Icons.Filled.PlayArrow,
                                contentDescription = if (player.isLoading) "Song loading" else if (playing) "Pause" else "Play",
                                tint = MaterialTheme.colorScheme.onPrimary,
                                modifier = Modifier.size(Dimens.MiniPlayerPlayPauseIconSize),
                            )
                        }
                    }

                    Box(
                        modifier = Modifier
                            .size(Dimens.MiniPlayerNextSize)
                            .clip(CircleShape)
                            .background(MaterialTheme.colorScheme.tertiaryContainer)
                            .then(
                                if (style.isPrototype) {
                                    Modifier.border(1.dp, style.nextButtonBorder, CircleShape)
                                } else {
                                    Modifier
                                },
                            )
                            .clickable(role = Role.Button, onClick = onNextTrack)
                            .testTag("mini_player_next"),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            imageVector = Icons.Filled.SkipNext,
                            contentDescription = "Next track",
                            tint = MaterialTheme.colorScheme.onTertiaryContainer,
                            modifier = Modifier.size(Dimens.MiniPlayerNextIconSize),
                        )
                    }
                }
            }

            AnimatedVisibility(
                visible = isExpanded,
                enter = expandVertically(
                    animationSpec = spring(
                        dampingRatio = 0.6f,
                        stiffness = 900f,
                    ),
                ) + fadeIn(animationSpec = tween(140)),
                exit = shrinkVertically(
                    animationSpec = spring(
                        dampingRatio = Spring.DampingRatioNoBouncy,
                        stiffness = 900f,
                    ),
                ) + fadeOut(animationSpec = tween(90)),
            ) {
                MiniPlayerExpandedControls(
                    progressProvider = progressProvider,
                    isScrubbing = isScrubbing,
                    scrubFraction = scrubFraction,
                    onScrubStart = { fraction ->
                        isScrubbing = true
                        scrubFraction = fraction
                    },
                    onScrubFinish = { targetMs ->
                        onSeek(targetMs)
                        isScrubbing = false
                    },
                    isPrototype = style.isPrototype,
                    onDismiss = onDismiss,
                )
            }
        }
    }
}

@Composable
private fun MiniPlayerSubtitle(
    displayAuthor: String,
    isExpanded: Boolean,
    progressProvider: () -> PlaybackProgress,
) {
    val subtitle by remember(displayAuthor, isExpanded, progressProvider) {
        derivedStateOf {
            if (!isExpanded) {
                val progress = progressProvider()
                val durSec = progress.durationMs / 1_000L
                if (durSec > 0L) {
                    val posSec = progress.positionMs / 1_000L
                    "$displayAuthor · ${formatDuration(posSec * 1_000L)} / ${formatDuration(durSec * 1_000L)}"
                } else {
                    displayAuthor
                }
            } else {
                displayAuthor
            }
        }
    }
    Text(
        text = subtitle,
        style = MaterialTheme.typography.bodySmall,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        modifier = Modifier.padding(top = 1.dp),
    )
}

@Composable
private fun MiniPlayerProgressButton(
    progressProvider: () -> PlaybackProgress,
    isScrubbing: Boolean,
    scrubFraction: Float,
    isLoading: Boolean,
    onTogglePlayPause: () -> Unit,
    backgroundColor: Color,
    progressColor: Color,
    buttonColor: Color,
    content: @Composable () -> Unit,
) {
    val progress = progressProvider()
    val fraction = if (progress.durationMs > 0) {
        (progress.positionMs.toFloat() / progress.durationMs.toFloat()).coerceIn(0f, 1f)
    } else {
        0f
    }
    val animatedFraction = animateFloatAsState(
        targetValue = fraction,
        animationSpec = if (fraction == 0f || isScrubbing) snap() else tween(durationMillis = 500, easing = LinearEasing),
        label = "miniPlayerProgress",
    )
    MorphingProgressIconButton(
        progress = { if (isScrubbing) scrubFraction else animatedFraction.value },
        indeterminate = isLoading,
        onClick = onTogglePlayPause,
        enabled = true,
        backgroundColor = backgroundColor,
        progressColor = progressColor,
        buttonColor = buttonColor,
        modifier = Modifier.testTag("mini_player_play_pause"),
        content = content,
    )
}

@Composable
private fun MiniPlayerExpandedControls(
    progressProvider: () -> PlaybackProgress,
    isScrubbing: Boolean,
    scrubFraction: Float,
    onScrubStart: (Float) -> Unit,
    onScrubFinish: (Long) -> Unit,
    isPrototype: Boolean,
    onDismiss: () -> Unit,
) {
    val progress = progressProvider()
    val fraction = if (progress.durationMs > 0) {
        (progress.positionMs.toFloat() / progress.durationMs.toFloat()).coerceIn(0f, 1f)
    } else {
        0f
    }
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(
                start = Dimens.MiniPlayerStartPadding,
                end = Dimens.MiniPlayerStartPadding,
                bottom = 12.dp,
            ),
    ) {
        val currentFraction = if (isScrubbing) scrubFraction else fraction
        val currentPositionMs = if (isScrubbing) {
            (scrubFraction * progress.durationMs).toLong().coerceIn(0L, progress.durationMs)
        } else {
            progress.positionMs
        }

        val sliderInteractionSource = remember { MutableInteractionSource() }
        val colorScheme = MaterialTheme.colorScheme
        val defaultSliderColors = SliderDefaults.colors()
        val sliderColors = remember(defaultSliderColors, colorScheme.primary, colorScheme.surfaceVariant) {
            defaultSliderColors.copy(
                thumbColor = colorScheme.primary,
                activeTrackColor = colorScheme.primary,
                inactiveTrackColor = colorScheme.surfaceVariant,
            )
        }
        val durationSec = progress.durationMs / 1_000L
        val formattedDuration = remember(durationSec) {
            if (durationSec > 0L) formatDuration(durationSec * 1_000L) else "0:00"
        }
        Slider(
            value = currentFraction,
            onValueChange = onScrubStart,
            onValueChangeFinished = {
                val targetMs = (scrubFraction * progress.durationMs).toLong().coerceIn(0L, progress.durationMs)
                onScrubFinish(targetMs)
            },
            enabled = progress.durationMs > 0,
            colors = sliderColors,
            interactionSource = sliderInteractionSource,
            modifier = Modifier
                .fillMaxWidth()
                .testTag("mini_player_seek_slider"),
        )

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 4.dp)
                .offset(y = (-6).dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = formatDuration(currentPositionMs),
                style = MaterialTheme.typography.labelSmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text(
                    text = formattedDuration,
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                if (isPrototype) {
                    Box(
                        modifier = Modifier
                            .size(24.dp)
                            .clip(CircleShape)
                            .clickable(role = Role.Button, onClick = onDismiss)
                            .testTag("mini_player_dismiss"),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = "Dismiss player",
                            tint = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.size(16.dp),
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun MiniPlayerVolumeControl(
    volume: Float,
    isMuted: Boolean,
    onVolumeChange: (Float) -> Unit,
    onToggleMute: () -> Unit,
) {
    var boostEnabled by remember { mutableStateOf(volume > 1f) }
    LaunchedEffect(volume) {
        if (volume > 1f) {
            boostEnabled = true
        }
    }
    val maxVolume = if (boostEnabled) 2f else 1f
    val effectiveVolume = if (isMuted) 0f else volume.coerceIn(0f, maxVolume)
    val volumePercent = (effectiveVolume * 100f).roundToInt()
    val isBoosted = !isMuted && effectiveVolume > 1f
    val volumeIcon = when {
        isMuted || effectiveVolume <= 0f -> Icons.Rounded.VolumeOff
        effectiveVolume < 0.5f -> Icons.Rounded.VolumeDown
        else -> Icons.Rounded.VolumeUp
    }
    val colorScheme = MaterialTheme.colorScheme
    val defaultSliderColors = SliderDefaults.colors()
    val accentColor = if (isBoosted) colorScheme.tertiary else colorScheme.primary
    val sliderColors = remember(defaultSliderColors, accentColor, colorScheme.surfaceVariant) {
        defaultSliderColors.copy(
            thumbColor = accentColor,
            activeTrackColor = accentColor,
            inactiveTrackColor = colorScheme.surfaceVariant,
        )
    }

    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(2.dp),
        modifier = Modifier.padding(end = 6.dp),
    ) {
        Box(
            modifier = Modifier
                .size(36.dp)
                .clip(CircleShape)
                .clickable(
                    role = Role.Button,
                    onClickLabel = if (isMuted || effectiveVolume <= 0f) "Unmute" else "Mute",
                    onClick = onToggleMute,
                )
                .testTag("mini_player_mute"),
            contentAlignment = Alignment.Center,
        ) {
            Icon(
                imageVector = volumeIcon,
                contentDescription = if (isMuted || effectiveVolume <= 0f) "Unmute ($volumePercent%)" else "Mute ($volumePercent%)",
                tint = when {
                    isMuted || effectiveVolume <= 0f -> colorScheme.onSurfaceVariant
                    isBoosted -> colorScheme.tertiary
                    else -> colorScheme.onSurface
                },
                modifier = Modifier.size(20.dp),
            )
        }
        Slider(
            value = effectiveVolume,
            onValueChange = onVolumeChange,
            valueRange = 0f..maxVolume,
            colors = sliderColors,
            modifier = Modifier
                .width(96.dp)
                .testTag("mini_player_volume_slider"),
        )
        Box(
            modifier = Modifier
                .clip(RoundedCornerShape(8.dp))
                .background(
                    when {
                        isBoosted -> colorScheme.tertiaryContainer
                        boostEnabled -> colorScheme.primaryContainer.copy(alpha = 0.6f)
                        else -> Color.Transparent
                    },
                )
                .clickable(
                    role = Role.Button,
                    onClickLabel = if (boostEnabled) "Disable volume boost" else "Enable 200% volume boost",
                    onClick = {
                        val nextBoost = !boostEnabled
                        boostEnabled = nextBoost
                        if (!nextBoost && volume > 1f) {
                            onVolumeChange(1f)
                        }
                    },
                )
                .padding(horizontal = 6.dp, vertical = 4.dp)
                .testTag("mini_player_volume_boost"),
            contentAlignment = Alignment.Center,
        ) {
            Text(
                text = "$volumePercent%",
                style = MaterialTheme.typography.labelSmall,
                color = when {
                    isBoosted -> colorScheme.onTertiaryContainer
                    boostEnabled -> colorScheme.onPrimaryContainer
                    else -> colorScheme.onSurfaceVariant
                },
                maxLines = 1,
            )
        }
    }
}
