package dev.dawngasm.app.ui.screens

import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.CloudOff
import androidx.compose.material.icons.outlined.SearchOff
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.dawngasm.app.model.Track
import dev.dawngasm.app.ui.components.CardGroupPosition
import dev.dawngasm.app.ui.components.EmptyState
import dev.dawngasm.app.ui.components.SearchRow
import dev.dawngasm.app.ui.components.TrackCard
import dev.dawngasm.app.ui.components.TrackSkeleton
import dev.dawngasm.app.ui.components.topCenterlineFadeMask
import dev.dawngasm.app.ui.theme.Dimens
import dev.dawngasm.app.ui.theme.LocalDawngasmVisualStyle
import dev.dawngasm.app.util.Clock

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun HomeScreen(
    tracks: List<Track>,
    savedIds: Set<String>,
    downloadedIds: Set<String>,
    downloadingIds: Set<String>,
    query: String,
    isLoading: Boolean,
    isRefreshing: Boolean,
    error: String?,
    hasMore: Boolean,
    onOpenSearch: () -> Unit,
    onClearSearch: () -> Unit,
    onRefresh: () -> Unit,
    onLoadMore: () -> Unit,
    onTrackClick: (Track) -> Unit,
    onToggleSave: (Track) -> Unit,
    onToggleDownload: (Track) -> Unit,
    modifier: Modifier = Modifier,
    bottomInset: Dp = 0.dp,
    isSimilarMode: Boolean = false,
    pendingScrollRestore: Pair<Int, Int>? = null,
    onScrollRestored: () -> Unit = {},
    onSimilarClick: (Track, Int, Int) -> Unit = { _, _, _ -> },
    showSearchRow: Boolean = true,
    showSimilarAction: Boolean = false,
    pullToRefreshEnabled: Boolean = true,
    currentTrackId: String? = null,
    horizontalPadding: Dp = Dimens.ScreenHorizontalPadding,
    contentTopPadding: Dp = 8.dp,
) {
    val style = LocalDawngasmVisualStyle.current
    val listState = rememberLazyListState()
    val useFloatingTopBar = style.isPrototype && showSearchRow
    val backgroundColor = MaterialTheme.colorScheme.background
    val nowSeconds = remember(tracks) { Clock.nowEpochMillis() / 1000L }

    LaunchedEffect(pendingScrollRestore, tracks.size) {
        val restore = pendingScrollRestore
        if (restore != null && (tracks.isNotEmpty() || restore.first == 0)) {
            listState.scrollToItem(restore.first, restore.second)
            onScrollRestored()
        }
    }

    // A pull gesture only makes sense on touch screens. On desktop the
    // nested-scroll indicator can get stuck at the top of the feed, so the
    // list is rendered without the pull-to-refresh container there.
    val feedContent: @Composable () -> Unit = {
        val showSkeletons = isLoading && tracks.isEmpty()
        val skeletonAlpha = if (showSkeletons) {
            val shimmer = rememberInfiniteTransition(label = "skeletonShimmer")
            shimmer.animateFloat(
                initialValue = 0.16f,
                targetValue = 0.42f,
                animationSpec = infiniteRepeatable(
                    animation = tween(900),
                    repeatMode = RepeatMode.Reverse,
                ),
                label = "skeletonAlpha",
            )
        } else {
            null
        }
        LazyColumn(
            state = listState,
            modifier = Modifier
                .fillMaxSize()
                .then(
                    if (useFloatingTopBar) {
                        Modifier.topCenterlineFadeMask(
                            fadeStart = 38.dp,
                            fadeEnd = 58.dp,
                            backgroundColor = backgroundColor,
                        )
                    } else {
                        Modifier
                    },
                )
                .testTag("home_track_list"),
            contentPadding = PaddingValues(
                start = horizontalPadding,
                end = horizontalPadding,
                top = if (useFloatingTopBar) 72.dp else contentTopPadding,
                bottom = 24.dp + bottomInset,
            ),
        ) {
            if (error != null && tracks.isNotEmpty()) {
                item(key = "error_banner", contentType = "error_banner") {
                    ErrorBanner(
                        message = error,
                        onRetry = onRefresh,
                        modifier = Modifier.padding(bottom = 10.dp),
                    )
                }
            }

            if (showSkeletons) {
                val alphaProvider: () -> Float = { skeletonAlpha?.value ?: 0.28f }
                items(8, contentType = { "skeleton" }) { index ->
                    val position = groupPosition(index, 8)
                    TrackSkeleton(
                        cardPosition = position,
                        shimmerAlpha = alphaProvider,
                    )
                    Spacer(modifier = Modifier.height(groupGap(position)))
                }
            } else if (tracks.isEmpty() && error != null) {
                item(key = "error_empty", contentType = "empty") {
                    EmptyState(
                        icon = Icons.Outlined.CloudOff,
                        title = "Could not load the feed",
                        subtitle = error,
                    )
                }
                item(key = "retry", contentType = "retry") {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(bottom = 24.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Button(onClick = onRefresh) {
                            Text("Retry")
                        }
                    }
                }
            } else if (tracks.isEmpty()) {
                item(key = "empty", contentType = "empty") {
                    EmptyState(
                        icon = Icons.Outlined.SearchOff,
                        title = if (isSimilarMode) "No similar posts" else "Nothing here yet",
                        subtitle = if (isSimilarMode) {
                            "No semantically similar posts were found for this track."
                        } else {
                            "Pull to refresh, widen the time window, or try another search."
                        },
                    )
                }
            } else {
                itemsIndexed(
                    items = tracks,
                    key = { _, track -> track.id },
                    contentType = { _, _ -> "track" },
                ) { index, track ->
                    val position = groupPosition(index, tracks.size)
                    TrackCard(
                        track = track,
                        isSaved = track.id in savedIds,
                        isDownloaded = track.id in downloadedIds,
                        isDownloading = track.id in downloadingIds,
                        onTrackClick = onTrackClick,
                        onToggleSave = { onToggleSave(track) },
                        onToggleDownload = { onToggleDownload(track) },
                        onSimilarClick = {
                            onSimilarClick(
                                track,
                                listState.firstVisibleItemIndex,
                                listState.firstVisibleItemScrollOffset,
                            )
                        },
                        cardPosition = position,
                        showSaveAction = true,
                        showSimilarAction = showSimilarAction,
                        isPlaying = currentTrackId != null && track.id == currentTrackId,
                        nowSeconds = nowSeconds,
                    )
                    Spacer(modifier = Modifier.height(groupGap(position)))
                }

                if (hasMore) {
                    item(key = "load_more", contentType = "load_more") {
                        LaunchedEffect(tracks.size, hasMore) {
                            onLoadMore()
                        }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(vertical = 14.dp),
                            horizontalArrangement = Arrangement.Center,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            CircularProgressIndicator(
                                modifier = Modifier.size(22.dp),
                                strokeWidth = 2.5.dp,
                            )
                        }
                    }
                }
            }
        }
    }

    if (useFloatingTopBar) {
        Box(
            modifier = modifier
                .fillMaxSize()
                .testTag("home_screen"),
        ) {
            if (pullToRefreshEnabled) {
                PullToRefreshBox(
                    isRefreshing = isRefreshing,
                    onRefresh = onRefresh,
                    modifier = Modifier.fillMaxSize(),
                ) {
                    feedContent()
                }
            } else {
                feedContent()
            }

            FloatingHomeSearchRow(
                listState = listState,
                query = query,
                onOpenSearch = onOpenSearch,
                onClearSearch = onClearSearch,
                modifier = Modifier
                    .align(Alignment.TopCenter)
                    .padding(
                        start = horizontalPadding,
                        end = horizontalPadding,
                        top = Dimens.SearchRowTopPadding,
                    ),
            )
        }
    } else {
        Column(
            modifier = modifier
                .fillMaxSize()
                .testTag("home_screen"),
        ) {
            if (showSearchRow) {
                SearchRow(
                    query = query,
                    onClick = onOpenSearch,
                    onClear = onClearSearch,
                    modifier = Modifier.padding(
                        start = horizontalPadding,
                        end = horizontalPadding,
                        top = Dimens.SearchRowTopPadding,
                    ),
                )
            }

            if (pullToRefreshEnabled) {
                PullToRefreshBox(
                    isRefreshing = isRefreshing,
                    onRefresh = onRefresh,
                    modifier = Modifier.fillMaxSize(),
                ) {
                    feedContent()
                }
            } else {
                feedContent()
            }
        }
    }
}

@Composable
private fun FloatingHomeSearchRow(
    listState: LazyListState,
    query: String,
    onOpenSearch: () -> Unit,
    onClearSearch: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val isScrolled by remember(listState) {
        derivedStateOf {
            listState.firstVisibleItemIndex > 0 || listState.firstVisibleItemScrollOffset > 2
        }
    }
    SearchRow(
        query = query,
        onClick = onOpenSearch,
        onClear = onClearSearch,
        isScrolled = isScrolled,
        modifier = modifier,
    )
}

@Composable
private fun ErrorBanner(
    message: String,
    onRetry: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = MaterialTheme.shapes.large,
        color = MaterialTheme.colorScheme.errorContainer,
        contentColor = MaterialTheme.colorScheme.onErrorContainer,
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 18.dp, vertical = 14.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(
                imageVector = Icons.Outlined.CloudOff,
                contentDescription = null,
                modifier = Modifier.size(22.dp),
            )
            Text(
                text = message,
                style = MaterialTheme.typography.bodyMedium,
                modifier = Modifier
                    .weight(1f)
                    .padding(horizontal = 12.dp),
                textAlign = TextAlign.Start,
                maxLines = 2,
            )
            Button(onClick = onRetry) {
                Text("Retry")
            }
        }
    }
}

/** One continuous group: first = Top, last = Bottom, everything between = Middle. */
internal fun groupPosition(index: Int, total: Int): CardGroupPosition = when {
    total <= 1 -> CardGroupPosition.Standalone
    index == 0 -> CardGroupPosition.Top
    index == total - 1 -> CardGroupPosition.Bottom
    else -> CardGroupPosition.Middle
}

/** Small gap inside the group, larger gap after the group ends. */
internal fun groupGap(position: CardGroupPosition): Dp =
    if (position == CardGroupPosition.Bottom || position == CardGroupPosition.Standalone) {
        Dimens.CardGroupGap
    } else {
        Dimens.CardConnectedGap
    }
