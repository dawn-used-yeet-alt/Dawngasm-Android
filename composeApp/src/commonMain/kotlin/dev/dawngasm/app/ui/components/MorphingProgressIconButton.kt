// Shamelessly stolen from 
// https://github.com/brahmkshatriya/echo/blob/compose/client/src/commonMain/kotlin/ui/components/MorphingProgressIconButton.kt

package dev.dawngasm.app.ui.components

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CornerSize
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ripple
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathMeasure
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import kotlin.math.PI
import kotlin.math.cos

/** A progress-ring icon button whose outline morphs only while pressed. */
@Composable
fun MorphingProgressIconButton(
    progress: () -> Float,
    onClick: () -> Unit,
    enabled: Boolean,
    backgroundColor: Color,
    progressColor: Color,
    buttonColor: Color,
    modifier: Modifier = Modifier,
    indeterminate: Boolean = false,
    content: @Composable () -> Unit,
) {
    val interactionSource = remember { MutableInteractionSource() }
    val pressed = interactionSource.collectIsPressedAsState()
    val shapeProgress = animateFloatAsState(
        targetValue = if (pressed.value) 1f else 0f,
        animationSpec = spring(
            dampingRatio = Spring.DampingRatioMediumBouncy,
            stiffness = Spring.StiffnessMediumLow,
        ),
        label = "Progress button shape",
    )
    val clipShape = remember(shapeProgress) {
        RoundedCornerShape(
            object : CornerSize {
                override fun toPx(shapeSize: Size, density: Density): Float =
                    with(density) { (23.dp - 12.dp * shapeProgress.value.coerceIn(0f, 1f)).toPx() }
            },
        )
    }
    // Use a single periodic phase so rotation and arc length meet seamlessly
    // at the loop boundary. With a 0.30 maximum change in sweep, both ends of
    // the segment always move forwards (minimum leading-edge speed: 1 - 0.30π).
    val loadingPhase = if (indeterminate) {
        val transition = rememberInfiniteTransition(label = "Progress outline loading")
        transition.animateFloat(
            initialValue = 0f,
            targetValue = 1f,
            animationSpec = infiniteRepeatable(tween(1_800, easing = LinearEasing)),
            label = "Progress outline rotation",
        )
    } else null
    Box(
        modifier = modifier
            .size(46.dp)
            .clip(clipShape)
            .clickable(
                interactionSource = interactionSource,
                indication = ripple(),
                enabled = enabled,
                role = Role.Button,
                onClick = onClick,
            ),
        contentAlignment = Alignment.Center,
    ) {
        Spacer(Modifier.matchParentSize().drawWithCache {
            val stroke = 1.5.dp.toPx()
            val centerX = size.width / 2f
            val centerY = size.height / 2f
            val innerDiameter = 38.dp.toPx()
            val pathHalfSize = (44.dp.toPx() - stroke) / 2f
            val left = centerX - pathHalfSize
            val top = centerY - pathHalfSize
            val right = centerX + pathHalfSize
            val bottom = centerY + pathHalfSize
            val maxRadius = (right - left) / 2f
            val deltaCornerPx = 12.dp.toPx()
            val outerMaxCornerPx = 23.dp.toPx()
            val innerMaxCornerPx = 19.dp.toPx()
            val outline = Path()
            val measure = PathMeasure()
            val segment = Path()
            val wrapped = Path()
            val progressStroke = Stroke(width = stroke, cap = StrokeCap.Round)
            var lastMorph = Float.NaN

            onDrawBehind {
                val morph = shapeProgress.value.coerceIn(0f, 1f)
                if (morph != lastMorph) {
                    lastMorph = morph
                    val radius = (maxRadius - deltaCornerPx * morph).coerceIn(0f, maxRadius)
                    val diameter = radius * 2f
                    outline.reset()
                    outline.moveTo(centerX, top)
                    outline.lineTo(right - radius, top)
                    outline.arcTo(Rect(right - diameter, top, right, top + diameter), 270f, 90f, false)
                    outline.lineTo(right, bottom - radius)
                    outline.arcTo(Rect(right - diameter, bottom - diameter, right, bottom), 0f, 90f, false)
                    outline.lineTo(left + radius, bottom)
                    outline.arcTo(Rect(left, bottom - diameter, left + diameter, bottom), 90f, 90f, false)
                    outline.lineTo(left, top + radius)
                    outline.arcTo(Rect(left, top, left + diameter, top + diameter), 180f, 90f, false)
                    outline.close()
                    measure.setPath(outline, forceClosed = false)
                }

                val fraction = progress().coerceIn(0f, 1f)
                drawRoundRect(
                    color = backgroundColor,
                    cornerRadius = CornerRadius(outerMaxCornerPx - deltaCornerPx * morph),
                )

                drawRoundRect(
                    color = buttonColor,
                    topLeft = Offset(centerX - innerDiameter / 2f, centerY - innerDiameter / 2f),
                    size = Size(innerDiameter, innerDiameter),
                    cornerRadius = CornerRadius(innerMaxCornerPx - deltaCornerPx * morph),
                )

                segment.reset()
                if (indeterminate) {
                    val phase = loadingPhase?.value ?: 0f
                    val start = measure.length * phase
                    val sweepFraction = 0.08f +
                        (0.15 * (1.0 - cos(2.0 * PI * phase))).toFloat()
                    val end = start + measure.length * sweepFraction
                    measure.getSegment(start, minOf(end, measure.length), segment, startWithMoveTo = true)
                    drawPath(segment, progressColor, style = progressStroke)
                    if (end > measure.length) {
                        wrapped.reset()
                        measure.getSegment(0f, end - measure.length, wrapped, startWithMoveTo = true)
                        drawPath(wrapped, progressColor, style = progressStroke)
                    }
                } else if (fraction > 0f) {
                    measure.getSegment(0f, measure.length * fraction, segment, startWithMoveTo = true)
                    drawPath(segment, progressColor, style = progressStroke)
                }
            }
        })
        content()
    }
}
