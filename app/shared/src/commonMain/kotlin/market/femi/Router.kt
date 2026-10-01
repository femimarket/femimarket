package market.femi

import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.navigation3.runtime.NavKey
import androidx.navigation3.runtime.entryProvider
import androidx.navigation3.ui.NavDisplay
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.full_company_name
import femi.app.shared.generated.resources.music_videos
import femi.app.shared.generated.resources.splash_care
import femi.app.shared.generated.resources.splash_match
import femi.app.shared.generated.resources.splash_tech
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonElement
import market.femi.services.LogService
import market.femi.services.createRealLogService
import market.femi.carer.CareJobs
import market.femi.carer.CareLogin
import market.femi.carer.CarerJobsExperience
import market.femi.carer.CarerJobsHours
import market.femi.carer.CarerJobsSkills
import market.femi.carer.CarerJobsShifts
import market.femi.carer.rota.CareRotaSettings
import market.femi.carer.rota.CarerRota
import market.femi.carer.CarerRules
import market.femi.carer.stats.CarerUncovered
import market.femi.carer.register.CareNames
import market.femi.carer.register.CareContact
import market.femi.carer.register.CareRightToWork
import market.femi.carer.register.CareSponsorship
import market.femi.carer.register.CareChecklist
import market.femi.carer.CarerAvailability
import market.femi.carer.CarerAvailabilityNew
import market.femi.carer.CareChatList
import market.femi.carer.CareChatThread
import market.femi.carer.CarerTasks
import market.femi.carer.CareAccount
import market.femi.carer.CareCandidateCheck
import market.femi.carer.CareServers
import market.femi.carer.users.CareUserServiceUserAvailability
import market.femi.carer.users.CareUserServiceUserShift
import market.femi.carer.users.CareUserCreateUserName
import market.femi.carer.users.CareUserDateOfBirth
import market.femi.carer.users.CareUserId
import market.femi.carer.users.CareUserList
import market.femi.carer.users.serviceUserShiftWizard.IsCareNeededThisDay
import market.femi.carer.users.serviceUserShiftWizard.IsCareNeededThisTime
import market.femi.carer.users.serviceUserShiftWizard.IsSameAsDayBefore
import market.femi.carer.users.serviceUserShiftWizard.WhatDurationMins
import market.femi.carer.users.serviceUserShiftWizard.WhatEarliestStart
import market.femi.carer.users.serviceUserShiftWizard.WhatGender
import market.femi.carer.users.serviceUserShiftWizard.WhatIdealStart
import market.femi.carer.users.serviceUserShiftWizard.WhatLatestStart
import market.femi.carer.users.serviceUserShiftWizard.WhatMaxEarlyLeaveMin
import market.femi.carer.users.serviceUserShiftWizard.WhatMaxLateMins
import market.femi.carer.users.serviceUserShiftWizard.WhatPermissionedFrom
import market.femi.carer.users.serviceUserShiftWizard.WhatPermissionedTo
import market.femi.carer.users.serviceUserShiftWizard.WhatReason
import market.femi.carer.users.serviceUserShiftWizard.WhatSlotType
import market.femi.carer.users.serviceUserShiftWizard.WhatStaffsEarlyLeaveCount
import market.femi.carer.users.serviceUserShiftWizard.WhatStaffsRequired
import market.femi.carer.users.serviceUserShiftWizard.WhatWeight
import market.femi.match.MatchQuestionnaire
import market.femi.match.MatchCheck
import market.femi.match.MatchQuestionnaireList
import market.femi.tech.TechComposable
import market.femi.tech.TechJobs
import market.femi.carer.register.CareNoSlots
import market.femi.carer.register.CareShareCode
import market.femi.carer.register.CareOverseas
import market.femi.carer.register.CareDbs
import market.femi.carer.register.CareTrading
import market.femi.carer.register.CareBank
import market.femi.carer.register.CareDocuments
import market.femi.carer.register.CareHistory
import market.femi.carer.register.CareReferences
import market.femi.carer.register.CareHealth
import market.femi.carer.register.CareEquality
import market.femi.carer.register.CareVideo
import market.femi.carer.register.CareReview
import market.femi.carer.register.CarePassword
import market.femi.carer.register.CareAssessment
import market.femi.carer.register.CareDone
import market.femi.models.AudioLine
import market.femi.money.MoneyHome
import market.femi.money.MoneyAmount
import market.femi.money.MoneyRecipient
import market.femi.money.MoneyPhone
import market.femi.money.MoneyIdentity
import market.femi.money.MoneyPay
import market.femi.money.MoneyReview
import market.femi.money.MoneyReceipt
import market.femi.money.MoneyTransactions
import market.femi.money.MoneySettings
import market.femi.music.MusicSelect
import market.femi.music.MusicServers
import market.femi.music.MusicLogin
import market.femi.music.MusicStudio
import market.femi.music.song.ExtraProject
import market.femi.music.song.extract.ExtraLyrics
import market.femi.music.song.extract.ExtractGenre
import market.femi.music.song.extract.ExtractImage
import market.femi.music.studio.MusicLines
import market.femi.music.studio.MusicBlueprint
import market.femi.music.studio.MusicFaqs
import market.femi.music.studio.MusicScenes

class RouterState(private val state: State): ActiveShowState() {
    private val log: LogService = createRealLogService("RouterState")
    val backStack = mutableStateListOf<NavKey>(SplashRoute)
    val route by derivedStateOf {
        backStack.last()
    }
    fun navigateTo(route: Route) {
        if (backStack.lastOrNull() != route) backStack.add(route)
    }
    fun goBack() {
        if (backStack.size > 1) backStack.removeAt(backStack.lastIndex)
    }

    val title by derivedStateOf {
        if (isMusicRoute) {
            Res.string.music_videos
        } else if (isCareRoute) {
            Res.string.splash_care
        } else if (isMatchRoute) {
            Res.string.splash_match
        } else if (isTechRoute) {
            Res.string.splash_tech
        } else {
            Res.string.full_company_name
        }
    }
    val subtitle by derivedStateOf {
        if (route is SplashRoute) {
            null
        } else {
            Res.string.full_company_name
        }

    }

    val isSuperApp by derivedStateOf {
        when (backStack.last()) {
            SplashRoute, LegalInfoRoute -> true
            else -> false
        }
    }
    val isCareRegisterRoute by derivedStateOf {
        when (route) {
            CareNamesRoute, CareContactRoute, CareRightToWorkRoute, CareSponsorshipRoute, CareShareCodeRoute, CareOverseasRoute, CareDbsRoute, CareTradingRoute, CareBankRoute, CareDocumentsRoute, CareHistoryRoute, CareReferencesRoute, CareHealthRoute, CareEqualityRoute, CareVideoRoute, CareReviewRoute, CarePasswordRoute, CareAssessmentRoute, CareChecklistRoute, CareNoSlotsRoute, CareDoneRoute -> true
            else -> false
        }
    }
    val isCareRoute by derivedStateOf {
        route is CareRoute
    }
    val isMusicRoute by derivedStateOf {
        route is MusicRoute
    }
    val isMatchRoute by derivedStateOf {
        route is MatchRoute
    }
    val isTechRoute by derivedStateOf {
        route is TechRoute
    }
    val isMoneyRoute by derivedStateOf {
        route is MoneyRoute
    }

    fun openMusicApp() {
        navigateTo(MusicAppRoute)
    }
    fun openMusicLogin() {
        navigateTo(MusicLoginRoute)
    }
    fun openLogin() {
        navigateTo(LoginRoute)
    }
    fun openCare() {
        navigateTo(CareLoginRoute)
    }
    fun openMatchApp() {
        navigateTo(MatchCheckRoute)
        state.matchApp.check.check()
    }
    fun openTechApp() {
        navigateTo(TechJobsRoute)
    }
    fun openMoneyHome() {
        navigateTo(MoneyHomeRoute)
    }
    fun openMoneyAmount() {
        navigateTo(MoneyAmountRoute)
    }
    fun openMoneyRecipient() {
        navigateTo(MoneyRecipientRoute)
    }
    fun openMoneyPhone() {
        navigateTo(MoneyPhoneRoute)
    }
    fun openMoneyIdentity() {
        navigateTo(MoneyIdentityRoute)
    }
    fun openMoneyPay() {
        navigateTo(MoneyPayRoute)
    }
    fun openMoneyReview() {
        navigateTo(MoneyReviewRoute)
    }
    fun openMoneyReceipt() {
        navigateTo(MoneyReceiptRoute)
    }
    fun openMoneyTransactions() {
        navigateTo(MoneyTransactionsRoute)
    }
    fun openMoneySettings() {
        navigateTo(MoneySettingsRoute)
    }
    fun openSettings() {
        navigateTo(SettingsRoute)
    }
    fun openTechComposable(composableId: Int) {
        navigateTo(TechComposableRoute(composableId))
    }
    fun openMatchQuestionnaireList() {
        navigateTo(MatchQuestionnaireListRoute)
    }
    fun openMatchQuestionnaire(questionnaire: JsonElement) {
        navigateTo(MatchQuestionnaireRoute(questionnaire))
    }
    fun openCareAccount() {
        navigateTo(CareAccountRoute)
    }
    fun openCareRota() {
        navigateTo(CareRotaRoute)
    }
    fun openCareRotaSettings() {
        navigateTo(CareRotaSettingsRoute)
    }

    fun openCareJobsExperience() {
        navigateTo(CareJobsExperienceRoute)
    }
    fun openCareJobsSkills() {
        navigateTo(CareJobsSkillsRoute)
    }
    fun openCareJobsHours() {
        navigateTo(CareJobsHoursRoute)
    }
    fun openCareNames() {
        navigateTo(CareNamesRoute)
    }
    fun openCareJobsShifts() {
        navigateTo(CareJobsShiftsRoute)
    }
    fun openCareUncovered() {
        navigateTo(CareUncoveredRoute)
    }
    fun openCareAvailability() {
        navigateTo(CareAvailabilityRoute)
    }
    fun openCareAvailabilityNew() {
        navigateTo(CareAvailabilityNewRoute)
    }
    fun openCareServers() {
        navigateTo(CareServersRoute)
    }
    fun openCareUserList() {
        navigateTo(CareUserListRoute)
    }
    fun openCareTasks() {
        navigateTo(CareTasksRoute)
    }
    fun openCareChatList() {
        navigateTo(CareChatListRoute)
    }
    fun openCareChatThread(id: Long?) {
        navigateTo(CareChatThreadRoute(id))
    }
    fun openCareResume() {
        navigateTo(CareCandidateCheckRoute)
    }
    fun openCareContact() {
        navigateTo(CareContactRoute)
    }
    fun openCareRightToWork() {
        navigateTo(CareRightToWorkRoute)
    }
    fun openCareSponsorship() {
        navigateTo(CareSponsorshipRoute)
    }
    fun openCareShareCode() {
        navigateTo(CareShareCodeRoute)
    }
    fun openCareOverseas() {
        navigateTo(CareOverseasRoute)
    }
    fun openCareDbs() {
        navigateTo(CareDbsRoute)
    }
    fun openCareTrading() {
        navigateTo(CareTradingRoute)
    }
    fun openCareBank() {
        navigateTo(CareBankRoute)
    }
    fun openCareDocuments() {
        navigateTo(CareDocumentsRoute)
    }
    fun openCareHistory() {
        navigateTo(CareHistoryRoute)
    }
    fun openCareReferences() {
        navigateTo(CareReferencesRoute)
    }
    fun openCareHealth() {
        navigateTo(CareHealthRoute)
    }
    fun openCareEquality() {
        navigateTo(CareEqualityRoute)
    }
    fun openCareVideo() {
        navigateTo(CareVideoRoute)
    }
    fun openCareReview() {
        navigateTo(CareReviewRoute)
    }
    fun openCarePassword() {
        navigateTo(CarePasswordRoute)
    }
    fun openCareAssessment() {
        navigateTo(CareAssessmentRoute)
    }
    fun openCareChecklist() {
        navigateTo(CareChecklistRoute)
    }
    fun openCareNoSlots() {
        navigateTo(CareNoSlotsRoute)
    }
    fun openCareDone() {
        navigateTo(CareDoneRoute)
    }
    fun openMusicLyrics() {
        navigateTo(MusicLyricsRoute)
    }
    fun openMusicLine(id: Int) {
        navigateTo(LineRoute(id))
    }
    fun openMusicStudio() {
        navigateTo(MusicStudioRoute)
    }
    fun openMusicServer() {
        navigateTo(MusicServersRoute)
    }
    fun openMusicSongs() {
        navigateTo(MusicSongsRoute)
    }
    fun openMusicThemes(line: AudioLine) {
        state.scenes.pickLine(line)
        navigateTo(MusicScenesRoute)
    }
    fun openLegal() {
        navigateTo(LegalInfoRoute)
    }

    fun openInfo(){
        if (isCareRoute) {
            navigateTo(CareInfoRoute)
        } else if (isMusicRoute) {
            openMusicStudio()
        } else {
            openSettings()
        }
    }

    val lineRouteAudioLine by derivedStateOf {
        val route = backStack.lastOrNull() as? LineRoute ?: return@derivedStateOf null
        state.data.audio?.lines?.getOrNull(route.id)
    }
}

@Composable
fun Router(state: State){
    NavDisplay(
        transitionSpec = {
            (slideInHorizontally(tween(600)) { it } + fadeIn(tween(600))) togetherWith fadeOut(tween(600))
        },
        popTransitionSpec = {       // back: the push in reverse, same clock
            fadeIn(tween(600)) togetherWith (slideOutHorizontally(tween(600)) { it } + fadeOut(tween(600)))
        },
        predictivePopTransitionSpec = {  // gesture-back, same as pop
            fadeIn(tween(600)) togetherWith (slideOutHorizontally(tween(600)) { it } + fadeOut(tween(600)))
        },
        backStack = state.nav.backStack,
        onBack = { state.nav.goBack() },
        entryProvider = entryProvider {
            entry<SplashRoute> { Splash(state) }
            entry<MusicAppRoute> { MusicLines(state) }
            entry<MusicStudioRoute> { MusicStudio(state) }
            entry<MusicSongsRoute> { MusicSelect(state) }
            entry<ExtractGenreRoute> { route -> ExtractGenre(state, route.songId) }
            entry<ExtractImageRoute> { route -> ExtractImage(state, route.songId) }
            entry<ExtraLyricsRoute> { route -> ExtraLyrics(state, route.songId) }
            entry<ExtraProjectRoute> { route -> ExtraProject(state, route.songId) }
            entry<MusicServersRoute> { MusicServers(state) }
            entry<MusicLyricsRoute> { MusicLines(state) }
            entry<MusicFaqsRoute> { MusicFaqs(state) }
            entry<MusicBlueprintRoute> { MusicBlueprint(state) }
            entry<MusicScenesRoute> { MusicScenes(state) }
            entry<LegalInfoRoute> { Legal(state) }
            entry<LoginRoute> { Login(state) }
            entry<MusicLoginRoute> { MusicLogin(state) }
            entry<CareLoginRoute> { CareLogin(state) }
            entry<CareRulesRoute> { CarerRules(state) }
            entry<MatchCheckRoute> { MatchCheck(state) }
            entry<MatchQuestionnaireListRoute> { MatchQuestionnaireList(state) }
            entry<TechJobsRoute> { TechJobs(state) }
            entry<SettingsRoute> { Settings(state) }
            entry<CareRotaRoute> { CarerRota(state) }
            entry<CareRotaSettingsRoute> { CareRotaSettings(state) }
            entry<CareJobsRoute> { CareJobs(state) }
            entry<CareJobsExperienceRoute> { CarerJobsExperience(state) }
            entry<CareJobsSkillsRoute> { CarerJobsSkills(state) }
            entry<CareJobsHoursRoute> { CarerJobsHours(state) }
            entry<CareJobsShiftsRoute> { CarerJobsShifts(state) }
            entry<CareUncoveredRoute> { CarerUncovered(state) }
            entry<CareAvailabilityRoute> { CarerAvailability(state) }
            entry<CareAvailabilityNewRoute> { CarerAvailabilityNew(state) }
            entry<CareServersRoute> { CareServers(state) }
            entry<CareUserListRoute> { CareUserList(state) }
            entry<CareTasksRoute> { CarerTasks(state) }
            entry<CareChatListRoute> { CareChatList(state) }
            entry<CareAccountRoute> { CareAccount(state) }
            entry<CareCandidateCheckRoute> { CareCandidateCheck(state) }
            entry<CareNamesRoute> { CareNames(state) }
            entry<CareContactRoute> { CareContact(state) }
            entry<CareRightToWorkRoute> { CareRightToWork(state) }
            entry<CareSponsorshipRoute> { CareSponsorship(state) }
            entry<CareShareCodeRoute> { CareShareCode(state) }
            entry<CareOverseasRoute> { CareOverseas(state) }
            entry<CareDbsRoute> { CareDbs(state) }
            entry<CareTradingRoute> { CareTrading(state) }
            entry<CareBankRoute> { CareBank(state) }
            entry<CareDocumentsRoute> { CareDocuments(state) }
            entry<CareHistoryRoute> { CareHistory(state) }
            entry<CareReferencesRoute> { CareReferences(state) }
            entry<CareHealthRoute> { CareHealth(state) }
            entry<CareEqualityRoute> { CareEquality(state) }
            entry<CareVideoRoute> { CareVideo(state) }
            entry<CareReviewRoute> { CareReview(state) }
            entry<CarePasswordRoute> { CarePassword(state) }
            entry<CareAssessmentRoute> { CareAssessment(state) }
            entry<CareChecklistRoute> { CareChecklist(state) }
            entry<CareNoSlotsRoute> { CareNoSlots(state) }
            entry<CareDoneRoute> { CareDone(state) }
            entry<CarerJobsRoute> { CareJobs(state) }
            entry<MoneyHomeRoute> { MoneyHome(state) }
            entry<MoneyAmountRoute> { MoneyAmount(state) }
            entry<MoneyRecipientRoute> { MoneyRecipient(state) }
            entry<MoneyPhoneRoute> { MoneyPhone(state) }
            entry<MoneyIdentityRoute> { MoneyIdentity(state) }
            entry<MoneyPayRoute> { MoneyPay(state) }
            entry<MoneyReviewRoute> { MoneyReview(state) }
            entry<MoneyReceiptRoute> { MoneyReceipt(state) }
            entry<MoneyTransactionsRoute> { MoneyTransactions(state) }
            entry<MoneySettingsRoute> { MoneySettings(state) }
            entry<MatchQuestionnaireRoute> { route -> MatchQuestionnaire(state, route.questionnaire) }
            entry<TechComposableRoute> { route -> TechComposable(state, route.composableId) }
            entry<CareUserIdRoute> { route -> CareUserId(state, route.id) }
            entry<CareChatThreadRoute> { route -> CareChatThread(state, route.id) }
            entry<CareUserCreateUserNameRoute> { route -> CareUserCreateUserName(state, route.id) }
            entry<CareUserDateOfBirthRoute> { route -> CareUserDateOfBirth(state, route.id) }
            entry<CareUserServiceUserAvailabilityRoute> { route -> CareUserServiceUserAvailability(state, route.id) }
            entry<CareUserServiceUserShiftRoute> { route -> CareUserServiceUserShift(state, route.id) }
            entry<IsSameAsDayBeforeRoute> { route -> IsSameAsDayBefore(state, route.id, route.slot) }
            entry<IsCareNeededThisDayRoute> { route -> IsCareNeededThisDay(state, route.id, route.slot) }
            entry<IsCareNeededThisTimeRoute> { route -> IsCareNeededThisTime(state, route.id, route.slot) }
            entry<WhatSlotTypeRoute> { route -> WhatSlotType(state, route.id, route.slot) }
            entry<WhatIdealStartRoute> { route -> WhatIdealStart(state, route.id, route.slot) }
            entry<WhatEarliestStartRoute> { route -> WhatEarliestStart(state, route.id, route.slot) }
            entry<WhatLatestStartRoute> { route -> WhatLatestStart(state, route.id, route.slot) }
            entry<WhatDurationMinsRoute> { route -> WhatDurationMins(state, route.id, route.slot) }
            entry<WhatStaffsRequiredRoute> { route -> WhatStaffsRequired(state, route.id, route.slot) }
            entry<WhatGenderRoute> { route -> WhatGender(state, route.id, route.slot) }
            entry<WhatMaxLateMinsRoute> { route -> WhatMaxLateMins(state, route.id, route.slot) }
            entry<WhatMaxEarlyLeaveMinRoute> { route -> WhatMaxEarlyLeaveMin(state, route.id, route.slot) }
            entry<WhatStaffsEarlyLeaveCountRoute> { route -> WhatStaffsEarlyLeaveCount(state, route.id, route.slot) }
            entry<WhatPermissionedFromRoute> { route -> WhatPermissionedFrom(state, route.id, route.slot) }
            entry<WhatPermissionedToRoute> { route -> WhatPermissionedTo(state, route.id, route.slot) }
            entry<WhatWeightRoute> { route -> WhatWeight(state, route.id, route.slot) }
            entry<WhatReasonRoute> { route -> WhatReason(state, route.id, route.slot) }
        },
    )
}


@Serializable sealed interface Route : NavKey

@Serializable sealed interface MusicRoute : Route

@Serializable sealed interface CareRoute : Route

@Serializable sealed interface TechRoute : Route

@Serializable sealed interface MatchRoute : Route

@Serializable sealed interface MoneyRoute : Route

@Serializable @SerialName("splash") data object SplashRoute : Route
@Serializable @SerialName("music") data object MusicAppRoute : MusicRoute
@Serializable @SerialName("music/servers") data object MusicServersRoute : MusicRoute
@Serializable @SerialName("music/lyrics") data object MusicLyricsRoute : MusicRoute
@Serializable @SerialName("legal") data object LegalInfoRoute : Route
@Serializable @SerialName("music/studio") data object MusicStudioRoute : MusicRoute
@Serializable @SerialName("music/faqs") data object MusicFaqsRoute : MusicRoute
@Serializable @SerialName("music/blueprint") data object MusicBlueprintRoute : MusicRoute
@Serializable @SerialName("music/scenes") data object MusicScenesRoute : MusicRoute
@Serializable @SerialName("care") data object CareInfoRoute : CareRoute
@Serializable @SerialName("care/carer-jobs") data object CarerJobsRoute : CareRoute
@Serializable @SerialName("login") data object LoginRoute : Route
@Serializable @SerialName("music/login") data object MusicLoginRoute : Route
@Serializable @SerialName("match/questionnaire") data class MatchQuestionnaireRoute(val questionnaire: JsonElement) : MatchRoute
@Serializable @SerialName("match/check") data object MatchCheckRoute : MatchRoute
@Serializable @SerialName("match/questionnaires") data object MatchQuestionnaireListRoute : MatchRoute
@Serializable @SerialName("settings") data object SettingsRoute : Route
@Serializable @SerialName("tech/jobs") data object TechJobsRoute : TechRoute
@Serializable @SerialName("tech/composable") data class TechComposableRoute(val composableId: Int) : TechRoute

@Serializable @SerialName("music/songs") data object MusicSongsRoute : MusicRoute
@Serializable @SerialName("music/song/extract-genre") data class ExtractGenreRoute(val songId: Long) : MusicRoute
@Serializable @SerialName("music/song/extract-image") data class ExtractImageRoute(val songId: Long) : MusicRoute
@Serializable @SerialName("music/song/extra-lyrics") data class ExtraLyricsRoute(val songId: Long) : MusicRoute
@Serializable @SerialName("music/song/extra-project") data class ExtraProjectRoute(val songId: Long) : MusicRoute

@Serializable @SerialName("setup") data object SetupRoute : Route

@Serializable @SerialName("care/login") data object CareLoginRoute : CareRoute
@Serializable @SerialName("care/rules") data object CareRulesRoute : CareRoute
@Serializable @SerialName("care/rota") data object CareRotaRoute : CareRoute
@Serializable @SerialName("care/rota/settings") data object CareRotaSettingsRoute : CareRoute
@Serializable @SerialName("care/jobs") data object CareJobsRoute : CareRoute
@Serializable @SerialName("care/jobs/experience") data object CareJobsExperienceRoute : CareRoute
@Serializable @SerialName("care/jobs/skills") data object CareJobsSkillsRoute : CareRoute
@Serializable @SerialName("care/jobs/hours") data object CareJobsHoursRoute : CareRoute
@Serializable @SerialName("care/jobs/shifts") data object CareJobsShiftsRoute : CareRoute
@Serializable @SerialName("care/uncovered") data object CareUncoveredRoute : CareRoute
@Serializable @SerialName("care/availability") data object CareAvailabilityRoute : CareRoute
@Serializable @SerialName("care/availability/new") data object CareAvailabilityNewRoute : CareRoute
@Serializable @SerialName("care/servers") data object CareServersRoute : CareRoute
@Serializable @SerialName("care/users") data object CareUserListRoute : CareRoute
@Serializable @SerialName("care/users/name") data class CareUserCreateUserNameRoute(val id: Long?) : CareRoute
@Serializable @SerialName("care/users/id") data class CareUserIdRoute(val id: Long) : CareRoute
@Serializable @SerialName("care/users/date-of-birth") data class CareUserDateOfBirthRoute(val id: Long) : CareRoute
@Serializable @SerialName("care/users/availability") data class CareUserServiceUserAvailabilityRoute(val id: Long) : CareRoute
@Serializable @SerialName("care/users/shift") data class CareUserServiceUserShiftRoute(val id: Long) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/is-same-as-day-before") data class IsSameAsDayBeforeRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/is-care-needed-this-day") data class IsCareNeededThisDayRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/is-care-needed-this-time") data class IsCareNeededThisTimeRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/what-slot-type") data class WhatSlotTypeRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/what-ideal-start") data class WhatIdealStartRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/what-earliest-start") data class WhatEarliestStartRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/what-latest-start") data class WhatLatestStartRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/what-duration-mins") data class WhatDurationMinsRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/what-staffs-required") data class WhatStaffsRequiredRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/what-gender") data class WhatGenderRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/what-max-late-mins") data class WhatMaxLateMinsRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/what-max-early-leave-min") data class WhatMaxEarlyLeaveMinRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/what-staffs-early-leave-count") data class WhatStaffsEarlyLeaveCountRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/what-permissioned-from") data class WhatPermissionedFromRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/what-permissioned-to") data class WhatPermissionedToRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/what-weight") data class WhatWeightRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/users/shift-wizard/what-reason") data class WhatReasonRoute(val id: Long, val slot: Int) : CareRoute
@Serializable @SerialName("care/tasks") data object CareTasksRoute : CareRoute
@Serializable @SerialName("care/chat") data object CareChatListRoute : CareRoute
@Serializable @SerialName("care/chat/thread") data class CareChatThreadRoute(val id: Long?) : CareRoute
@Serializable @SerialName("care/account") data object CareAccountRoute : CareRoute
@Serializable @SerialName("care/candidate-check") data object CareCandidateCheckRoute : CareRoute
@Serializable @SerialName("care/register/names") data object CareNamesRoute : CareRoute
@Serializable @SerialName("care/register/contact") data object CareContactRoute : CareRoute
@Serializable @SerialName("care/register/right-to-work") data object CareRightToWorkRoute : CareRoute
@Serializable @SerialName("care/register/sponsorship") data object CareSponsorshipRoute : CareRoute
@Serializable @SerialName("care/register/share-code") data object CareShareCodeRoute : CareRoute
@Serializable @SerialName("care/register/overseas") data object CareOverseasRoute : CareRoute
@Serializable @SerialName("care/register/dbs") data object CareDbsRoute : CareRoute
@Serializable @SerialName("care/register/trading") data object CareTradingRoute : CareRoute
@Serializable @SerialName("care/register/bank") data object CareBankRoute : CareRoute
@Serializable @SerialName("care/register/documents") data object CareDocumentsRoute : CareRoute
@Serializable @SerialName("care/register/history") data object CareHistoryRoute : CareRoute
@Serializable @SerialName("care/register/references") data object CareReferencesRoute : CareRoute
@Serializable @SerialName("care/register/health") data object CareHealthRoute : CareRoute
@Serializable @SerialName("care/register/equality") data object CareEqualityRoute : CareRoute
@Serializable @SerialName("care/register/video") data object CareVideoRoute : CareRoute
@Serializable @SerialName("care/register/review") data object CareReviewRoute : CareRoute
@Serializable @SerialName("care/register/password") data object CarePasswordRoute : CareRoute
@Serializable @SerialName("care/register/assessment") data object CareAssessmentRoute : CareRoute
@Serializable @SerialName("care/register/checklist") data object CareChecklistRoute : CareRoute
@Serializable @SerialName("care/register/no-slots") data object CareNoSlotsRoute : CareRoute
@Serializable @SerialName("care/register/done") data object CareDoneRoute : CareRoute

@Serializable @SerialName("money") data object MoneyHomeRoute : MoneyRoute
@Serializable @SerialName("money/amount") data object MoneyAmountRoute : MoneyRoute
@Serializable @SerialName("money/recipient") data object MoneyRecipientRoute : MoneyRoute
@Serializable @SerialName("money/phone") data object MoneyPhoneRoute : MoneyRoute
@Serializable @SerialName("money/identity") data object MoneyIdentityRoute : MoneyRoute
@Serializable @SerialName("money/pay") data object MoneyPayRoute : MoneyRoute
@Serializable @SerialName("money/review") data object MoneyReviewRoute : MoneyRoute
@Serializable @SerialName("money/receipt") data object MoneyReceiptRoute : MoneyRoute
@Serializable @SerialName("money/transactions") data object MoneyTransactionsRoute : MoneyRoute
@Serializable @SerialName("money/settings") data object MoneySettingsRoute : MoneyRoute

@Serializable @SerialName("editor") data object EditorRoute : Route

@Serializable @SerialName("line") data class LineRoute(val id: Int) : Route
