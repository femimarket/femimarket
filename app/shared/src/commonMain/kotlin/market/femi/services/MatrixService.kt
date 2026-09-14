@file:OptIn(MSC3814::class, MSC4143::class, MSC4354::class)

package market.femi.services

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import de.connect2x.trixnity.clientserverapi.client.LogoutInfo
import de.connect2x.trixnity.clientserverapi.client.MatrixClientAuthProviderData
import de.connect2x.trixnity.clientserverapi.client.MatrixClientAuthProviderDataStore
import de.connect2x.trixnity.clientserverapi.client.MatrixClientServerApiClientImpl
import de.connect2x.trixnity.clientserverapi.client.oauth2.ApplicationType
import de.connect2x.trixnity.clientserverapi.client.oauth2.LocalizedField
import de.connect2x.trixnity.clientserverapi.client.oauth2.OAuth2DeviceAuthorizationLoginFlowImpl
import de.connect2x.trixnity.clientserverapi.client.oauth2.OAuth2MatrixClientAuthProvider
import de.connect2x.trixnity.clientserverapi.client.oauth2.OAuth2MatrixClientAuthProviderData
import de.connect2x.trixnity.clientserverapi.client.oauth2.oAuth2
import de.connect2x.trixnity.clientserverapi.model.room.CreateRoom
import de.connect2x.trixnity.clientserverapi.model.room.GetEvents
import de.connect2x.trixnity.clientserverapi.model.sync.Sync
import de.connect2x.trixnity.core.MSC3814
import de.connect2x.trixnity.core.MSC4143
import de.connect2x.trixnity.core.MSC4354
import de.connect2x.trixnity.core.MatrixServerException
import de.connect2x.trixnity.core.model.EventId
import de.connect2x.trixnity.core.model.RoomAliasId
import de.connect2x.trixnity.core.model.RoomId
import de.connect2x.trixnity.core.model.UserId
import de.connect2x.trixnity.core.model.events.ClientEvent
import de.connect2x.trixnity.core.model.events.m.RelatesTo
import de.connect2x.trixnity.core.model.events.m.RelationType
import de.connect2x.trixnity.core.model.events.m.room.Membership
import de.connect2x.trixnity.core.model.events.block.m.TextContentBlock
import de.connect2x.trixnity.core.model.events.block.m.TopicContentBlock
import de.connect2x.trixnity.core.model.events.m.DehydratedDeviceEventContent
import de.connect2x.trixnity.core.model.events.m.DirectEventContent
import de.connect2x.trixnity.core.model.events.m.DummyEventContent
import de.connect2x.trixnity.core.model.events.m.ForwardedRoomKeyEventContent
import de.connect2x.trixnity.core.model.events.m.FullyReadEventContent
import de.connect2x.trixnity.core.model.events.m.IdentityServerEventContent
import de.connect2x.trixnity.core.model.events.m.IgnoredUserListEventContent
import de.connect2x.trixnity.core.model.events.m.InvitePermissionConfigEventContent
import de.connect2x.trixnity.core.model.events.m.MarkedUnreadEventContent
import de.connect2x.trixnity.core.model.events.m.MegolmBackupV1EventContent
import de.connect2x.trixnity.core.model.events.m.PresenceEventContent
import de.connect2x.trixnity.core.model.events.m.PushRulesEventContent
import de.connect2x.trixnity.core.model.events.m.ReactionEventContent
import de.connect2x.trixnity.core.model.events.m.ReceiptEventContent
import de.connect2x.trixnity.core.model.events.m.RecentEmojiEventContent
import de.connect2x.trixnity.core.model.events.m.RoomKeyEventContent
import de.connect2x.trixnity.core.model.events.m.RoomKeyRequestEventContent
import de.connect2x.trixnity.core.model.events.m.TagEventContent
import de.connect2x.trixnity.core.model.events.m.TypingEventContent
import de.connect2x.trixnity.core.model.events.m.call.CallEventContent
import de.connect2x.trixnity.core.model.events.m.crosssigning.MasterKeyEventContent
import de.connect2x.trixnity.core.model.events.m.crosssigning.SelfSigningKeyEventContent
import de.connect2x.trixnity.core.model.events.m.crosssigning.UserSigningKeyEventContent
import de.connect2x.trixnity.core.model.events.m.key.verification.SasAcceptEventContent
import de.connect2x.trixnity.core.model.events.m.key.verification.SasKeyEventContent
import de.connect2x.trixnity.core.model.events.m.key.verification.SasMacEventContent
import de.connect2x.trixnity.core.model.events.m.key.verification.VerificationCancelEventContent
import de.connect2x.trixnity.core.model.events.m.key.verification.VerificationDoneEventContent
import de.connect2x.trixnity.core.model.events.m.key.verification.VerificationReadyEventContent
import de.connect2x.trixnity.core.model.events.m.key.verification.VerificationRequestToDeviceEventContent
import de.connect2x.trixnity.core.model.events.m.key.verification.VerificationStartEventContent
import de.connect2x.trixnity.core.model.events.m.policy.RoomRuleEventContent
import de.connect2x.trixnity.core.model.events.m.policy.ServerRuleEventContent
import de.connect2x.trixnity.core.model.events.m.policy.UserRuleEventContent
import de.connect2x.trixnity.core.model.events.m.room.AvatarEventContent
import de.connect2x.trixnity.core.model.events.m.room.CanonicalAliasEventContent
import de.connect2x.trixnity.core.model.events.m.room.CreateEventContent
import de.connect2x.trixnity.core.model.events.m.room.EncryptedMessageEventContent
import de.connect2x.trixnity.core.model.events.m.room.EncryptedToDeviceEventContent
import de.connect2x.trixnity.core.model.events.m.room.EncryptionEventContent
import de.connect2x.trixnity.core.model.events.m.room.GuestAccessEventContent
import de.connect2x.trixnity.core.model.events.m.room.HistoryVisibilityEventContent
import de.connect2x.trixnity.core.model.events.m.room.JoinRulesEventContent
import de.connect2x.trixnity.core.model.events.m.room.MemberEventContent
import de.connect2x.trixnity.core.model.events.m.room.NameEventContent
import de.connect2x.trixnity.core.model.events.m.room.PinnedEventsEventContent
import de.connect2x.trixnity.core.model.events.m.room.PolicyEventContent
import de.connect2x.trixnity.core.model.events.m.room.PowerLevelsEventContent
import de.connect2x.trixnity.core.model.events.m.room.RedactionEventContent
import de.connect2x.trixnity.core.model.events.m.room.RoomMessageEventContent
import de.connect2x.trixnity.core.model.events.m.room.ServerACLEventContent
import de.connect2x.trixnity.core.model.events.m.room.ThirdPartyInviteEventContent
import de.connect2x.trixnity.core.model.events.m.room.TombstoneEventContent
import de.connect2x.trixnity.core.model.events.m.room.TopicEventContent
import de.connect2x.trixnity.core.model.events.m.secret.SecretKeyRequestEventContent
import de.connect2x.trixnity.core.model.events.m.secret.SecretKeySendEventContent
import de.connect2x.trixnity.core.model.events.m.secretstorage.DefaultSecretKeyEventContent
import de.connect2x.trixnity.core.model.events.m.secretstorage.SecretKeyEventContent
import de.connect2x.trixnity.core.model.events.m.space.ChildEventContent
import de.connect2x.trixnity.core.model.events.m.space.ParentEventContent
import de.connect2x.trixnity.core.serialization.events.EventContentSerializerMappings
import de.connect2x.trixnity.core.serialization.events.RtcMemberEventContentSerializer
import de.connect2x.trixnity.core.serialization.events.RtcSlotEventContentSerializer
import de.connect2x.trixnity.core.serialization.events.blockOf
import de.connect2x.trixnity.core.serialization.events.ephemeralOf
import de.connect2x.trixnity.core.serialization.events.globalAccountDataOf
import de.connect2x.trixnity.core.serialization.events.invoke
import de.connect2x.trixnity.core.serialization.events.messageOf
import de.connect2x.trixnity.core.serialization.events.roomAccountDataOf
import de.connect2x.trixnity.core.serialization.events.stateOf
import de.connect2x.trixnity.core.serialization.events.toDeviceOf
import io.ktor.http.HttpStatusCode
import io.ktor.http.Url
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import market.femi.State

interface MatrixService {
//    val isLoggedIn: Boolean
    val userId: String
    val userCode: String?
    val verificationUri: String?
    suspend fun checkLogin()
    suspend fun login(afterReceiveCode:() -> Unit ={})
    suspend fun signOut()
    suspend fun listRooms(): List<ChatRoom>
    suspend fun listPosts(): List<ChatMessage>
    suspend fun listMessages(id: String): List<ChatMessage>
    suspend fun loginRequest(): String
    suspend fun reply(id: String, body: String)
}

data class ChatRoom(
    val id: String,
    val name: String,
)

data class ChatMessage(
    val id: String,
    val sender: String,
    val body: String,
    val loginRequest: Boolean,
    val originTimestamp: Long,
)

const val CAREBOT = "@carebot:femi.market"
const val LOGIN_REQUEST = "market.femi.login_request"
const val LOGIN_REQUEST_BODY = "Staff login request"

fun createRealMatrixService(kv: KvService, http: HttpService): MatrixService = RealOpenApiMatrixService(kv, http)

class RealOpenApiMatrixService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealOpenApiMatrixService"),
) : MatrixService {

    var sync by mutableStateOf(false)

    override var userId by mutableStateOf("")
        private set

    val store = object : MatrixClientAuthProviderDataStore {
        override suspend fun getAuthData() = kv.matrixAccessToken.takeIf { it.isNotEmpty() }?.let {
            MatrixClientAuthProviderData.oAuth2(Url(kv.matrixUrl), kv.matrixClientId, it, refreshToken = kv.matrixRefreshToken.ifEmpty { null })
        }
        override suspend fun setAuthData(authData: MatrixClientAuthProviderData?) {
            (authData as? OAuth2MatrixClientAuthProviderData)?.let {
                kv.matrixClientId = it.clientId
                kv.matrixAccessToken = it.accessToken
                it.refreshToken?.let { refreshToken -> kv.matrixRefreshToken = refreshToken }
            }
        }
    }
    val onLogout: suspend (LogoutInfo) -> Unit = {
        kv.matrixAccessToken = ""
        kv.matrixRefreshToken = ""
        userId = ""
    }
    val authProvider = OAuth2MatrixClientAuthProvider(
        Url(kv.matrixUrl),
        store,
        onLogout = onLogout,
        httpClientEngine = http.client.engine,
        httpClientConfig = null
    )
    val mappings = EventContentSerializerMappings {
        messageOf("m.room.message", RoomMessageEventContent.Serializer)
        messageOf<ReactionEventContent>("m.reaction")
        messageOf<RedactionEventContent>("m.room.redaction")
        messageOf("m.room.encrypted", EncryptedMessageEventContent.Serializer)
        messageOf("m.key.verification.start", VerificationStartEventContent.serializer())
        messageOf<VerificationReadyEventContent>("m.key.verification.ready")
        messageOf<VerificationDoneEventContent>("m.key.verification.done")
        messageOf<VerificationCancelEventContent>("m.key.verification.cancel")
        messageOf<SasAcceptEventContent>("m.key.verification.accept")
        messageOf<SasKeyEventContent>("m.key.verification.key")
        messageOf<SasMacEventContent>("m.key.verification.mac")
        messageOf<CallEventContent.Invite>("m.call.invite")
        messageOf<CallEventContent.Candidates>("m.call.candidates")
        messageOf<CallEventContent.Answer>("m.call.answer")
        messageOf<CallEventContent.Hangup>("m.call.hangup")
        messageOf<CallEventContent.Negotiate>("m.call.negotiate")
        messageOf<CallEventContent.Reject>("m.call.reject")
        messageOf<CallEventContent.SelectAnswer>("m.call.select_answer")
        messageOf<CallEventContent.SdpStreamMetadataChanged>("m.call.sdp_stream_metadata_changed")
        messageOf("org.matrix.msc4143.rtc.member", RtcMemberEventContentSerializer())
        messageOf("m.rtc.member", RtcMemberEventContentSerializer())

        stateOf<AvatarEventContent>("m.room.avatar")
        stateOf<CanonicalAliasEventContent>("m.room.canonical_alias")
        stateOf<CreateEventContent>("m.room.create")
        stateOf<JoinRulesEventContent>("m.room.join_rules")
        stateOf<MemberEventContent>("m.room.member")
        stateOf<NameEventContent>("m.room.name")
        stateOf<PinnedEventsEventContent>("m.room.pinned_events")
        stateOf<PowerLevelsEventContent>("m.room.power_levels")
        stateOf<TopicEventContent>("m.room.topic")
        stateOf<EncryptionEventContent>("m.room.encryption")
        stateOf<HistoryVisibilityEventContent>("m.room.history_visibility")
        stateOf<ThirdPartyInviteEventContent>("m.room.third_party_invite")
        stateOf<GuestAccessEventContent>("m.room.guest_access")
        stateOf<ServerACLEventContent>("m.room.server_acl")
        stateOf<TombstoneEventContent>("m.room.tombstone")
        stateOf<UserRuleEventContent>("m.policy.rule.user")
        stateOf<RoomRuleEventContent>("m.policy.rule.room")
        stateOf<ServerRuleEventContent>("m.policy.rule.server")
        stateOf<ParentEventContent>("m.space.parent")
        stateOf<ChildEventContent>("m.space.child")
        stateOf<PolicyEventContent>("m.room.policy")
        stateOf("org.matrix.msc4143.rtc.slot", RtcSlotEventContentSerializer())
        stateOf("m.rtc.slot", RtcSlotEventContentSerializer())

        ephemeralOf<PresenceEventContent>("m.presence")
        ephemeralOf<TypingEventContent>("m.typing")
        ephemeralOf<ReceiptEventContent>("m.receipt")

        toDeviceOf("m.room.encrypted", EncryptedToDeviceEventContent.Serializer)
        toDeviceOf<RoomKeyEventContent>("m.room_key")
        toDeviceOf<RoomKeyRequestEventContent>("m.room_key_request")
        toDeviceOf<ForwardedRoomKeyEventContent>("m.forwarded_room_key")
        toDeviceOf<DummyEventContent>("m.dummy")
        toDeviceOf<VerificationRequestToDeviceEventContent>("m.key.verification.request")
        toDeviceOf("m.key.verification.start", VerificationStartEventContent.serializer())
        toDeviceOf<VerificationReadyEventContent>("m.key.verification.ready")
        toDeviceOf<VerificationDoneEventContent>("m.key.verification.done")
        toDeviceOf<VerificationCancelEventContent>("m.key.verification.cancel")
        toDeviceOf<SasAcceptEventContent>("m.key.verification.accept")
        toDeviceOf<SasKeyEventContent>("m.key.verification.key")
        toDeviceOf<SasMacEventContent>("m.key.verification.mac")
        toDeviceOf<SecretKeyRequestEventContent>("m.secret.request")
        toDeviceOf<SecretKeySendEventContent>("m.secret.send")

        globalAccountDataOf<IdentityServerEventContent>("m.identity_server")
        globalAccountDataOf<DirectEventContent>("m.direct")
        globalAccountDataOf<PushRulesEventContent>("m.push_rules")
        globalAccountDataOf<DefaultSecretKeyEventContent>("m.secret_storage.default_key")
        globalAccountDataOf("m.secret_storage.key.*", SecretKeyEventContent.Serializer)
        globalAccountDataOf<MasterKeyEventContent>("m.cross_signing.master")
        globalAccountDataOf<SelfSigningKeyEventContent>("m.cross_signing.self_signing")
        globalAccountDataOf<UserSigningKeyEventContent>("m.cross_signing.user_signing")
        globalAccountDataOf<MegolmBackupV1EventContent>("m.megolm_backup.v1")
        globalAccountDataOf<DehydratedDeviceEventContent>("org.matrix.msc3814")
        globalAccountDataOf<IgnoredUserListEventContent>("m.ignored_user_list")
        globalAccountDataOf<RecentEmojiEventContent>("m.recent_emoji")
        globalAccountDataOf<InvitePermissionConfigEventContent>("m.invite_permission_config")

        roomAccountDataOf<FullyReadEventContent>("m.fully_read")
        roomAccountDataOf<MarkedUnreadEventContent>("m.marked_unread")
        roomAccountDataOf<TagEventContent>("m.tag")

        blockOf(TextContentBlock)
        blockOf(TopicContentBlock)
    }
    val api = MatrixClientServerApiClientImpl(authProvider = authProvider, eventContentSerializerMappings = mappings)

    override suspend fun checkLogin() {
        api.authentication.whoAmI().fold(
            onSuccess = {
                userId = it.userId.full
                if (!sync) {
                    api.sync.start()
                    sync = true
                }
            },
            onFailure = { error ->
                if (error is MatrixServerException && error.statusCode == HttpStatusCode.Unauthorized) {
                    userId = ""
                } else {
                    log.e { "[checkLogin] $error" }
                    throw error
                }
            },
        )
    }

    override suspend fun signOut() {
        authProvider.logout().onFailure { error ->
            log.e { "[signOut] $error" }
            throw error
        }
        onLogout(LogoutInfo(isSoft = false, isLocked = false))
    }

    override suspend fun listRooms(): List<ChatRoom> = api.sync.sync().getOrThrow().room?.join.orEmpty().map { (roomId, joined) ->
        ChatRoom(
            id = roomId.full,
            name = (joined.state?.events.orEmpty() + joined.timeline?.events.orEmpty())
                .filter { it.content is NameEventContent }
                .map { (it.content as NameEventContent).name }
                .lastOrNull() ?: roomId.full,
        )
    }

    private suspend fun carebotRoom(): RoomId? = api.room.getRoomAlias(RoomAliasId(userId.replaceFirst('@', '#'))).getOrNull()?.roomId

    private fun chatMessage(event: ClientEvent.RoomEvent.MessageEvent<*>): ChatMessage? = (event.content as? RoomMessageEventContent)?.let { content ->
        ChatMessage(
            id = event.id.full,
            sender = event.sender.full,
            body = content.body,
            loginRequest = content.type == LOGIN_REQUEST,
            originTimestamp = event.originTimestamp,
        )
    }

    override suspend fun listPosts(): List<ChatMessage> {
        val sync = api.sync.sync().getOrThrow()
        val room = carebotRoom() ?: return emptyList()
        return api.room.getEvents(room, from = sync.nextBatch, dir = GetEvents.Direction.BACKWARDS, limit = 100).getOrThrow().chunk.orEmpty()
            .filterIsInstance<ClientEvent.RoomEvent.MessageEvent<*>>()
            .filter { it.sender.full == userId && (it.content as? RoomMessageEventContent)?.relatesTo == null }
            .mapNotNull { chatMessage(it) }
    }

    override suspend fun listMessages(id: String): List<ChatMessage> {
        val room = carebotRoom(api.sync.sync().getOrThrow()) ?: return emptyList()
        val root = api.room.getEvent(room, EventId(id)).getOrThrow()
        val replies = api.room.getRelations(room, EventId(id), RelationType.Thread).getOrThrow().chunk
        return (listOf(root) + replies)
            .filterIsInstance<ClientEvent.RoomEvent.MessageEvent<*>>()
            .mapNotNull { chatMessage(it) }
            .sortedBy { it.originTimestamp }
    }

    override suspend fun loginRequest(): String {
        val room = carebotRoom(api.sync.sync().getOrThrow())
            ?: api.room.createRoom(invite = setOf(UserId(CAREBOT)), preset = CreateRoom.Request.Preset.PRIVATE, isDirect = true).getOrThrow()
        return api.room.sendMessageEvent(
            room,
            RoomMessageEventContent.Unknown(
                type = LOGIN_REQUEST,
                body = LOGIN_REQUEST_BODY,
                raw = JsonObject(mapOf("msgtype" to JsonPrimitive(LOGIN_REQUEST), "body" to JsonPrimitive(LOGIN_REQUEST_BODY))),
            ),
        ).getOrThrow().full
    }

    override suspend fun reply(id: String, body: String) {
        val room = carebotRoom(api.sync.sync().getOrThrow()) ?: error("no room with $CAREBOT")
        api.room.sendMessageEvent(room, RoomMessageEventContent.TextBased.Text(body, relatesTo = RelatesTo.Thread(EventId(id)))).getOrThrow()
    }

    override var userCode by mutableStateOf<String?>(null)
        private set
    override var verificationUri by mutableStateOf<String?>(null)
        private set

    override suspend fun login(afterReceiveCode: () -> Unit) {
        val flow = OAuth2DeviceAuthorizationLoginFlowImpl(
            baseUrl = Url(kv.matrixUrl),
            applicationType = ApplicationType.Native,
            clientUri = "https://femi.market",
            redirectUri = "https://femi.market",
            clientName = LocalizedField("femi"),
            httpClientEngine = http.client.engine,
        )
        val request = flow.createAuthRequest().getOrThrow()
        userCode = request.userCode
        verificationUri = (request.verificationUriComplete ?: request.verificationUri).toString()
        afterReceiveCode()
        try {
            store.setAuthData(flow.waitForLogin().getOrThrow())
            checkLogin()
        } finally {
            userCode = null
            verificationUri = null
        }
    }
}


val mappings = EventContentSerializerMappings {
    messageOf("m.room.message", RoomMessageEventContent.Serializer)
    messageOf<ReactionEventContent>("m.reaction")
    messageOf<RedactionEventContent>("m.room.redaction")
    messageOf("m.room.encrypted", EncryptedMessageEventContent.Serializer)
    messageOf("m.key.verification.start", VerificationStartEventContent.serializer())
    messageOf<VerificationReadyEventContent>("m.key.verification.ready")
    messageOf<VerificationDoneEventContent>("m.key.verification.done")
    messageOf<VerificationCancelEventContent>("m.key.verification.cancel")
    messageOf<SasAcceptEventContent>("m.key.verification.accept")
    messageOf<SasKeyEventContent>("m.key.verification.key")
    messageOf<SasMacEventContent>("m.key.verification.mac")
    messageOf<CallEventContent.Invite>("m.call.invite")
    messageOf<CallEventContent.Candidates>("m.call.candidates")
    messageOf<CallEventContent.Answer>("m.call.answer")
    messageOf<CallEventContent.Hangup>("m.call.hangup")
    messageOf<CallEventContent.Negotiate>("m.call.negotiate")
    messageOf<CallEventContent.Reject>("m.call.reject")
    messageOf<CallEventContent.SelectAnswer>("m.call.select_answer")
    messageOf<CallEventContent.SdpStreamMetadataChanged>("m.call.sdp_stream_metadata_changed")
    messageOf("org.matrix.msc4143.rtc.member", RtcMemberEventContentSerializer())
    messageOf("m.rtc.member", RtcMemberEventContentSerializer())

    stateOf<AvatarEventContent>("m.room.avatar")
    stateOf<CanonicalAliasEventContent>("m.room.canonical_alias")
    stateOf<CreateEventContent>("m.room.create")
    stateOf<JoinRulesEventContent>("m.room.join_rules")
    stateOf<MemberEventContent>("m.room.member")
    stateOf<NameEventContent>("m.room.name")
    stateOf<PinnedEventsEventContent>("m.room.pinned_events")
    stateOf<PowerLevelsEventContent>("m.room.power_levels")
    stateOf<TopicEventContent>("m.room.topic")
    stateOf<EncryptionEventContent>("m.room.encryption")
    stateOf<HistoryVisibilityEventContent>("m.room.history_visibility")
    stateOf<ThirdPartyInviteEventContent>("m.room.third_party_invite")
    stateOf<GuestAccessEventContent>("m.room.guest_access")
    stateOf<ServerACLEventContent>("m.room.server_acl")
    stateOf<TombstoneEventContent>("m.room.tombstone")
    stateOf<UserRuleEventContent>("m.policy.rule.user")
    stateOf<RoomRuleEventContent>("m.policy.rule.room")
    stateOf<ServerRuleEventContent>("m.policy.rule.server")
    stateOf<ParentEventContent>("m.space.parent")
    stateOf<ChildEventContent>("m.space.child")
    stateOf<PolicyEventContent>("m.room.policy")
    stateOf("org.matrix.msc4143.rtc.slot", RtcSlotEventContentSerializer())
    stateOf("m.rtc.slot", RtcSlotEventContentSerializer())

    ephemeralOf<PresenceEventContent>("m.presence")
    ephemeralOf<TypingEventContent>("m.typing")
    ephemeralOf<ReceiptEventContent>("m.receipt")

    toDeviceOf("m.room.encrypted", EncryptedToDeviceEventContent.Serializer)
    toDeviceOf<RoomKeyEventContent>("m.room_key")
    toDeviceOf<RoomKeyRequestEventContent>("m.room_key_request")
    toDeviceOf<ForwardedRoomKeyEventContent>("m.forwarded_room_key")
    toDeviceOf<DummyEventContent>("m.dummy")
    toDeviceOf<VerificationRequestToDeviceEventContent>("m.key.verification.request")
    toDeviceOf("m.key.verification.start", VerificationStartEventContent.serializer())
    toDeviceOf<VerificationReadyEventContent>("m.key.verification.ready")
    toDeviceOf<VerificationDoneEventContent>("m.key.verification.done")
    toDeviceOf<VerificationCancelEventContent>("m.key.verification.cancel")
    toDeviceOf<SasAcceptEventContent>("m.key.verification.accept")
    toDeviceOf<SasKeyEventContent>("m.key.verification.key")
    toDeviceOf<SasMacEventContent>("m.key.verification.mac")
    toDeviceOf<SecretKeyRequestEventContent>("m.secret.request")
    toDeviceOf<SecretKeySendEventContent>("m.secret.send")

    globalAccountDataOf<IdentityServerEventContent>("m.identity_server")
    globalAccountDataOf<DirectEventContent>("m.direct")
    globalAccountDataOf<PushRulesEventContent>("m.push_rules")
    globalAccountDataOf<DefaultSecretKeyEventContent>("m.secret_storage.default_key")
    globalAccountDataOf("m.secret_storage.key.*", SecretKeyEventContent.Serializer)
    globalAccountDataOf<MasterKeyEventContent>("m.cross_signing.master")
    globalAccountDataOf<SelfSigningKeyEventContent>("m.cross_signing.self_signing")
    globalAccountDataOf<UserSigningKeyEventContent>("m.cross_signing.user_signing")
    globalAccountDataOf<MegolmBackupV1EventContent>("m.megolm_backup.v1")
    globalAccountDataOf<DehydratedDeviceEventContent>("org.matrix.msc3814")
    globalAccountDataOf<IgnoredUserListEventContent>("m.ignored_user_list")
    globalAccountDataOf<RecentEmojiEventContent>("m.recent_emoji")
    globalAccountDataOf<InvitePermissionConfigEventContent>("m.invite_permission_config")

    roomAccountDataOf<FullyReadEventContent>("m.fully_read")
    roomAccountDataOf<MarkedUnreadEventContent>("m.marked_unread")
    roomAccountDataOf<TagEventContent>("m.tag")

    blockOf(TextContentBlock)
    blockOf(TopicContentBlock)
}

