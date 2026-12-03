package dev.dawngasm.app.ui.components

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.TextFieldColors
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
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

private val BRACKET_TOKEN_REGEX = Regex("\\[[^\\]]+\\]")
private val LEAD_TAG_REGEX = Regex("^\\[[^\\]]*4[^\\]]*\\]$", RegexOption.IGNORE_CASE)

/**
 * Highlights bracketed tags and the leading audience tag (e.g. `[F4M]`) in
 * track titles to match the Midnight Rose prototype.
 */
fun formatPrototypeTitle(
    title: String,
    leadTagColor: Color,
    tagColor: Color,
): AnnotatedString = buildAnnotatedString {
    var cursor = 0
    var leadSeen = false
    for (match in BRACKET_TOKEN_REGEX.findAll(title)) {
        if (match.range.first > cursor) {
            append(title.substring(cursor, match.range.first))
        }
        val token = match.value
        val isLead = !leadSeen && LEAD_TAG_REGEX.matches(token)
        if (isLead) {
            leadSeen = true
            withStyle(SpanStyle(color = leadTagColor, fontWeight = FontWeight.SemiBold)) {
                append(token)
            }
        } else {
            withStyle(SpanStyle(color = tagColor, fontWeight = FontWeight.Normal)) {
                append(token)
            }
        }
        cursor = match.range.last + 1
    }
    if (cursor < title.length) {
        append(title.substring(cursor))
    }
}

fun floatingGlassBorderBrush(
    borderColor: Color,
    topSheenColor: Color,
): Brush = Brush.verticalGradient(
    0f to topSheenColor,
    0.38f to borderColor,
    1f to borderColor,
)

/**
 * Masks list items at the top centerline of the floating frosted topbar so
 * scrolled cards fade smoothly behind the lower half of the bar and never peek
 * out above it.
 */
fun Modifier.topCenterlineFadeMask(
    fadeStart: Dp,
    fadeEnd: Dp,
): Modifier = this
    .graphicsLayer(compositingStrategy = CompositingStrategy.Offscreen)
    .drawWithContent {
        drawContent()
        val startPx = fadeStart.toPx()
        val endPx = fadeEnd.toPx()
        if (size.height > endPx && endPx > startPx && startPx >= 0f) {
            drawRect(
                brush = Brush.verticalGradient(
                    0f to Color.Transparent,
                    (startPx / size.height).coerceIn(0f, 1f) to Color.Transparent,
                    (endPx / size.height).coerceIn(0f, 1f) to Color.Black,
                    1f to Color.Black,
                ),
                blendMode = BlendMode.DstIn,
            )
        }
    }

@Composable
fun prototypeOutlinedTextFieldColors(style: DawngasmVisualStyle): TextFieldColors =
    OutlinedTextFieldDefaults.colors(
        focusedBorderColor = MaterialTheme.colorScheme.primary,
        unfocusedBorderColor = style.borderInput,
        focusedLabelColor = MaterialTheme.colorScheme.primary,
        unfocusedLabelColor = MaterialTheme.colorScheme.onSurfaceVariant,
        focusedLeadingIconColor = MaterialTheme.colorScheme.onSurfaceVariant,
        unfocusedLeadingIconColor = MaterialTheme.colorScheme.onSurfaceVariant,
        focusedTrailingIconColor = MaterialTheme.colorScheme.onSurfaceVariant,
        unfocusedTrailingIconColor = MaterialTheme.colorScheme.onSurfaceVariant,
        cursorColor = MaterialTheme.colorScheme.primary,
    )
