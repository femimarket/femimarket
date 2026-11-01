//package market.femi.carer
//
//import market.femi.NAMESPACE_CARE
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.selection.selectable
//import androidx.compose.foundation.selection.selectableGroup
//import androidx.compose.material3.ListItem
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.RadioButton
//import androidx.compose.material3.Text
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.semantics.Role
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import market.femi.Server
//import market.femi.State
//import market.femi.models.UserListIdRef
//import market.femi.models.USER_LIST_ID_USER_TYPE_CANDIDATE
//import market.femi.models.USER_LIST_ID_USER_TYPE_COMPANY
//import market.femi.models.USER_LIST_ID_USER_TYPE_MANAGEMENT
//import market.femi.models.USER_LIST_ID_USER_TYPE_SERVICE_USER
//import market.femi.models.USER_LIST_ID_USER_TYPE_STAFF
//import market.femi.services.UserService
//
//@Composable
//fun CareServers(state: State) {
//    LaunchedEffect(Unit) {
//        try {
//            state.userListId = if (state.kv.password.isEmpty()) UserListIdRef(ByteArray(0)) else state.user.listId(namespace = NAMESPACE_CARE, password = state.kv.password, ops = UserService.ListId.OPS_PASSWORD_EQ)
//        } catch (e: Exception) {
//            state.logger.e(e) { "[CareServers] care user load failed: ${e.message}" }
//        }
//    }
//    Server(
//        state = state,
//        title = "Your server, your data",
//        subtitle = "Your data stays with whoever runs your service.",
//    ) {
//        item {
//            Column(
//                modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
//                verticalArrangement = Arrangement.spacedBy(12.dp),
//            ) {
//                Text(
//                    text = "Your role",
//                    style = MaterialTheme.typography.titleMedium,
//                )
//                Text(
//                    text = "Everyone in the company uses the same system. Your role decides what you see and what you can change.",
//                    style = MaterialTheme.typography.bodyLarge,
//                )
//                Column(Modifier.selectableGroup()) {
//                    val user = state.userListId
//                    if (user.size > 0) {
//                        ListItem(
//                            headlineContent = {
//                                Text(
//                                    when (user.userType()) {
//                                        USER_LIST_ID_USER_TYPE_SERVICE_USER -> "Service user"
//                                        USER_LIST_ID_USER_TYPE_STAFF -> "Staff"
//                                        USER_LIST_ID_USER_TYPE_CANDIDATE -> "Candidate"
//                                        USER_LIST_ID_USER_TYPE_MANAGEMENT -> "Management"
//                                        USER_LIST_ID_USER_TYPE_COMPANY -> "Company"
//                                        else -> error("user type ${user.userType()}")
//                                    },
//                                )
//                            },
//                            leadingContent = { RadioButton(selected = state.userListId == user, onClick = null) },
//                            modifier = Modifier.selectable(
//                                selected = state.userListId == user,
//                                role = Role.RadioButton,
//                                onClick = { state.userListId = user },
//                            ),
//                        )
//                    }
//                }
//            }
//        }
//    }
//}
//