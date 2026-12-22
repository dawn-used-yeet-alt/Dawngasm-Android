package dev.dawngasm.app.ui.components

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.Download
import androidx.compose.material.icons.outlined.DownloadDone
import androidx.compose.material3.Button
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import dev.dawngasm.app.data.AppUpdater
import dev.dawngasm.app.data.UpdateDownloadState
import dev.dawngasm.app.data.UpdateInfo
import dev.dawngasm.app.ui.theme.LocalDawngasmVisualStyle

@Composable
fun UpdateDialogOverlay(
    update: UpdateInfo?,
    downloadState: UpdateDownloadState,
    onUpdate: () -> Unit,
    onDismiss: (suppressForRelease: Boolean) -> Unit,
    modifier: Modifier = Modifier,
) {
    val style = LocalDawngasmVisualStyle.current
    val isBusy = downloadState is UpdateDownloadState.Downloading ||
        downloadState is UpdateDownloadState.Installing

    AnimatedVisibility(
        visible = update != null,
        enter = fadeIn(tween(180)) + scaleIn(
            initialScale = 0.92f,
            animationSpec = spring(
                dampingRatio = 0.65f,
                stiffness = 520f,
            ),
        ),
        exit = fadeOut(tween(140)) + scaleOut(
            targetScale = 0.94f,
            animationSpec = spring(
                dampingRatio = Spring.DampingRatioNoBouncy,
                stiffness = 700f,
            ),
        ),
        modifier = modifier,
    ) {
        val currentUpdate = update ?: return@AnimatedVisibility
        val packageMeta = remember(currentUpdate) {
            val sizeLabel = AppUpdater.formatByteSize(currentUpdate.assetSizeBytes)
            buildString {
                if (!currentUpdate.assetName.isNullOrBlank()) {
                    append(currentUpdate.assetName)
                    if (sizeLabel.isNotEmpty()) append(" · $sizeLabel")
                } else if (currentUpdate.targetLabel.isNotBlank()) {
                    append(currentUpdate.targetLabel)
                }
            }
        }
        val formattedChangelog = remember(currentUpdate) {
            formatChangelogText(currentUpdate.changelog)
        }

        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.scrim.copy(alpha = 0.56f))
                .clickable(
                    interactionSource = remember { MutableInteractionSource() },
                    indication = null,
                    enabled = !isBusy,
                    onClick = { onDismiss(false) },
                )
                .padding(horizontal = 20.dp, vertical = 24.dp),
            contentAlignment = Alignment.Center,
        ) {
            Surface(
                modifier = Modifier
                    .widthIn(max = 480.dp)
                    .fillMaxWidth()
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = {},
                    )
                    .animateContentSize(
                        animationSpec = spring<IntSize>(
                            dampingRatio = 0.72f,
                            stiffness = 700f,
                        ),
                    )
                    .inverseDesktopScroll(LocalInverseDesktopScroll.current)
                    .testTag("update_dialog"),
                shape = MaterialTheme.shapes.extraLarge,
                color = MaterialTheme.colorScheme.surfaceContainerLow,
                tonalElevation = 6.dp,
                border = if (style.isPrototype) BorderStroke(1.dp, style.borderSubtle) else null,
            ) {
                Column(modifier = Modifier.padding(20.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Surface(
                            shape = CircleShape,
                            color = MaterialTheme.colorScheme.primaryContainer,
                            contentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                        ) {
                            Icon(
                                imageVector = if (downloadState is UpdateDownloadState.Completed) {
                                    Icons.Outlined.DownloadDone
                                } else {
                                    Icons.Outlined.Download
                                },
                                contentDescription = null,
                                modifier = Modifier
                                    .padding(9.dp)
                                    .size(20.dp),
                            )
                        }
                        Column(modifier = Modifier.weight(1f)) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                Text(
                                    text = "Update available",
                                    style = MaterialTheme.typography.titleMedium,
                                    color = MaterialTheme.colorScheme.onSurface,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Surface(
                                    shape = CircleShape,
                                    color = MaterialTheme.colorScheme.primary.copy(alpha = 0.16f),
                                    contentColor = MaterialTheme.colorScheme.primary,
                                ) {
                                    Text(
                                        text = "v${currentUpdate.version}",
                                        style = MaterialTheme.typography.labelSmall,
                                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp),
                                    )
                                }
                            }
                            if (packageMeta.isNotBlank()) {
                                Text(
                                    text = packageMeta,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                        }
                        IconButton(
                            onClick = { onDismiss(false) },
                            modifier = Modifier.testTag("update_close_button"),
                        ) {
                            Icon(
                                imageVector = Icons.Outlined.Close,
                                contentDescription = "Close",
                                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }

                    Spacer(modifier = Modifier.height(14.dp))

                    Surface(
                        modifier = Modifier.fillMaxWidth(),
                        shape = MaterialTheme.shapes.large,
                        color = MaterialTheme.colorScheme.surfaceContainer,
                        border = if (style.isPrototype) BorderStroke(1.dp, style.borderSubtle) else null,
                    ) {
                        Column(
                            modifier = Modifier
                                .heightIn(min = 84.dp, max = 250.dp)
                                .verticalScroll(rememberScrollState())
                                .padding(14.dp),
                            verticalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            Text(
                                text = currentUpdate.title,
                                style = MaterialTheme.typography.labelLarge,
                                color = MaterialTheme.colorScheme.onSurface,
                            )
                            Text(
                                text = formattedChangelog,
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }

                    when (downloadState) {
                        UpdateDownloadState.Idle -> Unit
                        is UpdateDownloadState.Downloading -> {
                            Spacer(modifier = Modifier.height(12.dp))
                            val totalBytes = downloadState.totalBytes
                            val targetProgress = if (totalBytes != null && totalBytes > 0L) {
                                (downloadState.bytesRead.toFloat() / totalBytes.toFloat()).coerceIn(0f, 1f)
                            } else {
                                null
                            }
                            if (targetProgress != null) {
                                val animatedProgress = animateFloatAsState(
                                    targetValue = targetProgress,
                                    animationSpec = spring(stiffness = 500f),
                                    label = "updateDownloadProgress",
                                )
                                LinearProgressIndicator(
                                    progress = { animatedProgress.value },
                                    modifier = Modifier.fillMaxWidth(),
                                )
                            } else {
                                LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
                            }
                            Spacer(modifier = Modifier.height(6.dp))
                            val readText = AppUpdater.formatByteSize(downloadState.bytesRead).ifBlank { "0 KB" }
                            val totalText = totalBytes?.let { AppUpdater.formatByteSize(it) }
                            val progressLabel = if (!totalText.isNullOrBlank()) {
                                "Downloading update... $readText / $totalText"
                            } else {
                                "Downloading update... $readText"
                            }
                            Text(
                                text = progressLabel,
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }

                        UpdateDownloadState.Installing -> {
                            Spacer(modifier = Modifier.height(12.dp))
                            LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
                            Spacer(modifier = Modifier.height(6.dp))
                            Text(
                                text = "Starting installer for ${currentUpdate.targetLabel}...",
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }

                        is UpdateDownloadState.Completed -> {
                            Spacer(modifier = Modifier.height(12.dp))
                            Surface(
                                shape = MaterialTheme.shapes.medium,
                                color = MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.45f),
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Text(
                                    text = downloadState.message,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurface,
                                    modifier = Modifier.padding(12.dp),
                                )
                            }
                        }

                        is UpdateDownloadState.Failed -> {
                            Spacer(modifier = Modifier.height(12.dp))
                            Surface(
                                shape = MaterialTheme.shapes.medium,
                                color = MaterialTheme.colorScheme.errorContainer,
                                modifier = Modifier.fillMaxWidth(),
                            ) {
                                Text(
                                    text = downloadState.error,
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onErrorContainer,
                                    modifier = Modifier.padding(12.dp),
                                )
                            }
                        }
                    }

                    Spacer(modifier = Modifier.height(14.dp))
                    HorizontalDivider(
                        color = if (style.isPrototype) {
                            style.borderSubtle
                        } else {
                            MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.35f)
                        },
                    )
                    Spacer(modifier = Modifier.height(10.dp))

                    if (downloadState is UpdateDownloadState.Idle || downloadState is UpdateDownloadState.Failed) {
                        TextButton(
                            onClick = { onDismiss(true) },
                            modifier = Modifier
                                .fillMaxWidth()
                                .testTag("update_dont_show_again_button"),
                        ) {
                            Text("Don't show again for this release")
                        }
                        Spacer(modifier = Modifier.height(4.dp))
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp, Alignment.End),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        if (downloadState is UpdateDownloadState.Completed) {
                            Button(
                                onClick = { onDismiss(false) },
                                modifier = Modifier.testTag("update_done_button"),
                            ) {
                                Text("Close")
                            }
                        } else {
                            OutlinedButton(
                                onClick = { onDismiss(false) },
                                modifier = Modifier
                                    .weight(1f)
                                    .testTag("update_no_button"),
                            ) {
                                Text(if (isBusy) "Cancel" else "No")
                            }
                            Button(
                                onClick = onUpdate,
                                enabled = !isBusy,
                                modifier = Modifier
                                    .weight(1f)
                                    .testTag("update_yes_button"),
                            ) {
                                Text(
                                    text = when (downloadState) {
                                        is UpdateDownloadState.Downloading -> "Downloading..."
                                        UpdateDownloadState.Installing -> "Installing..."
                                        is UpdateDownloadState.Failed -> "Retry"
                                        else -> "Update"
                                    },
                                    fontWeight = FontWeight.SemiBold,
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

private fun formatChangelogText(raw: String): String {
    return raw.lines().joinToString("\n") { line ->
        val trimmed = line.trimStart()
        when {
            trimmed.startsWith("### ") -> trimmed.removePrefix("### ")
            trimmed.startsWith("## ") -> trimmed.removePrefix("## ")
            trimmed.startsWith("# ") -> trimmed.removePrefix("# ")
            trimmed.startsWith("- ") || trimmed.startsWith("* ") -> "• ${trimmed.drop(2)}"
            else -> line
        }
    }.trim()
}
