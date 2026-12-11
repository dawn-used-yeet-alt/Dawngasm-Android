package dev.dawngasm.app.ui.components

import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.nestedscroll.NestedScrollConnection
import androidx.compose.ui.input.nestedscroll.NestedScrollSource
import androidx.compose.ui.input.nestedscroll.nestedScroll

/**
 * Whether desktop scroll inversion is active for the current composition tree.
 */
val LocalInverseDesktopScroll = staticCompositionLocalOf { false }

private object InverseDesktopScrollConnection : NestedScrollConnection {
    override fun onPreScroll(available: Offset, source: NestedScrollSource): Offset {
        return if (source == NestedScrollSource.UserInput) {
            available * 2f
        } else {
            Offset.Zero
        }
    }
}

/**
 * Inverts user-initiated scroll deltas for child scrollables when [enabled] is true.
 */
fun Modifier.inverseDesktopScroll(enabled: Boolean): Modifier =
    if (enabled) nestedScroll(InverseDesktopScrollConnection) else this
