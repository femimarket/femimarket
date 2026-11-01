//package market.femi.rota.chat
//
//import androidx.compose.foundation.layout.consumeWindowInsets
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.lazy.LazyListState
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material3.AlertDialog
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Text
//import androidx.compose.material3.TextButton
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.derivedStateOf
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableIntStateOf
//import androidx.compose.runtime.mutableStateListOf
//import androidx.compose.runtime.mutableStateMapOf
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.text.style.TextOverflow
//import market.femi.NAMESPACE_ROTA
//import market.femi.State
//import market.femi.chat.AppChatThread
//import market.femi.services.UserService
//
//class RotaChatThreadState(private val state: State) {
//    val namespace = NAMESPACE_ROTA
//    var title by mutableStateOf("")
//    val messages = mutableStateListOf<Triple<Long, ULong, String>>()
//    val reactions = mutableStateMapOf<Int, String>()
//    val quotes = mutableStateMapOf<Int, Int>()
//    val attachments = mutableStateMapOf<Int, List<Long>>()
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
//        if (attached.isNotEmpty()) attachments[messages.size] = attached
//        if (messages.isEmpty()) title = fields[1]
//        messages.add(Triple(time, sender, fields[1]))
//    }
//
//    fun show(comments: List<Pair<ULong, List<String>>>) {
//        messages.clear()
//        reactions.clear()
//        quotes.clear()
//        attachments.clear()
//        title = ""
//        for ((sender, fields) in comments) add(sender, fields)
//        seeded = messages.size
//    }
//}
//
//object RotaChatThread : AppChatThread {
//    @OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//    @Composable
//    operator fun invoke(state: State, postId: Long) {
//        var notLoggedIn by remember { mutableStateOf(false) }
//        LaunchedEffect(Unit) {
//            if (state.rotaUserListId.size == 0 && state.kv.rotaPassword.isNotEmpty()) state.rotaUserListId = state.user.listId(namespace = NAMESPACE_ROTA, password = state.kv.rotaPassword, ops = UserService.ListId.OPS_PASSWORD_EQ)
//            notLoggedIn = state.rotaUserListId.size == 0
//        }
//        if (notLoggedIn) {
//            AlertDialog(
//                onDismissRequest = {},
//                title = { Text("You are not logged in") },
//                text = { Text("Log in to open this page.") },
//                confirmButton = { TextButton(onClick = { notLoggedIn = false; state.nav.openUi("rota/login") }) { Text("OK") } },
//            )
//        }
//        if (state.rotaUserListId.size == 0) return
//        val chat = state.rotaApp.rotaChatThreadState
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
//            RotaChatConvo(state, postId, Modifier.padding(padding).consumeWindowInsets(padding))
//        }
//    }
//}
//