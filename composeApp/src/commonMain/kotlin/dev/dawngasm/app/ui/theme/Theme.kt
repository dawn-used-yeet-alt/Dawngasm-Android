package dev.dawngasm.app.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import dev.dawngasm.app.model.AppTheme

/**
 * Dynamic color is disabled to keep the app's pink identity. Android keeps the
 * same behaviour as before the KMP migration.
 */
val PinkLightColorScheme = lightColorScheme(
    primary = LightPrimary,
    onPrimary = LightOnPrimary,
    primaryContainer = LightPrimaryContainer,
    onPrimaryContainer = LightOnPrimaryContainer,
    secondary = LightSecondary,
    onSecondary = LightOnSecondary,
    secondaryContainer = LightSecondaryContainer,
    onSecondaryContainer = LightOnSecondaryContainer,
    tertiary = LightTertiary,
    onTertiary = LightOnTertiary,
    tertiaryContainer = LightTertiaryContainer,
    onTertiaryContainer = LightOnTertiaryContainer,
    error = LightError,
    onError = LightOnError,
    errorContainer = LightErrorContainer,
    onErrorContainer = LightOnErrorContainer,
    background = LightBackground,
    onBackground = LightOnBackground,
    surface = LightSurface,
    onSurface = LightOnSurface,
    surfaceVariant = LightSurfaceVariant,
    onSurfaceVariant = LightOnSurfaceVariant,
    surfaceContainerLowest = LightSurfaceContainerLowest,
    surfaceContainerLow = LightSurfaceContainerLow,
    surfaceContainer = LightSurfaceContainer,
    surfaceContainerHigh = LightSurfaceContainerHigh,
    surfaceContainerHighest = LightSurfaceContainerHighest,
    outline = LightOutline,
    outlineVariant = LightOutlineVariant,
    inverseSurface = LightInverseSurface,
    inverseOnSurface = LightInverseOnSurface,
    inversePrimary = LightInversePrimary,
)

val PinkDarkColorScheme = darkColorScheme(
    primary = DarkPrimary,
    onPrimary = DarkOnPrimary,
    primaryContainer = DarkPrimaryContainer,
    onPrimaryContainer = DarkOnPrimaryContainer,
    secondary = DarkSecondary,
    onSecondary = DarkOnSecondary,
    secondaryContainer = DarkSecondaryContainer,
    onSecondaryContainer = DarkOnSecondaryContainer,
    tertiary = DarkTertiary,
    onTertiary = DarkOnTertiary,
    tertiaryContainer = DarkTertiaryContainer,
    onTertiaryContainer = DarkOnTertiaryContainer,
    error = DarkError,
    onError = DarkOnError,
    errorContainer = DarkErrorContainer,
    onErrorContainer = DarkOnErrorContainer,
    background = DarkBackground,
    onBackground = DarkOnBackground,
    surface = DarkSurface,
    onSurface = DarkOnSurface,
    surfaceVariant = DarkSurfaceVariant,
    onSurfaceVariant = DarkOnSurfaceVariant,
    surfaceContainerLowest = DarkSurfaceContainerLowest,
    surfaceContainerLow = DarkSurfaceContainerLow,
    surfaceContainer = DarkSurfaceContainer,
    surfaceContainerHigh = DarkSurfaceContainerHigh,
    surfaceContainerHighest = DarkSurfaceContainerHighest,
    outline = DarkOutline,
    outlineVariant = DarkOutlineVariant,
    inverseSurface = DarkInverseSurface,
    inverseOnSurface = DarkInverseOnSurface,
    inversePrimary = DarkInversePrimary,
)

val MidnightRoseColorScheme = darkColorScheme(
    primary = MidnightRosePrimary,
    onPrimary = MidnightRoseOnPrimary,
    primaryContainer = MidnightRosePrimaryContainer,
    onPrimaryContainer = MidnightRoseOnPrimaryContainer,
    secondary = MidnightRoseSecondary,
    onSecondary = MidnightRoseOnSecondary,
    secondaryContainer = MidnightRoseSecondaryContainer,
    onSecondaryContainer = MidnightRoseOnSecondaryContainer,
    tertiary = MidnightRoseTertiary,
    onTertiary = MidnightRoseOnTertiary,
    tertiaryContainer = MidnightRoseTertiaryContainer,
    onTertiaryContainer = MidnightRoseOnTertiaryContainer,
    error = MidnightRoseError,
    onError = MidnightRoseOnError,
    errorContainer = MidnightRoseErrorContainer,
    onErrorContainer = MidnightRoseOnErrorContainer,
    background = MidnightRoseBackground,
    onBackground = MidnightRoseOnBackground,
    surface = MidnightRoseSurface,
    onSurface = MidnightRoseOnSurface,
    surfaceVariant = MidnightRoseSurfaceVariant,
    onSurfaceVariant = MidnightRoseOnSurfaceVariant,
    surfaceContainerLowest = MidnightRoseSurfaceContainerLowest,
    surfaceContainerLow = MidnightRoseSurfaceContainerLow,
    surfaceContainer = MidnightRoseSurfaceContainer,
    surfaceContainerHigh = MidnightRoseSurfaceContainerHigh,
    surfaceContainerHighest = MidnightRoseSurfaceContainerHighest,
    outline = MidnightRoseOutline,
    outlineVariant = MidnightRoseOutlineVariant,
    inverseSurface = MidnightRoseInverseSurface,
    inverseOnSurface = MidnightRoseInverseOnSurface,
    inversePrimary = MidnightRoseInversePrimary,
)

@Immutable
data class DawngasmVisualStyle(
    val theme: AppTheme = AppTheme.PINK,
    val isPrototype: Boolean = false,
    val borderSubtle: Color = Color.Transparent,
    val borderHover: Color = Color.Transparent,
    val borderInput: Color = Color.Transparent,
    val hoverTint: Color = Color.Transparent,
    val floatingGlassBackground: Color = Color.Transparent,
    val floatingGlassScrolledBackground: Color = Color.Transparent,
    val floatingGlassBorder: Color = Color.Transparent,
    val floatingGlassScrolledBorder: Color = Color.Transparent,
    val floatingGlassTopSheen: Color = Color.Transparent,
    val miniPlayerBackground: Color = Color.Transparent,
    val nextButtonBorder: Color = Color.Transparent,
    val playingCardBackground: Color = Color.Transparent,
    val playingCardBorder: Color = Color.Transparent,
    val leadTagColor: Color = Color.Unspecified,
    val tagColor: Color = Color.Unspecified,
    val authorColor: Color = Color.Unspecified,
    val scrimColor: Color = Color.Black.copy(alpha = 0.32f),
    val navActiveIndicatorBorder: Color = Color.Transparent,
)

private val PinkVisualStyle = DawngasmVisualStyle(
    theme = AppTheme.PINK,
    isPrototype = false,
)

private val MidnightRoseVisualStyle = DawngasmVisualStyle(
    theme = AppTheme.MIDNIGHT_ROSE,
    isPrototype = true,
    borderSubtle = MidnightRoseBorderSubtle,
    borderHover = MidnightRoseBorderHover,
    borderInput = MidnightRoseBorderInput,
    hoverTint = MidnightRoseHoverTint,
    floatingGlassBackground = MidnightRoseFloatingGlassBackground,
    floatingGlassScrolledBackground = MidnightRoseFloatingGlassScrolledBackground,
    floatingGlassBorder = MidnightRoseFloatingGlassBorder,
    floatingGlassScrolledBorder = MidnightRoseFloatingGlassScrolledBorder,
    floatingGlassTopSheen = MidnightRoseFloatingGlassTopSheen,
    miniPlayerBackground = MidnightRoseMiniPlayerBackground,
    nextButtonBorder = MidnightRoseNextButtonBorder,
    playingCardBackground = MidnightRosePlayingCardBackground,
    playingCardBorder = MidnightRosePlayingCardBorder,
    leadTagColor = MidnightRoseLeadTagColor,
    tagColor = MidnightRoseTagColor,
    authorColor = MidnightRoseAuthorColor,
    scrimColor = MidnightRoseScrimColor,
    navActiveIndicatorBorder = MidnightRoseNavActiveIndicatorBorder,
)

val LocalDawngasmVisualStyle = staticCompositionLocalOf { PinkVisualStyle }

@Composable
fun DawngasmTheme(
    theme: AppTheme = AppTheme.DEFAULT,
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit,
) {
    val effectiveDarkTheme = when (theme) {
        AppTheme.PINK -> darkTheme
        AppTheme.MIDNIGHT_ROSE -> true
    }
    PlatformThemeEffect(effectiveDarkTheme)

    val colorScheme = when (theme) {
        AppTheme.PINK -> if (darkTheme) PinkDarkColorScheme else PinkLightColorScheme
        AppTheme.MIDNIGHT_ROSE -> MidnightRoseColorScheme
    }
    val visualStyle = when (theme) {
        AppTheme.PINK -> PinkVisualStyle
        AppTheme.MIDNIGHT_ROSE -> MidnightRoseVisualStyle
    }

    CompositionLocalProvider(LocalDawngasmVisualStyle provides visualStyle) {
        MaterialTheme(
            colorScheme = colorScheme,
            typography = DawngasmTypography,
            shapes = DawngasmShapes,
            content = content,
        )
    }
}

/** Platform hook for system bar / status bar appearance. */
@Composable
expect fun PlatformThemeEffect(darkTheme: Boolean)
