package dev.dawngasm.app.ui.screens

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Download
import androidx.compose.material.icons.outlined.FavoriteBorder
import androidx.compose.material.icons.outlined.History
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.dawngasm.app.model.Track
import dev.dawngasm.app.state.LibrarySubTab
import dev.dawngasm.app.ui.components.EmptyState
import dev.dawngasm.app.ui.components.PillTabs
import dev.dawngasm.app.ui.components.TrackCard
import dev.dawngasm.app.ui.components.topCenterlineFadeMask
import dev.dawngasm.app.ui.theme.Dimens
import dev.dawngasm.app.ui.theme.LocalDawngasmVisualStyle
import dev.dawngasm.app.util.Clock

@Composable
fun LibraryScreen(
    historyTracks: List<Track>,
    savedTracks: List<Track>,
    downloadedTracks: List<Track>,
    downloadedIds: Set<String>,
    downloadingIds: Set<String>,
    selectedSubTab: LibrarySubTab,
    onSubTabSelected: (LibrarySubTab) -> Unit,
    onTrackClick: (Track, List<Track>) -> Unit,
    onToggleDownload: (Track) -> Unit,
    modifier: Modifier = Modifier,
    bottomInset: Dp = 0.dp,
    onSimilarClick: ((Track) -> Unit)? = null,
    showTabs: Boolean = true,
    showSimilarAction: Boolean = false,
    currentTrackId: String? = null,
    horizontalPadding: Dp = Dimens.ScreenHorizontalPadding,
    contentTopPadding: Dp = Dimens.ScreenHorizontalPadding,
) {
    val style = LocalDawngasmVisualStyle.current
    val useFloatingTopBar = style.isPrototype && showTabs
    val isScrolledState = remember(selectedSubTab) { mutableStateOf(false) }

    val listContent: @Composable () -> Unit = {
        AnimatedContent(
            targetState = selectedSubTab,
            transitionSpec = {
                (fadeIn(tween(200)) + scaleIn(
                    initialScale = 0.97f,
                    animationSpec = spring(
                        dampingRatio = Spring.DampingRatioLowBouncy,
                        stiffness = Spring.StiffnessMediumLow,
                    ),
                )) togetherWith (fadeOut(tween(120)) + scaleOut(targetScale = 1.01f))
            },
            label = "libraryTabTransition",
            modifier = Modifier.fillMaxSize(),
        ) { targetTab ->
            val listTopPadding = if (useFloatingTopBar) 78.dp else contentTopPadding
            when (targetTab) {
                LibrarySubTab.History -> TrackList(
                    tracks = historyTracks,
                    downloadedIds = downloadedIds,
                    downloadingIds = downloadingIds,
                    emptyIcon = Icons.Outlined.History,
                    emptyTitle = "No listening history",
                    emptySubtitle = "Tracks you play will appear here.",
                    testTag = "history_track_list",
                    onTrackClick = { onTrackClick(it, historyTracks) },
                    onToggleDownload = onToggleDownload,
                    onSimilarClick = onSimilarClick,
                    showSimilarAction = showSimilarAction,
                    currentTrackId = currentTrackId,
                    useFloatingTopMask = useFloatingTopBar,
                    onScrolledChange = { scrolled ->
                        if (selectedSubTab == LibrarySubTab.History) isScrolledState.value = scrolled
                    },
                    bottomInset = bottomInset,
                    horizontalPadding = horizontalPadding,
                    contentTopPadding = listTopPadding,
                )

                LibrarySubTab.Saved -> TrackList(
                    tracks = savedTracks,
                    downloadedIds = downloadedIds,
                    downloadingIds = downloadingIds,
                    emptyIcon = Icons.Outlined.FavoriteBorder,
                    emptyTitle = "No saved tracks yet",
                    emptySubtitle = "Heart a track on Home to keep it here.",
                    testTag = "saved_track_list",
                    onTrackClick = { onTrackClick(it, savedTracks) },
                    onToggleDownload = onToggleDownload,
                    onSimilarClick = onSimilarClick,
                    showSimilarAction = showSimilarAction,
                    currentTrackId = currentTrackId,
                    useFloatingTopMask = useFloatingTopBar,
                    onScrolledChange = { scrolled ->
                        if (selectedSubTab == LibrarySubTab.Saved) isScrolledState.value = scrolled
                    },
                    bottomInset = bottomInset,
                    horizontalPadding = horizontalPadding,
                    contentTopPadding = listTopPadding,
                )

                LibrarySubTab.Downloads -> TrackList(
                    tracks = downloadedTracks,
                    downloadedIds = downloadedIds,
                    downloadingIds = downloadingIds,
                    emptyIcon = Icons.Outlined.Download,
                    emptyTitle = "No downloads yet",
                    emptySubtitle = "Tap download on any track to listen offline.",
                    testTag = "downloads_track_list",
                    onTrackClick = { onTrackClick(it, downloadedTracks) },
                    onToggleDownload = onToggleDownload,
                    onSimilarClick = onSimilarClick,
                    showSimilarAction = showSimilarAction,
                    currentTrackId = currentTrackId,
                    useFloatingTopMask = useFloatingTopBar,
                    onScrolledChange = { scrolled ->
                        if (selectedSubTab == LibrarySubTab.Downloads) isScrolledState.value = scrolled
                    },
                    bottomInset = bottomInset,
                    horizontalPadding = horizontalPadding,
                    contentTopPadding = listTopPadding,
                )
            }
        }
    }

    if (useFloatingTopBar) {
        Box(
            modifier = modifier
                .fillMaxSize()
                .testTag("library_screen"),
        ) {
            listContent()
            FloatingPillTabs(
                selectedTab = selectedSubTab,
                onTabSelected = onSubTabSelected,
                isScrolledProvider = { isScrolledState.value },
                modifier = Modifier
                    .align(Alignment.TopCenter)
                    .padding(
                        start = horizontalPadding,
                        end = horizontalPadding,
                        top = 12.dp,
                    ),
            )
        }
    } else {
        Column(
            modifier = modifier
                .fillMaxSize()
                .testTag("library_screen"),
        ) {
            if (showTabs) {
                PillTabs(
                    selectedTab = selectedSubTab,
                    onTabSelected = onSubTabSelected,
                    modifier = Modifier.padding(
                        start = horizontalPadding,
                        end = horizontalPadding,
                        top = contentTopPadding,
                    ),
                )
            }
            listContent()
        }
    }
}

@Composable
private fun TrackList(
    tracks: List<Track>,
    downloadedIds: Set<String>,
    downloadingIds: Set<String>,
    emptyIcon: androidx.compose.ui.graphics.vector.ImageVector,
    emptyTitle: String,
    emptySubtitle: String,
    testTag: String,
    onTrackClick: (Track) -> Unit,
    onToggleDownload: (Track) -> Unit,
    bottomInset: Dp = 0.dp,
    onSimilarClick: ((Track) -> Unit)? = null,
    showSimilarAction: Boolean = false,
    currentTrackId: String? = null,
    useFloatingTopMask: Boolean = false,
    onScrolledChange: (Boolean) -> Unit = {},
    horizontalPadding: Dp = Dimens.ScreenHorizontalPadding,
    contentTopPadding: Dp = Dimens.ScreenHorizontalPadding,
) {
    if (tracks.isEmpty()) {
        LaunchedEffect(Unit) {
            onScrolledChange(false)
        }
        EmptyState(
            icon = emptyIcon,
            title = emptyTitle,
            subtitle = emptySubtitle,
        )
        return
    }

    val listState = rememberLazyListState()
    val backgroundColor = MaterialTheme.colorScheme.background
    val nowSeconds = remember(tracks) { Clock.nowEpochMillis() / 1000L }
    val isScrolled by remember {
        derivedStateOf {
            listState.firstVisibleItemIndex > 0 || listState.firstVisibleItemScrollOffset > 2
        }
    }
    LaunchedEffect(isScrolled) {
        onScrolledChange(isScrolled)
    }

    LazyColumn(
        state = listState,
        modifier = Modifier
            .fillMaxSize()
            .then(
                if (useFloatingTopMask) {
                    Modifier.topCenterlineFadeMask(
                        fadeStart = 40.dp,
                        fadeEnd = 62.dp,
                        backgroundColor = backgroundColor,
                    )
                } else {
                    Modifier
                },
            )
            .testTag(testTag),
        contentPadding = PaddingValues(
            start = horizontalPadding,
            end = horizontalPadding,
            top = contentTopPadding,
            bottom = 24.dp + bottomInset,
        ),
    ) {
        itemsIndexed(
            items = tracks,
            key = { _, track -> track.id },
            contentType = { _, _ -> "track" },
        ) { index, track ->
            // groupPosition/groupGap live in HomeScreen.kt (same package).
            val position = groupPosition(index, tracks.size)
            TrackCard(
                track = track,
                isSaved = false,
                isDownloaded = track.id in downloadedIds,
                isDownloading = track.id in downloadingIds,
                onTrackClick = onTrackClick,
                onToggleSave = {},
                onToggleDownload = { onToggleDownload(track) },
                onSimilarClick = { onSimilarClick?.invoke(track) },
                cardPosition = position,
                showSaveAction = false,
                showSimilarAction = showSimilarAction,
                isPlaying = currentTrackId != null && track.id == currentTrackId,
                nowSeconds = nowSeconds,
            )
            Spacer(modifier = Modifier.height(groupGap(position)))
        }
    }
}

@Composable
private fun FloatingPillTabs(
    selectedTab: LibrarySubTab,
    onTabSelected: (LibrarySubTab) -> Unit,
    isScrolledProvider: () -> Boolean,
    modifier: Modifier = Modifier,
) {
    PillTabs(
        selectedTab = selectedTab,
        onTabSelected = onTabSelected,
        isScrolled = isScrolledProvider(),
        modifier = modifier,
    )
}
