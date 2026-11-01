//package market.femi.carer.chat
//
//import androidx.compose.foundation.layout.consumeWindowInsets
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.lazy.LazyListState
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.MaterialShapes
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Text
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.snapshots.SnapshotStateList
//import androidx.compose.runtime.snapshots.SnapshotStateMap
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.text.style.TextOverflow
//import io.ktor.client.request.get
//import io.ktor.client.statement.bodyAsText
//import io.ktor.http.ContentType
//import io.ktor.http.contentType
//import io.ktor.http.isSuccess
//import market.femi.State
//import market.femi.models.ChatListReplyRef
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT
//import market.femi.services.ChatService
//import market.femi.models.USER_LIST_ID_USER_TYPE_BOT
//import market.femi.services.GraphService
//import market.femi.services.UserService
//import androidx.compose.runtime.derivedStateOf
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableIntStateOf
//import androidx.compose.runtime.mutableStateListOf
//import androidx.compose.runtime.mutableStateMapOf
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.setValue
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.material3.AlertDialog
//import androidx.compose.material3.TextButton
//import market.femi.NAMESPACE_CARE
//import market.femi.chat.AppChatThread
//
//class CareChatThreadState(private val state: State) {
//    val namespace = NAMESPACE_CARE
//    var title by mutableStateOf("")
//    val messages = mutableStateListOf<Triple<Long, ULong, String>>()
//    val reactions = mutableStateMapOf<Int, String>()
//    val quotes = mutableStateMapOf<Int, Int>()
//    val photos = mutableStateMapOf<Int, List<Long>>()
//    val mimes = mutableStateMapOf<Long, UByte>()
//    var seeded by mutableIntStateOf(0)
//    val listState = LazyListState()
//    val runs by derivedStateOf { messages.indices.filter { it == 0 || messages[it - 1].second != messages[it].second } }
//    var sending by mutableStateOf(false)
//    var loaded by mutableStateOf(false)
//    var follow by mutableStateOf(true)
//    var fresh by mutableIntStateOf(0)
//    var sheet by mutableStateOf(false)
//
//    fun add(sender: ULong, fields: List<String>) {
//        val time = fields[0].toLong()
//        val quoted = fields[13].toLong()
//        val target = messages.indexOfFirst { it.first == quoted }
//        if (quoted != 0L && target < 0) error("comment $time quotes $quoted, which no comment of this chat has")
//        if (fields[12].isNotEmpty()) {
//            reactions[target] = fields[12]
//            return
//        }
//        if (quoted != 0L) quotes[messages.size] = target
//        val attached = fields.subList(2, 12).map { it.toLong() }.filter { it != 0L }
//        if (attached.isNotEmpty()) photos[messages.size] = attached
//        if (messages.isEmpty()) title = fields[1]
//        messages.add(Triple(time, sender, fields[1]))
//    }
//
//    fun show(comments: List<Pair<ULong, List<String>>>) {
//        messages.clear()
//        reactions.clear()
//        quotes.clear()
//        photos.clear()
//        title = ""
//        for ((sender, fields) in comments) add(sender, fields)
//        seeded = messages.size
//    }
//}
//
//object CareChatThread : AppChatThread {
//    @OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//    @Composable
//    operator fun invoke(state: State, postId: Long) {
//        var notLoggedIn by remember { mutableStateOf(false) }
//        LaunchedEffect(Unit) {
//            if (state.userListId.size == 0 && state.kv.password.isNotEmpty()) state.userListId = state.user.listId(namespace = NAMESPACE_CARE, password = state.kv.password, ops = UserService.ListId.OPS_PASSWORD_EQ)
//            notLoggedIn = state.userListId.size == 0
//        }
//        if (notLoggedIn) {
//            AlertDialog(
//                onDismissRequest = {},
//                title = { Text("You are not logged in") },
//                text = { Text("Log in to open this page.") },
//                confirmButton = { TextButton(onClick = { notLoggedIn = false; /* state.nav.openCare() */ }) { Text("OK") } },
//            )
//        }
//        if (state.userListId.size == 0) return
//        val chat = state.careApp.careChatThreadState
//        Scaffold(
//            topBar = {
//                TopAppBar(
//                    title = {
//                        Text(
//                            chat.title,
//                            maxLines = 1,
//                            overflow = TextOverflow.Ellipsis,
//                        )
//                    },
//                    navigationIcon = {
//                        IconButton(onClick = { state.nav.goBack() }) {
//                            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
//                        }
//                    },
//                    colors = TopAppBarDefaults.topAppBarColors(
//                        containerColor = MaterialTheme.colorScheme.primaryContainer,
//                        titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                    ),
//                )
//            },
//        ) { padding ->
//            CareChatConvo(state, postId, Modifier.padding(padding).consumeWindowInsets(padding))
//        }
//    }
//}
//