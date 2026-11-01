//package market.femi.carer
//
//import market.femi.NAMESPACE_CARE
//import androidx.compose.runtime.Composable
//import femi.app.shared.generated.resources.Res
//import femi.app.shared.generated.resources.care_belief
//import femi.app.shared.generated.resources.care_goal
//import femi.app.shared.generated.resources.care_login_belief
//import femi.app.shared.generated.resources.care_login_belief_title
//import femi.app.shared.generated.resources.care_login_goal
//import femi.app.shared.generated.resources.care_login_goal_title
//import femi.app.shared.generated.resources.care_login_how
//import femi.app.shared.generated.resources.care_login_how_title
//import femi.app.shared.generated.resources.care_login_service
//import femi.app.shared.generated.resources.care_login_service_title
//import femi.app.shared.generated.resources.care_login_what
//import femi.app.shared.generated.resources.care_login_what_title
//import femi.app.shared.generated.resources.care_login_why
//import femi.app.shared.generated.resources.care_login_why_title
//import femi.app.shared.generated.resources.care_why
//import femi.app.shared.generated.resources.splash_care
//import market.femi.AppLogin
//import market.femi.State
//
//@Composable
//fun CareLogin(state: State) {
//    AppLogin(
//        state = state,
//        namespace = NAMESPACE_CARE,
//        title = Res.string.splash_care,
//        whatTitle = Res.string.care_login_what_title,
//        what = Res.string.care_login_what,
//        whatVideo = "care-what-this-is.mp4",
//        whyTitle = Res.string.care_login_why_title,
//        why = Res.string.care_login_why,
//        whyImage = Res.drawable.care_why,
//        beliefTitle = Res.string.care_login_belief_title,
//        belief = Res.string.care_login_belief,
//        beliefImage = Res.drawable.care_belief,
//        goalTitle = Res.string.care_login_goal_title,
//        goal = Res.string.care_login_goal,
//        goalImage = Res.drawable.care_goal,
//        serviceTitle = Res.string.care_login_service_title,
//        service = Res.string.care_login_service,
//        howTitle = Res.string.care_login_how_title,
//        how = Res.string.care_login_how,
//        onEnter = { /* state.nav.openCareRota() */ },
//    )
//}
//