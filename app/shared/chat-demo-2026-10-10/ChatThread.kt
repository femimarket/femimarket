package market.femi.chat

import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.chat_login_request_title
import market.femi.State
import org.jetbrains.compose.resources.stringResource

const val CHAT_DELIMITER = "\u001F"
const val CHAT_DEMO_CARD_TASKS = "card:tasks"
const val CHAT_DEMO_CARD_SHIFT = "card:shift"

val CHAT_DEMO_SUBTITLES = listOf(
    "Visit at Rose Hill · 09:30 to 10:30",
    "Carer · on shift",
    "Visit at Rose Hill · 09:30 to 10:30",
    "Management",
    "Carer · on shift",
    "Night team",
    "Carer · on shift",
    "Carer · on shift",
)
val CHAT_DEMO_DAYS = listOf("Today", "Today", "Today", "Yesterday", "Monday", "Monday", "Sunday", "Sunday")
val CHAT_DEMO_CHIPS = listOf(
    listOf("All tasks done", "No marks", "Door locked, key in key safe"),
    listOf("Yes, I can", "Let me check", "Sorry, can't"),
    listOf("I'm at the door", "Running late"),
    listOf("Thanks", "Will do"),
    listOf("Thanks"),
    listOf("Thanks"),
    listOf("See you there", "Running late"),
    listOf("On my way", "Sorry, can't"),
)
val CHAT_DEMO_ANSWERS = listOf(
    "Thanks, noted.",
    "Thank you so much! 🙏",
    "Great, thanks.",
    "Thanks, noted.",
    "👍",
    "Thanks.",
    "🙂",
    "Brilliant, thank you!",
)
val CHAT_DEMO_TASKS = listOf("Wash and dress", "Teeth", "Breakfast", "Morning tablets", "Fluids chart")
val CHAT_DEMO_SHIFT_CARDS = mapOf(
    1 to Triple("Thursday evening", "17:00 to 21:00", "Hill Road round · 3 visits"),
    2 to Triple("Ivy at Rose Hill", "09:30 to 10:30", "Clocked in at 09:31"),
)
val CHAT_DEMO_SHIFT_ASKS = listOf(1)
val CHAT_DEMO_THREADS = listOf(
    listOf(
        Triple(628L, 1uL, "Hi Sam, how was Ivy this morning? Tell me which tasks you did, any medicines, and how you left the home."),
        Triple(629L, 0uL, "All done. Wash, teeth and breakfast. Morning tablets given."),
        Triple(629L, 0uL, "She ate porridge and had a cup of tea."),
        Triple(630L, 1uL, "Thanks. Did you notice any marks, bruises or sore skin?"),
        Triple(631L, 0uL, "Small graze on her left shin. I told the office."),
        Triple(633L, 1uL, "Got it. How did you leave the home?"),
        Triple(634L, 0uL, "Door locked, key in the key safe."),
        Triple(634L, 1uL, "Here's the visit as I've noted it:"),
        Triple(634L, 1uL, CHAT_DEMO_CARD_TASKS),
        Triple(634L, 1uL, "You're clocked out. Thanks, Sam, have a good afternoon."),
    ),
    listOf(
        Triple(598L, 1uL, "Morning! Are you on the Hill Road round today?"),
        Triple(601L, 0uL, "Yes, until 2."),
        Triple(611L, 1uL, "I've got a school thing at 6 on Thursday."),
        Triple(612L, 1uL, "Could you swap Thursday evening with me?"),
        Triple(612L, 1uL, CHAT_DEMO_CARD_SHIFT),
    ),
    listOf(
        Triple(570L, 1uL, "Hi Sam, are you at the door?"),
        Triple(571L, 0uL, "Yes, just arrived."),
        Triple(571L, 1uL, CHAT_DEMO_CARD_SHIFT),
        Triple(571L, 1uL, "You're clocked in at 09:31. Enjoy the visit."),
    ),
    listOf(
        Triple(965L, 1uL, "Hi all, next week's rota is ready in the app."),
        Triple(966L, 1uL, "Next week's rota is out. Please check your Tuesday."),
    ),
    listOf(
        Triple(1120L, 0uL, "Did you leave the keys?"),
        Triple(1132L, 1uL, "Keys are back in the key safe 👍"),
    ),
    listOf(
        Triple(370L, 1uL, "Slept well, fluids charted at 06:00."),
    ),
    listOf(
        Triple(1100L, 1uL, "Are you on the late handover tonight?"),
        Triple(1102L, 0uL, "Yes, from 9."),
        Triple(1103L, 1uL, "See you at the handover 🙂"),
    ),
    listOf(
        Triple(1180L, 1uL, "Hi Sam!"),
        Triple(1181L, 1uL, "I'm out of gloves at Elm Court."),
        Triple(1181L, 1uL, "Can you bring the spare gloves?"),
    ),
)

class ChatThreadState(val id: Long?) {
    val index = id?.let { it.toInt() - 1 }
    val messages = mutableStateListOf<Triple<Long, ULong, String>>().apply { if (index != null) addAll(CHAT_DEMO_THREADS[index]) }
    val seeded = messages.size
    val reactions = mutableStateMapOf<Int, String>()
    val quotes = mutableStateMapOf<Int, Int>()
    val tasksDone = mutableStateListOf(true, true, true, true, false)
    val listState = LazyListState()
    val runs by derivedStateOf { messages.indices.filter { it == 0 || messages[it - 1].second != messages[it].second } }
    var shiftAnswer by mutableStateOf<Boolean?>(null)
    var replyTo by mutableStateOf<Int?>(null)
    var draft by mutableStateOf("")
    var typing by mutableStateOf(false)
    var follow by mutableStateOf(true)
    var fresh by mutableIntStateOf(0)
    var sheet by mutableStateOf(false)
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun ChatThread(state: State, id: Long?) {
    val threadState = remember(id) { ChatThreadState(id) }
    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Text(
                        if (threadState.index == null) stringResource(Res.string.chat_login_request_title) else CHAT_DEMO_TITLES[threadState.index],
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                },
                subtitle = { Text(if (threadState.index == null) "New request" else CHAT_DEMO_SUBTITLES[threadState.index], maxLines = 1, overflow = TextOverflow.Ellipsis) },
                navigationIcon = {
                    IconButton(onClick = { state.nav.goBack() }) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.primaryContainer,
                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                    subtitleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                ),
            )
        },
    ) { padding ->
        ChatConversation(threadState, Modifier.padding(padding).consumeWindowInsets(padding))
    }
}
