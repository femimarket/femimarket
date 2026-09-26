package market.femi.carer.users

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
import androidx.compose.material.icons.filled.AutoAwesome
import androidx.compose.material.icons.filled.Cake
import androidx.compose.material.icons.filled.CalendarMonth
import androidx.compose.material.icons.filled.Person
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.window.core.layout.WindowSizeClass
import market.femi.CareUserServiceUserAvailabilityRoute
import market.femi.CareUserCreateUserNameRoute
import market.femi.CareUserDateOfBirthRoute
import market.femi.IsCareNeededThisDayRoute
import market.femi.State
import market.femi.models.UserListUserRef

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun CareUserId(state: State, id: Long) {
    var serviceUser by remember { mutableStateOf(UserListUserRef(ByteArray(0))) }
    LaunchedEffect(id) {
        serviceUser = state.user.getUser(id)
    }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { if (serviceUser.size > 0) Text(listOfNotNull(serviceUser.firstName(), serviceUser.lastName()).joinToString(" ") + " - CareUserId.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
                subtitle = { Text("Their profile, section by section") },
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
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            if (serviceUser.size > 0) {
                val it = serviceUser
                ListItem(
                    overlineContent = { Text("Name") },
                    headlineContent = { Text(listOfNotNull(it.firstName(), it.lastName()).joinToString(" ")) },
                    leadingContent = { Icon(Icons.Filled.Person, contentDescription = null) },
                    trailingContent = { Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null) },
                    colors = ListItemDefaults.colors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
                    tonalElevation = 1.dp,
                    modifier = Modifier
                        .clip(RoundedCornerShape(10.dp))
                        .clickable { state.nav.backStack.add(CareUserCreateUserNameRoute(it.id().toLong())) },
                )
                ListItem(
                    overlineContent = { Text("Date of birth") },
                    headlineContent = { Text(it.dateOfBirth()?.toString() ?: "Not set") },
                    leadingContent = { Icon(Icons.Filled.Cake, contentDescription = null) },
                    trailingContent = { Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null) },
                    colors = ListItemDefaults.colors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
                    tonalElevation = 1.dp,
                    modifier = Modifier
                        .clip(RoundedCornerShape(10.dp))
                        .clickable { state.nav.backStack.add(CareUserDateOfBirthRoute(it.id().toLong())) },
                )
                ListItem(
                    overlineContent = { Text("Availability") },
                    headlineContent = { Text("When they can be seen") },
                    leadingContent = { Icon(Icons.Filled.CalendarMonth, contentDescription = null) },
                    trailingContent = { Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null) },
                    colors = ListItemDefaults.colors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
                    tonalElevation = 1.dp,
                    modifier = Modifier
                        .clip(RoundedCornerShape(10.dp))
                        .clickable { state.nav.backStack.add(CareUserServiceUserAvailabilityRoute(it.id().toLong())) },
                )
                ListItem(
                    overlineContent = { Text("Shift Wizard") },
                    headlineContent = { Text("Set the week up one question at a time") },
                    leadingContent = { Icon(Icons.Filled.AutoAwesome, contentDescription = null) },
                    trailingContent = { Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null) },
                    colors = ListItemDefaults.colors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
                    tonalElevation = 1.dp,
                    modifier = Modifier
                        .clip(RoundedCornerShape(10.dp))
                        .clickable { state.nav.backStack.add(IsCareNeededThisDayRoute(it.id().toLong(), 0)) },
                )
            }
        }
    }
}
