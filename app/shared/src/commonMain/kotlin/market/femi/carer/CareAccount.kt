//package market.femi.carer
//
//import androidx.compose.foundation.clickable
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.verticalScroll
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
//import androidx.compose.material.icons.filled.Group
//import androidx.compose.material.icons.filled.Home
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.ListItem
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Text
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.runtime.Composable
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import femi.app.shared.generated.resources.Res
//import femi.app.shared.generated.resources.care_account_users
//import femi.app.shared.generated.resources.care_nav_account
//import market.femi.State
//import market.femi.models.USER_LIST_ID_USER_TYPE_MANAGEMENT
//import org.jetbrains.compose.resources.stringResource
//
//@OptIn(ExperimentalMaterial3Api::class)
//@Composable
//fun CareAccount(state: State) {
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text(stringResource(Res.string.care_nav_account), maxLines = 1, overflow = TextOverflow.Ellipsis) },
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
//    ) { padding ->
//        Column(
//            modifier = Modifier
//                .fillMaxSize()
//                .padding(padding)
//                .verticalScroll(rememberScrollState())
//                .wrapContentWidth(Alignment.CenterHorizontally)
//                .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
//                .fillMaxWidth(),
//        ) {
//            if (state.userListId.size > 0 && state.userListId.userType() == USER_LIST_ID_USER_TYPE_MANAGEMENT) {
//                ListItem(
//                    headlineContent = { Text(stringResource(Res.string.care_account_users)) },
//                    supportingContent = { Text("Service users, staff, candidates and companies") },
//                    leadingContent = { Icon(Icons.Filled.Group, contentDescription = null) },
//                    trailingContent = { Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null) },
//                    modifier = Modifier
//                        .fillMaxWidth()
//                        .clickable { /* state.nav.openCareUserList() */ },
//                )
//            }
//            ListItem(
//                headlineContent = { Text("Go home") },
//                supportingContent = { Text("The first page, where you choose Music or Homecare") },
//                leadingContent = { Icon(Icons.Filled.Home, contentDescription = null) },
//                trailingContent = { Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null) },
//                modifier = Modifier
//                    .fillMaxWidth()
//                    .clickable { state.nav.openUi("") },
//            )
//        }
//    }
//}
//