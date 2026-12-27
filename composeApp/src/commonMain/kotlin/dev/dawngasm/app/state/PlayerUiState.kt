package dev.dawngasm.app.state

import dev.dawngasm.app.model.Track

data class PlayerUiState(
    val currentTrack: Track? = null,
    val isPlaying: Boolean = false,
    val isLoading: Boolean = false,
    val error: String? = null,
    val volume: Float = 1f,
    val isMuted: Boolean = false,
)

enum class NavigationTab { Home, Library, Settings }

enum class LibrarySubTab { History, Saved, Downloads }
