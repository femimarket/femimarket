package market.femi

import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInParent
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.window.core.layout.WindowSizeClass
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.care_login_enter
import femi.app.shared.generated.resources.care_login_password
import io.github.kdroidfilter.composemediaplayer.VideoPlayerSurface
import io.github.kdroidfilter.composemediaplayer.rememberVideoPlayerState
import io.ktor.client.plugins.auth.authProviders
import io.ktor.client.plugins.auth.providers.BearerAuthProvider
import kotlinx.coroutines.launch
import market.femi.models.UserListIdRef
import market.femi.services.UserService
import org.jetbrains.compose.resources.DrawableResource
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.painterResource
import org.jetbrains.compose.resources.stringResource
import kotlin.math.roundToInt

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AppLogin(
    state: State,
    namespace: String,
    title: StringResource,
    whatTitle: StringResource,
    what: StringResource,
    whatVideo: String,
    whyTitle: StringResource,
    why: StringResource,
    whyImage: DrawableResource,
    beliefTitle: StringResource,
    belief: StringResource,
    beliefImage: DrawableResource,
    goalTitle: StringResource,
    goal: StringResource,
    goalImage: DrawableResource,
    serviceTitle: StringResource,
    service: StringResource,
    howTitle: StringResource? = null,
    how: StringResource? = null,
    onEnter: () -> Unit,
) {
    LaunchedEffect(Unit){
        try {
            if (namespace == NAMESPACE_MUSIC) state.musicUserListId = if (state.kv.musicPassword.isEmpty()) UserListIdRef(ByteArray(0)) else state.user.listId(namespace = namespace, password = state.kv.musicPassword, ops = UserService.ListId.OPS_PASSWORD_EQ)
            else state.userListId = if (state.kv.password.isEmpty()) UserListIdRef(ByteArray(0)) else state.user.listId(namespace = namespace, password = state.kv.password, ops = UserService.ListId.OPS_PASSWORD_EQ)
        } catch (e: Exception) {
            state.log.e(e) { "[AppLogin] login check failed: ${e.message}" }
        }
    }
    val loginError = remember { mutableStateOf("") }
    val showLogin = remember { mutableStateOf(false) }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(stringResource(title), maxLines = 1, overflow = TextOverflow.Ellipsis) },
                navigationIcon = {
                    if (state.nav.backStack.size > 1) {
                        IconButton(onClick = { state.nav.goBack() }) {
                            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
                        }
                    }
                },
                actions = {
                    TextButton(
                        onClick = {
                            if ((if (namespace == NAMESPACE_MUSIC) state.musicUserListId else state.userListId).size > 0) {
                                onEnter()
                            } else {
                                showLogin.value = true
                            }
                        },
                    ) {
                        Text("Continue")
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.primaryContainer,
                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                ),
            )
        },
    ) { padding ->
    BoxWithConstraints(modifier = Modifier.fillMaxSize().padding(padding)) {
        val viewportHeight = maxHeight
        val scrollState = rememberScrollState()
        Column(
            modifier = Modifier
                .fillMaxSize()
                .verticalScroll(scrollState)
                .wrapContentWidth(Alignment.CenterHorizontally)
                .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
                .fillMaxWidth()
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Text(
                text = stringResource(whatTitle),
                style = MaterialTheme.typography.headlineSmall,
            )
            Text(
                text = stringResource(what),
                style = MaterialTheme.typography.bodyLarge,
            )
            val player = rememberVideoPlayerState()
            LaunchedEffect(Unit) {
                player.loop = true
                player.volume = 0f
                player.openUri(state.kv.withFsUrl(whatVideo))
            }
            VideoPlayerSurface(
                playerState = player,
                modifier = Modifier
                    .fillMaxWidth()
                    .height(200.dp)
                    .clip(MaterialTheme.shapes.extraLarge),
                contentScale = ContentScale.Crop,
            )

            Text(
                text = stringResource(whyTitle),
                style = MaterialTheme.typography.headlineSmall,
            )
            Text(
                text = stringResource(why),
                style = MaterialTheme.typography.bodyLarge,
            )
            val whyY = remember { mutableStateOf(0f) }
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(200.dp)
                    .clip(MaterialTheme.shapes.extraLarge)
                    .onGloballyPositioned { whyY.value = it.positionInParent().y },
            ) {
                Image(
                    painter = painterResource(whyImage),
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(280.dp)
                        .offset {
                            val progress = ((scrollState.value + viewportHeight.toPx() - whyY.value) /
                                (viewportHeight.toPx() + 200.dp.toPx())).coerceIn(0f, 1f)
                            IntOffset(0, ((progress - 1f) * 80.dp.toPx()).roundToInt())
                        },
                )
            }

            Text(
                text = stringResource(beliefTitle),
                style = MaterialTheme.typography.headlineSmall,
            )
            Text(
                text = stringResource(belief),
                style = MaterialTheme.typography.bodyLarge,
            )
            val beliefY = remember { mutableStateOf(0f) }
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(200.dp)
                    .clip(MaterialTheme.shapes.extraLarge)
                    .onGloballyPositioned { beliefY.value = it.positionInParent().y },
            ) {
                Image(
                    painter = painterResource(beliefImage),
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(280.dp)
                        .offset {
                            val progress = ((scrollState.value + viewportHeight.toPx() - beliefY.value) /
                                (viewportHeight.toPx() + 200.dp.toPx())).coerceIn(0f, 1f)
                            IntOffset(0, ((progress - 1f) * 80.dp.toPx()).roundToInt())
                        },
                )
            }

            Text(
                text = stringResource(goalTitle),
                style = MaterialTheme.typography.headlineSmall,
            )
            Text(
                text = stringResource(goal),
                style = MaterialTheme.typography.bodyLarge,
            )
            val goalY = remember { mutableStateOf(0f) }
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(200.dp)
                    .clip(MaterialTheme.shapes.extraLarge)
                    .onGloballyPositioned { goalY.value = it.positionInParent().y },
            ) {
                Image(
                    painter = painterResource(goalImage),
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(280.dp)
                        .offset {
                            val progress = ((scrollState.value + viewportHeight.toPx() - goalY.value) /
                                (viewportHeight.toPx() + 200.dp.toPx())).coerceIn(0f, 1f)
                            IntOffset(0, ((progress - 1f) * 80.dp.toPx()).roundToInt())
                        },
                )
            }

            Text(
                text = stringResource(serviceTitle),
                style = MaterialTheme.typography.headlineSmall,
            )
            Text(
                text = stringResource(service),
                style = MaterialTheme.typography.bodyLarge,
            )

            howTitle?.let {
                Text(
                    text = stringResource(it),
                    style = MaterialTheme.typography.headlineSmall,
                )
            }
            how?.let {
                Text(
                    text = stringResource(it),
                    style = MaterialTheme.typography.bodyLarge,
                )
            }
            if ((if (namespace == NAMESPACE_MUSIC) state.musicUserListId else state.userListId).size > 0) {
                OutlinedButton(onClick = {
                    state.scope.launch {
                        state.kv.username = ""
                        if (namespace == NAMESPACE_MUSIC) state.kv.musicPassword = "" else state.kv.password = ""
                        state.http.client.authProviders.filterIsInstance<BearerAuthProvider>().forEach { it.clearToken() }
                        if (namespace == NAMESPACE_MUSIC) state.musicUserListId = UserListIdRef(ByteArray(0)) else state.userListId = UserListIdRef(ByteArray(0))
                    }
                }) {
                    Text("Log out")
                }
            } else {
                val password = remember { mutableStateOf("") }
                if (loginError.value.isNotEmpty()) {
                    Text(loginError.value)
                }
                if (showLogin.value) {
                    AlertDialog(
                        onDismissRequest = { showLogin.value = false },
                        confirmButton = {
                            Button(
                                onClick = {
                                    state.scope.launch {
                                        try {
                                            if (namespace == NAMESPACE_MUSIC) state.kv.musicPassword = password.value else state.kv.password = password.value
                                            state.http.client.authProviders.filterIsInstance<BearerAuthProvider>().forEach { it.clearToken() }
                                            val userListId = state.user.listId(namespace = namespace, password = password.value, ops = UserService.ListId.OPS_PASSWORD_EQ)
                                            if (namespace == NAMESPACE_MUSIC) state.musicUserListId = userListId else state.userListId = userListId
                                            if (userListId.size == 0) error("no user with this password")
                                            showLogin.value = false
                                            onEnter()
                                        } catch (e: Exception) {
                                            state.log.e(e) { "[AppLogin] ${e.message}" }
                                            loginError.value = e.toString()
                                        }
                                    }
                                },
                            ) {
                                Text(stringResource(Res.string.care_login_enter))
                            }
                        },
                        text = {
                            Column {
                                OutlinedTextField(
                                    value = password.value,
                                    onValueChange = { password.value = it },
                                    label = { Text(stringResource(Res.string.care_login_password)) },
                                    visualTransformation = PasswordVisualTransformation(),
                                )
                                if (loginError.value.isNotEmpty()) {
                                    Text(loginError.value)
                                }
                            }
                        },
                    )
                }
            }
        }
    }
    }
}
