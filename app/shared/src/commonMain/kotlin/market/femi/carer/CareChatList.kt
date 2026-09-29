package market.femi.carer

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.Chat
import androidx.compose.material.icons.automirrored.filled.Login
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Work
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.FloatingActionButtonMenu
import androidx.compose.material3.FloatingActionButtonMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.ToggleFloatingActionButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.care_chat_find_a_job
import femi.app.shared.generated.resources.care_chat_staff_login
import femi.app.shared.generated.resources.care_chat_start_chat
import femi.app.shared.generated.resources.care_nav_chat
import market.femi.Footer
import market.femi.State
import market.femi.models.ChatListBodyRef
import market.femi.models.ChatListPostRef
import market.femi.services.ChatService
import org.jetbrains.compose.resources.stringResource

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun CareChatList(state: State) {
    var posts by remember { mutableStateOf(ChatListPostRef(ByteArray(0))) }
    var chatListBody by remember { mutableStateOf(ChatListBodyRef(ByteArray(0))) }
    var error by remember { mutableStateOf("") }
    var expanded by remember { mutableStateOf(false) }
    LaunchedEffect(Unit) {
        try {
            posts = state.chat.listPost(userId = state.userListId.id().toLong(), ops = ChatService.ListPost.OPS_USER_ID_EQ)
            chatListBody = state.chat.listBody()
        } catch (e: Exception) {
            state.log.e(e) { "[CareChatList] ${e.message}" }
            error = e.toString()
        }
    }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(stringResource(Res.string.care_nav_chat), maxLines = 1, overflow = TextOverflow.Ellipsis) },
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
        bottomBar = { Footer(state) },
        floatingActionButton = {
            FloatingActionButtonMenu(
                expanded = expanded,
                button = {
                    ToggleFloatingActionButton(checked = expanded, onCheckedChange = { expanded = it }) {
                        Icon(Icons.Filled.Add, contentDescription = null)
                    }
                },
            ) {
                FloatingActionButtonMenuItem(
                    onClick = {
                        expanded = false
                        state.nav.openCareChatThread(null)
                    },
                    text = { Text(stringResource(Res.string.care_chat_staff_login)) },
                    icon = { Icon(Icons.AutoMirrored.Filled.Login, contentDescription = null) },
                )
                FloatingActionButtonMenuItem(
                    onClick = {},
                    text = { Text(stringResource(Res.string.care_chat_find_a_job)) },
                    icon = { Icon(Icons.Filled.Work, contentDescription = null) },
                )
                FloatingActionButtonMenuItem(
                    onClick = {},
                    text = { Text(stringResource(Res.string.care_chat_start_chat)) },
                    icon = { Icon(Icons.AutoMirrored.Filled.Chat, contentDescription = null) },
                )
            }
        },
    ) { padding ->
        when {
            error.isNotEmpty() -> Text(error, modifier = Modifier.padding(padding).padding(24.dp))
            else -> LazyColumn(modifier = Modifier.fillMaxSize().padding(padding)) {
                items(posts.size) { index ->
                    ListItem(
                        headlineContent = { Text(chatListBody.text((0 until chatListBody.size).indexOfFirst { chatListBody.id(it) == posts.bodyId(index) })) },
                        modifier = Modifier.clickable { state.nav.openCareChatThread(posts.id(index).toLong()) },
                    )
                }
            }
        }
    }
}
