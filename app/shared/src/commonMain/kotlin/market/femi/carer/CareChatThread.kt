package market.femi.carer

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.window.core.layout.WindowSizeClass
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.care_chat_login_request
import femi.app.shared.generated.resources.care_chat_login_request_title
import femi.app.shared.generated.resources.care_chat_reply
import femi.app.shared.generated.resources.care_chat_send
import kotlin.time.Instant
import kotlinx.coroutines.launch
import market.femi.State
import market.femi.services.ChatMessage
import nl.jacobras.humanreadable.HumanReadable
import org.jetbrains.compose.resources.stringResource

@OptIn(ExperimentalMaterial3Api::class, ExperimentalFoundationApi::class)
@Composable
fun CareChatThread(state: State, id: String?) {
    var threadId by remember { mutableStateOf(id) }
    var messages by remember { mutableStateOf(emptyList<ChatMessage>()) }
    var replyingTo by remember { mutableStateOf<String?>(null) }
    var reply by remember { mutableStateOf("") }
    var error by remember { mutableStateOf("") }
    val scope = rememberCoroutineScope()
    LaunchedEffect(threadId) {
        try {
            messages = threadId?.let { state.matrix.listMessages(it) }.orEmpty()
            state.log.i { "[CareChatThread] me=${state.matrix.userId}" }
            messages.forEach { state.log.i { "[CareChatThread] sender=${it.sender} body=${it.body}" } }
        } catch (e: Exception) {
            state.log.e(e) { "[CareChatThread] ${e.message}" }
            error = e.toString()
        }
    }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(stringResource(Res.string.care_chat_login_request_title), maxLines = 1, overflow = TextOverflow.Ellipsis) },
                navigationIcon = {
                    IconButton(onClick = { state.nav.goBack() }) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.primaryContainer,
                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                ),
            )
        },
    ) { padding ->
        when {
            error.isNotEmpty() -> Text(error, modifier = Modifier.padding(padding).padding(24.dp))
            else -> {
                val replies = messages.filter { it.id != threadId }
                val starts = replies.indices.filter { it == 0 || replies[it - 1].sender != replies[it].sender }
                val runs = starts.mapIndexed { index, start -> replies.subList(start, if (index + 1 < starts.size) starts[index + 1] else replies.size) }
                LazyColumn(
                    modifier = Modifier
                        .fillMaxSize()
                        .padding(padding)
                        .wrapContentWidth(Alignment.CenterHorizontally)
                        .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
                        .fillMaxWidth()
                        .padding(16.dp),
                    verticalArrangement = Arrangement.spacedBy(16.dp),
                ) {
                    item {
                        Text(
                            text = stringResource(Res.string.care_chat_login_request_title),
                            style = MaterialTheme.typography.headlineSmall,
                        )
                    }
                    item {
                        Text(
                            text = stringResource(Res.string.care_chat_login_request),
                            style = MaterialTheme.typography.bodyLarge,
                        )
                    }
                    item {
                        Button(
                            onClick = {
                                scope.launch {
                                    try {
                                        threadId = state.matrix.loginRequest()
                                    } catch (e: Exception) {
                                        state.log.e(e) { "[CareChatThread] ${e.message}" }
                                        error = e.toString()
                                    }
                                }
                            },
                            enabled = threadId == null,
                        ) {
                            Text(stringResource(Res.string.care_chat_send))
                        }
                    }
                    items(runs) { run ->
                        val color = if (run.first().sender == state.matrix.userId) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.tertiary
                        Column {
                        Row(modifier = Modifier.height(IntrinsicSize.Min)) {
                            Row {
                                Column {
                                    Box {
                                        Box(modifier = Modifier.padding(top = 20.dp).width(40.dp).height(20.dp).background(color.copy(alpha = 0.2f)))
                                        Box(
                                            modifier = Modifier.size(40.dp).clip(CircleShape).background(color),
                                            contentAlignment = Alignment.Center,
                                        ) {
                                            Text(
                                                text = run.first().sender.removePrefix("@").take(1).uppercase(),
                                                style = MaterialTheme.typography.titleMedium,
                                                color = if (run.first().sender == state.matrix.userId) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onTertiary,
                                            )
                                        }
                                    }
                                    Box(
                                        modifier = Modifier
                                            .width(40.dp)
                                            .weight(1f)
                                            .background(color.copy(alpha = 0.2f), RoundedCornerShape(bottomStart = 20.dp, bottomEnd = 20.dp)),
                                    )
                                }
                            }
                            Row {
                                Column(modifier = Modifier.fillMaxWidth()) {
                                    run.forEach { message ->
                                        ListItem(
                                            headlineContent = { Text(message.body) },
                                            supportingContent = { Text(HumanReadable.timeAgo(Instant.fromEpochMilliseconds(message.originTimestamp))) },
                                        )
                                    }
                                }
                            }
                        }
                        if (run.last().id == replies.last().id) {
                            if (replyingTo == run.last().id) {
                                val requester = remember { BringIntoViewRequester() }
                                LaunchedEffect(Unit) { requester.bringIntoView() }
                                OutlinedTextField(
                                    value = reply,
                                    onValueChange = { reply = it },
                                    minLines = 3,
                                    maxLines = 3,
                                    modifier = Modifier.fillMaxWidth().padding(start = 56.dp, end = 16.dp),
                                )
                                Button(
                                    modifier = Modifier.bringIntoViewRequester(requester).padding(start = 56.dp),
                                    onClick = {
                                        scope.launch {
                                            try {
                                                threadId?.let { sent ->
                                                    state.matrix.reply(sent, reply)
                                                    reply = ""
                                                    replyingTo = null
                                                    messages = state.matrix.listMessages(sent)
                                                }
                                            } catch (e: Exception) {
                                                state.log.e(e) { "[CareChatThread] ${e.message}" }
                                                error = e.toString()
                                            }
                                        }
                                    },
                                ) {
                                    Text(stringResource(Res.string.care_chat_send))
                                }
                            } else {
                                OutlinedButton(modifier = Modifier.padding(start = 56.dp), onClick = { replyingTo = run.last().id }) {
                                    Text(stringResource(Res.string.care_chat_reply))
                                }
                            }
                        }
                        }
                    }
                }
            }
        }
    }
}
