//@file:OptIn(ExperimentalMaterial3ExpressiveApi::class)
//
//package market.femi
//
//import androidx.compose.foundation.layout.WindowInsets
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.filled.AccountCircle
//import androidx.compose.material.icons.filled.DateRange
//import androidx.compose.material.icons.filled.Chat
//import androidx.compose.material.icons.filled.Work
//import androidx.compose.material.icons.filled.Dns
//import androidx.compose.material.icons.filled.Explore
//import androidx.compose.material.icons.filled.LibraryMusic
//import androidx.compose.material.icons.filled.MovieFilter
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.NavigationBar
//import androidx.compose.material3.NavigationBarItem
//import androidx.compose.material3.Icon
//import androidx.compose.material3.Text
//import androidx.compose.runtime.Composable
//import androidx.compose.ui.Modifier
//import femi.app.shared.generated.resources.Res
//import femi.app.shared.generated.resources.care_nav_account
//import femi.app.shared.generated.resources.care_nav_jobs
//import femi.app.shared.generated.resources.care_nav_rota
//import femi.app.shared.generated.resources.care_nav_servers
//import femi.app.shared.generated.resources.care_nav_chat
//import femi.app.shared.generated.resources.music_nav_explore
//import femi.app.shared.generated.resources.music_nav_servers
//import femi.app.shared.generated.resources.music_nav_songs
//import femi.app.shared.generated.resources.music_nav_studio
//import femi.app.shared.generated.resources.music_nav_you
//import org.jetbrains.compose.resources.stringResource
//
//class FooterState(private val state: State): ActiveShowState() {
//    fun clickJobs(){
//        if (state.kv.candidateId.isEmpty()) {
//            state.nav.openUi("care/jobs/shifts")
//        } else {
//            state.nav.openUi("care/candidate-check")
//        }
//    }
//
//}
//
//@Composable
//fun Footer(state: State) {
////    if (state.nav.isMusicRoute) {
////        NavigationBar(windowInsets = WindowInsets(0)) {
////            NavigationBarItem(
////                selected = state.nav.route?.name == "music/servers",
////                onClick = { state.nav.openMusicServer() },
////                icon = {
////                    Icon(
////                        imageVector = Icons.Filled.Dns,
////                        contentDescription = null,
////                    )
////                },
////                label = { Text(stringResource(Res.string.music_nav_servers)) },
////            )
////            NavigationBarItem(
////                selected = state.nav.route?.name == "music_songs",
////                onClick = { state.nav.openMusicSongs() },
////                icon = {
////                    Icon(
////                        imageVector = Icons.Filled.LibraryMusic,
////                        contentDescription = null,
////                    )
////                },
////                label = { Text(stringResource(Res.string.music_nav_songs)) },
////            )
////            NavigationBarItem(
////                selected = false,
////                onClick = {},
////                icon = {
////                    Icon(
////                        imageVector = Icons.Filled.Explore,
////                        contentDescription = null,
////                    )
////                },
////                label = { Text(stringResource(Res.string.music_nav_explore)) },
////            )
////            NavigationBarItem(
////                selected = false,
////                onClick = {},
////                icon = {
////                    Icon(
////                        imageVector = Icons.Filled.AccountCircle,
////                        contentDescription = null,
////                    )
////                },
////                label = { Text(stringResource(Res.string.music_nav_you)) },
////            )
////            NavigationBarItem(
////                selected = state.nav.route?.name == "music/studio",
////                onClick = { state.nav.openMusicStudio() },
////                icon = {
////                    Icon(
////                        imageVector = Icons.Filled.MovieFilter,
////                        contentDescription = null,
////                    )
////                },
////                label = { Text(stringResource(Res.string.music_nav_studio)) },
////            )
////        }
////    } else if (state.nav.isCareRegisterRoute) {
////    } else if (state.nav.isCareRoute) {
////        NavigationBar(windowInsets = WindowInsets(0)) {
////            NavigationBarItem(
////                selected = state.nav.route?.name == "care/servers",
////                onClick = { state.nav.openCareServers() },
////                icon = {
////                    Icon(
////                        imageVector = Icons.Filled.Dns,
////                        contentDescription = null,
////                    )
////                },
////                label = { Text(stringResource(Res.string.care_nav_servers)) },
////            )
////            NavigationBarItem(
////                selected = state.nav.route?.name == "care/jobs/shifts" || state.nav.route?.name == "care/jobs" || state.nav.route?.name == "care/candidate-check",
////                onClick = { state.footer.clickJobs() },
////                icon = {
////                    Icon(
////                        imageVector = Icons.Filled.Work,
////                        contentDescription = null,
////                    )
////                },
////                label = { Text(stringResource(Res.string.care_nav_jobs)) },
////            )
////            NavigationBarItem(
////                selected = state.nav.route?.name == "care/rota",
////                onClick = { state.nav.openCareRota() },
////                icon = {
////                    Icon(
////                        imageVector = Icons.Filled.DateRange,
////                        contentDescription = null,
////                    )
////                },
////                label = { Text(stringResource(Res.string.care_nav_rota)) },
////            )
////            NavigationBarItem(
////                selected = state.nav.route?.name == "care/chat",
////                onClick = { state.nav.openCareChatPost(0, "", 0u) },
////                icon = {
////                    Icon(
////                        imageVector = Icons.Filled.Chat,
////                        contentDescription = null,
////                    )
////                },
////                label = { Text(stringResource(Res.string.care_nav_chat)) },
////            )
////            NavigationBarItem(
////                selected = state.nav.route?.name == "care/account",
////                onClick = { state.nav.openCareAccount() },
////                icon = {
////                    Icon(
////                        imageVector = Icons.Filled.AccountCircle,
////                        contentDescription = null,
////                    )
////                },
////                label = { Text(stringResource(Res.string.care_nav_account)) },
////            )
////        }
////    }
//}
//