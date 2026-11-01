//package market.femi.music
//
//import market.femi.NAMESPACE_MUSIC
//import androidx.compose.runtime.Composable
//import femi.app.shared.generated.resources.Res
//import femi.app.shared.generated.resources.music_info_belief
//import femi.app.shared.generated.resources.music_info_belief_title
//import femi.app.shared.generated.resources.music_info_goal
//import femi.app.shared.generated.resources.music_info_goal_title
//import femi.app.shared.generated.resources.music_info_service
//import femi.app.shared.generated.resources.music_info_service_title
//import femi.app.shared.generated.resources.music_info_what
//import femi.app.shared.generated.resources.music_info_what_title
//import femi.app.shared.generated.resources.music_info_why
//import femi.app.shared.generated.resources.music_info_why_title
//import femi.app.shared.generated.resources.music_videos
//import market.femi.AppLogin
//import market.femi.State
//
//@Composable
//fun MusicLogin(state: State) {
//    AppLogin(
//        state = state,
//        namespace = NAMESPACE_MUSIC,
//        title = Res.string.music_videos,
//        whatTitle = Res.string.music_info_what_title,
//        what = Res.string.music_info_what,
//        whatVideo = "music-info-what.mp4",
//        whyTitle = Res.string.music_info_why_title,
//        why = Res.string.music_info_why,
//        whyImage = Res.drawable.music_info_why,
//        beliefTitle = Res.string.music_info_belief_title,
//        belief = Res.string.music_info_belief,
//        beliefImage = Res.drawable.music_info_belief,
//        goalTitle = Res.string.music_info_goal_title,
//        goal = Res.string.music_info_goal,
//        goalImage = Res.drawable.music_info_goal,
//        serviceTitle = Res.string.music_info_service_title,
//        service = Res.string.music_info_service,
//        onEnter = { state.nav.openUi("music/servers") },
//    )
//}
//