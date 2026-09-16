package market.femi.carer

import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import kotlin.time.Duration.Companion.hours
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.care_nav_rota
import market.femi.State
import market.femi.Timeline
import market.femi.TimelineData
import market.femi.TimelineLane
import org.jetbrains.compose.resources.stringResource

data class Assignment(
    val client: String,
    val startTime: String,
    val endTime: String,
    val isDouble: Boolean,
    val lateMins: Int,
    val taxiFrom: String?,
)

data class CarerDay(
    val carer: String,
    val assignments: List<Assignment>,
)

private val wednesday = listOf(
    CarerDay(
        "Folasade Adeyemi",
        listOf(
            Assignment("Baldev Sandhu", "08:00:00", "10:00:00", true, 0, null),
            Assignment("Norah Pickering", "10:07:00", "10:52:00", false, 3, null),
            Assignment("Edith Naylor", "11:00:00", "11:30:00", false, 0, null),
            Assignment("Arthur Beckwith", "12:00:00", "12:30:00", true, 1, null),
            Assignment("Kamala Deol", "12:30:00", "13:30:00", false, 9, "Arthur Beckwith"),
            Assignment("Norah Pickering", "13:30:00", "14:00:00", false, 1, null),
            Assignment("Norah Pickering", "16:30:00", "17:00:00", false, 0, null),
            Assignment("Baldev Sandhu", "17:30:00", "18:30:00", true, 0, null),
            Assignment("Kamala Deol", "19:00:00", "19:30:00", false, 0, null),
            Assignment("Norah Pickering", "19:30:00", "20:00:00", false, 1, null),
        ),
    ),
    CarerDay(
        "Grace Ogunleye",
        listOf(
            Assignment("Sylvia Trenholm", "07:00:00", "07:45:00", true, 0, null),
            Assignment("Rosemary Dunnett", "08:00:00", "08:45:00", true, 0, null),
            Assignment("Alice Pemberton", "08:45:00", "09:45:00", false, 0, null),
            Assignment("Marjorie Ellerby", "09:45:00", "10:30:00", true, 8, null),
            Assignment("Reginald Askew", "10:30:00", "11:30:00", true, 14, null),
            Assignment("Winifred 'Muriel' Fotheringay", "11:45:00", "12:15:00", false, 0, null),
            Assignment("Beatrice Ramnarine", "13:30:00", "20:00:00", false, 0, null),
        ),
    ),
    CarerDay(
        "Nasrin Begum",
        listOf(
            Assignment("Beatrice Ramnarine", "08:00:00", "13:00:00", false, 0, null),
            Assignment("Sylvia Trenholm", "13:00:00", "13:30:00", true, 7, null),
            Assignment("Reginald Askew", "13:30:00", "14:00:00", true, 7, null),
            Assignment("Marjorie Ellerby", "15:12:00", "15:42:00", true, 0, null),
            Assignment("Sylvia Trenholm", "15:50:00", "16:20:00", true, 0, null),
            Assignment("Edith Naylor", "16:39:00", "17:09:00", false, 0, null),
            Assignment("Reginald Askew", "17:30:00", "18:00:00", true, 0, null),
            Assignment("Marjorie Ellerby", "18:12:00", "18:42:00", true, 0, null),
            Assignment("Sylvia Trenholm", "18:50:00", "19:20:00", true, 0, null),
            Assignment("Arthur Beckwith", "19:30:00", "20:00:00", true, 4, null),
        ),
    ),
    CarerDay(
        "Tunde Ajayi",
        listOf(
            Assignment("Rosemary Dunnett", "08:00:00", "08:45:00", true, 0, null),
            Assignment("Marjorie Ellerby", "09:45:00", "10:30:00", true, 0, null),
            Assignment("Marjorie Ellerby", "15:12:00", "15:42:00", true, 0, null),
            Assignment("Baldev Sandhu", "17:30:00", "18:30:00", true, 0, null),
            Assignment("Arthur Beckwith", "19:30:00", "20:00:00", true, 0, null),
        ),
    ),
    CarerDay(
        "Marlon Cheng",
        listOf(
            Assignment("Sylvia Trenholm", "07:00:00", "07:45:00", true, 0, null),
            Assignment("Pauline Draycott", "07:58:00", "08:43:00", false, 0, null),
            Assignment("Arthur Beckwith", "09:00:00", "09:45:00", true, 0, null),
            Assignment("Muriel Frances Hartley", "11:00:00", "11:30:00", false, 0, null),
            Assignment("Arthur Beckwith", "12:00:00", "12:30:00", true, 0, null),
            Assignment("Sylvia Trenholm", "13:00:00", "13:30:00", true, 0, null),
            Assignment("Constance Fairweather", "13:48:00", "14:18:00", false, 0, null),
            Assignment("Arthur Beckwith", "15:30:00", "16:00:00", true, 0, null),
            Assignment("Pauline Draycott", "16:30:00", "17:00:00", false, 0, null),
            Assignment("Constance Fairweather", "18:30:00", "19:00:00", false, 0, null),
            Assignment("Pauline Draycott", "19:30:00", "20:00:00", false, 0, null),
        ),
    ),
    CarerDay(
        "Priya Sharma",
        listOf(
            Assignment("Baldev Sandhu", "08:00:00", "10:00:00", true, 0, null),
            Assignment("Reginald Askew", "10:30:00", "11:30:00", true, 0, null),
            Assignment("Baldev Sandhu", "12:00:00", "13:00:00", true, 0, null),
            Assignment("Reginald Askew", "13:30:00", "14:00:00", true, 0, null),
            Assignment("Sylvia Trenholm", "15:50:00", "16:20:00", true, 0, null),
            Assignment("Reginald Askew", "17:30:00", "18:00:00", true, 0, null),
            Assignment("Marjorie Ellerby", "18:12:00", "18:42:00", true, 0, null),
            Assignment("Sylvia Trenholm", "18:50:00", "19:20:00", true, 0, null),
        ),
    ),
    CarerDay(
        "Anjali Thapa",
        listOf(
            Assignment("Constance Fairweather", "07:45:00", "08:30:00", false, 0, null),
            Assignment("Arthur Beckwith", "09:00:00", "09:45:00", true, 0, "Constance Fairweather"),
            Assignment("Harold Wetherby", "09:45:00", "10:45:00", false, 0, null),
            Assignment("Baldev Sandhu", "12:00:00", "13:00:00", true, 0, null),
            Assignment("Alice Pemberton", "13:30:00", "14:00:00", false, 7, null),
            Assignment("Rosemary Dunnett", "14:08:00", "14:38:00", false, 0, null),
            Assignment("Arthur Beckwith", "15:30:00", "16:00:00", true, 0, null),
            Assignment("Alice Pemberton", "16:30:00", "17:00:00", false, 0, null),
            Assignment("Rosemary Dunnett", "18:52:00", "19:22:00", false, 0, null),
            Assignment("Alice Pemberton", "19:30:00", "20:00:00", false, 0, null),
        ),
    ),
)

fun minuteOf(time: String): Int =
    time.substring(0, 2).toInt() * 60 + time.substring(3, 5).toInt()

fun clockOf(minute: Int): String =
    "${(minute / 60).toString().padStart(2, '0')}:${(minute % 60).toString().padStart(2, '0')}"

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun CarerRota(state: State) {
    var chosen by remember { mutableStateOf<TimelineData?>(null) }
    val lanes = remember {
        wednesday.mapIndexed { laneIndex, day ->
            val blocks = mutableStateMapOf<Long, TimelineData>()
            day.assignments.forEachIndexed { index, a ->
                val startMs = minuteOf(a.startTime) * 60_000L
                blocks[startMs] = TimelineData(
                    id = "$laneIndex-$index",
                    startMs = startMs,
                    endMs = minuteOf(a.endTime) * 60_000L,
                    label = a.client,
                )
            }
            TimelineLane(day.carer.substringBefore(' '), blocks)
        }
    }
    val byId = remember {
        wednesday.flatMapIndexed { laneIndex, day ->
            day.assignments.mapIndexed { index, a -> "$laneIndex-$index" to a }
        }.toMap()
    }

    Scaffold(
        modifier = Modifier.fillMaxSize(),
        topBar = {
            TopAppBar(
                title = { Text(stringResource(Res.string.care_nav_rota), maxLines = 1, overflow = TextOverflow.Ellipsis) },
                navigationIcon = {
                    if (state.nav.backStack.size > 1) {
                        IconButton(onClick = { state.nav.goBack() }) {
                            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
                        }
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.primaryContainer,
                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                ),
            )
        },
    ) { innerPadding ->
        Column(modifier = Modifier.fillMaxSize().padding(innerPadding)) {
            Timeline(
                lanes = lanes,
                length = 24.hours,
                viewFrom = 7.hours,
                onSelect = { chosen = it },
                modifier = Modifier.fillMaxWidth().weight(1f),
            )
            chosen?.let { data ->
                val a = byId[data.id]
                val startMinute = (data.startMs / 60_000L).toInt()
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(16.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column {
                        Text(data.label, style = MaterialTheme.typography.titleMedium)
                        Text(
                            text = "${clockOf(startMinute)}–${clockOf((data.endMs / 60_000L).toInt())}" +
                                if (a?.isDouble == true) " · double-up" else "",
                            style = MaterialTheme.typography.bodyMedium.copy(fontFamily = FontFamily.Monospace),
                        )
                        if (a != null && a.lateMins > 0) {
                            Text(
                                text = "arrives ${clockOf(startMinute + a.lateMins)} (+${a.lateMins}m)",
                                style = MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace),
                            )
                        }
                        a?.taxiFrom?.let { from ->
                            Text(
                                text = "taxi from $from",
                                style = MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace),
                            )
                        }
                    }
                    Text(
                        text = "close",
                        style = MaterialTheme.typography.labelLarge,
                        modifier = Modifier.pointerInput(Unit) { detectTapGestures { chosen = null } },
                    )
                }
            }
        }
    }
}
