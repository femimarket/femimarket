package market.femi

import androidx.compose.animation.ContentTransform
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.navigation3.runtime.NavEntry
import androidx.navigation3.runtime.NavKey
import androidx.navigation3.ui.NavDisplay
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.full_company_name
import femi.app.shared.generated.resources.music_videos
import femi.app.shared.generated.resources.splash_care
import io.ktor.client.request.get
import io.ktor.client.statement.readRawBytes
import io.ktor.http.isSuccess
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.builtins.serializer
import market.femi.services.LogService
import market.femi.services.UiService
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
import market.femi.carer.chat.CareChatPost
import market.femi.carer.chat.CareChatThread
import market.femi.chat.ChatDemo
import market.femi.timesheet.TimesheetEntries
import market.femi.timesheet.TimesheetEntryEdit
import market.femi.timesheet.TimesheetStaff
import market.femi.timesheet.TimesheetVisitType
import market.femi.timesheet.TimesheetLongShift
import market.femi.timesheet.TimesheetStandardHours
import market.femi.timesheet.TimesheetSummary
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
import market.femi.models.ASSET_LIST_FILE_MIME_HCL
import market.femi.models.ASSET_LIST_FILE_PERMISSION_PUBLIC
import market.femi.models.AudioLine
import market.femi.services.AssetService
import market.femi.music.MusicSelect
import market.femi.music.MusicServers
import market.femi.music.MusicLogin
import market.femi.music.MusicStudio
import market.femi.music.song.ExtraProject
import market.femi.music.song.extract.ExtraLyrics
import market.femi.music.song.extract.ExtractGenre
import market.femi.music.song.extract.ExtractImage
import market.femi.music.song.extract.extracted.ExtractedGenre
import market.femi.music.song.extract.extracted.ExtractedImage
import market.femi.music.song.extract.extracted.ExtractedLyrics
import market.femi.music.studio.MusicLines
import market.femi.music.studio.MusicBlueprint
import market.femi.music.studio.MusicFaqs
import market.femi.music.studio.MusicScenes
import market.femi.ui.UiArgs
import market.femi.ui.UiBlock
import market.femi.ui.UiRun
import market.femi.ui.UiScreen
import market.femi.ui.number
import market.femi.ui.text
import market.femi.ui.uiBody

class RouterState(private val state: State): ActiveShowState() {
    private val log: LogService = createRealLogService("RouterState")
    val backStack = mutableStateListOf<NavKey>()
    val route by derivedStateOf {
        backStack.lastOrNull() as UiRoute?
    }
    var router by mutableStateOf<UiBlock?>(null)
    var routerError by mutableStateOf("")
    var routerId = 0L
    var tap = Rect.Zero
    val opened = mutableMapOf<NavKey, Rect>()
    fun navigateTo(route: Route) {
        if (backStack.lastOrNull() != route) {
            opened[route] = tap
            backStack.add(route)
        }
    }
    fun goBack() {
        if (backStack.size > 1) backStack.removeAt(backStack.lastIndex)
    }

    suspend fun readRouter() {
        if (routerId == 0L) routerId = hclFileId("router", "")
        val block = hclFile(routerId)
        if (block.kind != "router") error("the router's file does not hold a router block")
        router = block
        if (backStack.isEmpty()) backStack.add(UiRoute(block.literal("start"), 0, ""))
    }

    suspend fun hclFile(id: Long): UiBlock {
        val source = state.http.client.get("${state.kv.apiUrl}/$NAMESPACE_CARE/$id.hcl")
        if (!source.status.isSuccess()) error("the hcl file $id.hcl answered ${source.status}")
        val block = uiBody(AppJson.parseToJsonElement(state.uiService.hclToAst(namespace = NAMESPACE_CARE, bytes = source.readRawBytes()).decodeToString())).single { it is UiBlock }
        if (block !is UiBlock) error("the hcl file $id.hcl holds no block")
        return block
    }

    suspend fun hclFileId(kind: String, label: String): Long {
        val publicFiles = state.assetService.listFile(namespace = NAMESPACE_CARE, mime = ASSET_LIST_FILE_MIME_HCL, permission = ASSET_LIST_FILE_PERMISSION_PUBLIC, ops = AssetService.ListFile.OPS_MIME_EQ or AssetService.ListFile.OPS_PERMISSION_EQ)
        for (index in 0 until publicFiles.size) {
            val block = hclFile(publicFiles.id(index).toLong())
            if (block.kind == kind && (label.isEmpty() || block.label == label)) return publicFiles.id(index).toLong()
        }
        val files = state.assetService.listFile(namespace = NAMESPACE_CARE, mime = ASSET_LIST_FILE_MIME_HCL, ops = AssetService.ListFile.OPS_MIME_EQ)
        for (index in 0 until files.size) {
            if (files.permission(index) == ASSET_LIST_FILE_PERMISSION_PUBLIC) continue
            val block = hclFile(files.id(index).toLong())
            if (block.kind == kind && (label.isEmpty() || block.label == label)) return files.id(index).toLong()
        }
        error("none of the ${files.size} hcl files listed holds a $kind block $label")
    }

    fun screen(name: String): String {
        val router = router
        if (router == null) return name
        val named = router.blocks("route").singleOrNull { it.label == name }
        return if (named == null || named.attr("screen") == null) name else named.literal("screen")
    }

    fun transition(name: String?): UiBlock {
        val router = router
        if (router == null) error("the router is not read yet")
        val named = if (name == null) null else router.blocks("route").singleOrNull { it.label == name }
        val wanted = if (named == null) router.literal("default") else named.literal("transition")
        val found = router.blocks("transition").singleOrNull { it.label == wanted }
        if (found == null) error("no transition named $wanted in the router")
        return found
    }

    fun push(transition: UiBlock, key: NavKey?): ContentTransform = enter(transition, "enter", key) togetherWith exit(transition, "exit", key)

    fun pop(transition: UiBlock, key: NavKey?): ContentTransform = enter(transition, "pop_enter", key) togetherWith exit(transition, "pop_exit", key)

    private fun words(transition: UiBlock, name: String): List<String> {
        val value = UiRun(state, "router", 0, "").scope.eval(transition.required(name))
        return if (value is List<*>) value.map { text(it) } else listOf(text(value))
    }

    private fun millis(transition: UiBlock): Int = number(UiRun(state, "router", 0, "").scope.eval(transition.required("millis"))).toInt()

    private fun enter(transition: UiBlock, name: String, key: NavKey?): EnterTransition {
        val millis = millis(transition)
        return words(transition, name).fold(EnterTransition.None) { all, word ->
            all + when (word) {
                "grow_in" -> {
                    if (key == null) error("grow_in needs the route it opens")
                    val from = opened.getValue(key)
                    scaleIn(tween(millis), initialScale = from.width, transformOrigin = TransformOrigin(from.center.x, from.center.y))
                }
                "fade_in" -> fadeIn(tween(millis))
                "slide_in_from_end" -> slideInHorizontally(tween(millis)) { it }
                "slide_in_from_start" -> slideInHorizontally(tween(millis)) { -it }
                else -> error("no enter transition named $word")
            }
        }
    }

    private fun exit(transition: UiBlock, name: String, key: NavKey?): ExitTransition {
        val millis = millis(transition)
        return words(transition, name).fold(ExitTransition.None) { all, word ->
            all + when (word) {
                "shrink_out" -> {
                    if (key == null) error("shrink_out needs the route it closes")
                    val from = opened.getValue(key)
                    scaleOut(tween(millis), targetScale = from.width, transformOrigin = TransformOrigin(from.center.x, from.center.y))
                }
                "fade_out" -> fadeOut(tween(millis))
                "slide_out_to_end" -> slideOutHorizontally(tween(millis)) { it }
                "slide_out_to_start" -> slideOutHorizontally(tween(millis)) { -it }
                else -> error("no exit transition named $word")
            }
        }
    }

    val title by derivedStateOf {
        if (isMusicRoute) {
            Res.string.music_videos
        } else if (isCareRoute) {
            Res.string.splash_care
        } else {
            Res.string.full_company_name
        }
    }
    val subtitle by derivedStateOf {
        Res.string.full_company_name
    }
    val isCareRegisterRoute by derivedStateOf {
        val name = route?.name
        name != null && name.startsWith("care/register/")
    }
    val isCareRoute by derivedStateOf {
        val name = route?.name
        name != null && (name == "care" || name.startsWith("care/"))
    }
    val isMusicRoute by derivedStateOf {
        val name = route?.name
        name != null && (name == "music" || name.startsWith("music/"))
    }
    val isTimesheetRoute by derivedStateOf {
        val name = route?.name
        name != null && (name == "timesheet" || name.startsWith("timesheet/"))
    }

    fun openMusicApp() {
        openUi("music")
    }
    fun openMusicLogin() {
        openUi("music/login")
    }
    fun openLogin() {
        openUi("login")
    }
    fun openCare() {
        openUi("care/login")
    }
    fun openUi(name: String, a: Long = 0, b: String = "") {
        navigateTo(UiRoute(name, a, b))
    }
    fun openSettings() {
        openUi("settings")
    }
    fun openCareAccount() {
        openUi("care/account")
    }
    fun openCareRota() {
        openUi("care/rota")
    }
    fun openCareRotaSettings() {
        openUi("care/rota/settings")
    }

    fun openCareJobsExperience() {
        openUi("care/jobs/experience")
    }
    fun openCareJobsSkills() {
        openUi("care/jobs/skills")
    }
    fun openCareJobsHours() {
        openUi("care/jobs/hours")
    }
    fun openCareNames() {
        openUi("care/register/names")
    }
    fun openCareJobsShifts() {
        openUi("care/jobs/shifts")
    }
    fun openCareUncovered() {
        openUi("care/uncovered")
    }
    fun openCareAvailability() {
        openUi("care/availability")
    }
    fun openCareAvailabilityNew() {
        openUi("care/availability/new")
    }
    fun openCareServers() {
        openUi("care/servers")
    }
    fun openCareUserList() {
        openUi("care/users")
    }
    fun openCareTasks() {
        openUi("care/tasks")
    }
    fun openCareChatPost(chatId: Long, name: String, graphLinkType: UByte) {
        openUi("care/chat", chatId, "name = ${AppJson.encodeToString(String.serializer(), name)}\ngraph_link_type = $graphLinkType")
    }
    fun openCareChatThread(postId: Long) {
        openUi("care/chat/thread", postId)
    }
    fun openCareResume() {
        openUi("care/register/names")
    }
    fun openCareContact() {
        openUi("care/register/contact")
    }
    fun openCareRightToWork() {
        openUi("care/register/right-to-work")
    }
    fun openCareSponsorship() {
        openUi("care/register/sponsorship")
    }
    fun openCareShareCode() {
        openUi("care/register/share-code")
    }
    fun openCareOverseas() {
        openUi("care/register/overseas")
    }
    fun openCareDbs() {
        openUi("care/register/dbs")
    }
    fun openCareTrading() {
        openUi("care/register/trading")
    }
    fun openCareBank() {
        openUi("care/register/bank")
    }
    fun openCareDocuments() {
        openUi("care/register/documents")
    }
    fun openCareHistory() {
        openUi("care/register/history")
    }
    fun openCareReferences() {
        openUi("care/register/references")
    }
    fun openCareHealth() {
        openUi("care/register/health")
    }
    fun openCareEquality() {
        openUi("care/register/equality")
    }
    fun openCareVideo() {
        openUi("care/register/video")
    }
    fun openCareReview() {
        openUi("care/register/review")
    }
    fun openCarePassword() {
        openUi("care/register/password")
    }
    fun openCareAssessment() {
        openUi("care/register/assessment")
    }
    fun openCareChecklist() {
        openUi("care/register/checklist")
    }
    fun openCareNoSlots() {
        openUi("care/register/no-slots")
    }
    fun openCareDone() {
        openUi("care/register/done")
    }
    fun openMusicLyrics() {
        openUi("music/lyrics")
    }
    fun openMusicStudio() {
        openUi("music/studio")
    }
    fun openMusicServer() {
        openUi("music/servers")
    }
    fun openMusicSongs() {
        openUi("music/songs")
    }
    fun openMusicThemes(line: AudioLine) {
        state.scenes.pickLine(line)
        openUi("music/scenes")
    }

    fun openInfo(){
        if (isMusicRoute) {
            openMusicStudio()
        } else if (!isCareRoute) {
            openSettings()
        }
    }

    val careChatPost by derivedStateOf {
        backStack.filterIsInstance<UiRoute>().lastOrNull { it.name == "care/chat" }
    }

    val lineRouteAudioLine by derivedStateOf {
        val route = route ?: return@derivedStateOf null
        if (route.name != "line") return@derivedStateOf null
        state.data.audio?.lines?.getOrNull(route.a.toInt())
    }
}

val kotlinPages: Map<String, @Composable (State, UiRoute) -> Unit> = mapOf(
    "music" to { state, _ -> MusicLines(state) },
    "music/studio" to { state, _ -> MusicStudio(state) },
    "music/songs" to { state, _ -> MusicSelect(state) },
    "music/song/extract-genre" to { state, route -> ExtractGenre(state, route.a) },
    "music/song/extract-image" to { state, route -> ExtractImage(state, route.a) },
    "music/song/extra-lyrics" to { state, route -> ExtraLyrics(state, route.a) },
    "music/song/extra-project" to { state, route -> ExtraProject(state, route.a) },
    "music/song/extracted-genre" to { state, route -> ExtractedGenre(state, route.a) },
    "music/song/extracted-image" to { state, route -> ExtractedImage(state, route.a) },
    "music/song/extracted-lyrics" to { state, route -> ExtractedLyrics(state, route.a) },
    "music/servers" to { state, _ -> MusicServers(state) },
    "music/lyrics" to { state, _ -> MusicLines(state) },
    "music/faqs" to { state, _ -> MusicFaqs(state) },
    "music/blueprint" to { state, _ -> MusicBlueprint(state) },
    "music/scenes" to { state, _ -> MusicScenes(state) },
    "login" to { state, _ -> Login(state) },
    "music/login" to { state, _ -> MusicLogin(state) },
    "care/login" to { state, _ -> CareLogin(state) },
    "care/rules" to { state, _ -> CarerRules(state) },
    "settings" to { state, _ -> Settings(state) },
    "care/rota" to { state, _ -> CarerRota(state) },
    "timesheet" to { state, _ -> TimesheetEntries(state) },
    "timesheet/entry" to { state, route -> TimesheetEntryEdit(state, route.a) },
    "timesheet/entry/visit-type" to { state, _ -> TimesheetVisitType(state) },
    "timesheet/entry/long-shift" to { state, _ -> TimesheetLongShift(state) },
    "timesheet/entry/standard-hours" to { state, _ -> TimesheetStandardHours(state) },
    "timesheet/staff" to { state, _ -> TimesheetStaff(state) },
    "timesheet/summary" to { state, _ -> TimesheetSummary(state) },
    "care/rota/settings" to { state, _ -> CareRotaSettings(state) },
    "care/jobs" to { state, _ -> CareJobs(state) },
    "care/jobs/experience" to { state, _ -> CarerJobsExperience(state) },
    "care/jobs/skills" to { state, _ -> CarerJobsSkills(state) },
    "care/jobs/hours" to { state, _ -> CarerJobsHours(state) },
    "care/jobs/shifts" to { state, _ -> CarerJobsShifts(state) },
    "care/uncovered" to { state, _ -> CarerUncovered(state) },
    "care/availability" to { state, _ -> CarerAvailability(state) },
    "care/availability/new" to { state, _ -> CarerAvailabilityNew(state) },
    "care/servers" to { state, _ -> CareServers(state) },
    "care/users" to { state, _ -> CareUserList(state) },
    "care/tasks" to { state, _ -> CarerTasks(state) },
    "care/chat" to { state, route -> UiArgs(state, route) { args -> CareChatPost(state, args) } },
    "chat-demo" to { state, _ -> ChatDemo(state) },
    "chat-demo-1" to { state, _ -> market.femi.chat.ChatDemoFilterPage(state) },
    "chat-demo-2" to { state, _ -> market.femi.chat.ChatDemoSearchTokens(state) },
    "chat-demo-3" to { state, _ -> market.femi.chat.ChatDemoViews(state) },
    "care/account" to { state, _ -> CareAccount(state) },
    "care/candidate-check" to { state, _ -> CareCandidateCheck(state) },
    "care/register/names" to { state, _ -> CareNames(state) },
    "care/register/contact" to { state, _ -> CareContact(state) },
    "care/register/right-to-work" to { state, _ -> CareRightToWork(state) },
    "care/register/sponsorship" to { state, _ -> CareSponsorship(state) },
    "care/register/share-code" to { state, _ -> CareShareCode(state) },
    "care/register/overseas" to { state, _ -> CareOverseas(state) },
    "care/register/dbs" to { state, _ -> CareDbs(state) },
    "care/register/trading" to { state, _ -> CareTrading(state) },
    "care/register/bank" to { state, _ -> CareBank(state) },
    "care/register/documents" to { state, _ -> CareDocuments(state) },
    "care/register/history" to { state, _ -> CareHistory(state) },
    "care/register/references" to { state, _ -> CareReferences(state) },
    "care/register/health" to { state, _ -> CareHealth(state) },
    "care/register/equality" to { state, _ -> CareEquality(state) },
    "care/register/video" to { state, _ -> CareVideo(state) },
    "care/register/review" to { state, _ -> CareReview(state) },
    "care/register/password" to { state, _ -> CarePassword(state) },
    "care/register/assessment" to { state, _ -> CareAssessment(state) },
    "care/register/checklist" to { state, _ -> CareChecklist(state) },
    "care/register/no-slots" to { state, _ -> CareNoSlots(state) },
    "care/register/done" to { state, _ -> CareDone(state) },
    "care/carer-jobs" to { state, _ -> CareJobs(state) },
    "care/users/id" to { state, route -> CareUserId(state, route.a) },
    "care/chat/thread" to { state, route -> CareChatThread(state, route.a) },
    "care/users/name" to { state, route -> CareUserCreateUserName(state, if (route.a == 0L) null else route.a) },
    "care/users/date-of-birth" to { state, route -> CareUserDateOfBirth(state, route.a) },
    "care/users/availability" to { state, route -> CareUserServiceUserAvailability(state, route.a) },
    "care/users/shift" to { state, route -> CareUserServiceUserShift(state, route.a) },
    "care/users/shift-wizard/is-same-as-day-before" to { state, route -> UiArgs(state, route) { args -> IsSameAsDayBefore(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/is-care-needed-this-day" to { state, route -> UiArgs(state, route) { args -> IsCareNeededThisDay(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/is-care-needed-this-time" to { state, route -> UiArgs(state, route) { args -> IsCareNeededThisTime(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/what-slot-type" to { state, route -> UiArgs(state, route) { args -> WhatSlotType(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/what-ideal-start" to { state, route -> UiArgs(state, route) { args -> WhatIdealStart(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/what-earliest-start" to { state, route -> UiArgs(state, route) { args -> WhatEarliestStart(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/what-latest-start" to { state, route -> UiArgs(state, route) { args -> WhatLatestStart(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/what-duration-mins" to { state, route -> UiArgs(state, route) { args -> WhatDurationMins(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/what-staffs-required" to { state, route -> UiArgs(state, route) { args -> WhatStaffsRequired(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/what-gender" to { state, route -> UiArgs(state, route) { args -> WhatGender(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/what-max-late-mins" to { state, route -> UiArgs(state, route) { args -> WhatMaxLateMins(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/what-max-early-leave-min" to { state, route -> UiArgs(state, route) { args -> WhatMaxEarlyLeaveMin(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/what-staffs-early-leave-count" to { state, route -> UiArgs(state, route) { args -> WhatStaffsEarlyLeaveCount(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/what-permissioned-from" to { state, route -> UiArgs(state, route) { args -> WhatPermissionedFrom(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/what-permissioned-to" to { state, route -> UiArgs(state, route) { args -> WhatPermissionedTo(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/what-weight" to { state, route -> UiArgs(state, route) { args -> WhatWeight(state, route.a, number(args.getValue("slot")).toInt()) } },
    "care/users/shift-wizard/what-reason" to { state, route -> UiArgs(state, route) { args -> WhatReason(state, route.a, number(args.getValue("slot")).toInt()) } },
)

@Composable
fun Router(state: State){
    val nav = state.nav
    val top = nav.backStack.lastOrNull()
    LaunchedEffect(top) {
        try {
            nav.readRouter()
        } catch (e: Exception) {
            state.log.e(e) { "[Router] ${e.message}" }
            nav.routerError = e.toString()
        }
    }
    if (nav.router == null) {
        if (nav.routerError.isNotEmpty()) Text(nav.routerError, color = MaterialTheme.colorScheme.error)
        return
    }
    if (nav.backStack.isEmpty()) return
    NavDisplay(
        transitionSpec = { nav.push(nav.transition(null), null) },
        popTransitionSpec = { nav.pop(nav.transition(null), null) },
        predictivePopTransitionSpec = { nav.pop(nav.transition(null), null) },
        backStack = nav.backStack,
        onBack = { nav.goBack() },
        entryProvider = { key ->
            val route = key as UiRoute
            val transition = nav.transition(route.name)
            NavEntry(
                key,
                metadata = NavDisplay.transitionSpec { nav.push(transition, key) } +
                    NavDisplay.popTransitionSpec { nav.pop(transition, key) } +
                    NavDisplay.predictivePopTransitionSpec { _ -> nav.pop(transition, key) },
            ) {
                val screen = nav.screen(route.name)
                val page = if (screen == route.name) kotlinPages[route.name] else null
                Box(modifier = Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)) {
                    if (page != null) page(state, route) else UiScreen(state, screen, route.a, route.b)
                }
            }
        },
    )
}


@Serializable sealed interface Route : NavKey

@Serializable @SerialName("ui") data class UiRoute(val name: String, val a: Long, val b: String) : Route
