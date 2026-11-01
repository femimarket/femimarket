//package market.femi
//
//import market.femi.ui.Route
//import market.femi.ui.RouterState
//import androidx.compose.runtime.derivedStateOf
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableStateListOf
//import androidx.compose.runtime.mutableStateMapOf
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.graphics.Color
//import androidx.lifecycle.ViewModel
//import androidx.lifecycle.viewModelScope
//import com.russhwolf.settings.Settings
//import dev.shivathapaa.logger.api.Log
//import femi.app.shared.generated.resources.Res
//import femi.app.shared.generated.resources.menu_about_faqs
//import femi.app.shared.generated.resources.menu_about_storyboard
//import femi.app.shared.generated.resources.menu_import_directory
//import femi.app.shared.generated.resources.menu_select_audio
//import femi.app.shared.generated.resources.menu_setup
//import femi.app.shared.generated.resources.music_settings_blueprint
//import femi.app.shared.generated.resources.music_settings_faq
//import femi.app.shared.generated.resources.music_settings_import
//import femi.app.shared.generated.resources.music_settings_setup
//import femi.app.shared.generated.resources.music_settings_song
//import org.jetbrains.compose.resources.StringResource
//import kotlinx.coroutines.CoroutineScope
//import kotlinx.coroutines.Job
//import kotlinx.coroutines.async
//import kotlinx.coroutines.awaitAll
//import kotlinx.coroutines.coroutineScope
//import kotlinx.coroutines.flow.MutableSharedFlow
//import kotlinx.coroutines.flow.MutableStateFlow
//import kotlinx.coroutines.flow.SharedFlow
//import kotlinx.coroutines.flow.asSharedFlow
//import kotlinx.coroutines.launch
//import kotlinx.serialization.json.JsonObject
//import market.femi.carer.register.CareNamesState
//import market.femi.models.Audio
//import market.femi.models.AudioLine
//import market.femi.models.AudioQA
//import market.femi.models.Image
//import market.femi.models.Matrix
//import market.femi.models.Video
//import market.femi.models.XmpItem
//import market.femi.models.getAlignedLines
//import market.femi.music.studio.MusicLinesState
//import market.femi.services.ApiService
//import market.femi.services.AssetService
//import market.femi.services.AudioService
//import market.femi.carer.CarerCandidateCheckState
//import market.femi.carer.CareJobsState
//import market.femi.carer.rota.CareRotaSettingsState
//import market.femi.carer.rota.CareRotaState
//import market.femi.carer.chat.CareChatPostState
//import market.femi.carer.chat.CareChatThreadState
//import market.femi.rota.RotaGenerateState
//import market.femi.rota.RotaViewState
//import market.femi.rota.chat.RotaChatPostState
//import market.femi.rota.chat.RotaChatThreadState
//import market.femi.music.studio.MusicScenesState
//import market.femi.services.CareService
//import market.femi.services.CodecService
//import market.femi.services.DbService
//import market.femi.services.FakeAudioService
//import market.femi.services.FakeKvService
//import market.femi.services.FileService
//import market.femi.services.KvService
//import market.femi.services.LlmService
//import market.femi.services.LoggerService
//import market.femi.services.MetaService
//import market.femi.services.createRealApiService
//import market.femi.services.createRealAssetService
//import market.femi.services.GraphService
//import market.femi.services.createRealGraphService
//import market.femi.services.GeoService
//import market.femi.services.createRealGeoService
//import market.femi.services.LocaleService
//import market.femi.services.createRealLocaleService
//import market.femi.services.PaymentService
//import market.femi.services.createRealPaymentService
//import market.femi.services.UiService
//import market.femi.services.createRealUiService
//import market.femi.services.RotaService
//import market.femi.services.LogService
//import market.femi.services.createRealLogService
//import market.femi.services.createRealRotaService
//import market.femi.services.UiBridge
//import market.femi.services.createRealUiBridge
//import market.femi.services.createRealAudioService
//import io.github.vinceglb.filekit.FileKit
//import io.github.vinceglb.filekit.dialogs.FileKitType
//import io.github.vinceglb.filekit.dialogs.openFilePicker
//import io.github.vinceglb.filekit.name
//import io.github.vinceglb.filekit.readBytes
//import market.femi.music.MusicSongsState
//import market.femi.services.MusicService
//import market.femi.services.UserService
//import market.femi.services.ChatService
//import market.femi.services.HttpService
//import market.femi.services.createRealHttpService
//import market.femi.services.createRealMusicService
//import market.femi.services.createRealCareService
//import market.femi.services.createRealUserService
//import market.femi.services.createRealChatService
//import market.femi.services.createRealCodecService
//import market.femi.services.createRealDbService
//import market.femi.services.createRealFsService2
//import market.femi.services.createRealKvService
//import market.femi.services.createRealLmStudioLlmService
//import market.femi.services.createRealLoggerService
//import market.femi.models.UserListIdRef
//import market.femi.services.createRealMetaService
//import market.femi.state.CareLoginState
//import market.femi.state.MusicAboutState
//import kotlin.collections.set
//import kotlin.to
//
//interface IState {
//    val db: DbService
//    val api: ApiService
//    val fs: FileService
//    val meta: MetaService
//    val http: HttpService
//    val kv: Settings
//    val audio: AudioService
//    val media: CodecService
//    val logger: LoggerService
//    val llm: LlmService
//    val care: CareService
//    val user: UserService
//    val chat: ChatService
//    val musicService: MusicService
//    val assetService: AssetService
//    val graphService: GraphService
//    val geoService: GeoService
//    val localeService: LocaleService
//    val paymentService: PaymentService
//    val uiService: UiService
//    val rotaService: RotaService
//    val log: LogService
//    val uiBridge: UiBridge
//    var userListId: UserListIdRef
//    var musicUserListId: UserListIdRef
//    var timesheetUserListId: UserListIdRef
//    var rotaUserListId: UserListIdRef
//    var logUserListId: UserListIdRef
//}
//
//
//fun fakeState(): State {
//    return State(
//        kv = FakeKvService(),
//        audio = FakeAudioService()
//    )
//}
//
//
//class State(
//    override val logger: LoggerService = createRealLoggerService(),
//    override val kv: KvService = createRealKvService(),
//    override val llm: LlmService = createRealLmStudioLlmService(kv),
//    override val fs: FileService = createRealFsService2(kv),
//    override val audio: AudioService = createRealAudioService(),
//    override val db: DbService = createRealDbService(kv,logger),
//    override val meta: MetaService = createRealMetaService(kv,fs),
//    override val media: CodecService = createRealCodecService(kv),
//    override val api: ApiService = createRealApiService(kv,fs),
//    override val http: HttpService = createRealHttpService(kv),
//    override val care: CareService = createRealCareService(kv, http),
//    override val user: UserService = createRealUserService(kv, http),
//    override val chat: ChatService = createRealChatService(kv, http),
//    override val musicService: MusicService = createRealMusicService(kv, http),
//    override val assetService: AssetService = createRealAssetService(kv, http),
//    override val graphService: GraphService = createRealGraphService(kv, http),
//    override val geoService: GeoService = createRealGeoService(kv, http),
//    override val localeService: LocaleService = createRealLocaleService(kv, http),
//    override val paymentService: PaymentService = createRealPaymentService(kv, http),
//    override val uiService: UiService = createRealUiService(kv, http),
//    override val rotaService: RotaService = createRealRotaService(kv, http),
//    override val log: LogService = createRealLogService(kv, http),
//    override val uiBridge: UiBridge = createRealUiBridge(asset = assetService, care = care, chat = chat, geo = geoService, graph = graphService, locale = localeService, music = musicService, payment = paymentService, rota = rotaService, log = log, ui = uiService, user = user),
//    val startTracking: () -> Unit = {},
//    val stopTracking: () -> Unit = {},
//    val getLocation: suspend () -> Pair<Double, Double> = { error("this platform has no getLocation") },
////    val frameClock: FakeFrameClock = FakeFrameClock(),
//) :  IState, ViewModel() {
//    override var userListId by mutableStateOf(UserListIdRef(ByteArray(0)))
//    override var musicUserListId by mutableStateOf(UserListIdRef(ByteArray(0)))
//    override var timesheetUserListId by mutableStateOf(UserListIdRef(ByteArray(0)))
//    override var rotaUserListId by mutableStateOf(UserListIdRef(ByteArray(0)))
//    override var logUserListId by mutableStateOf(UserListIdRef(ByteArray(0)))
//    val tracker = MutableStateFlow(0.0 to 0.0)
//    val scope get() = viewModelScope
//    val data = ActiveData()
////    val dufs: FileService = RealDufsFsService(kv)
//    val nav = RouterState(this)
//    val header = HeaderState(this)
//    val footer = FooterState(this)
//    val theme = ActiveTheme(this)
//
//    val timeline = ActiveTimeline(this)
//
//
//    val music = MusicApp(this)
//    val careApp = CareApp(this)
//    val rotaApp = RotaApp(this)
//
//
//
//    var showMenu = ActiveShowState()
//    val setupDialog = SetupDialog(this)
//    val audioDialog = MusicSongsState(this)
//    val musicLines = MusicLinesState(this)
//    val lyricsDialog = EditLyricsDialogState(this)
//    val faqsDialog = FaqsState(this)
//    val socialMediaBlueprintDialog = SocialMediaBlueprintDialogState(this)
//    val scenes = MusicScenesState(this)
//
////    val activeData by mutableStateOf(ActiveFieldState())
//    var errorMessage by mutableStateOf<String?>(null)
//    var editMode by mutableStateOf(false)
//    var selectedTabIndex by mutableStateOf(0)
//    val videoTrimChanges = mutableStateMapOf<String, Video>()      // Studio.kt:325
//    val snapChange = mutableStateMapOf<String, Double>()           // Studio.kt:321
//    var unmutedVideoId by mutableStateOf<String?>(null)
//    val computedAudioStarts: Map<String, Double> by derivedStateOf {
//        val starts = mutableMapOf<String, Double>()
//        // group by project so two projects' clips pack on independent timelines (mirrors videosByProject).
//        data.projectVideos.groupBy { it.project }.forEach { (_, clipsInProject) ->
//            var currentStartMs = 0.0
//            clipsInProject.forEach { video ->
//                starts[video.id] = currentStartMs
//                // the staged edit wins over the persisted row so an in-flight trim/speed repacks live.
//                val activeVideo = videoTrimChanges[video.id] ?: video
//                // defensively avoid divide-by-zero on a 0/negative speed (mirrors the source guard).
//                val speedFactor = (activeVideo.speed.takeIf { it > 0 } ?: 100L) / 100.0
//                currentStartMs += (activeVideo.endMs - activeVideo.startMs) / speedFactor
//            }
//        }
//        starts
//    }
//    private val _effects = MutableSharedFlow<UiEffect>(extraBufferCapacity = 64, replay = 64)
//    val effects: SharedFlow<UiEffect> = _effects.asSharedFlow()
//
//    init {
//        // the ONE narrow handoff with the Jobs satellite: results flow back here to persist.
//        viewModelScope.launch {
////           snapshotFlow { activeAudio?.project }
////            jobs.results.collect { r ->
////                repo.upsert(videos = r.videos, images = r.images)
////                r.videos.forEach { videos[it.id] = it }
////                r.images.forEach { images[it.id] = it }
////                if (r.videos.isNotEmpty()) ui.emit(UiEffect.ClipsAdded(r.videos.size))
////            }
//        }
//    }
//
//
//    // ── user actions (intents) — the surface a journey test drives ──
//
//    fun loadProject(name: String) = viewModelScope.launch {
//        TODO("migrate from Studio.kt:516-540 — repo.videos(name)/images(name) → projectVideos/projectImages")
//    }
//
//    fun searchMedia() = viewModelScope.launch {
//        TODO("migrate from Viewport.kt:245 filterViewport — repo.searchAudios(...) honoring the filters above")
//    }
//
//    suspend fun upsertAudioAndReload(audio: Audio){
//        // every Audio field → its meta endpoint, in parallel (the server serializes writes,
//        // so concurrent posts are safe). Nullable fields are skipped when absent.
//        coroutineScope {
//            listOf(
//                async { meta.writeAudioId(audio.name, audio.id) },
//                async { meta.writeAudioBackedUp(audio.name, audio.backedUp.toString()) },
//                async { meta.writeAudioName(audio.name, audio.name) },
//                async { audio.error?.let { meta.writeAudioError(audio.name, it) } },
//                async { audio.genre?.let { meta.writeAudioGenre(audio.name, it) } },
//                async { meta.writeAudioImage(audio.name, audio.image) },
//                async { audio.like?.let { meta.writeAudioLike(audio.name, it.toString()) } },
//                async { audio.lyrics?.let { meta.writeAudioLyrics(audio.name, it) } },
//                async { audio.elevenLabsForcedAlignment?.let { meta.writeAudioElevenLabsForcedAlignment(audio.name, AppJson.encodeToString(it)) } },
//                async { audio.protagonist?.let { meta.writeAudioProtagonist(audio.name, it) } },
//                async { meta.writeAudioProject(audio.name, audio.project) },
//                async { audio.uid?.let { meta.writeAudioUid(audio.name, it) } },
//                async { meta.writeAudioAudioLines(audio.name, AppJson.encodeToString(audio.audioLines)) },
//                async { meta.writeAudioWordAlignments(audio.name, AppJson.encodeToString(audio.wordAlignments)) },
//                async { meta.writeAudioFaqs(audio.name, AppJson.encodeToString(audio.faqs)) },
//                async { audio.socialMediaBlueprint?.let { meta.writeAudioSocialMediaBlueprint(audio.name, it) } },
//                async { audio.video?.let { meta.writeAudioVideo(audio.name, it) } },
//                async { meta.writeAudioLyricTokens(audio.name, AppJson.encodeToString(audio.lyricTokens)) },
//            ).awaitAll()
//        }
//        db.upsert(audios = listOf(audio))
//        data.audios.map.clear()
//        data.audios.map.putAll(db.audios(audio.project).associateBy { it.id })
//    }
//
//    suspend fun readAudioMeta(name: String): Audio = coroutineScope {
//        // every Audio field ← its meta endpoint, in parallel — the per-field reads compose
//        // the Audio here (there is no model-level read on the server). Absent fields take
//        // the model's own defaults; id/image are the model's required fields, so a file
//        // without them throws, same contract as before.
//        val id = async { meta.readAudioId(name) }
//        val backedUp = async { meta.readAudioBackedUp(name) }
//        val audioName = async { meta.readAudioName(name) }
//        val error = async { meta.readAudioError(name) }
//        val genre = async { meta.readAudioGenre(name) }
//        val image = async { meta.readAudioImage(name) }
//        val like = async { meta.readAudioLike(name) }
//        val lyrics = async { meta.readAudioLyrics(name) }
//        val editedLyrics = async { meta.readAudioEditedLyrics(name) }
//        val elevenLabsForcedAlignment = async { meta.readAudioElevenLabsForcedAlignment(name) }
//        val protagonist = async { meta.readAudioProtagonist(name) }
//        val project = async { meta.readAudioProject(name) }
//        val uid = async { meta.readAudioUid(name) }
//        val audioLines = async { meta.readAudioAudioLines(name) }
//        val wordAlignments = async { meta.readAudioWordAlignments(name) }
//        val faqs = async { meta.readAudioFaqs(name) }
//        val socialMediaBlueprint = async { meta.readAudioSocialMediaBlueprint(name) }
//        val video = async { meta.readAudioVideo(name) }
//        val lyricTokens = async { meta.readAudioLyricTokens(name) }
//            Audio(
//                id = id.await()!!,
//                backedUp = backedUp.await() ?: false,
//                name = audioName.await() ?: "",
//                error = error.await(),
//                genre = genre.await(),
//                image = image.await()!!,
//                like = like.await(),
//                lyrics = lyrics.await(),
//                editedLyrics = editedLyrics.await(),
//                elevenLabsForcedAlignment = elevenLabsForcedAlignment.await(),
//                protagonist = protagonist.await(),
//                project = project.await() ?: "Default",
//                uid = uid.await(),
//                audioLines = audioLines.await(),
//                wordAlignments = wordAlignments.await(),
//                faqs = faqs.await().ifEmpty { Audio.emptyFaqs() },
//                socialMediaBlueprint = socialMediaBlueprint.await(),
//                video = video.await(),
//                lyricTokens = lyricTokens.await(),
//            )
//    }
//
//    fun setup() {
//        require(setupDialog.value)
//        setupDialog.hide()
//    }
//
//    fun play(name: String, fromSec: Double? = null, loop: LoopRegion? = null) = viewModelScope.launch {
//        timeline.loopRegion = loop
//        if (!fs.exists(name)) fs.writeBytes(name, fs.readBytes(name))
//        audio.play(kv.withFsUrl(name), fromSec, loop)
//    }
//
//    var isWorking by mutableStateOf(false)
//
//
////    val isWorking: Boolean by derivedStateOf {
////
////        importDialog.isImporting or header.loader.isWorking
////    }
//
//
//
//    fun alignLyrics(audioId: String) = viewModelScope.launch {
//        val audio = data.audios.map[audioId] ?: return@launch
//        val lyrics =
//            audio.editedLyrics ?: audio.lyrics ?: return@launch   // alignment needs the lyrics
//        data.action.isAligning = true
//        runCatching {
//            val words = api.forceAlign(lyrics, audio.name)
//            meta.writeAudioWordAlignments(audio.name, AppJson.encodeToString(words))
//            val updated = audio.copy(wordAlignments = words)
//            db.upsert(audios = listOf(updated))
//            data.audios.map[audioId] = updated
//            _effects.tryEmit(UiEffect.LyricsAligned(words.size))
//        }.onFailure {
//            Log.e("[alignLyrics] $it")
//            _effects.tryEmit(UiEffect.OperationFailed(OperationKind.ALIGN))
//        }
//        data.action.isAligning = false
//    }
//
//    /** As the user types — transient only. No repo write, no id3 write. */
//    fun editLyricsDraft(text: String) {
//        data.draft.lyricsDraft = text
//    }
//
//    /**
//     * The durable transition: draft → `editedLyrics`. Writes the FILE first (the source of truth,
//     * §PLAN FS-as-truth) so a failed write can't leave a "saved" edit that the next reload wipes;
//     * then updates the repo + in-memory cache. On failure the edit stays a draft and an error surfaces.
//     */
//    fun commitLyrics(audioId: String) = viewModelScope.launch {
//        val audio = data.audios.map[audioId] ?: return@launch
//        // nothing typed → nothing to commit:
//        val editedLyrics = data.draft.lyricsDraft ?: return@launch
//        data.action.isSavingLyrics = true
//        runCatching {
//            // File FIRST (durable truth) — the "edited"-descriptor frame, original untouched:
//            val bytes = fs.readBytes(audio.name)
//            meta.writeAudioEditedLyrics(audio.name, editedLyrics)
//            // then the cache (DB + in-memory):
//            val updated = audio.copy(editedLyrics = editedLyrics)
//            db.upsert(audios = listOf(updated))
//            data.audios.map[audioId] = updated
//            // clear the draft only once it's saved:
//            data.draft.lyricsDraft = null
//        }.onFailure { _effects.tryEmit(UiEffect.OperationFailed(OperationKind.COMMIT_LYRICS)) }
//        data.action.isSavingLyrics = false
//    }
//
//    fun editAudioLine(index: Int, text: String) {
//        TODO("migrate from Studio.kt:2528-2553 — replace line in activeAudio.audioLines, persist")
//    }
//
//    fun trimVideo(id: String, deltaMs: Double) {
//        TODO("migrate from Timeline.kt:394-424 drag math into videoTrimChanges")
//    }
//
//    fun saveTrims(audioId: String) {
//        // dispatch a MuxJob to the Jobs satellite; results come back via the init collector.
//        TODO("migrate from Studio.kt:2349-2393 muxTrimSave — build MuxJob from videoTrimChanges, jobs.execute(it)")
//    }
//
//    fun generateImageForLine(audioId: String, lineIndex: Int, prompt: String) {
//        // jobs.execute(ImageGenJob(...))
//        TODO("build ImageGenJob (see AsyncJob.kt:220-301) and dispatch to jobs")
//    }
//
//    fun runStoryboard(audioId: String) {
//        TODO("migrate from Studio.kt:1439-1456 storyboardPipeline — fan out ImageGenJobs to jobs")
//    }
//
//    fun requestFinalCut(audioId: String) {
//        TODO("build MuxJob from projectVideos and dispatch to jobs")
//    }
//
//    fun deleteMedia(videos: List<Video> = emptyList(), audios: List<Audio> = emptyList()) =
//        viewModelScope.launch {
//            TODO("migrate from Viewport.kt:32 deleteData — repo.delete(...) then drop from the maps")
//        }
//
////    /** Play the active clip — hands bytes to the Playback satellite. */
////    fun playActive() = viewModelScope.launch {
////        val a = activeAudio ?: return@launch
////        playback.setClip(files.readBytes(a.name))
////        // playback.play(fromMs, loop)  ← compute bounds, see Studio.kt:769-803
////    }
////
////    /** Rehydrate from the repo — the assertion that proves data persisted through the port. */
////    suspend fun loadFromRepo() {
////        audios.clear(); repo.audios().forEach { audios[it.id] = it }
////        videos.clear(); repo.videos().forEach { videos[it.id] = it }
////    }
//
//
////    val jobs = JobsViewModel(gen, codec, ids)
////    val playback = PlaybackViewModel(audioEngine, frameClock)
////    val workspace = WorkspaceViewModel(repo, files, gen, meta, settings, secrets, ids, jobs, playback)
////
////    /**
////     * The effects the UI would have shown. NOT a peek into any impl — it's a real subscriber to
////     * workspace.effects, the single output stream the host UI collects
////     * (LaunchedEffect { vm.effects.collect { snackbar(it) } }), with Jobs' effects already folded
////     * in. Call before the journey so the subscription is live when effects fire, then assert.
////     */
////    val effects = mutableListOf<UiEffect>()
////    fun observeEffects(scope: CoroutineScope) {
////        scope.launch { workspace.effects.collect { effects += it } }
////    }
//}
//
//
//class ActiveEdits {
//    var video by mutableStateOf<Video?>(null)
//    var image by mutableStateOf<Image?>(null)
//    var audio by mutableStateOf<Audio?>(null)
//    var file by mutableStateOf<XmpItem?>(null)
//}
//
//
//data class MemoryFile(val name: String, val bytes: ByteArray) {
//    override fun equals(other: Any?) = this === other
//    override fun hashCode() = name.hashCode()
//}
//
//data class WordAlignmentDraft(
//    val audioId: String,
//    val index: Int,
//    val start: Double,
//    val end: Double
//)
//
//data class QueryFilter(
//    val indexName: String,
//    val value: String
//)
//
//class ActiveFilters {
//
//    // 1. Search Queries
//    var video by mutableStateOf<QueryFilter?>(null)
//    var audio by mutableStateOf<QueryFilter?>(null)
//    var image by mutableStateOf<QueryFilter?>(null)
//    var file by mutableStateOf<QueryFilter?>(null)
//    var matrix by mutableStateOf<QueryFilter?>(null) // 👉 Added
//
//    // 2. Selected Projects
//    var audioSearchLikedOnly by mutableStateOf(true)
//    var audioSearchProjects by mutableStateOf(true)
//
//
//    var videoProject by mutableStateOf<String?>(null)
//    var audioProject by mutableStateOf<String?>(null)
//    var fileProject by mutableStateOf<String?>(null)
//    var imageProject by mutableStateOf<String?>(null)
//
//    var audioProtagonist by mutableStateOf<String?>(null)
//}
//
//
//class ActiveProjects {
//    var projectName by mutableStateOf<String?>(null)
//    var images by mutableStateOf<List<Image>>(emptyList())
//    var videos by mutableStateOf<List<Video>>(emptyList())
////    var videos2 by mutableStateOf<Array<Video2>>(emptyArray())
//}
//
//
//
//
//class MusicApp(private val state: State){
//    val settings = listOf(
//        Res.string.menu_setup,
//        Res.string.menu_import_directory,
//        Res.string.menu_select_audio,
//        Res.string.menu_about_faqs,
//        Res.string.menu_about_storyboard,
//    )
//    val settingsIcons = listOf(
//        Res.drawable.music_settings_setup,
//        Res.drawable.music_settings_import,
//        Res.drawable.music_settings_song,
//        Res.drawable.music_settings_faq,
//        Res.drawable.music_settings_blueprint,
//    )
//
//    val about = MusicAboutState(state)
//}
//
//class CareApp(private val state: State){
//    val candidateCheck = CarerCandidateCheckState(state)
//
//    val login = CareLoginState(state)
//
//    val jobs = CareJobsState(state)
//
//    val careRotaState = CareRotaState(state)
//
//    val careChatPostState = CareChatPostState(state)
//
//    val careChatThreadState = CareChatThreadState(state)
//
//    val careRotaSettingsState = CareRotaSettingsState(state)
//
//    val names = CareNamesState(state)
//
//    val about = MusicAboutState(state)
//}
//
//class RotaApp(private val state: State){
//    val rotaChatPostState = RotaChatPostState(state)
//
//    val rotaChatThreadState = RotaChatThreadState(state)
//
//    val rotaGenerateState = RotaGenerateState(state)
//
//    val rotaViewState = RotaViewState(state)
//}
//
//class ActiveTimeline(private val state: State){
//    var loopRegion by mutableStateOf<LoopRegion?>(null)
//    val activeAudioLines by derivedStateOf {
//        val inMs = loopRegion?.inMs
//        val outMs = loopRegion?.outMs
//        if (inMs != null && outMs != null) {
//            state.data.audio?.lines.orEmpty().filter { it.startMs in inMs..<outMs }
//        } else {
//            val active = if (state.data.audio?.lines.orEmpty().isEmpty()) null
//            else state.data.audio?.lines?.lastOrNull { it.startMs <= state.audio.positionSec } ?: state.data.audio?.lines!!.first()
//            listOfNotNull(active)
//        }
//    }
//}
//
//
//class ActiveTheme(private val state: State) {
//    private val careSeed = Color(0xFF00897B)          // teal — care
//    private val musicBaselineSeed = Color(0xFFE91E63) // pink, until a song seeds it
//    private val timesheetSeed = Color(0xFF3F51B5)
//    private val rotaSeed = Color(0xFF2E7D32)
//
//    private val musicSeed: Color by derivedStateOf {
//        state.data.audio?.current?.let { audio ->
//            val hue = ((audio.id.hashCode() % 360) + 360) % 360
//            Color.hsv(hue.toFloat(), 0.55f, 0.72f)
//        } ?: musicBaselineSeed
//    }
//    val uiSeeds = mutableStateMapOf<String, Color>()
//    val seedColor: Color? by derivedStateOf {
//        val route = state.nav.route
//        val own = if (route == null) null else uiSeeds[route.name]
//        if (own != null) {
//            own
////        } else if (state.nav.isCareRoute) {
////            careSeed
////        } else if (state.nav.isMusicRoute) {
////            musicSeed
////        } else if (state.nav.isTimesheetRoute) {
////            timesheetSeed
////        } else if (state.nav.isRotaRoute) {
////            rotaSeed
//        } else {
//            null
//        }
//    }
//}
//
//
//
//class ActiveAudio(initialAudio: Audio) {
//    var current by mutableStateOf(initialAudio)
//    val id: String get() = current.id
//    val lines: List<AudioLine> by derivedStateOf {
//        deriveLines(current)
//    }
//
//    private fun deriveLines(audio: Audio): List<AudioLine> = when {
//        audio.audioLines.isNotEmpty() -> audio.audioLines
//        audio.wordAlignments.isNotEmpty() -> audio.getAlignedLines()
//            .mapIndexed { index, alignedLine ->
//                AudioLine(
//                    id = index,
//                    text = alignedLine.text,
//                    startMs = alignedLine.start,
//                    expands = emptyList(),
//                    themes = emptyList(),
//                    scenes = emptyList(),
//                )
//            }
//
//        else -> emptyList()
//    }
//}
//
//
//open class ActiveShowState(val load:(Boolean) -> Unit = {}, private val onShow: () -> Unit = {}) {
//    private var state by mutableStateOf(false)
//    // Change this to a standard property read/write
//    var value: Boolean
//        get() = state
//        set(v) {
//            state = v
//        }
//    fun click() {
//        state = true
//        onShow()
//    }
//    fun hide() {
//        state = false
//    }
//    fun toggle(){
//        state = !state
//    }
//
//    var isWorking by mutableStateOf(false)
//    var err by mutableStateOf("")
//
////    fun working(
////        scope: CoroutineScope,
////        logger: LoggerService,
////        name: String,
////        body: suspend () -> Unit
////    ) = scope.launch {
////        isWorking = true
////        err = ""
////        try {
////            body()
////        } catch (e: Exception) {
////            logger.e(e) { "[$name]" }
////            err = e.toString()
////        } finally {
////            isWorking = false
////        }
////    }
//
//    fun working(
//        scope: CoroutineScope,
//        logger: LoggerService,
//        name: String,
//        requireShown: Boolean = true,
//        setWorking: (Boolean) -> Unit = { isWorking = it; load(it) },
//        body: suspend () -> Unit
//    ) = scope.launch {
//        setWorking(true)
//        err = ""
//        try {
//            if (requireShown) require(value) { "[$name] dialog not shown" }
//            body()
//        } catch (e: Exception) {
//            logger.e(e) { "[$name]" }
//            err = e.toString()
//        } finally {
//            setWorking(false)
//        }
//    }
//}
//
//
//class ActiveFieldState(s: String="") {
//    private var state by mutableStateOf(s)
//    val value: String get() = state
//    fun type(s: String) {
//        state = s
//    }
//    fun clear() {
//        state = ""
//    }
//}
//
//class ActiveObjectState<T> {
//    private var state by mutableStateOf<T?>(null)
//    val value: T? get() = state
//    fun select(s: T) {
//        state = s
//    }
//    fun clear() {
//        state = null
//    }
//}
//
//class SetupDialog(state: State) : ActiveShowState(onShow = { state.showMenu.hide() })
//
//data class SplashPage(val title: StringResource, val route: Route)
//
//
//
//
//class EditLyricsDialogState(val state: State) : ActiveShowState(onShow = { state.showMenu.hide() }) {
//    val lyrics = ActiveFieldState(state.data.audio?.current?.lyrics().orEmpty())
//    var isSaving by mutableStateOf(false)
//    fun confirmLyrics() = state.scope.launch {
//        isSaving = true
//        try {
//            if (lyrics.value.isNotBlank() && state.data.audio!!.current.lyrics() != lyrics.value) {
//                state.data.audio!!.current = state.data.audio!!.current.copy(editedLyrics = lyrics.value)
//                state.upsertAudioAndReload(state.data.audio!!.current)
//            }
//        } catch (e: Exception) {
//            state.logger.e { "[confirmLyrics] $e" }
//        } finally {
//            isSaving = false
//            lyrics.clear()
//        }
//    }
//}
//
//class FaqsState(
//    private val state: State,
//    private val logger: LoggerService=createRealLoggerService("AboutFaqsDialogState")
//) : ActiveShowState(onShow = { state.showMenu.hide() }) {
//    val current: List<AudioQA> by derivedStateOf {
//        state.data.audio?.current?.faqs ?: Audio.emptyFaqs()
//    }
//    private var edited by mutableStateOf<List<AudioQA>?>(null)
//
//    var faqs: List<AudioQA>
//        get() = edited ?: current      // untouched → always the live model
//        set(value) { edited = value }
//
//    var isExpanded = ActiveShowState()
//    fun editQuestion(value:String, index: Int){
//        faqs = faqs.toMutableList()
//            .also { it[index] = it[index].copy(question = value) }
//    }
//    fun editAnswer(value:String, index: Int){
//        faqs = faqs.toMutableList()
//            .also { it[index] = it[index].copy(answer = value) }
//    }
//
//    fun generateFaqs(): Job = working(state.scope, logger, ::generateFaqs.name) {
//        val prompt = """
//        Analyze the following lyrics and generate exactly 10 distinct, insightful questions about the track's protagonist, themes, setting, and narrative arc.
//        Output strictly as a numbered list from 1 to 10.
//
//        Lyrics:
//        ${state.data.audio!!.current.lyrics()}
//    """.trimIndent()
//        val response = state.llm.generateText(prompt)
//        val newQuestions = response.lines()
//            .map { it.trim() }
//            .filter { it.matches(Regex("^\\d+\\..+")) }
//            .map { it.substringAfter(".").trim() }
//
//        require(newQuestions.size == 10) { "AI did not return exactly 10 questions. Please try again." }
//
//        val updatedQas = newQuestions.mapIndexed { i, q ->
//            faqs.getOrNull(i)?.copy(question = q)
//                ?: AudioQA(question = q, answer = "")
//        }
//        val finalQas = (updatedQas + List(10) {
//            AudioQA(
//                question = "",
//                answer = ""
//            )
//        }).take(10)
//        faqs = finalQas
//    }
//
//    fun confirm(): Job = working(state.scope, logger, ::confirm.name) {
//        state.data.audio!!.current = state.data.audio!!.current.copy(faqs = faqs)
//        state.upsertAudioAndReload(state.data.audio!!.current)
//        edited = null      // disarm the override — next open tracks the live model again
//        hide()
//    }
//
//    fun cancel() {
//        edited = null      // discard edits — cancel changes nothing
//        hide()
//    }
//}
//
////val prompt = """
////            Please describe the vibe or energy of these lyrics:
////
////            $formattedQas
////        """.trimIndent()
//
//class SocialMediaBlueprintDialogState(
//    val state: State,
//    private val logger: LoggerService=createRealLoggerService("SocialMediaBlueprintDialogState")
//) : ActiveShowState(onShow = { state.showMenu.hide() }) {
//    val current by derivedStateOf {
//        state.data.audio?.current?.socialMediaBlueprint ?: ""
//    }
//    private var edited by mutableStateOf("")
//    var blueprint
//        get() = edited.ifBlank { current }      // untouched → always the live model
//        set(value) { edited = value }
//    var isExpanded = ActiveShowState()
//
//    fun generateBlueprint(): Job = working(state.scope, logger, ::generateBlueprint.name) {
//        require(state.data.audio?.current?.faqs !== null)
//        val faqs = state.data.audio?.current?.faqs!!
//        val formattedQas = faqs.joinToString("\n\n") { "Q: ${it.question}\nA: ${it.answer}" }
//        //        val prompt = """
////            Based on the following questions and answers about a music track, generate a comprehensive, detailed 'About' section for the track.
////            This should be a cohesive summary exploring the protagonist, themes, setting, and narrative arc in a long, unstructured format.
////
////            $formattedQas
////        """.trimIndent()
//        val prompt = """
//            i gave prompt of i want to make a post to multiple platforms about a song. Each platform gets following perspective: - What is song about as creator - Your feedback as creator - Snapshot perspective from moment in lyric - How you went about creating song and inspirations - Couples one liner memes derived from song In order to do this, instead of answering these questions one by one. I figured it'll be better if i told AI to ask me questions to more fluidly transfer context and mind state to understand beyond fixed questions. I've been thinking about how to do this deterministically. I'm thinking have AI ask me 10 questions then have json object with 10 - 20 fields representing aspects deduced from questionning. Then I can use that object to derive the actual wording to post to each platform.
//            Please just return formatted json as reponse nothing more nothing less.
//
//            $formattedQas
//        """.trimIndent()
//        val res = state.llm.generateText(prompt)
//        require(runCatching { AppJson.parseToJsonElement(res) }.getOrNull() is JsonObject) { "LLM did not return a JSON object: $res" }
//        blueprint = res
//    }
//
//    fun confirm(): Job = working(state.scope, logger, ::confirm.name) {
//        with(state.data.audio!!) {
//            current = current.copy(
//                socialMediaBlueprint = blueprint
//            )
//            println("the bluepint ${current.socialMediaBlueprint}")
//            state.upsertAudioAndReload(current)
//            println("blueprint saved")
//        }
//        blueprint = ""
//        hide()
//    }
//
//    fun cancel() {
//        edited = ""      // discard edits — cancel changes nothing
//        hide()
//    }
//}
//
//
//
//
//
//
//class StoryboardState(val state: State)  {
//    var isProcessing by mutableStateOf(false)
//
//
//    fun process(){
//
//    }
//}
//
//
////
////class ActiveShow {
////    var showMenu = ActiveShowState()
////    var showStoryboardDialog = ActiveShowState() { showMenu.hide() }
////    var showSettingsDialog = ActiveShowState() { showMenu.hide() }
////    var showVeoPromptDialog = ActiveShowState() { showMenu.hide() }
////    var showProjectLibraryDialog = ActiveShowState() { showMenu.hide() }
////    var showNewAudioDialog by mutableStateOf<String?>(null)
////    var showSunoSyncDialog = ActiveShowState() { showMenu.hide() }
////    var showMatrixLibraryDialog = ActiveShowState() { showMenu.hide() }
////    var showExportDialog = ActiveShowState() { showMenu.hide() }
//////    var selectAudio = ActiveSelectAudioDialog  {showMenu.hide() }
////    var showImportFilesDialog = ActiveShowState() { showMenu.hide() }
////    var showForm = ActiveShowState() { showMenu.hide() }
////    var showProtagonistDialog = ActiveShowState() { showMenu.hide() }
////    var showLyricsDialog = ActiveShowState() { showMenu.hide() }
////    var showAboutDialog = ActiveShowState() { showMenu.hide() }
////    var showElevenLabsDialog = ActiveShowState() { showMenu.hide() }
////    var showWordAlignmentDialog = ActiveShowState() { showMenu.hide() }
////    var showQwen3AsrDialog = ActiveShowState() { showMenu.hide() }
////    var showLmStudioDialog = ActiveShowState() { showMenu.hide() }
////    var showKeysConfigDialog = ActiveShowState() { showMenu.hide() }
////    var showSequenceEditor = ActiveShowState() { showMenu.hide() }
////
////
////}
//
//class ActiveAction {
//    var isSelectingAudio by mutableStateOf(false)
//    var isAligning by mutableStateOf(false)
//    var isSavingLyrics by mutableStateOf(false)
//    var isSavingAlignment by mutableStateOf(false)
//    var isSavingProtagonist by mutableStateOf(false)
//    var isDirectoryConnected by mutableStateOf(false)
//    var isSavingAbout by mutableStateOf(false)
//    var isGeneratingAbout by mutableStateOf(false)
//}
//
//class ActiveDraft {
//    var lyricsDraft by mutableStateOf<String?>(null)
//    var wordAlignmentDraft by mutableStateOf<WordAlignmentDraft?>(null)
//    var protagonistDraft by mutableStateOf<MemoryFile?>(null)
//}
//
////class ActiveField {
////    var filters by mutableStateOf(ActiveFieldState())
////    var lyricsDraft by mutableStateOf<String?>(null)
////    var wordAlignmentDraft by mutableStateOf<WordAlignmentDraft?>(null)
////    var protagonistDraft by mutableStateOf<MemoryFile?>(null)
////}
//
//class StateAudios {
//    val map = mutableStateMapOf<String, Audio>()
//    val list: List<Audio> by derivedStateOf {
//        map.values.toList()
//    }
//}
//
//class StateImages {
//    val map = mutableStateMapOf<String, Image>()
//    val list: List<Image> by derivedStateOf {
//        map.values.toList()
//    }
//    val leemImageMap by derivedStateOf {
//        list.groupBy { "${it.audioLineText}|${it.theme}" }
//    }
//}
//
//class StateVideos {
//    val map = mutableStateMapOf<String, Video>()
//    val list: List<Video> by derivedStateOf {
//        map.values.toList()
//    }
//    val linstVideos by derivedStateOf  {
////        val groupedResult = flib.groupVideosByAudio(activeProject.videos)
//        val grouped = list.groupBy { it.audioLineId.toString() }
////        println("[diag] linstVideos: totalVideos=${activeProject.videos.size}, keyCount=${grouped.keys.size}, sampleKeys=${grouped.keys.take(3).toList()}")
//        grouped
//    }
//}
//
//class ActiveData(onShow: () -> Unit = {}) {
//    var filters by mutableStateOf<ActiveFilters>(ActiveFilters())
//    var edits by mutableStateOf<ActiveEdits>(ActiveEdits())
//    var projects by mutableStateOf<ActiveProjects>(ActiveProjects())
//
//    var videos = StateVideos()
//    var audios = StateAudios()
//    var images = StateImages()
//    var files_ = mutableStateMapOf<Int, XmpItem>()
//    var matrixs = mutableStateMapOf<String, Matrix>()
//
//
//    var audio by mutableStateOf<ActiveAudio?>(null)
//    private val cost by derivedStateOf {
//        val lines = audio?.lines ?: return@derivedStateOf Cost() to emptyMap()
//        val leem = images.leemImageMap
//        val map = audio?.lines?.associateWith { line ->
//            Cost().apply {
//                calculate(listOf(line), leem)
//            }
//        } ?: emptyMap()
//        val total = Cost().apply {
//            calculate(lines, leem)
//        }
//        total to map
//    }
//    val totalCost: Cost
//        get() = cost.first
//    val lineCostMap: Map<AudioLine, Cost>
//        get() = cost.second
//
////    var projectName by mutableStateOf<String?>(null)
//    val projectVideos = mutableStateListOf<Video>()
//    val projectImages = mutableStateListOf<Image>()
//
//    var activeSequence by mutableStateOf<Video?>(null)
//
//    val leemImageMap: Map<String, List<Image>> by derivedStateOf {
//        images.list.groupBy { "${it.audioLineText}|${it.theme}" }
//    }
//
//    val draft by mutableStateOf(ActiveDraft())
//    val action by mutableStateOf(ActiveAction())
////    val dialogs by mutableStateOf(ActiveShow())
//
//    private fun deriveLines(audio: Audio): List<AudioLine> = when {
//        audio.audioLines.isNotEmpty() -> audio.audioLines
//        audio.wordAlignments.isNotEmpty() -> audio.getAlignedLines()
//            .mapIndexed { index, alignedLine ->
//                AudioLine(
//                    id = index,
//                    text = alignedLine.text,
//                    startMs = alignedLine.start,
//                    expands = emptyList(),
//                    themes = emptyList(),
//                    scenes = emptyList(),
//                )
//            }
//
//        else -> emptyList()
//    }
//}
//
//class Cost {
//    private val expandCost = 0.01
//    private val sceneCost = 0.01
//    private val imageCost = 0.10
//    val videoCost = 3.2
//
//    var expands by mutableStateOf(0)
//    var scenes by mutableStateOf(0)
//    var images by mutableStateOf(0)
//
//    var missingExpands by mutableStateOf(0)
//    var missingScenes by mutableStateOf(0)
//    var missingImages by mutableStateOf(0)
//
//    val completion: Int get() {
//        val completed = expands + scenes + images
//        val total = completed + missingExpands + missingScenes + missingImages
//        return if (total > 0) ((completed.toFloat() / total) * 100).toInt() else 0
//    }
//
//    val expandsCost get() = expands * expandCost
//    val scenesCost get() = scenes * sceneCost
//    val imagesCost get() = images * imageCost
//    val missingExpandsCost get() = missingExpands * expandCost
//    val missingScenesCost get() = missingScenes * sceneCost
//    val missingImagesCost get() = missingImages * imageCost
//
//    val totalCost get() = expandsCost + scenesCost + imagesCost
//    val totalPendingCost get() = missingExpandsCost + missingScenesCost + missingImagesCost
//
//    fun calculate(audioLines: List<AudioLine>, imageMap: Map<String, List<Image>>) {
//        var tempExpand = 0
//        var tempScene = 0
//        var tempImage = 0
//        var tempMissingExpand = 0
//        var tempMissingScene = 0
//        var tempMissingImage = 0
//        audioLines.forEach { line ->
//            line.themes.forEachIndexed { index, theme ->
//                if (theme.theme.isNotBlank()) {
//                    // Count Expands
//                    if (theme.expand.isNullOrBlank()) {
//                        tempMissingExpand++
//                    } else {
//                        tempExpand++
//                    }
//
//                    // Count Scenes
//                    if (theme.scene.isNullOrBlank()) {
//                        tempMissingScene++
//                    } else {
//                        tempScene++
//                    }
//
//                    // Count Images
//                    if (!imageMap.containsKey("${line.text}|${theme.theme}")) {
//                        tempMissingImage++
//                    } else {
//                        tempImage++
//                    }
//                }
//            }
//        }
//        expands = tempExpand
//        scenes = tempScene
//        images = tempImage
//        missingExpands = tempMissingExpand
//        missingScenes = tempMissingScene
//        missingImages = tempMissingImage
//    }
//}
//
//
//
//const val TEST_FS_URL = "https://femi.market"
//const val TEST_DB_URL = "https://db.femi.market"
//const val TEST_CODEC_URL = "https://codec.femi.market"
//const val TEST_META_URL = "https://meta.femi.market"
//const val TEST_LLM_URL = "https://llm.femi.market"
//const val TEST_API_URL = "https://femi.market"
//const val NAMESPACE_CARE = "care"
//const val NAMESPACE_MUSIC = "music"
//const val NAMESPACE_TIMESHEET = "timesheet"
//const val NAMESPACE_ROTA = "rota"
//const val NAMESPACE_LOG = "log"
//const val NAMESPACE_ASSET = "asset"
//const val TEST_DB_USER = "admin"
//const val TEST_DB_PASS = "abc123"
//const val TEST_USERNAME = ""
//const val TEST_PASSWORD = ""
//const val TEST_CANDIDATE_ID = ""
//const val TEST_MATCH_SESSION_ID = ""
//const val ID = "4"
//const val FS_URL_KEY = "FS_URL_KEY$ID"
//const val DB_URL_KEY = "DB_URL_KEY$ID"
//const val CODEC_URL_KEY = "CODEC_URL_KEY$ID"
//const val META_URL_KEY = "META_URL_KEY$ID"
//const val LLM_URL_KEY = "LLM_URL_KEY$ID"
//const val API_URL_KEY = "API_URL_KEY$ID"
//const val CANDIDATE_ID_KEY = "CANDIDATE_ID_KEY$ID"
//const val MATCH_SESSION_ID_KEY = "MATCH_SESSION_ID_KEY$ID"
//const val DB_USER_KEY = "DB_USER_KEY$ID"
//const val DB_PASS_KEY = "DB_PASS_KEY$ID"
//const val MUSIC_INFO_KEY = "MUSIC_INFO_KEY$ID"
//const val CARE_LOGIN_KEY = "CARE_LOGIN_KEY$ID"
//const val USERNAME_KEY = "USERNAME_KEY$ID"
//const val PASSWORD_KEY = "PASSWORD_KEY$ID"
//const val MUSIC_PASSWORD_KEY = "MUSIC_PASSWORD_KEY$ID"
//const val TIMESHEET_PASSWORD_KEY = "TIMESHEET_PASSWORD_KEY$ID"
//const val ROTA_PASSWORD_KEY = "ROTA_PASSWORD_KEY$ID"
//const val LOG_PASSWORD_KEY = "LOG_PASSWORD_KEY$ID"
//const val TABLE_AUDIO = "audios"
//const val TABLE_VIDEO = "videos"
//const val TABLE_IMAGE = "images"
//const val TABLE_MATRIX = "matrixs"
//
//const val AUDIO_FILE = "song.mp3"
//const val VIDEO_FILE = "video.mp4"
//val RGBA_FILE = "video.rgba".encodeToByteArray()
//
//const val AUDIO_IMAGE_FILE = "song.png"
//const val LYRICS = "Hello world\nsecond line"
//const val ALBUM = "Neon Nights"
//const val EDITED_LYRICS = "Hello world\nsecond line\nthird line"
//val SONG_BYTES = ByteArray(32) { it.toByte() }
//const val PROTAGONIST_IMAGE_FILE = "hero.png"
//val PROTAGONIST_IMAGE_BYTES = byteArrayOf(9, 9, 9)
//const val AUDIO_PROTAGONIST_FILE = "song-protagonist.png"
//const val REPICK_IMAGE_FILE = "repick.jpg"
//val REPICK_IMAGE_BYTES = byteArrayOf(0xFF.toByte(), 0xD8.toByte(), 7)
//const val AUDIO_PROTAGONIST_FILE_JPG = "song-protagonist.jpg"
//const val STORYBOARD_THEME = "neon skyline"
//const val IMAGE_PROMPT = "a neon skyline at night, cinematic wide shot"
//const val LINE0_TEXT = "Hello world"
//// Built in setUp(), AFTER Dispatchers.setMain — see the note there.
////    lateinit var app: StudioHarness
//
//const val DIR_KEY = "fileStoreRootPath12DDddeeeE22323"
//const val TOKEN_SYMBOL = "FEMI"
//
//fun String.toRgbaFileName(): String {
//    require(endsWith(".mp4", ignoreCase = true)) {
//        "File must end with .mp4 extension (got: $this)"
//    }
//    return replaceAfterLast('.', "rgba")
//}
