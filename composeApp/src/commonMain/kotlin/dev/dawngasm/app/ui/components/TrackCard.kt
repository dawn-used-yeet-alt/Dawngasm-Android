package dev.dawngasm.app.ui.components

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Favorite
import androidx.compose.material.icons.outlined.Download
import androidx.compose.material.icons.outlined.DownloadDone
import androidx.compose.material.icons.outlined.FavoriteBorder
import androidx.compose.material.icons.outlined.Hub
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import dev.dawngasm.app.model.Track
import dev.dawngasm.app.ui.theme.Dimens
import dev.dawngasm.app.ui.theme.LocalDawngasmVisualStyle
import dev.dawngasm.app.util.Clock
import dev.dawngasm.app.util.compactScore
import dev.dawngasm.app.util.relativeTime

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun TrackCard(
    track: Track,
    isSaved: Boolean,
    isDownloaded: Boolean,
    isDownloading: Boolean,
    onTrackClick: (Track) -> Unit,
    onToggleSave: () -> Unit,
    onToggleDownload: () -> Unit,
    modifier: Modifier = Modifier,
    cardPosition: CardGroupPosition = CardGroupPosition.Standalone,
    showSaveAction: Boolean = true,
    showSimilarAction: Boolean = false,
    isPlaying: Boolean = false,
    onSimilarClick: () -> Unit = {},
    nowSeconds: Long = Clock.nowEpochMillis() / 1000L,
) {
    val style = LocalDawngasmVisualStyle.current
    var isExpanded by remember(track.id) { mutableStateOf(false) }
    val haptic = LocalHapticFeedback.current
    val interaction = remember { MutableInteractionSource() }
    val pressed by interaction.collectIsPressedAsState()
    val scale = animateFloatAsState(
        targetValue = if (pressed) 0.985f else 1f,
        animationSpec = spring(
            dampingRatio = Spring.DampingRatioMediumBouncy,
            stiffness = Spring.StiffnessMediumLow,
        ),
        label = "cardPressScale",
    )
    val heartScale = animateFloatAsState(
        targetValue = if (isSaved) 1.12f else 1f,
        animationSpec = spring(
            dampingRatio = Spring.DampingRatioMediumBouncy,
            stiffness = Spring.StiffnessMedium,
        ),
        label = "heartScale",
    )
    val expandProgress = animateFloatAsState(
        targetValue = if (isExpanded) 1f else 0f,
        animationSpec = spring(
            dampingRatio = Spring.DampingRatioLowBouncy,
            stiffness = Spring.StiffnessMediumLow,
        ),
        label = "trackCardExpandProgress",
    )

    val shape = ExpressiveCardShapes.forPosition(cardPosition)
    val cardBorder = remember(style, isPlaying) {
        if (style.isPrototype) {
            BorderStroke(
                width = 2.dp,
                color = if (isPlaying) style.playingCardBorder else style.borderSubtle,
            )
        } else {
            null
        }
    }

    Surface(
        modifier = modifier
            .fillMaxWidth()
            .animateContentSize(
                animationSpec = spring(
                    dampingRatio = 0.6f,
                    stiffness = 900f,
                ),
            )
            .graphicsLayer {
                val s = scale.value
                scaleX = s
                scaleY = s
            }
            .clip(shape)
            .combinedClickable(
                interactionSource = interaction,
                indication = ripple(),
                role = Role.Button,
                onClickLabel = "Play ${track.title}",
                onLongClickLabel = if (isExpanded) "Collapse title" else "Expand title",
                onClick = { onTrackClick(track) },
                onLongClick = {
                    haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                    isExpanded = !isExpanded
                },
            )
            .testTag("track_card_${track.id}"),
        shape = shape,
        color = if (style.isPrototype && isPlaying) {
            style.playingCardBackground
        } else {
            MaterialTheme.colorScheme.surfaceContainerLow
        },
        border = cardBorder,
        tonalElevation = 0.dp,
        shadowElevation = 0.dp,
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(
                    start = Dimens.CardInnerStartPadding,
                    end = Dimens.CardInnerEndPadding,
                    top = Dimens.CardInnerVerticalPadding,
                    bottom = Dimens.CardInnerVerticalPadding,
                ),
            verticalAlignment = Alignment.Top,
        ) {
            Column(
                modifier = Modifier
                    .weight(1f)
                    .padding(end = 4.dp),
            ) {
                if (style.isPrototype) {
                    val annotatedTitle = remember(track.title, style) {
                        formatPrototypeTitle(
                            title = track.title,
                            leadTagColor = style.leadTagColor,
                            tagColor = style.tagColor,
                        )
                    }
                    Text(
                        text = annotatedTitle,
                        style = MaterialTheme.typography.titleMedium,
                        color = MaterialTheme.colorScheme.onSurface,
                        maxLines = if (isExpanded) Int.MAX_VALUE else 2,
                        overflow = TextOverflow.Ellipsis,
                    )
                } else {
                    Text(
                        text = track.title,
                        style = MaterialTheme.typography.titleMedium,
                        color = MaterialTheme.colorScheme.onSurface,
                        maxLines = if (isExpanded) Int.MAX_VALUE else 2,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Spacer(modifier = Modifier.size(3.dp))
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(7.dp),
                ) {
                    if (style.isPrototype) {
                        val age = remember(track.createdUtc, nowSeconds) {
                            relativeTime(track.createdUtc, nowSeconds)
                        }
                        val metaText = remember(track.displayAuthor, age, track.score, style) {
                            buildAnnotatedString {
                                withStyle(
                                    SpanStyle(
                                        color = style.authorColor,
                                        fontWeight = FontWeight.Medium,
                                    ),
                                ) {
                                    append(track.displayAuthor)
                                }
                                if (age.isNotBlank()) append(" · $age")
                                if (track.score > 0) append(" · ${compactScore(track.score)}")
                            }
                        }
                        Text(
                            text = metaText,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    } else {
                        val metaText = remember(track.displayAuthor, track.createdUtc, track.score, nowSeconds) {
                            buildString {
                                append(track.displayAuthor)
                                val age = relativeTime(track.createdUtc, nowSeconds)
                                if (age.isNotBlank()) append(" · $age")
                                if (track.score > 0) append(" · ${compactScore(track.score)}")
                            }
                        }
                        Text(
                            text = metaText,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
            }

            TrackCardActions(
                isExpanded = isExpanded,
                expandProgress = expandProgress,
                showSaveAction = showSaveAction,
                isSaved = isSaved,
                heartScale = heartScale,
                onToggleSave = onToggleSave,
                isDownloaded = isDownloaded,
                isDownloading = isDownloading,
                onToggleDownload = onToggleDownload,
                showSimilarAction = showSimilarAction,
                onSimilarClick = onSimilarClick,
                trackId = track.id,
            )
        }
    }
}

@Composable
private fun TrackCardActions(
    isExpanded: Boolean,
    expandProgress: State<Float>,
    showSaveAction: Boolean,
    isSaved: Boolean,
    heartScale: State<Float>,
    onToggleSave: () -> Unit,
    isDownloaded: Boolean,
    isDownloading: Boolean,
    onToggleDownload: () -> Unit,
    showSimilarAction: Boolean,
    onSimilarClick: () -> Unit,
    trackId: String,
) {
    val clampedProgress = expandProgress.value.coerceIn(0f, 1f)
    val buttonSize = 48.dp
    val alwaysShowSimilar = showSimilarAction

    val containerWidth = when {
        alwaysShowSimilar -> buttonSize * (1 + (if (showSaveAction) 1 else 0) + 1)
        showSaveAction -> buttonSize * (2f - clampedProgress)
        else -> buttonSize
    }

    val containerHeight = when {
        alwaysShowSimilar -> buttonSize
        showSaveAction -> buttonSize * (1f + 2f * clampedProgress)
        else -> buttonSize * (1f + clampedProgress)
    }

    Box(
        modifier = Modifier.size(width = containerWidth, height = containerHeight),
    ) {
        if (showSaveAction) {
            SaveActionButton(
                isSaved = isSaved,
                heartScale = heartScale,
                onToggleSave = onToggleSave,
                trackId = trackId,
                modifier = Modifier
                    .offset(x = 0.dp, y = 0.dp)
                    .size(buttonSize),
            )
        }

        val downloadOffsetX = when {
            alwaysShowSimilar -> if (showSaveAction) buttonSize else 0.dp
            showSaveAction -> buttonSize * (1f - clampedProgress)
            else -> 0.dp
        }
        val downloadOffsetY = if (alwaysShowSimilar) {
            0.dp
        } else if (showSaveAction) {
            buttonSize * clampedProgress
        } else {
            0.dp
        }

        DownloadActionButton(
            isDownloaded = isDownloaded,
            isDownloading = isDownloading,
            onToggleDownload = onToggleDownload,
            trackId = trackId,
            modifier = Modifier
                .offset(x = downloadOffsetX, y = downloadOffsetY)
                .size(buttonSize),
        )

        val similarOffsetX = if (alwaysShowSimilar) {
            buttonSize * (if (showSaveAction) 2 else 1)
        } else {
            0.dp
        }
        val similarOffsetY = when {
            alwaysShowSimilar -> 0.dp
            showSaveAction -> buttonSize * (1f + clampedProgress)
            else -> buttonSize * clampedProgress
        }
        if (alwaysShowSimilar || clampedProgress > 0.01f) {
            IconButton(
                onClick = onSimilarClick,
                enabled = alwaysShowSimilar || (isExpanded && clampedProgress > 0.7f),
                modifier = Modifier
                    .offset(x = similarOffsetX, y = similarOffsetY)
                    .size(buttonSize)
                    .graphicsLayer {
                        val p = expandProgress.value.coerceIn(0f, 1f)
                        val a = if (alwaysShowSimilar) 1f else p
                        val s = if (alwaysShowSimilar) 1f else 0.5f + 0.5f * p
                        alpha = a
                        scaleX = s
                        scaleY = s
                    }
                    .testTag("similar_track_$trackId"),
            ) {
                Icon(
                    imageVector = Icons.Outlined.Hub,
                    contentDescription = "Related posts",
                    tint = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

@Composable
private fun SaveActionButton(
    isSaved: Boolean,
    heartScale: State<Float>,
    onToggleSave: () -> Unit,
    trackId: String,
    modifier: Modifier = Modifier,
) {
    val heartTint by animateColorAsState(
        targetValue = if (isSaved) {
            MaterialTheme.colorScheme.primary
        } else {
            MaterialTheme.colorScheme.onSurfaceVariant
        },
        animationSpec = tween(160),
        label = "heartTint",
    )
    IconButton(
        onClick = onToggleSave,
        modifier = modifier.testTag("save_track_$trackId"),
    ) {
        Icon(
            imageVector = if (isSaved) {
                Icons.Filled.Favorite
            } else {
                Icons.Outlined.FavoriteBorder
            },
            contentDescription = if (isSaved) "Saved" else "Save",
            tint = heartTint,
            modifier = Modifier.graphicsLayer {
                val s = heartScale.value
                scaleX = s
                scaleY = s
            },
        )
    }
}

@Composable
private fun DownloadActionButton(
    isDownloaded: Boolean,
    isDownloading: Boolean,
    onToggleDownload: () -> Unit,
    trackId: String,
    modifier: Modifier = Modifier,
) {
    val downloadTint by animateColorAsState(
        targetValue = if (isDownloaded || isDownloading) {
            MaterialTheme.colorScheme.primary
        } else {
            MaterialTheme.colorScheme.onSurfaceVariant
        },
        animationSpec = tween(160),
        label = "downloadTint",
    )
    IconButton(
        onClick = onToggleDownload,
        enabled = !isDownloading,
        modifier = modifier.testTag("download_track_$trackId"),
    ) {
        if (isDownloading) {
            CircularProgressIndicator(
                modifier = Modifier.size(21.dp),
                strokeWidth = 2.dp,
                color = MaterialTheme.colorScheme.primary,
            )
        } else {
            Icon(
                imageVector = if (isDownloaded) {
                    Icons.Outlined.DownloadDone
                } else {
                    Icons.Outlined.Download
                },
                contentDescription = if (isDownloaded) "Downloaded" else "Download",
                tint = downloadTint,
            )
        }
    }
}

/** A soft skeleton used while the first feed page is loading. */
@Composable
fun TrackSkeleton(
    modifier: Modifier = Modifier,
    cardPosition: CardGroupPosition = CardGroupPosition.Standalone,
    shimmerAlpha: (() -> Float)? = null,
) {
    val alphaProvider: () -> Float = if (shimmerAlpha != null) {
        shimmerAlpha
    } else {
        val transition = rememberInfiniteTransition(label = "skeletonShimmer")
        val alpha = transition.animateFloat(
            initialValue = 0.16f,
            targetValue = 0.42f,
            animationSpec = infiniteRepeatable(
                animation = tween(900),
                repeatMode = RepeatMode.Reverse,
            ),
            label = "skeletonAlpha",
        )
        val fallback: () -> Float = { alpha.value }
        fallback
    }
    val barColor = MaterialTheme.colorScheme.onSurfaceVariant
    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = ExpressiveCardShapes.forPosition(cardPosition),
        color = MaterialTheme.colorScheme.surfaceContainerLow,
    ) {
        Column(
            modifier = Modifier.padding(
                start = Dimens.CardInnerStartPadding,
                end = 64.dp,
                top = 18.dp,
                bottom = 18.dp,
            ),
        ) {
            SkeletonBar(widthFraction = 0.72f, height = 16.dp, color = barColor, alphaProvider = alphaProvider)
            Spacer(modifier = Modifier.size(9.dp))
            SkeletonBar(widthFraction = 0.42f, height = 11.dp, color = barColor, alphaProvider = alphaProvider)
        }
    }
}

@Composable
private fun SkeletonBar(
    widthFraction: Float,
    height: androidx.compose.ui.unit.Dp,
    color: Color,
    alphaProvider: () -> Float,
) {
    Box(
        modifier = Modifier
            .fillMaxWidth(widthFraction)
            .height(height)
            .clip(CircleShape)
            .drawBehind {
                drawRect(color = color, alpha = alphaProvider())
            },
    )
}
