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

val SaikouColorScheme = darkColorScheme(
    primary = SaikouPrimary,
    onPrimary = SaikouOnPrimary,
    primaryContainer = SaikouPrimaryContainer,
    onPrimaryContainer = SaikouOnPrimaryContainer,
    secondary = SaikouSecondary,
    onSecondary = SaikouOnSecondary,
    secondaryContainer = SaikouSecondaryContainer,
    onSecondaryContainer = SaikouOnSecondaryContainer,
    tertiary = SaikouTertiary,
    onTertiary = SaikouOnTertiary,
    tertiaryContainer = SaikouTertiaryContainer,
    onTertiaryContainer = SaikouOnTertiaryContainer,
    error = SaikouError,
    onError = SaikouOnError,
    errorContainer = SaikouErrorContainer,
    onErrorContainer = SaikouOnErrorContainer,
    background = SaikouBackground,
    onBackground = SaikouOnBackground,
    surface = SaikouSurface,
    onSurface = SaikouOnSurface,
    surfaceVariant = SaikouSurfaceVariant,
    onSurfaceVariant = SaikouOnSurfaceVariant,
    surfaceContainerLowest = SaikouSurfaceContainerLowest,
    surfaceContainerLow = SaikouSurfaceContainerLow,
    surfaceContainer = SaikouSurfaceContainer,
    surfaceContainerHigh = SaikouSurfaceContainerHigh,
    surfaceContainerHighest = SaikouSurfaceContainerHighest,
    outline = SaikouOutline,
    outlineVariant = SaikouOutlineVariant,
    inverseSurface = SaikouInverseSurface,
    inverseOnSurface = SaikouInverseOnSurface,
    inversePrimary = SaikouInversePrimary,
)

@Immutable
data class DawngasmVisualStyle(
    val theme: AppTheme = AppTheme.PINK,
    val isPrototype: Boolean = false,
    val borderSubtle: Color = Color.Transparent,
    val borderHover: Color = Color.Transparent,
    val borderInput: Color = Color.Transparent,
    val hoverTint: Color = Color.Transparent,
    val searchBarBackground: Color = Color.Transparent,
    val searchBarScrolledBackground: Color = Color.Transparent,
    val searchBarBorder: Color = Color.Transparent,
    val searchBarTopSheen: Color = Color.Transparent,
    val searchShortcutBackground: Color = Color.Transparent,
    val pillTabsBackground: Color = Color.Transparent,
    val pillTabsScrolledBackground: Color = Color.Transparent,
    val pillTabsBorder: Color = Color.Transparent,
    val pillTabsTopSheen: Color = Color.Transparent,
    val miniPlayerBackground: Color = Color.Transparent,
    val miniPlayerBorder: Color = Color.Transparent,
    val nextButtonBorder: Color = Color.Transparent,
    val playingCardBackground: Color = Color.Transparent,
    val playingCardBorder: Color = Color.Transparent,
    val leadTagColor: Color = Color.Unspecified,
    val tagColor: Color = Color.Unspecified,
    val authorColor: Color = Color.Unspecified,
    val scrimColor: Color = Color.Black.copy(alpha = 0.32f),
    val desktopScrimColor: Color = Color.Black.copy(alpha = 0.32f),
    val navActiveIndicatorBorder: Color = Color.Transparent,
)

private val PinkVisualStyle = DawngasmVisualStyle(
    theme = AppTheme.PINK,
    isPrototype = false,
)

private val SaikouVisualStyle = DawngasmVisualStyle(
    theme = AppTheme.SAIKOU,
    isPrototype = true,
    borderSubtle = SaikouBorderSubtle,
    borderHover = SaikouBorderHover,
    borderInput = SaikouBorderInput,
    hoverTint = SaikouHoverTint,
    searchBarBackground = SaikouSearchBarBackground,
    searchBarScrolledBackground = SaikouSearchBarScrolledBackground,
    searchBarBorder = SaikouBorderSubtle,
    searchBarTopSheen = SaikouSearchBarTopSheen,
    searchShortcutBackground = SaikouSearchShortcutBackground,
    pillTabsBackground = SaikouPillTabsBackground,
    pillTabsScrolledBackground = SaikouPillTabsScrolledBackground,
    pillTabsBorder = SaikouBorderInput,
    pillTabsTopSheen = SaikouPillTabsTopSheen,
    miniPlayerBackground = SaikouMiniPlayerBackground,
    miniPlayerBorder = SaikouBorderInput,
    nextButtonBorder = SaikouNextButtonBorder,
    playingCardBackground = SaikouPlayingCardBackground,
    playingCardBorder = SaikouPlayingCardBorder,
    leadTagColor = SaikouLeadTagColor,
    tagColor = SaikouTagColor,
    authorColor = SaikouAuthorColor,
    scrimColor = SaikouScrimColor,
    desktopScrimColor = SaikouDesktopScrimColor,
    navActiveIndicatorBorder = SaikouNavActiveIndicatorBorder,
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
        AppTheme.SAIKOU -> true
    }
    PlatformThemeEffect(effectiveDarkTheme)

    val colorScheme = when (theme) {
        AppTheme.PINK -> if (darkTheme) PinkDarkColorScheme else PinkLightColorScheme
        AppTheme.SAIKOU -> SaikouColorScheme
    }
    val visualStyle = when (theme) {
        AppTheme.PINK -> PinkVisualStyle
        AppTheme.SAIKOU -> SaikouVisualStyle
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
