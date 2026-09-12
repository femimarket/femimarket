package market.femi.carer.users

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.window.core.layout.WindowSizeClass
import market.femi.State
import market.femi.care.models.User

private val days = listOf("Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun")
private val bands = listOf("Morning", "Lunch", "Tea", "Evening", "Night")

private fun User.availability(): List<List<Boolean>> = listOf(
    listOf(mondayMorning, tuesdayMorning, wednesdayMorning, thursdayMorning, fridayMorning, saturdayMorning, sundayMorning),
    listOf(mondayLunch, tuesdayLunch, wednesdayLunch, thursdayLunch, fridayLunch, saturdayLunch, sundayLunch),
    listOf(mondayTea, tuesdayTea, wednesdayTea, thursdayTea, fridayTea, saturdayTea, sundayTea),
    listOf(mondayEvening, tuesdayEvening, wednesdayEvening, thursdayEvening, fridayEvening, saturdayEvening, sundayEvening),
    listOf(mondayNight, tuesdayNight, wednesdayNight, thursdayNight, fridayNight, saturdayNight, sundayNight),
)

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun CareUserAvailability(state: State, id: String) {
    var serviceUser by remember { mutableStateOf<User?>(null) }
    val chosen = remember { mutableStateListOf<String>() }
    LaunchedEffect(id) {
        val user = state.care.getUser(id)
        serviceUser = user
        chosen.clear()
        user.availability().forEachIndexed { band, values ->
            values.forEachIndexed { day, on ->
                if (on) chosen.add("${days[day]} ${bands[band]}")
            }
        }
    }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { serviceUser?.let { Text(listOfNotNull(it.firstName, it.lastName).joinToString(" "), maxLines = 1, overflow = TextOverflow.Ellipsis) } },
                subtitle = { Text("The hours they can be seen, across the week") },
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
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding)
                .verticalScroll(rememberScrollState())
                .wrapContentWidth(Alignment.CenterHorizontally)
                .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
                .fillMaxWidth()
                .padding(24.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(12.dp),
                color = MaterialTheme.colorScheme.surfaceContainerLow,
            ) {
                Column(
                    modifier = Modifier.padding(14.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Row(modifier = Modifier.fillMaxWidth()) {
                        Box(modifier = Modifier.width(74.dp))
                        days.forEach { day ->
                            Box(modifier = Modifier.weight(1f), contentAlignment = Alignment.Center) {
                                Text(day, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                        }
                    }
                    bands.forEach { band ->
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                text = band,
                                style = MaterialTheme.typography.bodyMedium,
                                modifier = Modifier.width(74.dp),
                            )
                            days.forEach { day ->
                                val key = "$day $band"
                                val on = chosen.contains(key)
                                Box(
                                    modifier = Modifier
                                        .weight(1f)
                                        .padding(2.dp)
                                        .height(32.dp)
                                        .clip(RoundedCornerShape(6.dp))
                                        .background(if (on) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.surfaceContainerHighest)
                                        .clickable {
                                            if (chosen.contains(key)) chosen.remove(key) else chosen.add(key)
                                        },
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}
