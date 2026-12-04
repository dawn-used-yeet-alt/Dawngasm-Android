package dev.dawngasm.app.ui.components

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.dawngasm.app.ui.theme.Dimens
import dev.dawngasm.app.ui.theme.LocalDawngasmVisualStyle

@Composable
fun SearchRow(
    query: String,
    onClick: () -> Unit,
    onClear: () -> Unit,
    modifier: Modifier = Modifier,
    shortcutHint: String? = null,
    height: Dp = Dimens.SearchRowHeight,
    isScrolled: Boolean = false,
) {
    val style = LocalDawngasmVisualStyle.current
    val containerColor by animateColorAsState(
        targetValue = when {
            !style.isPrototype -> MaterialTheme.colorScheme.surfaceContainerHigh
            isScrolled -> style.searchBarScrolledBackground
            else -> style.searchBarBackground
        },
        animationSpec = tween(180),
        label = "searchRowBg",
    )
    val shadowElevation by animateDpAsState(
        targetValue = when {
            !style.isPrototype -> 0.dp
            isScrolled -> 8.dp
            else -> 4.dp
        },
        animationSpec = tween(180),
        label = "searchRowElevation",
    )

    Surface(
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = 2.dp)
            .height(height)
            .clip(CircleShape)
            .clickable(onClick = onClick)
            .testTag("search_row"),
        shape = CircleShape,
        color = containerColor,
        border = if (style.isPrototype) {
            BorderStroke(1.dp, style.searchBarBorder)
        } else {
            null
        },
        tonalElevation = 0.dp,
        shadowElevation = shadowElevation,
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(
                    start = Dimens.SearchRowHorizontalPadding,
                    end = 6.dp,
                ),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                imageVector = Icons.Rounded.Search,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.size(Dimens.SearchIconSize),
            )
            Spacer(modifier = Modifier.width(10.dp))
            AnimatedContent(
                targetState = query.isNotBlank(),
                transitionSpec = {
                    fadeIn(tween(140)) togetherWith fadeOut(tween(90))
                },
                label = "searchRowContent",
                modifier = Modifier.weight(1f),
            ) { hasQuery ->
                Text(
                    text = if (hasQuery) query else "Search titles and tags",
                    style = MaterialTheme.typography.bodyLarge,
                    color = when {
                        hasQuery -> MaterialTheme.colorScheme.onSurface
                        style.isPrototype -> Color.White
                        else -> MaterialTheme.colorScheme.onSurfaceVariant
                    },
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            AnimatedVisibility(
                visible = shortcutHint != null && query.isBlank(),
                enter = fadeIn(tween(140)) + scaleIn(
                    initialScale = 0.85f,
                    animationSpec = spring(
                        dampingRatio = 0.6f,
                        stiffness = 800f,
                    ),
                ),
                exit = fadeOut(tween(100)) + scaleOut(targetScale = 0.85f),
            ) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Surface(
                        shape = CircleShape,
                        color = if (style.isPrototype) {
                            style.searchShortcutBackground
                        } else {
                            MaterialTheme.colorScheme.surfaceContainerHighest
                        },
                        border = if (style.isPrototype) BorderStroke(1.dp, style.borderSubtle) else null,
                        tonalElevation = 0.dp,
                    ) {
                        Text(
                            text = shortcutHint.orEmpty(),
                            style = MaterialTheme.typography.labelMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier
                                .padding(horizontal = 12.dp, vertical = 6.dp)
                                .testTag("search_shortcut_hint"),
                        )
                    }
                    Spacer(modifier = Modifier.width(8.dp))
                }
            }
            AnimatedVisibility(
                visible = query.isNotBlank(),
                enter = fadeIn(tween(140)) + scaleIn(
                    initialScale = 0.72f,
                    animationSpec = spring(
                        dampingRatio = 0.6f,
                        stiffness = 800f,
                    ),
                ),
                exit = fadeOut(tween(100)) + scaleOut(targetScale = 0.72f),
            ) {
                IconButton(
                    onClick = onClear,
                    modifier = Modifier
                        .size(40.dp)
                        .testTag("search_clear"),
                ) {
                    Icon(
                        imageVector = Icons.Rounded.Close,
                        contentDescription = "Clear search",
                        tint = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.size(20.dp),
                    )
                }
            }
        }
    }
}
