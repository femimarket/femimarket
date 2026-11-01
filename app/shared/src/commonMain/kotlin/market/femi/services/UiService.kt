//package market.femi.services
//
//import io.ktor.client.request.forms.InputProvider
//import io.ktor.client.request.forms.formData
//import io.ktor.client.request.forms.submitFormWithBinaryData
//import io.ktor.client.request.get
//import io.ktor.client.request.header
//import io.ktor.client.request.patch
//import io.ktor.client.request.post
//import io.ktor.client.request.put
//import io.ktor.client.request.setBody
//import io.ktor.client.statement.bodyAsText
//import io.ktor.client.statement.readRawBytes
//import io.ktor.http.ContentType
//import io.ktor.http.HttpMethod
//import io.ktor.http.contentType
//import io.ktor.http.isSuccess
//import io.ktor.utils.io.core.ByteReadPacket
//import market.femi.models.UiListInstanceRef
//import market.femi.models.writeLongLe
//
//interface UiService {
//    object ListInstance {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_USER_ID_EQ: ULong = 0x8uL
//        const val OPS_USER_ID_GT: ULong = 0x10uL
//        const val OPS_USER_ID_GTE: ULong = 0x18uL
//        const val OPS_USER_ID_LT: ULong = 0x20uL
//        const val OPS_USER_ID_LTE: ULong = 0x28uL
//        const val OPS_SCREEN_ID_EQ: ULong = 0x40uL
//        const val OPS_SCREEN_ID_GT: ULong = 0x80uL
//        const val OPS_SCREEN_ID_GTE: ULong = 0xC0uL
//        const val OPS_SCREEN_ID_LT: ULong = 0x100uL
//        const val OPS_SCREEN_ID_LTE: ULong = 0x140uL
//        const val OPS_ARG_A_EQ: ULong = 0x200uL
//        const val OPS_ARG_A_GT: ULong = 0x400uL
//        const val OPS_ARG_A_GTE: ULong = 0x600uL
//        const val OPS_ARG_A_LT: ULong = 0x800uL
//        const val OPS_ARG_A_LTE: ULong = 0xA00uL
//        const val OPS_ASSET_ID_EQ: ULong = 0x1000uL
//        const val OPS_ASSET_ID_GT: ULong = 0x2000uL
//        const val OPS_ASSET_ID_GTE: ULong = 0x3000uL
//        const val OPS_ASSET_ID_LT: ULong = 0x4000uL
//        const val OPS_ASSET_ID_LTE: ULong = 0x5000uL
//    }
//    suspend fun listInstance(
//        namespace: String,
//        id: Long = 0,
//        userId: Long = 0,
//        screenId: Long = 0,
//        argA: ULong = 0uL,
//        assetId: Long = 0,
//        ops: ULong = 0uL,
//    ): UiListInstanceRef
//    suspend fun createListInstance(
//        namespace: String,
//        userId: Long,
//        screenId: Long,
//        argA: ULong,
//        assetId: Long,
//    ): UiListInstanceRef
//    suspend fun updateListInstance(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        screenId: Long,
//        argA: ULong,
//        assetId: Long,
//    )
//    suspend fun patchListInstanceUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    )
//    suspend fun patchListInstanceScreenId(
//        namespace: String,
//        id: Long,
//        screenId: Long,
//    )
//    suspend fun patchListInstanceArgA(
//        namespace: String,
//        id: Long,
//        argA: ULong,
//    )
//    suspend fun patchListInstanceAssetId(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//    )
//    suspend fun hclToAst(
//        namespace: String,
//        bytes: ByteArray,
//    ): ByteArray
//    suspend fun astToHcl(
//        namespace: String,
//        bytes: ByteArray,
//    ): ByteArray
//}
//
//fun createRealUiService(kv: KvService, http: HttpService): UiService = RealUiService(kv, http)
//
//class RealUiService(
//    private val kv: KvService,
//    private val http: HttpService,
//    private val logger: LoggerService = createRealLoggerService("RealUiService"),
//    private val url: String = kv.apiUrl,
//) : UiService {
//
//    override suspend fun listInstance(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        screenId: Long,
//        argA: ULong,
//        assetId: Long,
//        ops: ULong,
//    ): UiListInstanceRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, userId)
//        filter.writeLongLe(24, screenId)
//        filter.writeLongLe(32, argA.toLong())
//        filter.writeLongLe(40, assetId)
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/ui/list-instance") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listInstance] ${response.status}: $reason" }
//            error("[listInstance] ${response.status}: $reason")
//        }
//        return UiListInstanceRef(response.readRawBytes())
//    }
//
//    override suspend fun createListInstance(
//        namespace: String,
//        userId: Long,
//        screenId: Long,
//        argA: ULong,
//        assetId: Long,
//    ): UiListInstanceRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, userId)
//        body.writeLongLe(24, screenId)
//        body.writeLongLe(32, argA.toLong())
//        body.writeLongLe(40, assetId)
//        val response = http.client.post("$url/api/$namespace/ui/list-instance") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListInstance] ${response.status}: $reason" }
//            error("[createListInstance] ${response.status}: $reason")
//        }
//        return UiListInstanceRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListInstance(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        screenId: Long,
//        argA: ULong,
//        assetId: Long,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, userId)
//        body.writeLongLe(24, screenId)
//        body.writeLongLe(32, argA.toLong())
//        body.writeLongLe(40, assetId)
//        val response = http.client.put("$url/api/$namespace/ui/list-instance") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListInstance] ${response.status}: $reason" }
//            error("[updateListInstance] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListInstanceUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, userId)
//        val response = http.client.patch("$url/api/$namespace/ui/list-instance/user-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListInstanceUserId] ${response.status}: $reason" }
//            error("[patchListInstanceUserId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListInstanceScreenId(
//        namespace: String,
//        id: Long,
//        screenId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, screenId)
//        val response = http.client.patch("$url/api/$namespace/ui/list-instance/screen-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListInstanceScreenId] ${response.status}: $reason" }
//            error("[patchListInstanceScreenId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListInstanceArgA(
//        namespace: String,
//        id: Long,
//        argA: ULong,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, argA.toLong())
//        val response = http.client.patch("$url/api/$namespace/ui/list-instance/arg-a") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListInstanceArgA] ${response.status}: $reason" }
//            error("[patchListInstanceArgA] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListInstanceAssetId(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, assetId)
//        val response = http.client.patch("$url/api/$namespace/ui/list-instance/asset-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListInstanceAssetId] ${response.status}: $reason" }
//            error("[patchListInstanceAssetId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun hclToAst(
//        namespace: String,
//        bytes: ByteArray,
//    ): ByteArray {
//        val body = ByteArray(64)
//        val response = http.client.submitFormWithBinaryData(
//            url = "$url/api/$namespace/ui/hcl-to-ast",
//            formData = formData {
//                append(
//                    "dto",
//                    InputProvider(body.size.toLong()) { ByteReadPacket(body) },
//                )
//                append(
//                    "file",
//                    InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },
//                )
//            },
//        ) {
//            method = HttpMethod.Post
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[hclToAst] ${response.status}: $reason" }
//            error("[hclToAst] ${response.status}: $reason")
//        }
//        return response.readRawBytes()
//    }
//
//    override suspend fun astToHcl(
//        namespace: String,
//        bytes: ByteArray,
//    ): ByteArray {
//        val body = ByteArray(64)
//        val response = http.client.submitFormWithBinaryData(
//            url = "$url/api/$namespace/ui/ast-to-hcl",
//            formData = formData {
//                append(
//                    "dto",
//                    InputProvider(body.size.toLong()) { ByteReadPacket(body) },
//                )
//                append(
//                    "file",
//                    InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },
//                )
//            },
//        ) {
//            method = HttpMethod.Post
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[astToHcl] ${response.status}: $reason" }
//            error("[astToHcl] ${response.status}: $reason")
//        }
//        return response.readRawBytes()
//    }
//}
//