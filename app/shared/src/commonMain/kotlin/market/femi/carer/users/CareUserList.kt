//package market.femi.carer.users
//
//import market.femi.NAMESPACE_CARE
//import androidx.compose.foundation.clickable
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Box
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.shape.RoundedCornerShape
//import androidx.compose.foundation.verticalScroll
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
//import androidx.compose.material.icons.filled.Add
//import androidx.compose.material.icons.filled.Person
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.FloatingActionButton
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.ListItem
//import androidx.compose.material3.ListItemDefaults
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.PrimaryScrollableTabRow
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Tab
//import androidx.compose.material3.Text
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableIntStateOf
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.draw.clip
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import market.femi.State
//import market.femi.models.USER_LIST_ID_USER_TYPE_CANDIDATE
//import market.femi.models.USER_LIST_ID_USER_TYPE_COMPANY
//import market.femi.models.USER_LIST_ID_USER_TYPE_SERVICE_USER
//import market.femi.models.USER_LIST_ID_USER_TYPE_STAFF
//import market.femi.models.UserListIdRef
//import market.femi.models.UserListPersonalRef
//import market.femi.services.UserService
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun CareUserList(state: State) {
//    val tabs = listOf("Service users", "Staff", "Candidates", "Companies")
//    var tab by remember { mutableIntStateOf(0) }
//    var users by remember { mutableStateOf(UserListIdRef(ByteArray(0))) }
//    var userListPersonal by remember { mutableStateOf(UserListPersonalRef(ByteArray(0))) }
//    LaunchedEffect(tab) {
//        users = UserListIdRef(ByteArray(0))
//        try {
//            users = state.user.listId(
//                namespace = NAMESPACE_CARE,
//                userType = when (tab) {
//                    0 -> USER_LIST_ID_USER_TYPE_SERVICE_USER
//                    1 -> USER_LIST_ID_USER_TYPE_STAFF
//                    2 -> USER_LIST_ID_USER_TYPE_CANDIDATE
//                    else -> USER_LIST_ID_USER_TYPE_COMPANY
//                },
//                ops = UserService.ListId.OPS_USER_TYPE_EQ,
//            )
//            userListPersonal = state.user.listPersonal(namespace = NAMESPACE_CARE)
//        } catch (e: Exception) {
//            state.logger.e(e) { "[CareUserList] ${tabs[tab].lowercase()} load failed: ${e.message}" }
//        }
//    }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text("Users - CareUserList.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                subtitle = { Text("Service users, staff, candidates and companies") },
//                navigationIcon = {
//                    if (state.nav.backStack.size > 1) {
//                        IconButton(onClick = { state.nav.goBack() }) {
//                            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
//                        }
//                    }
//                },
//                colors = TopAppBarDefaults.topAppBarColors(
//                    containerColor = MaterialTheme.colorScheme.primaryContainer,
//                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                ),
//            )
//        },
//        floatingActionButton = {
//            FloatingActionButton(onClick = { state.nav.openUi("care/users/name") }) {
//                Icon(Icons.Filled.Add, contentDescription = "New service user")
//            }
//        },
//    ) { padding ->
//        Column(modifier = Modifier.fillMaxSize().padding(padding)) {
//            PrimaryScrollableTabRow(selectedTabIndex = tab) {
//                tabs.forEachIndexed { index, label ->
//                    Tab(
//                        selected = tab == index,
//                        onClick = { tab = index },
//                        text = { Text(label) },
//                    )
//                }
//            }
//            Box(modifier = Modifier.fillMaxSize()) {
//                Column(
//                    modifier = Modifier
//                        .fillMaxSize()
//                        .verticalScroll(rememberScrollState())
//                        .wrapContentWidth(Alignment.CenterHorizontally)
//                        .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
//                        .fillMaxWidth()
//                        .padding(24.dp),
//                    verticalArrangement = Arrangement.spacedBy(10.dp),
//                ) {
//                    for (index in 0 until users.size) {
//                        val personal = (0 until userListPersonal.size).indexOfFirst { userListPersonal.userId(it) == users.id(index) }
//                        ListItem(
//                            overlineContent = {
//                                Text(
//                                    when (tab) {
//                                        0 -> "Service user"
//                                        1 -> "Staff"
//                                        2 -> "Candidate"
//                                        else -> "Company"
//                                    },
//                                )
//                            },
//                            headlineContent = { Text(if (personal == -1) "" else "${userListPersonal.firstName(personal)} ${userListPersonal.lastName(personal)}") },
//                            leadingContent = { Icon(Icons.Filled.Person, contentDescription = null) },
//                            trailingContent = { Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null) },
//                            colors = ListItemDefaults.colors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
//                            tonalElevation = 1.dp,
//                            modifier = Modifier
//                                .clip(RoundedCornerShape(10.dp))
//                                .clickable { state.nav.openUi("care/users/id", users.id(index).toLong()) },
//                        )
//                    }
//                }
//                if (users.size == 0) {
//                    Text("No ${tabs[tab].lowercase()} yet", modifier = Modifier.align(Alignment.Center))
//                }
//            }
//        }
//    }
//}
//