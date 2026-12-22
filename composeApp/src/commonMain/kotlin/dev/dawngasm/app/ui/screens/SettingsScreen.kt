package dev.dawngasm.app.ui.screens

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.shrinkVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.FlowRowOverflow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.DeleteOutline
import androidx.compose.material.icons.outlined.ExpandLess
import androidx.compose.material.icons.outlined.ExpandMore
import androidx.compose.material.icons.outlined.FolderOpen
import androidx.compose.material.icons.outlined.Info
import androidx.compose.material.icons.outlined.Language
import androidx.compose.material.icons.outlined.Lock
import androidx.compose.material.icons.outlined.Palette
import androidx.compose.material.icons.outlined.Sync
import androidx.compose.material.icons.outlined.Tag
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.InputChip
import androidx.compose.material3.InputChipDefaults
import androidx.compose.material3.LocalMinimumInteractiveComponentSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TextFieldColors
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import dev.dawngasm.app.data.ImportMode
import dev.dawngasm.app.data.SyncBackendType
import dev.dawngasm.app.data.SyncConfig
import dev.dawngasm.app.data.SyncStatus
import dev.dawngasm.app.model.AppTheme
import dev.dawngasm.app.model.SearchSyntax
import dev.dawngasm.app.model.TagSuggestion
import dev.dawngasm.app.platform.SettingsPlatformActions
import dev.dawngasm.app.ui.components.prototypeOutlinedTextFieldColors
import dev.dawngasm.app.ui.theme.DarkBackground
import dev.dawngasm.app.ui.theme.DarkPrimary
import dev.dawngasm.app.ui.theme.DarkPrimaryContainer
import dev.dawngasm.app.ui.theme.Dimens
import dev.dawngasm.app.ui.theme.LocalDawngasmVisualStyle
import dev.dawngasm.app.ui.theme.SaikouBackground
import dev.dawngasm.app.ui.theme.SaikouBorderHover
import dev.dawngasm.app.ui.theme.SaikouPrimary
import dev.dawngasm.app.util.Clock
import dev.dawngasm.app.util.compactScore
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

private const val TAG_LOOKUP_DEBOUNCE_MS = 180L

private val ExpressiveSizeSpring = spring<IntSize>(
    dampingRatio = 0.6f,
    stiffness = 800f,
)

private val ExpressiveCollapseSpring = spring<IntSize>(
    dampingRatio = Spring.DampingRatioNoBouncy,
    stiffness = 900f,
)

private val ExpressiveFloatSpring = spring<Float>(
    dampingRatio = 0.6f,
    stiffness = 800f,
)

private enum class BackupTab(val label: String) {
    EXPORT("Export"),
    IMPORT("Import"),
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun SettingsScreen(
    blockedTags: List<String>,
    downloadFolderLabel: String,
    downloadTreeUri: String?,
    tagLookup: suspend (String) -> List<TagSuggestion>,
    hotaudioConnected: Boolean,
    audiochanConnected: Boolean,
    mediaSessionServiceEnabled: Boolean = true,
    inverseDesktopScroll: Boolean = false,
    autoUpdateCheckEnabled: Boolean = true,
    isCheckingUpdates: Boolean = false,
    theme: AppTheme = AppTheme.DEFAULT,
    syncStatus: SyncStatus = SyncStatus(),
    onToggleMediaSessionService: (Boolean) -> Unit = {},
    onToggleInverseDesktopScroll: (Boolean) -> Unit = {},
    onToggleAutoUpdateCheck: (Boolean) -> Unit = {},
    onCheckForUpdates: () -> Unit = {},
    onThemeChange: (AppTheme) -> Unit = {},
    onClearHotaudioClearance: () -> Unit,
    onClearAudiochanClearance: () -> Unit,
    onAddBlockedTag: (String) -> Unit,
    onRemoveBlockedTag: (String) -> Unit,
    onDownloadTreeChange: (String?) -> Unit,
    onClearDownloads: () -> Unit,
    onExportBackup: suspend (String) -> Result<String> = { Result.success("") },
    onImportBackup: suspend (String, String, ImportMode) -> Result<Unit> = { _, _, _ -> Result.success(Unit) },
    onConfigureSync: suspend (SyncBackendType, String, String, String?, String) -> Result<SyncStatus> = { _, _, _, _, _ ->
        Result.success(SyncStatus())
    },
    onUnlockSync: suspend (String) -> Result<SyncStatus> = { Result.success(SyncStatus()) },
    onSyncNow: () -> Unit = {},
    onDisableSync: () -> Unit = {},
    onNotifyMessage: (String, Boolean) -> Unit = { _, _ -> },
    platform: SettingsPlatformActions,
    appVersion: String,
    modifier: Modifier = Modifier,
    isDesktop: Boolean = false,
    wideLayout: Boolean = false,
    showTitle: Boolean = true,
    bottomInset: Dp = 0.dp,
    horizontalPadding: Dp = Dimens.ScreenHorizontalPadding,
) {
    val clearanceDetail = remember(hotaudioConnected, platform) {
        platform.hotaudioClearanceDetail()
    }
    var tagDraft by rememberSaveable { mutableStateOf("") }
    var tagSuggestions by remember { mutableStateOf(emptyList<TagSuggestion>()) }
    var tagSearching by remember { mutableStateOf(false) }
    var blockedTagsExpanded by rememberSaveable { mutableStateOf(false) }

    fun addBlockedTag(raw: String) {
        val tag = SearchSyntax.normalizeTag(raw) ?: return
        if (blockedTags.none { it.equals(tag, ignoreCase = true) }) onAddBlockedTag(tag)
        tagDraft = ""
        tagSuggestions = emptyList()
    }

    LaunchedEffect(tagDraft, blockedTags) {
        val prefix = SearchSyntax.normalizeTag(tagDraft)
        if (prefix.isNullOrEmpty()) {
            tagSuggestions = emptyList()
            tagSearching = false
            return@LaunchedEffect
        }
        tagSearching = true
        delay(TAG_LOOKUP_DEBOUNCE_MS)
        val blockedLower = blockedTags.mapTo(HashSet()) { it.lowercase() }
        val result = try {
            tagLookup(prefix)
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (_: Exception) {
            emptyList()
        }
        tagSuggestions = result
            .filter { it.tag.lowercase() !in blockedLower }
            .distinctBy { it.tag.lowercase() }
            .take(4)
        tagSearching = false
    }

    LazyColumn(
        modifier = modifier
            .fillMaxSize()
            .testTag("settings_screen"),
        contentPadding = PaddingValues(
            start = horizontalPadding,
            end = horizontalPadding,
            top = 20.dp,
            bottom = 32.dp + bottomInset,
        ),
        verticalArrangement = Arrangement.spacedBy(if (wideLayout) 16.dp else 12.dp),
    ) {
        if (showTitle) {
            item(key = "settings_title") {
                Text(
                    text = "Settings",
                    style = MaterialTheme.typography.headlineMedium,
                    color = MaterialTheme.colorScheme.onBackground,
                    modifier = Modifier
                        .padding(bottom = 2.dp)
                        .testTag("settings_title"),
                )
            }
        }

        if (wideLayout) {
            item(key = "settings_row_0") {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(16.dp),
                    verticalAlignment = Alignment.Top,
                ) {
                    AppearanceAndPlaybackSection(
                        modifier = Modifier.weight(1f),
                        selectedTheme = theme,
                        onThemeChange = onThemeChange,
                        mediaSessionEnabled = mediaSessionServiceEnabled,
                        onToggleMediaSession = onToggleMediaSessionService,
                        isDesktop = isDesktop,
                        inverseDesktopScroll = inverseDesktopScroll,
                        onToggleInverseDesktopScroll = onToggleInverseDesktopScroll,
                        wideLayout = true,
                    )
                    BlockedTagsSection(
                        modifier = Modifier.weight(1f),
                        blockedTags = blockedTags,
                        blockedTagsExpanded = blockedTagsExpanded,
                        onExpandedChange = { blockedTagsExpanded = it },
                        tagDraft = tagDraft,
                        onTagDraftChange = { tagDraft = it },
                        tagSuggestions = tagSuggestions,
                        tagSearching = tagSearching,
                        onClearDraft = {
                            tagDraft = ""
                            tagSuggestions = emptyList()
                        },
                        onAddBlockedTag = { raw -> addBlockedTag(raw) },
                        onRemoveBlockedTag = onRemoveBlockedTag,
                    )
                }
            }
            item(key = "settings_row_1") {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(16.dp),
                    verticalAlignment = Alignment.Top,
                ) {
                    DownloadsSection(
                        modifier = Modifier.weight(1f),
                        downloadFolderLabel = downloadFolderLabel,
                        downloadTreeUri = downloadTreeUri,
                        platform = platform,
                        onDownloadTreeChange = onDownloadTreeChange,
                        onClearDownloads = onClearDownloads,
                    )
                    HostClearancesSection(
                        modifier = Modifier.weight(1f),
                        hotaudioConnected = hotaudioConnected,
                        hotaudioClearanceDetail = clearanceDetail,
                        audiochanConnected = audiochanConnected,
                        platform = platform,
                        onClearHotaudioClearance = onClearHotaudioClearance,
                        onClearAudiochanClearance = onClearAudiochanClearance,
                    )
                }
            }
            item(key = "settings_row_2") {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(16.dp),
                    verticalAlignment = Alignment.Top,
                ) {
                    CrossDeviceSyncSection(
                        modifier = Modifier.weight(1f),
                        syncStatus = syncStatus,
                        onConfigureSync = onConfigureSync,
                        onUnlockSync = onUnlockSync,
                        onSyncNow = onSyncNow,
                        onDisableSync = onDisableSync,
                        onNotifyMessage = onNotifyMessage,
                    )
                    EncryptedBackupSection(
                        modifier = Modifier.weight(1f),
                        platform = platform,
                        onExportBackup = onExportBackup,
                        onImportBackup = onImportBackup,
                        onNotifyMessage = onNotifyMessage,
                    )
                }
            }
        } else {
            item(key = "settings_section_appearance") {
                AppearanceAndPlaybackSection(
                    modifier = Modifier.fillMaxWidth(),
                    selectedTheme = theme,
                    onThemeChange = onThemeChange,
                    mediaSessionEnabled = mediaSessionServiceEnabled,
                    onToggleMediaSession = onToggleMediaSessionService,
                    isDesktop = isDesktop,
                    inverseDesktopScroll = inverseDesktopScroll,
                    onToggleInverseDesktopScroll = onToggleInverseDesktopScroll,
                    wideLayout = false,
                )
            }
            item(key = "settings_section_blocked_tags") {
                BlockedTagsSection(
                    modifier = Modifier.fillMaxWidth(),
                    blockedTags = blockedTags,
                    blockedTagsExpanded = blockedTagsExpanded,
                    onExpandedChange = { blockedTagsExpanded = it },
                    tagDraft = tagDraft,
                    onTagDraftChange = { tagDraft = it },
                    tagSuggestions = tagSuggestions,
                    tagSearching = tagSearching,
                    onClearDraft = {
                        tagDraft = ""
                        tagSuggestions = emptyList()
                    },
                    onAddBlockedTag = { raw -> addBlockedTag(raw) },
                    onRemoveBlockedTag = onRemoveBlockedTag,
                )
            }
            item(key = "settings_section_downloads") {
                DownloadsSection(
                    modifier = Modifier.fillMaxWidth(),
                    downloadFolderLabel = downloadFolderLabel,
                    downloadTreeUri = downloadTreeUri,
                    platform = platform,
                    onDownloadTreeChange = onDownloadTreeChange,
                    onClearDownloads = onClearDownloads,
                )
            }
            item(key = "settings_section_clearances") {
                HostClearancesSection(
                    modifier = Modifier.fillMaxWidth(),
                    hotaudioConnected = hotaudioConnected,
                    hotaudioClearanceDetail = clearanceDetail,
                    audiochanConnected = audiochanConnected,
                    platform = platform,
                    onClearHotaudioClearance = onClearHotaudioClearance,
                    onClearAudiochanClearance = onClearAudiochanClearance,
                )
            }
            item(key = "settings_section_sync") {
                CrossDeviceSyncSection(
                    modifier = Modifier.fillMaxWidth(),
                    syncStatus = syncStatus,
                    onConfigureSync = onConfigureSync,
                    onUnlockSync = onUnlockSync,
                    onSyncNow = onSyncNow,
                    onDisableSync = onDisableSync,
                    onNotifyMessage = onNotifyMessage,
                )
            }
            item(key = "settings_section_backup") {
                EncryptedBackupSection(
                    modifier = Modifier.fillMaxWidth(),
                    platform = platform,
                    onExportBackup = onExportBackup,
                    onImportBackup = onImportBackup,
                    onNotifyMessage = onNotifyMessage,
                )
            }
        }

        item(key = "settings_about") {
            AboutSection(
                modifier = Modifier.fillMaxWidth(),
                appVersion = appVersion,
                autoUpdateCheckEnabled = autoUpdateCheckEnabled,
                isCheckingUpdates = isCheckingUpdates,
                onToggleAutoUpdateCheck = onToggleAutoUpdateCheck,
                onCheckForUpdates = onCheckForUpdates,
            )
        }
    }
}

@Composable
private fun AppearanceAndPlaybackSection(
    selectedTheme: AppTheme,
    onThemeChange: (AppTheme) -> Unit,
    mediaSessionEnabled: Boolean,
    onToggleMediaSession: (Boolean) -> Unit,
    isDesktop: Boolean,
    inverseDesktopScroll: Boolean,
    onToggleInverseDesktopScroll: (Boolean) -> Unit,
    wideLayout: Boolean,
    modifier: Modifier = Modifier,
) {
    val style = LocalDawngasmVisualStyle.current
    SectionCard(
        modifier = modifier,
        icon = Icons.Outlined.Palette,
        title = "Appearance & playback",
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                AppTheme.entries.forEach { option ->
                    val selected = option == selectedTheme
                    val borderColor = when {
                        selected -> MaterialTheme.colorScheme.primary
                        style.isPrototype -> style.borderSubtle
                        else -> MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.5f)
                    }
                    val containerColor = if (selected) {
                        MaterialTheme.colorScheme.surfaceContainerHigh
                    } else {
                        MaterialTheme.colorScheme.surfaceContainer
                    }
                    val shortDesc = when (option) {
                        AppTheme.PINK -> "Material 3"
                        AppTheme.SAIKOU -> "Charcoal & pink"
                    }
                    Surface(
                        modifier = Modifier
                            .weight(1f)
                            .clip(MaterialTheme.shapes.medium)
                            .clickable { onThemeChange(option) }
                            .testTag("theme_option_${option.id}"),
                        shape = MaterialTheme.shapes.medium,
                        color = containerColor,
                        border = BorderStroke(
                            width = if (selected) 1.5.dp else 1.dp,
                            color = borderColor,
                        ),
                    ) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 12.dp, vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            ThemeSwatch(option = option)
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = option.label,
                                    style = MaterialTheme.typography.titleSmall,
                                    color = MaterialTheme.colorScheme.onSurface,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    text = shortDesc,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                            if (selected && wideLayout) {
                                Surface(
                                    shape = CircleShape,
                                    color = MaterialTheme.colorScheme.primary,
                                    contentColor = MaterialTheme.colorScheme.onPrimary,
                                ) {
                                    Text(
                                        text = "Active",
                                        style = MaterialTheme.typography.labelSmall,
                                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp),
                                    )
                                }
                            }
                        }
                    }
                }
            }

            SectionHairline()

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f).padding(end = 12.dp)) {
                    Text(
                        text = "Media session service",
                        style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.Medium),
                        color = MaterialTheme.colorScheme.onSurface,
                    )
                    Text(
                        text = if (mediaSessionEnabled) {
                            "Enabled · Background & lock screen"
                        } else {
                            "Disabled · Foreground only"
                        },
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Switch(
                    checked = mediaSessionEnabled,
                    onCheckedChange = onToggleMediaSession,
                    modifier = Modifier.testTag("media_session_service_switch"),
                )
            }

            if (isDesktop) {
                SectionHairline()

                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(modifier = Modifier.weight(1f).padding(end = 12.dp)) {
                        Text(
                            text = "Invert scroll direction",
                            style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.Medium),
                            color = MaterialTheme.colorScheme.onSurface,
                        )
                        Text(
                            text = if (inverseDesktopScroll) {
                                "Enabled · Reversed mouse & trackpad scroll"
                            } else {
                                "Disabled · Standard scroll direction"
                            },
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    Switch(
                        checked = inverseDesktopScroll,
                        onCheckedChange = onToggleInverseDesktopScroll,
                        modifier = Modifier.testTag("inverse_desktop_scroll_switch"),
                    )
                }
            }
        }
    }
}

@Composable
private fun ThemeSwatch(option: AppTheme) {
    val (bg, primary, accent) = when (option) {
        AppTheme.PINK -> Triple(DarkBackground, DarkPrimary, DarkPrimaryContainer)
        AppTheme.SAIKOU -> Triple(SaikouBackground, SaikouPrimary, SaikouBorderHover)
    }
    Box(
        modifier = Modifier
            .size(32.dp)
            .clip(CircleShape)
            .background(bg)
            .border(1.dp, accent.copy(alpha = 0.5f), CircleShape),
        contentAlignment = Alignment.Center,
    ) {
        Row(horizontalArrangement = Arrangement.spacedBy((-4).dp)) {
            Box(
                modifier = Modifier
                    .size(12.dp)
                    .clip(CircleShape)
                    .background(primary),
            )
            Box(
                modifier = Modifier
                    .size(12.dp)
                    .clip(CircleShape)
                    .background(accent),
            )
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun BlockedTagsSection(
    blockedTags: List<String>,
    blockedTagsExpanded: Boolean,
    onExpandedChange: (Boolean) -> Unit,
    tagDraft: String,
    onTagDraftChange: (String) -> Unit,
    tagSuggestions: List<TagSuggestion>,
    tagSearching: Boolean,
    onClearDraft: () -> Unit,
    onAddBlockedTag: (String) -> Unit,
    onRemoveBlockedTag: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    SectionCard(
        modifier = modifier,
        icon = Icons.Outlined.Tag,
        title = "Blocked tags",
        subtitle = "Hidden from feed and search.",
        trailing = {
            Surface(
                shape = CircleShape,
                color = MaterialTheme.colorScheme.surfaceContainerHighest,
                contentColor = MaterialTheme.colorScheme.onSurfaceVariant,
            ) {
                Text(
                    text = blockedTags.size.toString(),
                    style = MaterialTheme.typography.labelMedium,
                    modifier = Modifier.padding(horizontal = 9.dp, vertical = 3.dp),
                )
            }
        },
    ) {
        Column {
            if (blockedTags.isEmpty()) {
                Text(
                    text = "No blocked tags",
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            } else {
                CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides Dp.Unspecified) {
                    FlowRow(
                        modifier = Modifier
                            .fillMaxWidth()
                            .animateContentSize(animationSpec = ExpressiveSizeSpring),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                        maxLines = if (blockedTagsExpanded) Int.MAX_VALUE else 4,
                        overflow = FlowRowOverflow.expandOrCollapseIndicator(
                            minRowsToShowCollapse = 4,
                            expandIndicator = {
                                AssistChip(
                                    onClick = { onExpandedChange(true) },
                                    label = { Text("Show more") },
                                    trailingIcon = {
                                        Icon(
                                            imageVector = Icons.Outlined.ExpandMore,
                                            contentDescription = "Show more blocked tags",
                                            modifier = Modifier.size(16.dp),
                                        )
                                    },
                                    modifier = Modifier
                                        .padding(end = 8.dp)
                                        .testTag("blocked_tags_expand"),
                                )
                            },
                            collapseIndicator = {
                                AssistChip(
                                    onClick = { onExpandedChange(false) },
                                    label = { Text("Show less") },
                                    trailingIcon = {
                                        Icon(
                                            imageVector = Icons.Outlined.ExpandLess,
                                            contentDescription = "Show fewer blocked tags",
                                            modifier = Modifier.size(16.dp),
                                        )
                                    },
                                    modifier = Modifier
                                        .padding(end = 8.dp)
                                        .testTag("blocked_tags_collapse"),
                                )
                            },
                        ),
                    ) {
                        blockedTags.forEach { tag ->
                            key(tag) {
                                val style = LocalDawngasmVisualStyle.current
                                val chipTrailingIcon: @Composable () -> Unit = {
                                    Icon(
                                        imageVector = Icons.Outlined.Close,
                                        contentDescription = "Remove $tag",
                                        modifier = Modifier.size(16.dp),
                                    )
                                }
                                if (style.isPrototype) {
                                    InputChip(
                                        selected = true,
                                        onClick = { onRemoveBlockedTag(tag) },
                                        colors = InputChipDefaults.inputChipColors(
                                            selectedContainerColor = MaterialTheme.colorScheme.surfaceContainerHighest,
                                            selectedLabelColor = MaterialTheme.colorScheme.onSurface,
                                            selectedTrailingIconColor = MaterialTheme.colorScheme.onSurfaceVariant,
                                        ),
                                        border = null,
                                        label = { Text(tag) },
                                        trailingIcon = chipTrailingIcon,
                                    )
                                } else {
                                    InputChip(
                                        selected = true,
                                        onClick = { onRemoveBlockedTag(tag) },
                                        label = { Text(tag) },
                                        trailingIcon = chipTrailingIcon,
                                    )
                                }
                            }
                        }
                    }
                }
            }

            Spacer(modifier = Modifier.height(10.dp))

            OutlinedTextField(
                value = tagDraft,
                onValueChange = onTagDraftChange,
                modifier = Modifier
                    .fillMaxWidth()
                    .testTag("blocked_tag_field"),
                singleLine = true,
                shape = CircleShape,
                colors = settingsOutlinedTextFieldColors(),
                placeholder = { Text("Add tag, e.g. incest") },
                trailingIcon = {
                    when {
                        tagSearching -> CircularProgressIndicator(
                            modifier = Modifier.size(18.dp),
                            strokeWidth = 2.dp,
                        )
                        tagDraft.isNotEmpty() -> IconButton(onClick = onClearDraft) {
                            Icon(
                                imageVector = Icons.Outlined.Close,
                                contentDescription = "Clear tag",
                                modifier = Modifier.size(18.dp),
                            )
                        }
                    }
                },
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(
                    onDone = { onAddBlockedTag(tagDraft) },
                ),
            )

            AnimatedVisibility(
                visible = tagSuggestions.isNotEmpty(),
                enter = fadeIn(tween(180)) + expandVertically(animationSpec = ExpressiveSizeSpring),
                exit = fadeOut(tween(120)) + shrinkVertically(animationSpec = ExpressiveCollapseSpring),
            ) {
                Surface(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(top = 10.dp),
                    shape = MaterialTheme.shapes.large,
                    color = MaterialTheme.colorScheme.surfaceContainerHighest,
                ) {
                    Column {
                        tagSuggestions.forEach { suggestion ->
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clickable { onAddBlockedTag(suggestion.tag) }
                                    .padding(horizontal = 16.dp, vertical = 12.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text(
                                    text = suggestion.tag,
                                    style = MaterialTheme.typography.bodyMedium,
                                    color = MaterialTheme.colorScheme.onSurface,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier.weight(1f),
                                )
                                Text(
                                    text = compactScore(suggestion.count),
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                                Spacer(modifier = Modifier.size(8.dp))
                                Icon(
                                    imageVector = Icons.Outlined.Add,
                                    contentDescription = "Block ${suggestion.tag}",
                                    tint = MaterialTheme.colorScheme.primary,
                                    modifier = Modifier.size(18.dp),
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun DownloadsSection(
    downloadFolderLabel: String,
    downloadTreeUri: String?,
    platform: SettingsPlatformActions,
    onDownloadTreeChange: (String?) -> Unit,
    onClearDownloads: () -> Unit,
    modifier: Modifier = Modifier,
) {
    SectionCard(
        modifier = modifier,
        icon = Icons.Outlined.FolderOpen,
        title = "Downloads",
        subtitle = "Saved with the system document picker.",
    ) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Surface(
                    color = MaterialTheme.colorScheme.surfaceContainerHighest,
                    shape = CircleShape,
                    modifier = Modifier.weight(1f),
                ) {
                    Row(
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 9.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(
                            imageVector = Icons.Outlined.FolderOpen,
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.size(18.dp),
                        )
                        Text(
                            text = downloadFolderLabel,
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurface,
                            modifier = Modifier
                                .weight(1f)
                                .padding(start = 8.dp),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
                Button(
                    onClick = { platform.chooseDownloadFolder() },
                    shape = CircleShape,
                    contentPadding = PaddingValues(horizontal = 16.dp, vertical = 8.dp),
                ) {
                    Text("Choose")
                }
            }

            if (downloadTreeUri != null || platform.canOpenDownloadFolder()) {
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    if (downloadTreeUri != null) {
                        TextButton(
                            onClick = { onDownloadTreeChange(null) },
                            shape = CircleShape,
                        ) {
                            Text("Use app storage")
                        }
                    }
                    if (platform.canOpenDownloadFolder()) {
                        TextButton(
                            onClick = { platform.openDownloadFolder() },
                            shape = CircleShape,
                        ) {
                            Text("Open folder")
                        }
                    }
                }
            }

            SectionHairline()

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f).padding(end = 12.dp)) {
                    Text(
                        text = "Downloaded entries",
                        style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.Medium),
                        color = MaterialTheme.colorScheme.onSurface,
                    )
                    Text(
                        text = "Removes library entries only",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                OutlinedButton(
                    onClick = onClearDownloads,
                    shape = CircleShape,
                    contentPadding = PaddingValues(horizontal = 14.dp, vertical = 8.dp),
                ) {
                    Icon(
                        imageVector = Icons.Outlined.DeleteOutline,
                        contentDescription = null,
                        modifier = Modifier.size(16.dp),
                    )
                    Spacer(modifier = Modifier.size(6.dp))
                    Text("Clear")
                }
            }
        }
    }
}

@Composable
private fun HostClearancesSection(
    hotaudioConnected: Boolean,
    hotaudioClearanceDetail: String?,
    audiochanConnected: Boolean,
    platform: SettingsPlatformActions,
    onClearHotaudioClearance: () -> Unit,
    onClearAudiochanClearance: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val hotaudioStatus = if (hotaudioConnected) {
        buildString {
            append("Clearance saved")
            if (!hotaudioClearanceDetail.isNullOrBlank()) {
                append(" (")
                append(hotaudioClearanceDetail)
                append(")")
            }
        }
    } else {
        "No clearance saved"
    }

    SectionCard(
        modifier = modifier,
        icon = Icons.Outlined.Language,
        title = "Host clearances",
        subtitle = "Cloudflare verification for streams & downloads.",
    ) {
        Column(
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            HostClearanceRow(
                hostName = "hotaudio",
                statusText = hotaudioStatus,
                connected = hotaudioConnected,
                onCheck = { platform.openHotaudioClearance() },
                onClear = onClearHotaudioClearance,
            )

            SectionHairline()

            HostClearanceRow(
                hostName = "audiochan",
                statusText = if (audiochanConnected) "Clearance saved" else "No clearance saved",
                connected = audiochanConnected,
                onCheck = { platform.openAudiochanClearance() },
                onClear = onClearAudiochanClearance,
            )
        }
    }
}

@Composable
private fun HostClearanceRow(
    hostName: String,
    statusText: String,
    connected: Boolean,
    onCheck: () -> Unit,
    onClear: () -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(modifier = Modifier.weight(1f).padding(end = 12.dp)) {
            Text(
                text = hostName,
                style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.Medium),
                color = MaterialTheme.colorScheme.onSurface,
            )
            Text(
                text = statusText,
                style = MaterialTheme.typography.bodySmall,
                color = if (connected) {
                    MaterialTheme.colorScheme.primary
                } else {
                    MaterialTheme.colorScheme.onSurfaceVariant
                },
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
        Row(
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            AnimatedVisibility(
                visible = connected,
                enter = fadeIn() + scaleIn(
                    initialScale = 0.85f,
                    animationSpec = ExpressiveFloatSpring,
                ),
                exit = fadeOut(),
            ) {
                TextButton(onClick = onClear, shape = CircleShape) {
                    Text("Clear")
                }
            }
            Button(
                onClick = onCheck,
                shape = CircleShape,
                contentPadding = PaddingValues(horizontal = 16.dp, vertical = 8.dp),
            ) {
                Text(if (connected) "Re-check" else "Verify")
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun CrossDeviceSyncSection(
    syncStatus: SyncStatus,
    onConfigureSync: suspend (SyncBackendType, String, String, String?, String) -> Result<SyncStatus>,
    onUnlockSync: suspend (String) -> Result<SyncStatus>,
    onSyncNow: () -> Unit,
    onDisableSync: () -> Unit,
    onNotifyMessage: (String, Boolean) -> Unit,
    modifier: Modifier = Modifier,
) {
    val scope = rememberCoroutineScope()
    @Suppress("DEPRECATION")
    val clipboard = LocalClipboardManager.current
    val config = syncStatus.config

    var selectedBackend by rememberSaveable(config.backend) {
        mutableStateOf(if (config.backend == SyncBackendType.NONE) SyncBackendType.GITHUB_GIST else config.backend)
    }
    var remoteUrl by rememberSaveable(config.remoteUrl) { mutableStateOf(config.remoteUrl) }
    var gistFilename by rememberSaveable(config.gistFilename) {
        mutableStateOf(config.gistFilename.ifBlank { SyncConfig.DEFAULT_GIST_FILENAME })
    }
    var authToken by rememberSaveable { mutableStateOf("") }
    var syncPassword by rememberSaveable { mutableStateOf("") }
    var busy by remember { mutableStateOf(false) }
    var configExpanded by rememberSaveable(syncStatus.needsUnlock, config.lastSyncError != null) {
        mutableStateOf(syncStatus.needsUnlock || config.lastSyncError != null)
    }

    val statusSummary = when {
        syncStatus.isSyncing -> "Syncing..."
        syncStatus.needsUnlock -> "Sync locked — enter password to unlock"
        config.lastSyncError != null -> "Error: ${config.lastSyncError}"
        config.enabled -> "Enabled · ${config.backend.label}"
        else -> "Off · Gist, WebDAV, or read-only link"
    }
    val statusColor = when {
        config.lastSyncError != null || syncStatus.needsUnlock -> MaterialTheme.colorScheme.error
        config.enabled -> MaterialTheme.colorScheme.primary
        else -> MaterialTheme.colorScheme.onSurfaceVariant
    }

    SectionCard(
        modifier = modifier,
        icon = Icons.Outlined.Sync,
        title = "Cross-device sync",
        subtitle = statusSummary,
        subtitleColor = statusColor,
        trailing = {
            TextButton(
                onClick = { configExpanded = !configExpanded },
                shape = CircleShape,
            ) {
                Text(
                    when {
                        configExpanded -> "Hide"
                        config.enabled -> "Configure"
                        else -> "Set up"
                    },
                )
            }
        },
    ) {
        Column {
            if (config.enabled && config.remoteUrl.isNotBlank()) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(bottom = 10.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = config.remoteUrl,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.weight(1f),
                    )
                    TextButton(
                        onClick = {
                            clipboard.setText(AnnotatedString(config.remoteUrl))
                            onNotifyMessage("Sync link copied", false)
                        },
                    ) {
                        Text("Copy link")
                    }
                }
            }

            CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides Dp.Unspecified) {
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    listOf(
                        SyncBackendType.GITHUB_GIST,
                        SyncBackendType.HTTP,
                        SyncBackendType.READ_ONLY_LINK,
                    ).forEach { backend ->
                        InputChip(
                            selected = selectedBackend == backend,
                            onClick = {
                                selectedBackend = backend
                                if (!configExpanded) configExpanded = true
                            },
                            label = { Text(backend.label) },
                        )
                    }
                }
            }

            AnimatedVisibility(
                visible = configExpanded,
                enter = fadeIn(tween(180)) + expandVertically(animationSpec = ExpressiveSizeSpring),
                exit = fadeOut(tween(120)) + shrinkVertically(animationSpec = ExpressiveCollapseSpring),
            ) {
                Column(modifier = Modifier.padding(top = 10.dp)) {
                    OutlinedTextField(
                        value = remoteUrl,
                        onValueChange = { remoteUrl = it },
                        modifier = Modifier
                            .fillMaxWidth()
                            .testTag("sync_remote_url"),
                        singleLine = true,
                        shape = CircleShape,
                        colors = settingsOutlinedTextFieldColors(),
                        placeholder = {
                            Text(
                                when (selectedBackend) {
                                    SyncBackendType.GITHUB_GIST -> "Gist URL/ID (leave blank with PAT to create private gist)"
                                    SyncBackendType.HTTP -> "https://server.example/dawngasm.txt"
                                    SyncBackendType.READ_ONLY_LINK -> "https://... or GitHub Gist/blob URL"
                                    SyncBackendType.NONE -> ""
                                },
                            )
                        },
                    )

                    AnimatedVisibility(
                        visible = selectedBackend == SyncBackendType.GITHUB_GIST,
                        enter = fadeIn(tween(180)) + expandVertically(animationSpec = ExpressiveSizeSpring),
                        exit = fadeOut(tween(120)) + shrinkVertically(animationSpec = ExpressiveCollapseSpring),
                    ) {
                        OutlinedTextField(
                            value = gistFilename,
                            onValueChange = { gistFilename = it },
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(top = 10.dp),
                            singleLine = true,
                            shape = CircleShape,
                            colors = settingsOutlinedTextFieldColors(),
                            placeholder = { Text("Gist filename (${SyncConfig.DEFAULT_GIST_FILENAME})") },
                        )
                    }

                    AnimatedVisibility(
                        visible = selectedBackend != SyncBackendType.READ_ONLY_LINK,
                        enter = fadeIn(tween(180)) + expandVertically(animationSpec = ExpressiveSizeSpring),
                        exit = fadeOut(tween(120)) + shrinkVertically(animationSpec = ExpressiveCollapseSpring),
                    ) {
                        OutlinedTextField(
                            value = authToken,
                            onValueChange = { authToken = it },
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(top = 10.dp),
                            singleLine = true,
                            shape = CircleShape,
                            colors = settingsOutlinedTextFieldColors(),
                            placeholder = {
                                Text(
                                    if (selectedBackend == SyncBackendType.GITHUB_GIST) {
                                        "GitHub PAT (gist scope)"
                                    } else {
                                        "Optional Authorization header (Bearer ...)"
                                    },
                                )
                            },
                            visualTransformation = PasswordVisualTransformation(),
                        )
                    }

                    Spacer(modifier = Modifier.height(10.dp))

                    OutlinedTextField(
                        value = syncPassword,
                        onValueChange = { syncPassword = it },
                        modifier = Modifier
                            .fillMaxWidth()
                            .testTag("sync_password"),
                        singleLine = true,
                        shape = CircleShape,
                        colors = settingsOutlinedTextFieldColors(),
                        placeholder = { Text("Encryption password") },
                        visualTransformation = PasswordVisualTransformation(),
                        keyboardOptions = KeyboardOptions(
                            keyboardType = KeyboardType.Password,
                            imeAction = ImeAction.Done,
                        ),
                    )

                    Spacer(modifier = Modifier.height(10.dp))

                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        val canConfigure = !busy &&
                            !syncStatus.isSyncing &&
                            syncPassword.isNotEmpty() &&
                            (
                                remoteUrl.isNotBlank() ||
                                    (selectedBackend == SyncBackendType.GITHUB_GIST && authToken.isNotBlank())
                                )
                        Button(
                            enabled = canConfigure,
                            onClick = {
                                scope.launch {
                                    busy = true
                                    onConfigureSync(
                                        selectedBackend,
                                        remoteUrl,
                                        syncPassword,
                                        authToken.takeIf { it.isNotBlank() },
                                        gistFilename,
                                    ).onSuccess {
                                        syncPassword = ""
                                        authToken = ""
                                        configExpanded = false
                                    }.onFailure { err ->
                                        onNotifyMessage(err.message ?: "Could not configure sync", true)
                                    }
                                    busy = false
                                }
                            },
                            shape = CircleShape,
                        ) {
                            Text(if (config.enabled) "Update & Sync" else "Enable Sync")
                        }

                        if (config.enabled) {
                            if (syncStatus.needsUnlock) {
                                OutlinedButton(
                                    enabled = !busy && syncPassword.isNotEmpty(),
                                    onClick = {
                                        scope.launch {
                                            busy = true
                                            onUnlockSync(syncPassword).onSuccess {
                                                syncPassword = ""
                                                configExpanded = false
                                            }.onFailure { err ->
                                                onNotifyMessage(err.message ?: "Unlock failed", true)
                                            }
                                            busy = false
                                        }
                                    },
                                    shape = CircleShape,
                                ) {
                                    Text("Unlock")
                                }
                            } else {
                                OutlinedButton(
                                    enabled = !busy && !syncStatus.isSyncing,
                                    onClick = onSyncNow,
                                    shape = CircleShape,
                                ) {
                                    Text("Sync now")
                                }
                            }

                            TextButton(
                                enabled = !busy && !syncStatus.isSyncing,
                                onClick = onDisableSync,
                                shape = CircleShape,
                            ) {
                                Text("Disable")
                            }
                        }
                    }
                }
            }

            AnimatedVisibility(
                visible = config.enabled && !configExpanded,
                enter = fadeIn(tween(180)) + expandVertically(animationSpec = ExpressiveSizeSpring),
                exit = fadeOut(tween(120)) + shrinkVertically(animationSpec = ExpressiveCollapseSpring),
            ) {
                FlowRow(
                    modifier = Modifier.padding(top = 10.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    if (!syncStatus.needsUnlock) {
                        OutlinedButton(
                            enabled = !busy && !syncStatus.isSyncing,
                            onClick = onSyncNow,
                            shape = CircleShape,
                        ) {
                            Text("Sync now")
                        }
                    }
                    TextButton(
                        enabled = !busy && !syncStatus.isSyncing,
                        onClick = onDisableSync,
                        shape = CircleShape,
                    ) {
                        Text("Disable")
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun EncryptedBackupSection(
    platform: SettingsPlatformActions,
    onExportBackup: suspend (String) -> Result<String>,
    onImportBackup: suspend (String, String, ImportMode) -> Result<Unit>,
    onNotifyMessage: (String, Boolean) -> Unit,
    modifier: Modifier = Modifier,
) {
    val scope = rememberCoroutineScope()
    @Suppress("DEPRECATION")
    val clipboard = LocalClipboardManager.current

    var activeTab by rememberSaveable { mutableStateOf(BackupTab.EXPORT) }
    var exportPassword by rememberSaveable { mutableStateOf("") }
    var importSource by rememberSaveable { mutableStateOf("") }
    var importPassword by rememberSaveable { mutableStateOf("") }
    var importMode by rememberSaveable { mutableStateOf(ImportMode.MERGE) }
    var working by remember { mutableStateOf(false) }
    var statusText by remember { mutableStateOf<String?>(null) }

    SectionCard(
        modifier = modifier,
        icon = Icons.Outlined.Lock,
        title = "Encrypted backup",
        subtitle = "Tracks, history, blocked tags & filters.",
        trailing = {
            BackupSegmentedToggle(
                selectedTab = activeTab,
                onSelectTab = { activeTab = it },
            )
        },
    ) {
        Column {
            AnimatedContent(
                targetState = activeTab,
                transitionSpec = {
                    (fadeIn(tween(180)) + scaleIn(
                        initialScale = 0.97f,
                        animationSpec = ExpressiveFloatSpring,
                    )) togetherWith fadeOut(tween(120)) using SizeTransform(clip = true) { initialSize, targetSize ->
                        if (targetSize.height < initialSize.height) {
                            ExpressiveCollapseSpring
                        } else {
                            ExpressiveSizeSpring
                        }
                    }
                },
                label = "backupTabTransition",
            ) { tab ->
                when (tab) {
                    BackupTab.EXPORT -> Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        OutlinedTextField(
                            value = exportPassword,
                            onValueChange = { exportPassword = it },
                            modifier = Modifier
                                .fillMaxWidth()
                                .testTag("backup_export_password"),
                            singleLine = true,
                            shape = CircleShape,
                            colors = settingsOutlinedTextFieldColors(),
                            placeholder = { Text("Backup password") },
                            visualTransformation = PasswordVisualTransformation(),
                            keyboardOptions = KeyboardOptions(
                                keyboardType = KeyboardType.Password,
                                imeAction = ImeAction.Done,
                            ),
                        )
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Button(
                                enabled = !working && exportPassword.isNotEmpty(),
                                onClick = {
                                    scope.launch {
                                        working = true
                                        statusText = null
                                        val encrypted = onExportBackup(exportPassword)
                                        encrypted.onSuccess { text ->
                                            val suggested = "dawngasm-backup-${Clock.nowEpochMillis()}.txt"
                                            platform.saveBackupFile(suggested, text) { saveResult ->
                                                saveResult.onSuccess { msg ->
                                                    statusText = msg
                                                    onNotifyMessage(msg, false)
                                                }.onFailure { err ->
                                                    val msg = err.message ?: "Failed to save backup file"
                                                    statusText = msg
                                                    onNotifyMessage(msg, true)
                                                }
                                            }
                                        }.onFailure { err ->
                                            val msg = err.message ?: "Export failed"
                                            statusText = msg
                                            onNotifyMessage(msg, true)
                                        }
                                        working = false
                                    }
                                },
                                shape = CircleShape,
                            ) {
                                Text("Save file")
                            }
                            OutlinedButton(
                                enabled = !working && exportPassword.isNotEmpty(),
                                onClick = {
                                    scope.launch {
                                        working = true
                                        statusText = null
                                        onExportBackup(exportPassword)
                                            .onSuccess { text ->
                                                clipboard.setText(AnnotatedString(text))
                                                statusText = "Encrypted backup copied to clipboard"
                                                onNotifyMessage("Encrypted backup copied", false)
                                            }
                                            .onFailure { err ->
                                                val msg = err.message ?: "Export failed"
                                                statusText = msg
                                                onNotifyMessage(msg, true)
                                            }
                                        working = false
                                    }
                                },
                                shape = CircleShape,
                            ) {
                                Text("Copy text")
                            }
                        }
                    }

                    BackupTab.IMPORT -> Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        OutlinedTextField(
                            value = importSource,
                            onValueChange = { importSource = it },
                            modifier = Modifier
                                .fillMaxWidth()
                                .testTag("backup_import_source"),
                            maxLines = 3,
                            shape = MaterialTheme.shapes.large,
                            colors = settingsOutlinedTextFieldColors(),
                            placeholder = { Text("Paste DAWNGASM-ENC-V1:... text, link, or file path") },
                        )
                        OutlinedTextField(
                            value = importPassword,
                            onValueChange = { importPassword = it },
                            modifier = Modifier
                                .fillMaxWidth()
                                .testTag("backup_import_password"),
                            singleLine = true,
                            shape = CircleShape,
                            colors = settingsOutlinedTextFieldColors(),
                            placeholder = { Text("Decryption password") },
                            visualTransformation = PasswordVisualTransformation(),
                            keyboardOptions = KeyboardOptions(
                                keyboardType = KeyboardType.Password,
                                imeAction = ImeAction.Done,
                            ),
                        )
                        Row(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides Dp.Unspecified) {
                                InputChip(
                                    selected = importMode == ImportMode.MERGE,
                                    onClick = { importMode = ImportMode.MERGE },
                                    label = { Text("Merge") },
                                )
                                InputChip(
                                    selected = importMode == ImportMode.REPLACE,
                                    onClick = { importMode = ImportMode.REPLACE },
                                    label = { Text("Replace") },
                                )
                            }
                        }
                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Button(
                                enabled = !working && importSource.isNotBlank() && importPassword.isNotEmpty(),
                                onClick = {
                                    scope.launch {
                                        working = true
                                        statusText = null
                                        onImportBackup(importSource, importPassword, importMode)
                                            .onSuccess {
                                                statusText = "Backup imported (${importMode.name.lowercase()})"
                                                importSource = ""
                                                importPassword = ""
                                            }
                                            .onFailure { err ->
                                                val msg = err.message ?: "Import failed"
                                                statusText = msg
                                                onNotifyMessage(msg, true)
                                            }
                                        working = false
                                    }
                                },
                                shape = CircleShape,
                            ) {
                                Text("Import")
                            }
                            if (platform.canPickBackupFiles()) {
                                OutlinedButton(
                                    enabled = !working,
                                    onClick = {
                                        platform.pickBackupFile { result ->
                                            result.onSuccess { content ->
                                                importSource = content
                                                statusText = "Backup file loaded — enter password to import"
                                            }.onFailure { err ->
                                                val msg = err.message ?: "Could not read file"
                                                statusText = msg
                                                onNotifyMessage(msg, true)
                                            }
                                        }
                                    },
                                    shape = CircleShape,
                                ) {
                                    Text("Choose file")
                                }
                            }
                        }
                    }
                }
            }

            AnimatedVisibility(
                visible = working,
                enter = fadeIn(tween(180)) + expandVertically(animationSpec = ExpressiveSizeSpring),
                exit = fadeOut(tween(120)) + shrinkVertically(animationSpec = ExpressiveCollapseSpring),
            ) {
                CircularProgressIndicator(
                    modifier = Modifier
                        .padding(top = 10.dp)
                        .size(18.dp),
                    strokeWidth = 2.dp,
                )
            }

            AnimatedVisibility(
                visible = statusText != null,
                enter = fadeIn(tween(180)) + expandVertically(animationSpec = ExpressiveSizeSpring),
                exit = fadeOut(tween(120)) + shrinkVertically(animationSpec = ExpressiveCollapseSpring),
            ) {
                statusText?.let { msg ->
                    Text(
                        text = msg,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(top = 10.dp),
                    )
                }
            }
        }
    }
}

@Composable
private fun BackupSegmentedToggle(
    selectedTab: BackupTab,
    onSelectTab: (BackupTab) -> Unit,
) {
    val style = LocalDawngasmVisualStyle.current
    Surface(
        shape = CircleShape,
        color = MaterialTheme.colorScheme.surfaceContainerHighest,
        border = if (style.isPrototype) BorderStroke(1.dp, style.borderSubtle) else null,
    ) {
        Row(
            modifier = Modifier.padding(3.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            BackupTab.entries.forEach { tab ->
                val selected = tab == selectedTab
                Surface(
                    shape = CircleShape,
                    color = if (selected) MaterialTheme.colorScheme.primary else Color.Transparent,
                    contentColor = if (selected) {
                        MaterialTheme.colorScheme.onPrimary
                    } else {
                        MaterialTheme.colorScheme.onSurfaceVariant
                    },
                    modifier = Modifier
                        .clip(CircleShape)
                        .clickable { onSelectTab(tab) },
                ) {
                    Text(
                        text = tab.label,
                        style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.SemiBold),
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 5.dp),
                    )
                }
            }
        }
    }
}

@Composable
private fun AboutSection(
    appVersion: String,
    autoUpdateCheckEnabled: Boolean,
    isCheckingUpdates: Boolean,
    onToggleAutoUpdateCheck: (Boolean) -> Unit,
    onCheckForUpdates: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val style = LocalDawngasmVisualStyle.current
    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = MaterialTheme.shapes.large,
        color = MaterialTheme.colorScheme.surfaceContainerLow,
        border = if (style.isPrototype) BorderStroke(1.dp, style.borderSubtle) else null,
    ) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Surface(
                    shape = CircleShape,
                    color = MaterialTheme.colorScheme.primaryContainer,
                    contentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                ) {
                    Icon(
                        imageVector = Icons.Outlined.Info,
                        contentDescription = null,
                        modifier = Modifier
                            .padding(7.dp)
                            .size(16.dp),
                    )
                }
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = "Dawngasm",
                        style = MaterialTheme.typography.titleSmall,
                        color = MaterialTheme.colorScheme.onSurface,
                    )
                    Text(
                        text = "Version $appVersion",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                OutlinedButton(
                    onClick = onCheckForUpdates,
                    enabled = !isCheckingUpdates,
                    modifier = Modifier.testTag("check_updates_button"),
                ) {
                    if (isCheckingUpdates) {
                        CircularProgressIndicator(
                            modifier = Modifier.size(14.dp),
                            strokeWidth = 2.dp,
                        )
                        Spacer(modifier = Modifier.width(8.dp))
                        Text("Checking...")
                    } else {
                        Text("Check updates")
                    }
                }
            }

            SectionHairline()

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Column(modifier = Modifier.weight(1f).padding(end = 12.dp)) {
                    Text(
                        text = "Check for updates on launch",
                        style = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.Medium),
                        color = MaterialTheme.colorScheme.onSurface,
                    )
                    Text(
                        text = if (autoUpdateCheckEnabled) {
                            "Enabled · GitHub releases"
                        } else {
                            "Disabled · Manual only"
                        },
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                Switch(
                    checked = autoUpdateCheckEnabled,
                    onCheckedChange = onToggleAutoUpdateCheck,
                    modifier = Modifier.testTag("auto_update_check_switch"),
                )
            }
        }
    }
}

@Composable
private fun settingsOutlinedTextFieldColors(): TextFieldColors {
    val style = LocalDawngasmVisualStyle.current
    return if (style.isPrototype) {
        prototypeOutlinedTextFieldColors(style)
    } else {
        OutlinedTextFieldDefaults.colors()
    }
}

@Composable
private fun SectionHairline() {
    val style = LocalDawngasmVisualStyle.current
    HorizontalDivider(
        color = if (style.isPrototype) {
            style.borderSubtle
        } else {
            MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.35f)
        },
    )
}

@Composable
private fun SectionCard(
    icon: ImageVector,
    title: String,
    subtitle: String? = null,
    subtitleColor: Color = MaterialTheme.colorScheme.onSurfaceVariant,
    trailing: (@Composable () -> Unit)? = null,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    val style = LocalDawngasmVisualStyle.current
    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = MaterialTheme.shapes.large,
        color = MaterialTheme.colorScheme.surfaceContainerLow,
        border = if (style.isPrototype) BorderStroke(1.dp, style.borderSubtle) else null,
    ) {
        Column(modifier = Modifier.padding(16.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Surface(
                    shape = CircleShape,
                    color = MaterialTheme.colorScheme.primaryContainer,
                    contentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                ) {
                    Icon(
                        imageVector = icon,
                        contentDescription = null,
                        modifier = Modifier
                            .padding(8.dp)
                            .size(18.dp),
                    )
                }
                Spacer(modifier = Modifier.size(10.dp))
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = title,
                        style = MaterialTheme.typography.titleMedium,
                        color = MaterialTheme.colorScheme.onSurface,
                    )
                    if (!subtitle.isNullOrBlank()) {
                        Text(
                            text = subtitle,
                            style = MaterialTheme.typography.bodySmall,
                            color = subtitleColor,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }
                if (trailing != null) {
                    Spacer(modifier = Modifier.size(8.dp))
                    trailing()
                }
            }
            Spacer(modifier = Modifier.height(12.dp))
            SectionHairline()
            Spacer(modifier = Modifier.height(12.dp))
            content()
        }
    }
}
