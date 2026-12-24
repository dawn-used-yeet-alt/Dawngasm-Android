package dev.dawngasm.app.ui.components

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Sort
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.dawngasm.app.model.AuthorSuggestion
import dev.dawngasm.app.model.SearchRequest
import dev.dawngasm.app.model.SearchSyntax
import dev.dawngasm.app.model.TagSuggestion
import dev.dawngasm.app.ui.theme.Dimens
import dev.dawngasm.app.ui.theme.LocalDawngasmVisualStyle
import dev.dawngasm.app.util.compactScore
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

private const val MAX_SUGGESTIONS = 6
private const val LOOKUP_DEBOUNCE_MS = 180L

private enum class ActiveSearchField {
    IncludeTags,
    ExcludeTags,
    Author,
}

private data class SheetSuggestion(
    val label: String,
    val count: Long,
)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SearchSheet(
    initialQuery: String,
    initialTags: List<String>,
    initialExcludeTags: List<String>,
    defaultSort: String,
    defaultWindow: String,
    tagLookup: suspend (String) -> List<TagSuggestion>,
    authorLookup: suspend (String) -> List<AuthorSuggestion> = { emptyList() },
    initialAuthors: List<String> = emptyList(),
    initialHosts: List<String> = emptyList(),
    onDismiss: () -> Unit,
    onApply: (SearchRequest) -> Unit,
    desktopOverlay: Boolean = false,
) {
    val style = LocalDawngasmVisualStyle.current
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val scope = rememberCoroutineScope()
    val keyboard = LocalSoftwareKeyboardController.current
    var submitting by remember { mutableStateOf(false) }
    var text by rememberSaveable { mutableStateOf(initialQuery) }
    var includeCsv by rememberSaveable { mutableStateOf(initialTags.joinToString(",")) }
    var excludeCsv by rememberSaveable { mutableStateOf(initialExcludeTags.joinToString(",")) }
    var authorCsv by rememberSaveable { mutableStateOf(initialAuthors.joinToString(",")) }
    var selectedHosts by rememberSaveable { mutableStateOf(initialHosts) }

    var includeDraft by rememberSaveable { mutableStateOf("") }
    var excludeDraft by rememberSaveable { mutableStateOf("") }
    var authorDraft by rememberSaveable { mutableStateOf("") }

    var sort by rememberSaveable { mutableStateOf(defaultSort) }
    var window by rememberSaveable { mutableStateOf(defaultWindow) }

    var activeField by rememberSaveable { mutableStateOf<ActiveSearchField?>(null) }
    var suggestions by remember { mutableStateOf(emptyList<SheetSuggestion>()) }
    var searching by remember { mutableStateOf(false) }

    // Tags and authors live in the query preview; each field is only a transient input, so
    // a chosen item clears the box and leaves it ready for the next one.
    val includeTags = remember(includeCsv) { SearchSyntax.parseTagList(includeCsv) }
    val excludeTags = remember(excludeCsv) { SearchSyntax.parseTagList(excludeCsv) }
    val authors = remember(authorCsv) { SearchSyntax.parseAuthorList(authorCsv) }

    fun addTag(csv: String, raw: String): String {
        val tag = SearchSyntax.normalizeTag(raw) ?: return csv
        return (SearchSyntax.parseTagList(csv) + tag)
            .distinctBy { it.lowercase() }
            .joinToString(",")
    }

    fun addAuthor(csv: String, raw: String): String {
        val author = SearchSyntax.normalizeAuthor(raw) ?: return csv
        return (SearchSyntax.parseAuthorList(csv) + author)
            .distinctBy { it.lowercase() }
            .joinToString(",")
    }

    val activeDraft = when (activeField) {
        ActiveSearchField.ExcludeTags -> excludeDraft
        ActiveSearchField.IncludeTags -> includeDraft
        ActiveSearchField.Author -> authorDraft
        null -> ""
    }

    LaunchedEffect(activeField, activeDraft, includeTags, excludeTags, authors) {
        val field = activeField
        if (field == null) {
            suggestions = emptyList()
            searching = false
            return@LaunchedEffect
        }

        when (field) {
            ActiveSearchField.IncludeTags, ActiveSearchField.ExcludeTags -> {
                val prefix = SearchSyntax.normalizeTag(activeDraft)
                if (prefix.isNullOrEmpty()) {
                    suggestions = emptyList()
                    searching = false
                    return@LaunchedEffect
                }
                searching = true
                delay(LOOKUP_DEBOUNCE_MS)
                val activeSelected = if (field == ActiveSearchField.IncludeTags) includeTags else excludeTags
                val selectedLower = activeSelected.mapTo(HashSet()) { it.lowercase() }
                val result = try {
                    tagLookup(prefix)
                } catch (cancelled: CancellationException) {
                    throw cancelled
                } catch (_: Exception) {
                    emptyList()
                }
                suggestions = result
                    .filter { it.tag.lowercase() !in selectedLower }
                    .distinctBy { it.tag.lowercase() }
                    .take(MAX_SUGGESTIONS)
                    .map { SheetSuggestion(it.tag, it.count) }
                searching = false
            }
            ActiveSearchField.Author -> {
                val prefix = SearchSyntax.normalizeAuthor(authorDraft)
                if (prefix.isNullOrEmpty()) {
                    suggestions = emptyList()
                    searching = false
                    return@LaunchedEffect
                }
                searching = true
                delay(LOOKUP_DEBOUNCE_MS)
                val selectedLower = authors.mapTo(HashSet()) { it.lowercase() }
                val result = try {
                    authorLookup(prefix)
                } catch (cancelled: CancellationException) {
                    throw cancelled
                } catch (_: Exception) {
                    emptyList()
                }
                suggestions = result
                    .filter { it.author.lowercase() !in selectedLower }
                    .distinctBy { it.author.lowercase() }
                    .take(MAX_SUGGESTIONS)
                    .map { SheetSuggestion(it.author, it.count) }
                searching = false
            }
        }
    }

    fun selectSuggestion(item: String) {
        when (activeField) {
            ActiveSearchField.ExcludeTags -> {
                excludeCsv = addTag(excludeCsv, item)
                excludeDraft = ""
            }
            ActiveSearchField.IncludeTags -> {
                includeCsv = addTag(includeCsv, item)
                includeDraft = ""
            }
            ActiveSearchField.Author -> {
                authorCsv = addAuthor(authorCsv, item)
                authorDraft = ""
            }
            null -> {}
        }
        suggestions = emptyList()
    }

    val preview = SearchRequest(
        text = text,
        includeTags = includeTags,
        excludeTags = excludeTags,
        sort = sort,
        window = window,
        hosts = selectedHosts,
        authors = authors,
    ).summary()

    fun apply() {
        if (submitting) return
        submitting = true
        keyboard?.hide()
        val request = SearchRequest(
            text = text.trim(),
            includeTags = includeTags.distinct(),
            excludeTags = excludeTags.distinct(),
            sort = sort,
            window = window,
            hosts = selectedHosts,
            authors = authors.distinct(),
        )
        if (desktopOverlay) {
            onApply(request)
        } else {
            scope.launch {
                try {
                    sheetState.hide()
                } finally {
                    onApply(request)
                }
            }
        }
    }

    val content: @Composable () -> Unit = {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .inverseDesktopScroll(!desktopOverlay && LocalInverseDesktopScroll.current)
                .navigationBarsPadding()
                .imePadding()
                .padding(top = 16.dp, bottom = 20.dp),
        ) {
            AnimatedVisibility(
                visible = suggestions.isNotEmpty(),
                enter = expandVertically(
                    animationSpec = spring(
                        dampingRatio = 0.6f,
                        stiffness = 800f,
                    ),
                    expandFrom = Alignment.Top,
                ) + fadeIn(
                    animationSpec = tween(
                        durationMillis = 160,
                        easing = FastOutSlowInEasing,
                    ),
                ),
                exit = shrinkVertically(
                    animationSpec = spring(
                        dampingRatio = Spring.DampingRatioNoBouncy,
                        stiffness = 900f,
                    ),
                    shrinkTowards = Alignment.Top,
                ) + fadeOut(
                    animationSpec = tween(
                        durationMillis = 100,
                    ),
                ),
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .horizontalScroll(rememberScrollState())
                        .padding(horizontal = 20.dp)
                        .padding(bottom = 12.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    suggestions.forEachIndexed { index, suggestion ->
                        key(suggestion.label) {
                            ExpressiveSuggestionPill(
                                label = suggestion.label,
                                count = suggestion.count,
                                index = index,
                                onClick = { selectSuggestion(suggestion.label) },
                            )
                        }
                    }
                }
            }

            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 20.dp),
            ) {
                OutlinedTextField(
                    value = text,
                    onValueChange = { text = it },
                    modifier = Modifier
                        .fillMaxWidth()
                        .onFocusChanged {
                            if (it.isFocused) {
                                suggestions = emptyList()
                                activeField = null
                            }
                        }
                        .testTag("search_field"),
                    singleLine = true,
                    shape = CircleShape,
                    colors = if (style.isPrototype) {
                        prototypeOutlinedTextFieldColors(style)
                    } else {
                        OutlinedTextFieldDefaults.colors()
                    },
                    placeholder = { Text("Text to Search") },
                    leadingIcon = {
                        Icon(Icons.Rounded.Search, contentDescription = null)
                    },
                    trailingIcon = {
                        if (text.isNotEmpty()) {
                            IconButton(onClick = { text = "" }) {
                                Icon(Icons.Rounded.Close, contentDescription = "Clear text")
                            }
                        }
                    },
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                    keyboardActions = KeyboardActions(onSearch = { apply() }),
                )

                Spacer(modifier = Modifier.height(14.dp))

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    TagPickerField(
                        label = "Block tags",
                        supportingText = "eg m4f, m4m",
                        draft = excludeDraft,
                        onDraftChange = {
                            excludeDraft = it
                            activeField = ActiveSearchField.ExcludeTags
                        },
                        onFocus = {
                            activeField = ActiveSearchField.ExcludeTags
                        },
                        onAddTag = {
                            excludeCsv = addTag(excludeCsv, it)
                            excludeDraft = ""
                            suggestions = emptyList()
                        },
                        searching = searching && activeField == ActiveSearchField.ExcludeTags,
                        modifier = Modifier.weight(1f),
                    )
                    DropdownField(
                        label = "Sort",
                        value = SearchSyntax.sortLabel(sort),
                        icon = Icons.AutoMirrored.Rounded.Sort,
                        options = SORT_OPTIONS,
                        onSelect = { sort = it },
                        modifier = Modifier.weight(1f),
                    )
                }

                Spacer(modifier = Modifier.height(8.dp))

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    TagPickerField(
                        label = "Search tags",
                        supportingText = "eg f4m, script fill",
                        draft = includeDraft,
                        onDraftChange = {
                            includeDraft = it
                            activeField = ActiveSearchField.IncludeTags
                        },
                        onFocus = {
                            activeField = ActiveSearchField.IncludeTags
                        },
                        onAddTag = {
                            includeCsv = addTag(includeCsv, it)
                            includeDraft = ""
                            suggestions = emptyList()
                        },
                        searching = searching && activeField == ActiveSearchField.IncludeTags,
                        modifier = Modifier.weight(1f),
                    )
                    DropdownField(
                        label = "Window",
                        value = SearchSyntax.windowLabel(window),
                        icon = Icons.Rounded.Schedule,
                        options = WINDOW_OPTIONS,
                        onSelect = { window = it },
                        modifier = Modifier.weight(1f),
                    )
                }

                Spacer(modifier = Modifier.height(8.dp))

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    TagPickerField(
                        label = "Author",
                        supportingText = "eg Ivy_WildeVA",
                        draft = authorDraft,
                        onDraftChange = {
                            authorDraft = it
                            activeField = ActiveSearchField.Author
                        },
                        onFocus = {
                            activeField = ActiveSearchField.Author
                        },
                        onAddTag = {
                            val parsed = SearchSyntax.parseAuthorList(it)
                            if (parsed.isNotEmpty()) {
                                authorCsv = (authors + parsed).distinctBy { a -> a.lowercase() }.joinToString(",")
                            }
                            authorDraft = ""
                            suggestions = emptyList()
                        },
                        searching = searching && activeField == ActiveSearchField.Author,
                        modifier = Modifier.weight(1f),
                    )
                    HostDropdownField(
                        label = "Host",
                        selectedHosts = selectedHosts,
                        onHostsChange = { selectedHosts = it },
                        modifier = Modifier.weight(1f),
                    )
                }

                AnimatedVisibility(
                    visible = preview.isNotEmpty(),
                    enter = expandVertically(
                        animationSpec = spring(
                            dampingRatio = 0.6f,
                            stiffness = 800f,
                        ),
                    ) + fadeIn(tween(160)) + scaleIn(
                        initialScale = 0.96f,
                        animationSpec = spring(
                            dampingRatio = 0.6f,
                            stiffness = 800f,
                        ),
                    ),
                    exit = shrinkVertically(
                        animationSpec = spring(
                            dampingRatio = Spring.DampingRatioNoBouncy,
                            stiffness = 900f,
                        ),
                    ) + fadeOut(tween(120)) + scaleOut(targetScale = 0.96f),
                ) {
                    Surface(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(top = 14.dp),
                        shape = MaterialTheme.shapes.large,
                        color = MaterialTheme.colorScheme.surfaceContainerHigh,
                    ) {
                        Row(
                            modifier = Modifier.padding(start = 16.dp, end = 8.dp, top = 6.dp, bottom = 6.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.Search,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.primary,
                                modifier = Modifier.size(18.dp),
                            )
                            Spacer(modifier = Modifier.width(10.dp))
                            Text(
                                text = preview,
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.onSurface,
                                maxLines = 2,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.weight(1f),
                            )
                            IconButton(
                                onClick = {
                                    text = ""
                                    includeCsv = ""
                                    excludeCsv = ""
                                    authorCsv = ""
                                    selectedHosts = emptyList()
                                },
                                modifier = Modifier.size(32.dp),
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.Close,
                                    contentDescription = "Clear all filters",
                                    tint = MaterialTheme.colorScheme.onSurfaceVariant,
                                    modifier = Modifier.size(18.dp),
                                )
                            }
                        }
                    }
                }

                Spacer(modifier = Modifier.height(18.dp))

                val searchInteraction = remember { MutableInteractionSource() }
                val searchPressed by searchInteraction.collectIsPressedAsState()
                val searchButtonScale = animateFloatAsState(
                    targetValue = if (searchPressed) 0.95f else 1f,
                    animationSpec = spring(
                        dampingRatio = 0.6f,
                        stiffness = 800f,
                    ),
                    label = "searchSubmitScale",
                )

                Button(
                    onClick = { apply() },
                    enabled = !submitting,
                    interactionSource = searchInteraction,
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(54.dp)
                        .graphicsLayer {
                            val s = searchButtonScale.value
                            scaleX = s
                            scaleY = s
                        }
                        .testTag("search_submit"),
                    shape = CircleShape,
                    colors = ButtonDefaults.buttonColors(
                        containerColor = MaterialTheme.colorScheme.primary,
                    ),
                ) {
                    Icon(Icons.Rounded.Search, contentDescription = null)
                    Spacer(modifier = Modifier.width(8.dp))
                    Text("Search", style = MaterialTheme.typography.labelLarge)
                }
            }
        }
    }

    if (desktopOverlay) {
        DesktopSearchPanel(
            onDismiss = onDismiss,
            content = content,
        )
    } else {
        ModalBottomSheet(
            onDismissRequest = onDismiss,
            sheetState = sheetState,
            containerColor = MaterialTheme.colorScheme.surfaceContainerLow,
            scrimColor = if (style.isPrototype) style.scrimColor else BottomSheetDefaults.ScrimColor,
            dragHandle = null,
        ) {
            content()
        }
    }
}

/**
 * Desktop search is a floating panel rather than a bottom sheet so the result
 * list stays visible. It is anchored near the search field and sized like the
 * content column.
 */
@Composable
private fun DesktopSearchPanel(
    onDismiss: () -> Unit,
    content: @Composable () -> Unit,
) {
    val style = LocalDawngasmVisualStyle.current
    // Visibility (enter/exit scale, fade and slide) is driven by the caller so
    // the panel can animate out instead of disappearing instantly.
    BoxWithConstraints(modifier = Modifier.fillMaxSize()) {
        val availableWidth = (maxWidth - Dimens.DesktopHorizontalPadding * 2).coerceAtLeast(0.dp)
        val panelWidth = Dimens.DesktopSearchPanelWidth.coerceAtMost(availableWidth)
        val panelMaxHeight = (
            maxHeight -
                Dimens.DesktopSearchPanelTopPadding -
                Dimens.DesktopSearchPanelBottomPadding
            ).coerceAtLeast(0.dp)

        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(style.desktopScrimColor)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = onDismiss,
                ),
        )

        Surface(
            modifier = Modifier
                .padding(
                    start = Dimens.DesktopHorizontalPadding,
                    top = Dimens.DesktopSearchPanelTopPadding,
                    end = Dimens.DesktopHorizontalPadding,
                    bottom = Dimens.DesktopSearchPanelBottomPadding,
                )
                .width(panelWidth)
                .heightIn(max = panelMaxHeight)
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    onClick = {},
                ),
            shape = MaterialTheme.shapes.extraLarge,
            color = MaterialTheme.colorScheme.surfaceContainerLow,
            border = if (style.isPrototype) BorderStroke(1.dp, style.borderSubtle) else null,
            shadowElevation = 24.dp,
        ) {
            content()
        }
    }
}

@Composable
private fun ExpressiveSuggestionPill(
    label: String,
    count: Long,
    index: Int,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    var isAppeared by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        val staggerDelay = (index * 28L).coerceAtMost(140L)
        if (staggerDelay > 0L) {
            delay(staggerDelay)
        }
        isAppeared = true
    }

    val enterScale = animateFloatAsState(
        targetValue = if (isAppeared) 1f else 0.65f,
        animationSpec = spring(
            dampingRatio = 0.58f,
            stiffness = 750f,
        ),
        label = "pillEnterScale",
    )

    val enterAlpha = animateFloatAsState(
        targetValue = if (isAppeared) 1f else 0f,
        animationSpec = tween(
            durationMillis = 150,
            easing = FastOutSlowInEasing,
        ),
        label = "pillEnterAlpha",
    )

    val interactionSource = remember { MutableInteractionSource() }
    val isPressed by interactionSource.collectIsPressedAsState()
    val pressScale = animateFloatAsState(
        targetValue = if (isPressed) 0.92f else 1f,
        animationSpec = spring(
            dampingRatio = 0.6f,
            stiffness = 900f,
        ),
        label = "pillPressScale",
    )

    val style = LocalDawngasmVisualStyle.current
    val haptic = LocalHapticFeedback.current

    Surface(
        modifier = modifier
            .graphicsLayer {
                val totalScale = enterScale.value * pressScale.value
                scaleX = totalScale
                scaleY = totalScale
                alpha = enterAlpha.value
            }
            .clip(CircleShape)
            .clickable(
                interactionSource = interactionSource,
                indication = ripple(),
                role = Role.Button,
                onClick = {
                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                    onClick()
                },
            )
            .testTag("suggestion_pill_$label"),
        shape = CircleShape,
        color = MaterialTheme.colorScheme.surfaceContainerHigh,
        tonalElevation = 0.dp,
        shadowElevation = 0.dp,
        border = BorderStroke(
            width = 1.dp,
            color = if (style.isPrototype) {
                style.borderSubtle
            } else {
                MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.35f)
            },
        ),
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp),
        ) {
            Icon(
                imageVector = Icons.Rounded.Add,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.primary,
                modifier = Modifier.size(15.dp),
            )
            Text(
                text = label,
                style = MaterialTheme.typography.labelLarge,
                color = MaterialTheme.colorScheme.onSurface,
                maxLines = 1,
            )
            if (count > 0) {
                Text(
                    text = compactScore(count),
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

@Composable
private fun TagPickerField(
    label: String,
    supportingText: String,
    draft: String,
    onDraftChange: (String) -> Unit,
    onAddTag: (String) -> Unit,
    searching: Boolean,
    onFocus: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val style = LocalDawngasmVisualStyle.current
    Column(modifier = modifier) {
        OutlinedTextField(
            value = draft,
            onValueChange = onDraftChange,
            modifier = Modifier
                .fillMaxWidth()
                .onFocusChanged {
                    if (it.isFocused) onFocus()
                }
                .testTag("tag_field_$label"),
            singleLine = true,
            shape = MaterialTheme.shapes.large,
            colors = if (style.isPrototype) {
                prototypeOutlinedTextFieldColors(style)
            } else {
                OutlinedTextFieldDefaults.colors()
            },
            label = { Text(label, maxLines = 1, overflow = TextOverflow.Ellipsis) },
            trailingIcon = {
                when {
                    searching -> CircularProgressIndicator(
                        modifier = Modifier.size(16.dp),
                        strokeWidth = 2.dp,
                    )
                    draft.isNotEmpty() -> IconButton(onClick = { onDraftChange("") }) {
                        Icon(
                            imageVector = Icons.Rounded.Close,
                            contentDescription = "Clear $label",
                            modifier = Modifier.size(18.dp),
                        )
                    }
                }
            },
            supportingText = {
                Text(supportingText, maxLines = 1, overflow = TextOverflow.Ellipsis)
            },
            keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
            keyboardActions = KeyboardActions(
                onDone = {
                    if (draft.isNotBlank()) {
                        onAddTag(draft)
                    }
                },
            ),
        )
    }
}

@Composable
private fun SelectionPillMenuItem(
    title: String,
    isSelected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    groupPosition: CardGroupPosition = CardGroupPosition.Standalone,
) {
    val backgroundColor by animateColorAsState(
        targetValue = if (isSelected) {
            MaterialTheme.colorScheme.primary
        } else {
            Color.Transparent
        },
        animationSpec = spring(
            dampingRatio = Spring.DampingRatioLowBouncy,
            stiffness = Spring.StiffnessMediumLow,
        ),
        label = "pillMenuBg",
    )
    val contentColor by animateColorAsState(
        targetValue = if (isSelected) {
            MaterialTheme.colorScheme.onPrimary
        } else {
            MaterialTheme.colorScheme.onSurface
        },
        animationSpec = tween(180),
        label = "pillMenuContent",
    )

    val shape = if (isSelected) {
        ExpressiveMenuItemShapes.forPosition(groupPosition)
    } else {
        CircleShape
    }

    val (topPadding, bottomPadding) = when (groupPosition) {
        CardGroupPosition.Top -> 2.dp to 1.5.dp
        CardGroupPosition.Middle -> 1.5.dp to 1.5.dp
        CardGroupPosition.Bottom -> 1.5.dp to 2.dp
        CardGroupPosition.Standalone -> 2.dp to 2.dp
    }

    Surface(
        modifier = modifier
            .fillMaxWidth()
            .padding(horizontal = 4.dp)
            .padding(top = topPadding, bottom = bottomPadding)
            .clip(shape)
            .clickable(
                role = Role.Button,
                onClick = onClick,
            )
            .testTag("menu_item_$title"),
        shape = shape,
        color = backgroundColor,
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = title,
                style = MaterialTheme.typography.bodyLarge,
                color = contentColor,
                fontWeight = if (isSelected) FontWeight.SemiBold else FontWeight.Normal,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun DropdownField(
    label: String,
    value: String,
    icon: ImageVector,
    options: List<Pair<String, String>>,
    onSelect: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val style = LocalDawngasmVisualStyle.current
    var expanded by remember { mutableStateOf(false) }

    ExposedDropdownMenuBox(
        expanded = expanded,
        onExpandedChange = { expanded = !expanded },
        modifier = modifier,
    ) {
        OutlinedTextField(
            value = value,
            onValueChange = {},
            readOnly = true,
            singleLine = true,
            shape = MaterialTheme.shapes.large,
            colors = if (style.isPrototype) {
                prototypeOutlinedTextFieldColors(style)
            } else {
                OutlinedTextFieldDefaults.colors()
            },
            label = { Text(label, maxLines = 1, overflow = TextOverflow.Ellipsis) },
            leadingIcon = {
                Icon(
                    imageVector = icon,
                    contentDescription = null,
                    modifier = Modifier.size(20.dp),
                )
            },
            trailingIcon = {
                ExposedDropdownMenuDefaults.TrailingIcon(expanded = expanded)
            },
            modifier = Modifier
                .menuAnchor(ExposedDropdownMenuAnchorType.PrimaryNotEditable)
                .fillMaxWidth(),
        )
        ExposedDropdownMenu(
            expanded = expanded,
            onDismissRequest = { expanded = false },
            containerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
            shape = MaterialTheme.shapes.large,
            modifier = Modifier.padding(vertical = 4.dp, horizontal = 4.dp),
        ) {
            options.forEach { (key, title) ->
                val isSelected = title == value || key == value
                SelectionPillMenuItem(
                    title = title,
                    isSelected = isSelected,
                    onClick = {
                        expanded = false
                        onSelect(key)
                    },
                )
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun HostDropdownField(
    label: String,
    selectedHosts: List<String>,
    onHostsChange: (List<String>) -> Unit,
    modifier: Modifier = Modifier,
) {
    val style = LocalDawngasmVisualStyle.current
    var expanded by remember { mutableStateOf(false) }

    val allHosts = HOST_OPTIONS

    val normalizedSelected = remember(selectedHosts) {
        selectedHosts.map { it.lowercase().trim() }.filter { it.isNotEmpty() }
    }
    val isAllSelected = normalizedSelected.isEmpty() || normalizedSelected.size >= allHosts.size

    val displayValue = remember(normalizedSelected, isAllSelected) {
        formatHostFilterDisplay(normalizedSelected, allHosts)
    }

    ExposedDropdownMenuBox(
        expanded = expanded,
        onExpandedChange = { expanded = !expanded },
        modifier = modifier,
    ) {
        OutlinedTextField(
            value = displayValue,
            onValueChange = {},
            readOnly = true,
            singleLine = true,
            shape = MaterialTheme.shapes.large,
            colors = if (style.isPrototype) {
                prototypeOutlinedTextFieldColors(style)
            } else {
                OutlinedTextFieldDefaults.colors()
            },
            label = { Text(label, maxLines = 1, overflow = TextOverflow.Ellipsis) },
            leadingIcon = {
                Icon(
                    imageVector = Icons.Rounded.GraphicEq,
                    contentDescription = null,
                    modifier = Modifier.size(20.dp),
                )
            },
            trailingIcon = {
                ExposedDropdownMenuDefaults.TrailingIcon(expanded = expanded)
            },
            modifier = Modifier
                .menuAnchor(ExposedDropdownMenuAnchorType.PrimaryNotEditable)
                .fillMaxWidth()
                .testTag("host_filter_field"),
        )
        ExposedDropdownMenu(
            expanded = expanded,
            onDismissRequest = { expanded = false },
            containerColor = MaterialTheme.colorScheme.surfaceContainerHigh,
            shape = MaterialTheme.shapes.large,
            modifier = Modifier.padding(vertical = 4.dp, horizontal = 4.dp),
        ) {
            val isSelectedList = remember(isAllSelected, normalizedSelected) {
                buildList {
                    add(isAllSelected)
                    allHosts.forEach { (key, _) ->
                        add(!isAllSelected && normalizedSelected.contains(key))
                    }
                }
            }

            SelectionPillMenuItem(
                title = "All hosts",
                isSelected = isAllSelected,
                onClick = {
                    onHostsChange(emptyList())
                },
                groupPosition = computeSelectionGroupPosition(0, isSelectedList),
            )
            allHosts.forEachIndexed { hostIndex, (key, title) ->
                val itemIndex = hostIndex + 1
                val isSelected = !isAllSelected && normalizedSelected.contains(key)
                SelectionPillMenuItem(
                    title = title,
                    isSelected = isSelected,
                    onClick = {
                        val current = if (isAllSelected) emptyList() else normalizedSelected
                        val next = if (current.contains(key)) {
                            current - key
                        } else {
                            current + key
                        }
                        if (next.size >= allHosts.size || next.isEmpty()) {
                            onHostsChange(emptyList())
                        } else {
                            onHostsChange(next)
                        }
                    },
                    groupPosition = computeSelectionGroupPosition(itemIndex, isSelectedList),
                )
            }
        }
    }
}

private val SORT_OPTIONS = SearchSyntax.SORTS.map { it to SearchSyntax.sortLabel(it) }

private val WINDOW_OPTIONS = listOf(
    "day" to "Past day",
    "week" to "Past week",
    "month" to "Past month",
    "year" to "Past year",
    "all" to "All time",
    "14d" to "Last 14 days",
    "30d" to "Last 30 days",
    "90d" to "Last 90 days",
)

val HOST_OPTIONS = listOf(
    "soundgasm" to "Soundgasm",
    "whyp" to "Whyp",
    "audiochan" to "Audiochan",
    "hotaudio" to "Hotaudio",
)

fun formatHostFilterDisplay(
    selectedHosts: List<String>,
    allHosts: List<Pair<String, String>> = HOST_OPTIONS,
): String {
    val normalized = selectedHosts.map { it.lowercase().trim() }.filter { it.isNotEmpty() }
    val isAllSelected = normalized.isEmpty() || normalized.size >= allHosts.size
    return when {
        isAllSelected -> "All hosts"
        normalized.size == 1 -> allHosts.firstOrNull { it.first == normalized[0] }?.second ?: normalized[0]
        else -> "${normalized.size} hosts"
    }
}
