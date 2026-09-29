package market.femi.carer

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.lazy.LazyColumn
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
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.window.core.layout.WindowSizeClass
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.care_chat_login_request
import femi.app.shared.generated.resources.care_chat_login_request_title
import femi.app.shared.generated.resources.care_chat_reply
import femi.app.shared.generated.resources.care_chat_send
import kotlinx.coroutines.launch
import market.femi.State
import market.femi.models.ChatListBodyRef
import market.femi.models.ChatListReplyRef
import market.femi.services.ChatService
import org.jetbrains.compose.resources.stringResource

@OptIn(ExperimentalMaterial3Api::class, ExperimentalFoundationApi::class)
@Composable
fun CareChatThread(state: State, id: Long?) {
    var threadId by remember { mutableStateOf(id) }
    var error by remember { mutableStateOf("") }
    val scope = rememberCoroutineScope()
    val loginRequestTitle = stringResource(Res.string.care_chat_login_request_title)
    var replies by remember { mutableStateOf(ChatListReplyRef(ByteArray(0))) }
    var chatListBody by remember { mutableStateOf(ChatListBodyRef(ByteArray(0))) }
    var replyingTo by remember { mutableStateOf<Long?>(null) }
    var reply by remember { mutableStateOf("") }
    LaunchedEffect(threadId) {
        try {
            val thread = threadId
            replies = if (thread == null) ChatListReplyRef(ByteArray(0)) else state.chat.listReply(postId = thread, ops = ChatService.ListReply.OPS_POST_ID_EQ)
            chatListBody = state.chat.listBody()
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
            else -> LazyColumn(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(padding)
                    .wrapContentWidth(Alignment.CenterHorizontally)
                    .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
                    .fillMaxWidth()
                    .padding(16.dp),
            ) {
                item {
                    Text(
                        text = stringResource(Res.string.care_chat_login_request_title),
                        style = MaterialTheme.typography.headlineSmall,
                        modifier = Modifier.padding(bottom = 16.dp),
                    )
                }
                item {
                    Text(
                        text = stringResource(Res.string.care_chat_login_request),
                        style = MaterialTheme.typography.bodyLarge,
                        modifier = Modifier.padding(bottom = 16.dp),
                    )
                }
                item {
                    Button(
                        onClick = {
                            scope.launch {
                                try {
                                    threadId = state.chat.createListPost(userId = state.userListId.id().toLong(), bodyId = state.chat.createListBody(loginRequestTitle).id().toLong()).id().toLong()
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
                items(replies.size) { index ->
                    val mine = state.userListId.size > 0 && replies.userId(index).toLong() == state.userListId.id().toLong()
                    val color = if (mine) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.tertiary
                    val firstOfRun = index == 0 || replies.userId(index - 1) != replies.userId(index)
                    val lastOfRun = index == replies.size - 1 || replies.userId(index + 1) != replies.userId(index)
                    Column(modifier = if (firstOfRun) Modifier.padding(top = 16.dp) else Modifier) {
                        Row(modifier = Modifier.height(IntrinsicSize.Min)) {
                            Column {
                                if (firstOfRun) {
                                    Box {
                                        Box(modifier = Modifier.padding(top = 20.dp).width(40.dp).height(20.dp).background(color.copy(alpha = 0.2f)))
                                        Box(
                                            modifier = Modifier.size(40.dp).clip(CircleShape).background(color),
                                            contentAlignment = Alignment.Center,
                                        ) {
                                            Text(
                                                text = replies.userId(index).toString().take(1).uppercase(),
                                                style = MaterialTheme.typography.titleMedium,
                                                color = if (mine) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onTertiary,
                                            )
                                        }
                                    }
                                }
                                Box(
                                    modifier = Modifier
                                        .width(40.dp)
                                        .weight(1f)
                                        .background(
                                            color.copy(alpha = 0.2f),
                                            if (lastOfRun) RoundedCornerShape(bottomStart = 20.dp, bottomEnd = 20.dp) else RectangleShape,
                                        ),
                                )
                            }
                            Column(modifier = Modifier.fillMaxWidth()) {
                                ListItem(
                                    headlineContent = { Text(chatListBody.text((0 until chatListBody.size).indexOfFirst { chatListBody.id(it) == replies.bodyId(index) })) },
                                )
                            }
                        }
                        if (index == replies.size - 1) {
                            if (replyingTo == replies.id(index).toLong()) {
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
                                                    state.chat.createListReply(postId = sent, userId = state.userListId.id().toLong(), bodyId = state.chat.createListBody(reply).id().toLong())
                                                    reply = ""
                                                    replyingTo = null
                                                    replies = state.chat.listReply(postId = sent, ops = ChatService.ListReply.OPS_POST_ID_EQ)
                                                    chatListBody = state.chat.listBody()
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
                                OutlinedButton(modifier = Modifier.padding(start = 56.dp), onClick = { replyingTo = replies.id(index).toLong() }) {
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
