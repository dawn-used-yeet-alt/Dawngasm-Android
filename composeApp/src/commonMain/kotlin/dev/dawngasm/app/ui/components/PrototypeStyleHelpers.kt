package dev.dawngasm.app.ui.components

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.TextFieldColors
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.Dp
import dev.dawngasm.app.ui.theme.DawngasmVisualStyle

/**
 * Highlights bracketed tags and the leading audience tag (e.g. `[F4M]`) in
 * track titles to match the Saikou prototype.
 */
fun formatPrototypeTitle(
    title: String,
    leadTagColor: Color,
    tagColor: Color,
): AnnotatedString {
    val firstOpen = title.indexOf('[')
    if (firstOpen < 0) return AnnotatedString(title)

    return buildAnnotatedString {
        var cursor = 0
        var leadSeen = false
        val len = title.length
        while (cursor < len) {
            val open = if (cursor == 0) firstOpen else title.indexOf('[', startIndex = cursor)
            if (open < 0) break
            val close = title.indexOf(']', startIndex = open + 1)
            if (close < 0) break
            // Match `\[[^\]]+\]`: require at least one char inside the brackets.
            if (close == open + 1) {
                append(title.substring(cursor, open + 1))
                cursor = open + 1
                continue
            }
            if (open > cursor) {
                append(title.substring(cursor, open))
            }
            var isLead = false
            if (!leadSeen) {
                for (i in (open + 1) until close) {
                    if (title[i] == '4') {
                        isLead = true
                        leadSeen = true
                        break
                    }
                }
            }
            val token = title.substring(open, close + 1)
            if (isLead) {
                withStyle(SpanStyle(color = leadTagColor, fontWeight = FontWeight.SemiBold)) {
                    append(token)
                }
            } else {
                withStyle(SpanStyle(color = tagColor, fontWeight = FontWeight.Normal)) {
                    append(token)
                }
            }
            cursor = close + 1
        }
        if (cursor < len) {
            append(title.substring(cursor))
        }
    }
}

/**
 * Masks list items at the top centerline of the floating frosted topbar so
 * scrolled cards fade smoothly behind the lower half of the bar and never peek
 * out above it.
 *
 * When [backgroundColor] is provided, draws a cached top-strip gradient scrim
 * directly over the top [fadeEnd] band—matching a DstIn fade against that
 * solid background without forcing an offscreen compositing layer on the
 * entire scrolling list.
 */
fun Modifier.topCenterlineFadeMask(
    fadeStart: Dp,
    fadeEnd: Dp,
    backgroundColor: Color = Color.Unspecified,
): Modifier = if (backgroundColor != Color.Unspecified) {
    this.drawWithCache {
        val startPx = fadeStart.toPx()
        val endPx = fadeEnd.toPx()
        val valid = size.height > endPx && endPx > startPx && startPx >= 0f
        val brush = if (valid) {
            Brush.verticalGradient(
                0f to backgroundColor,
                (startPx / endPx).coerceIn(0f, 1f) to backgroundColor,
                1f to backgroundColor.copy(alpha = 0f),
                startY = 0f,
                endY = endPx,
            )
        } else {
            null
        }
        onDrawWithContent {
            drawContent()
            if (brush != null) {
                drawRect(
                    brush = brush,
                    size = Size(size.width, endPx),
                )
            }
        }
    }
} else {
    this
        .graphicsLayer(compositingStrategy = CompositingStrategy.Offscreen)
        .drawWithCache {
            val startPx = fadeStart.toPx()
            val endPx = fadeEnd.toPx()
            val valid = size.height > endPx && endPx > startPx && startPx >= 0f
            val brush = if (valid) {
                Brush.verticalGradient(
                    0f to Color.Transparent,
                    (startPx / size.height).coerceIn(0f, 1f) to Color.Transparent,
                    (endPx / size.height).coerceIn(0f, 1f) to Color.Black,
                    1f to Color.Black,
                )
            } else {
                null
            }
            onDrawWithContent {
                drawContent()
                if (brush != null) {
                    drawRect(
                        brush = brush,
                        blendMode = BlendMode.DstIn,
                    )
                }
            }
        }
}

@Composable
fun prototypeOutlinedTextFieldColors(style: DawngasmVisualStyle): TextFieldColors {
    val colorScheme = MaterialTheme.colorScheme
    val defaults = OutlinedTextFieldDefaults.colors()
    return androidx.compose.runtime.remember(style, colorScheme, defaults) {
        defaults.copy(
            focusedIndicatorColor = style.borderHover,
            unfocusedIndicatorColor = style.borderInput,
            focusedLabelColor = colorScheme.primary,
            unfocusedLabelColor = colorScheme.onSurfaceVariant,
            focusedLeadingIconColor = colorScheme.onSurfaceVariant,
            unfocusedLeadingIconColor = colorScheme.onSurfaceVariant,
            focusedTrailingIconColor = colorScheme.onSurfaceVariant,
            unfocusedTrailingIconColor = colorScheme.onSurfaceVariant,
            cursorColor = colorScheme.primary,
        )
    }
}
