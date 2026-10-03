package market.femi.chat

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.MutableTransitionState
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.Reply
import androidx.compose.material.icons.automirrored.filled.Send
import androidx.compose.material.icons.filled.AddPhotoAlternate
import androidx.compose.material.icons.filled.ArrowDownward
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Checklist
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.Description
import androidx.compose.material.icons.filled.Event
import androidx.compose.material.icons.filled.LocationOn
import androidx.compose.material.icons.filled.PhotoCamera
import androidx.compose.material.icons.filled.PhotoLibrary
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.ExtendedFloatingActionButton
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.SuggestionChip
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.window.core.layout.WindowSizeClass
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.chat_login_request
import femi.app.shared.generated.resources.chat_login_request_title
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlin.time.Clock
import org.jetbrains.compose.resources.stringResource

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class, ExperimentalFoundationApi::class)
@Composable
fun ChatConversation(threadState: ChatThreadState, modifier: Modifier) {
    val title = if (threadState.index == null) stringResource(Res.string.chat_login_request_title) else CHAT_DEMO_TITLES[threadState.index]
    val scope = rememberCoroutineScope()
    val haptics = LocalHapticFeedback.current
    LaunchedEffect(threadState.messages.size, threadState.typing) {
        if (threadState.follow) threadState.listState.animateScrollToItem(threadState.runs.size + 1)
    }
    LaunchedEffect(threadState.listState.canScrollForward) {
        if (!threadState.listState.canScrollForward) threadState.fresh = 0
    }
    LaunchedEffect(threadState.typing) {
        if (threadState.typing && threadState.index != null) {
            delay(1800)
            threadState.follow = !threadState.listState.canScrollForward
            if (!threadState.follow) threadState.fresh += 1
            threadState.messages.add(Triple(Clock.System.now().toEpochMilliseconds() / 60_000, 1uL, CHAT_DEMO_ANSWERS[threadState.index]))
            threadState.typing = false
        }
    }
    val tones = listOf(
        MaterialTheme.colorScheme.primaryContainer to MaterialTheme.colorScheme.onPrimaryContainer,
        MaterialTheme.colorScheme.secondaryContainer to MaterialTheme.colorScheme.onSecondaryContainer,
        MaterialTheme.colorScheme.tertiaryContainer to MaterialTheme.colorScheme.onTertiaryContainer,
    )
    val initials = title.split(" ").take(2).joinToString("") { it.take(1) }.uppercase()
    val clock = { minutes: Long -> "${(minutes / 60 % 24).toString().padStart(2, '0')}:${(minutes % 60).toString().padStart(2, '0')}" }
    if (threadState.sheet) {
        ModalBottomSheet(onDismissRequest = { threadState.sheet = false }) {
            for ((label, icon) in listOf(
                "Photo library" to Icons.Filled.PhotoLibrary,
                "Camera" to Icons.Filled.PhotoCamera,
                "Location" to Icons.Filled.LocationOn,
                "Document" to Icons.Filled.Description,
            )) {
                ListItem(
                    headlineContent = { Text(label) },
                    leadingContent = { Icon(icon, contentDescription = null) },
                    colors = ListItemDefaults.colors(containerColor = Color.Transparent),
                    modifier = Modifier.clickable { threadState.sheet = false },
                )
            }
            Spacer(modifier = Modifier.height(24.dp))
        }
    }
    Column(modifier = modifier) {
        Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
            LazyColumn(
                state = threadState.listState,
                modifier = Modifier
                    .fillMaxSize()
                    .wrapContentWidth(Alignment.CenterHorizontally)
                    .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
                    .fillMaxWidth(),
                contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 4.dp, bottom = 16.dp),
            ) {
                if (threadState.index == null) {
                    item(key = "request") {
                        Box(modifier = Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
                            Surface(shape = MaterialTheme.shapes.extraLarge, color = MaterialTheme.colorScheme.surfaceContainerLow, modifier = Modifier.padding(vertical = 24.dp)) {
                                Text(
                                    stringResource(Res.string.chat_login_request),
                                    style = MaterialTheme.typography.bodyLarge,
                                    modifier = Modifier.padding(20.dp),
                                )
                            }
                        }
                    }
                } else {
                    stickyHeader(key = "day") {
                        Box(modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp), contentAlignment = Alignment.Center) {
                            Surface(shape = CircleShape, color = MaterialTheme.colorScheme.surfaceContainerHigh, shadowElevation = 1.dp) {
                                Text(
                                    CHAT_DEMO_DAYS[threadState.index],
                                    style = MaterialTheme.typography.labelMedium,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 4.dp),
                                )
                            }
                        }
                    }
                }
                items(threadState.runs.size, key = { threadState.runs[it] }) { run ->
                    val start = threadState.runs[run]
                    val end = if (run == threadState.runs.size - 1) threadState.messages.size else threadState.runs[run + 1]
                    val mine = threadState.messages[start].second == 0uL
                    val capsule = @Composable {
                        val tone = tones[checkNotNull(threadState.index) % tones.size]
                        Column(
                            modifier = Modifier
                                .width(40.dp)
                                .fillMaxHeight()
                                .clip(RoundedCornerShape(20.dp))
                                .background(tone.first.copy(alpha = 0.35f)),
                            horizontalAlignment = Alignment.CenterHorizontally,
                        ) {
                            Box(
                                modifier = Modifier.size(40.dp).clip(CHAT_DEMO_SHAPES[checkNotNull(threadState.index)].toShape()).background(tone.first),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(initials, style = MaterialTheme.typography.labelLarge, color = tone.second)
                            }
                        }
                    }
                    Box(
                        modifier = Modifier
                            .animateItem()
                            .fillMaxWidth()
                            .padding(top = 14.dp),
                    ) {
                        if (!mine) {
                            Box(modifier = Modifier.matchParentSize()) {
                                capsule()
                            }
                        }
                        Column(
                            modifier = Modifier.fillMaxWidth().padding(start = if (mine) 0.dp else 50.dp),
                            horizontalAlignment = if (mine) Alignment.End else Alignment.Start,
                            verticalArrangement = Arrangement.spacedBy(2.dp),
                        ) {
                            if (!mine) {
                                Text(
                                    title,
                                    style = MaterialTheme.typography.labelMedium,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    modifier = Modifier.padding(start = 4.dp, top = 2.dp),
                                )
                            }
                            for (position in start until end) {
                                val message = threadState.messages[position]
                                val visible = remember { MutableTransitionState(position < threadState.seeded) }.apply { targetState = true }
                                AnimatedVisibility(
                                    visibleState = visible,
                                    enter = fadeIn(tween(220)) + expandVertically(spring(dampingRatio = Spring.DampingRatioMediumBouncy, stiffness = Spring.StiffnessMediumLow)) +
                                        scaleIn(spring(dampingRatio = Spring.DampingRatioMediumBouncy), initialScale = 0.85f),
                                ) {
                                    Column(horizontalAlignment = if (mine) Alignment.End else Alignment.Start) {
                                        if (message.third == CHAT_DEMO_CARD_TASKS) {
                                            OutlinedCard(modifier = Modifier.widthIn(max = 340.dp)) {
                                                ListItem(
                                                    headlineContent = { Text("Visit summary") },
                                                    supportingContent = { Text("Ivy · 09:30 to 10:30") },
                                                    leadingContent = { Icon(Icons.Filled.Checklist, contentDescription = null) },
                                                    colors = ListItemDefaults.colors(containerColor = Color.Transparent),
                                                )
                                                HorizontalDivider()
                                                for ((task, label) in CHAT_DEMO_TASKS.withIndex()) {
                                                    ListItem(
                                                        headlineContent = { Text(label) },
                                                        leadingContent = { Checkbox(checked = threadState.tasksDone[task], onCheckedChange = null) },
                                                        colors = ListItemDefaults.colors(containerColor = Color.Transparent),
                                                        modifier = Modifier.toggleable(value = threadState.tasksDone[task], role = Role.Checkbox, onValueChange = { threadState.tasksDone[task] = it }),
                                                    )
                                                }
                                            }
                                        } else if (message.third == CHAT_DEMO_CARD_SHIFT) {
                                            val shift = CHAT_DEMO_SHIFT_CARDS.getValue(checkNotNull(threadState.index))
                                            OutlinedCard(modifier = Modifier.widthIn(max = 340.dp)) {
                                                ListItem(
                                                    overlineContent = { Text(shift.second) },
                                                    headlineContent = { Text(shift.first) },
                                                    supportingContent = { Text(shift.third) },
                                                    leadingContent = { Icon(Icons.Filled.Event, contentDescription = null) },
                                                    colors = ListItemDefaults.colors(containerColor = Color.Transparent),
                                                )
                                                if (threadState.index in CHAT_DEMO_SHIFT_ASKS) {
                                                    Row(modifier = Modifier.padding(start = 16.dp, end = 16.dp, bottom = 16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                                        if (threadState.shiftAnswer == null) {
                                                            Button(onClick = { threadState.shiftAnswer = true }) { Text("Accept swap") }
                                                            OutlinedButton(onClick = { threadState.shiftAnswer = false }) { Text("Decline") }
                                                        } else {
                                                            AssistChip(
                                                                onClick = {},
                                                                label = { Text(if (threadState.shiftAnswer == true) "You accepted the swap" else "You declined") },
                                                                leadingIcon = { Icon(if (threadState.shiftAnswer == true) Icons.Filled.Check else Icons.Filled.Close, contentDescription = null) },
                                                            )
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            var menu by remember { mutableStateOf(false) }
                                            val bubble = if (mine) {
                                                RoundedCornerShape(
                                                    topStart = 20.dp,
                                                    topEnd = if (position == start) 20.dp else 6.dp,
                                                    bottomEnd = if (position == end - 1) 20.dp else 6.dp,
                                                    bottomStart = 20.dp,
                                                )
                                            } else {
                                                RoundedCornerShape(
                                                    topStart = if (position == start) 20.dp else 6.dp,
                                                    topEnd = 20.dp,
                                                    bottomEnd = 20.dp,
                                                    bottomStart = if (position == end - 1) 20.dp else 6.dp,
                                                )
                                            }
                                            Box {
                                                Surface(
                                                    shape = bubble,
                                                    color = if (mine) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.surfaceContainerHigh,
                                                    contentColor = if (mine) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface,
                                                    modifier = Modifier
                                                        .widthIn(max = 320.dp)
                                                        .clip(bubble)
                                                        .combinedClickable(
                                                            onClick = {},
                                                            onLongClick = {
                                                                haptics.performHapticFeedback(HapticFeedbackType.LongPress)
                                                                menu = true
                                                            },
                                                        ),
                                                ) {
                                                    Column(modifier = Modifier.padding(horizontal = 14.dp, vertical = 10.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                                        threadState.quotes[position]?.let { quoted ->
                                                            Surface(shape = MaterialTheme.shapes.small, color = LocalContentColor.current.copy(alpha = 0.12f)) {
                                                                Column(modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp)) {
                                                                    Text(if (threadState.messages[quoted].second == 0uL) "You" else title, style = MaterialTheme.typography.labelMedium)
                                                                    Text(threadState.messages[quoted].third, style = MaterialTheme.typography.bodySmall, maxLines = 2, overflow = TextOverflow.Ellipsis)
                                                                }
                                                            }
                                                        }
                                                        Text(message.third, style = MaterialTheme.typography.bodyLarge)
                                                    }
                                                }
                                                DropdownMenu(expanded = menu, onDismissRequest = { menu = false }) {
                                                    Row(modifier = Modifier.padding(horizontal = 8.dp)) {
                                                        for (emoji in listOf("👍", "❤️", "🙏", "✅")) {
                                                            TextButton(onClick = {
                                                                threadState.reactions[position] = emoji
                                                                menu = false
                                                            }) {
                                                                Text(emoji, style = MaterialTheme.typography.titleMedium)
                                                            }
                                                        }
                                                    }
                                                    DropdownMenuItem(
                                                        text = { Text("Reply") },
                                                        leadingIcon = { Icon(Icons.AutoMirrored.Filled.Reply, contentDescription = null) },
                                                        onClick = {
                                                            threadState.replyTo = position
                                                            menu = false
                                                        },
                                                    )
                                                }
                                            }
                                            threadState.reactions[position]?.let { emoji ->
                                                Surface(
                                                    shape = CircleShape,
                                                    color = MaterialTheme.colorScheme.surfaceContainerHighest,
                                                    shadowElevation = 1.dp,
                                                    modifier = Modifier.offset(y = (-8).dp).padding(horizontal = 10.dp),
                                                ) {
                                                    Text(emoji, modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp))
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            Text(
                                if (mine && end == threadState.messages.size) "${clock(threadState.messages[end - 1].first)} · Delivered" else clock(threadState.messages[end - 1].first),
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
                            )
                        }
                    }
                }
                item(key = "typing") {
                    androidx.compose.animation.AnimatedVisibility(
                        visible = threadState.typing && threadState.index != null,
                        enter = fadeIn() + expandVertically(spring(dampingRatio = Spring.DampingRatioMediumBouncy)),
                        exit = fadeOut() + shrinkVertically(),
                    ) {
                        val tone = tones[checkNotNull(threadState.index) % tones.size]
                        val transition = rememberInfiniteTransition()
                        Row(modifier = Modifier.padding(top = 16.dp)) {
                            Column(
                                modifier = Modifier.width(40.dp).clip(RoundedCornerShape(20.dp)).background(tone.first.copy(alpha = 0.35f)),
                                horizontalAlignment = Alignment.CenterHorizontally,
                            ) {
                                Box(
                                    modifier = Modifier.size(40.dp).clip(CHAT_DEMO_SHAPES[checkNotNull(threadState.index)].toShape()).background(tone.first),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Text(initials, style = MaterialTheme.typography.labelLarge, color = tone.second)
                                }
                                Column(modifier = Modifier.padding(vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(5.dp)) {
                                    for (dot in 0 until 3) {
                                        val fade by transition.animateFloat(
                                            initialValue = 0.25f,
                                            targetValue = 1f,
                                            animationSpec = infiniteRepeatable(tween(durationMillis = 500, delayMillis = dot * 150), RepeatMode.Reverse),
                                        )
                                        Box(modifier = Modifier.size(7.dp).alpha(fade).clip(CircleShape).background(tone.second))
                                    }
                                }
                            }
                        }
                    }
                }
            }
            androidx.compose.animation.AnimatedVisibility(
                visible = threadState.index != null && threadState.listState.canScrollForward,
                enter = scaleIn(spring(dampingRatio = Spring.DampingRatioMediumBouncy)) + fadeIn(),
                exit = scaleOut() + fadeOut(),
                modifier = Modifier.align(Alignment.BottomEnd).padding(16.dp),
            ) {
                ExtendedFloatingActionButton(
                    onClick = {
                        threadState.follow = true
                        threadState.fresh = 0
                        scope.launch { threadState.listState.animateScrollToItem(threadState.runs.size + 1) }
                    },
                    icon = { Icon(Icons.Filled.ArrowDownward, contentDescription = null) },
                    text = { Text(if (threadState.fresh > 0) "${threadState.fresh} new" else "Latest") },
                )
            }
        }
        Surface(color = MaterialTheme.colorScheme.surfaceContainer) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .navigationBarsPadding()
                    .imePadding()
                    .wrapContentWidth(Alignment.CenterHorizontally)
                    .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
                    .fillMaxWidth()
                    .padding(horizontal = 12.dp, vertical = 8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                AnimatedVisibility(visible = threadState.replyTo != null, enter = expandVertically() + fadeIn(), exit = shrinkVertically() + fadeOut()) {
                    threadState.replyTo?.let { quoted ->
                        Surface(shape = MaterialTheme.shapes.large, color = MaterialTheme.colorScheme.surfaceContainerHighest) {
                            Row(modifier = Modifier.padding(start = 16.dp), verticalAlignment = Alignment.CenterVertically) {
                                Column(modifier = Modifier.weight(1f).padding(vertical = 10.dp)) {
                                    Text(
                                        if (threadState.messages[quoted].second == 0uL) "Replying to yourself" else "Replying to $title",
                                        style = MaterialTheme.typography.labelMedium,
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                    Text(threadState.messages[quoted].third, style = MaterialTheme.typography.bodySmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                }
                                IconButton(onClick = { threadState.replyTo = null }) {
                                    Icon(Icons.Filled.Close, contentDescription = "Cancel reply")
                                }
                            }
                        }
                    }
                }
                if (threadState.index != null) Row(
                    modifier = Modifier.horizontalScroll(rememberScrollState()),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    for (chip in CHAT_DEMO_CHIPS[threadState.index]) {
                        SuggestionChip(onClick = { threadState.draft = chip }, label = { Text(chip) })
                    }
                }
                Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    IconButton(onClick = { threadState.sheet = true }) {
                        Icon(Icons.Filled.AddPhotoAlternate, contentDescription = "Add a photo")
                    }
                    TextField(
                        value = threadState.draft,
                        onValueChange = { threadState.draft = it },
                        placeholder = { Text("Message") },
                        maxLines = 5,
                        shape = MaterialTheme.shapes.extraLarge,
                        colors = TextFieldDefaults.colors(
                            focusedIndicatorColor = Color.Transparent,
                            unfocusedIndicatorColor = Color.Transparent,
                            disabledIndicatorColor = Color.Transparent,
                        ),
                        modifier = Modifier.weight(1f),
                    )
                    FilledIconButton(
                        onClick = {
                            haptics.performHapticFeedback(HapticFeedbackType.Confirm)
                            threadState.replyTo?.let { threadState.quotes[threadState.messages.size] = it }
                            threadState.messages.add(Triple(Clock.System.now().toEpochMilliseconds() / 60_000, 0uL, threadState.draft.trim()))
                            threadState.draft = ""
                            threadState.replyTo = null
                            threadState.follow = true
                            threadState.typing = true
                        },
                        enabled = threadState.draft.isNotBlank(),
                        shapes = IconButtonDefaults.shapes(),
                    ) {
                        Icon(Icons.AutoMirrored.Filled.Send, contentDescription = "Send")
                    }
                }
            }
        }
    }
}
