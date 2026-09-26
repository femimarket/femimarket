package market.femi.services

import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.request.patch
import io.ktor.client.request.post
import io.ktor.client.request.put
import io.ktor.client.request.setBody
import io.ktor.client.statement.readRawBytes
import io.ktor.http.ContentType
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import market.femi.models.HISTORY_LOG_STRIDE
import market.femi.models.HistoryLogRef
import market.femi.models.writeIntLe
import market.femi.models.writeLongLe
import market.femi.models.writeShortLe
import market.femi.models.writeText

interface HistoryService {
    object Log {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_TARGET_ID_EQ: ULong = 0x8uL
        const val OPS_TARGET_ID_GT: ULong = 0x10uL
        const val OPS_TARGET_ID_GTE: ULong = 0x18uL
        const val OPS_TARGET_ID_LT: ULong = 0x20uL
        const val OPS_TARGET_ID_LTE: ULong = 0x28uL
        const val OPS_ROOT_ID_EQ: ULong = 0x40uL
        const val OPS_ROOT_ID_GT: ULong = 0x80uL
        const val OPS_ROOT_ID_GTE: ULong = 0xC0uL
        const val OPS_ROOT_ID_LT: ULong = 0x100uL
        const val OPS_ROOT_ID_LTE: ULong = 0x140uL
        const val OPS_CREATED_AT_EQ: ULong = 0x200uL
        const val OPS_CREATED_AT_GT: ULong = 0x400uL
        const val OPS_CREATED_AT_GTE: ULong = 0x600uL
        const val OPS_CREATED_AT_LT: ULong = 0x800uL
        const val OPS_CREATED_AT_LTE: ULong = 0xA00uL
        const val OPS_TARGET_KIND_EQ: ULong = 0x1000uL
        const val OPS_TARGET_KIND_GT: ULong = 0x2000uL
        const val OPS_TARGET_KIND_GTE: ULong = 0x3000uL
        const val OPS_TARGET_KIND_LT: ULong = 0x4000uL
        const val OPS_TARGET_KIND_LTE: ULong = 0x5000uL
        const val OPS_REASON_EQ: ULong = 0x8000uL
        const val OPS_REASON_STARTS_WITH: ULong = 0x30000uL
        const val OPS_REASON_CONTAINS: ULong = 0x38000uL
    }
    suspend fun log(
        id: Long = 0,
        targetId: Long = 0,
        rootId: Long = 0,
        createdAt: UInt = 0u,
        targetKind: UShort = 0u,
        reason: String = "",
        ops: ULong = 0uL,
    ): HistoryLogRef
    suspend fun createLog(targetId: Long, rootId: Long, createdAt: UInt, targetKind: UShort, reason: String): HistoryLogRef
    suspend fun updateLog(id: Long, targetId: Long, rootId: Long, createdAt: UInt, targetKind: UShort, reason: String)
    suspend fun patchLogTargetId(id: Long, targetId: Long)
    suspend fun patchLogRootId(id: Long, rootId: Long)
    suspend fun patchLogCreatedAt(id: Long, createdAt: UInt)
    suspend fun patchLogTargetKind(id: Long, targetKind: UShort)
    suspend fun patchLogReason(id: Long, reason: String)
}

fun createRealHistoryService(kv: KvService, http: HttpService): HistoryService = RealHistoryService(kv, http)

class RealHistoryService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealHistoryService"),
    private val url: String = "${kv.apiUrl}/api/history",
) : HistoryService {

    override suspend fun log(
        id: Long,
        targetId: Long,
        rootId: Long,
        createdAt: UInt,
        targetKind: UShort,
        reason: String,
        ops: ULong,
    ): HistoryLogRef {
        val filter = HistoryLogRef(ByteArray(HISTORY_LOG_STRIDE)).apply { write(id = id.toULong(), targetId = targetId.toULong(), rootId = rootId.toULong(), createdAt = createdAt, targetKind = targetKind, reason = reason) }.bytes
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/log") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[log] ${response.status}" }
            error("[log] ${response.status}")
        }
        return HistoryLogRef(response.readRawBytes())
    }

    override suspend fun createLog(targetId: Long, rootId: Long, createdAt: UInt, targetKind: UShort, reason: String): HistoryLogRef {
        val response = http.client.post("$url/log") {
            contentType(ContentType.Application.OctetStream)
            setBody(HistoryLogRef(ByteArray(HISTORY_LOG_STRIDE)).apply { write(targetId = targetId.toULong(), rootId = rootId.toULong(), createdAt = createdAt, targetKind = targetKind, reason = reason) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createLog] ${response.status}" }
            error("[createLog] ${response.status}")
        }
        return HistoryLogRef(response.readRawBytes())
    }

    override suspend fun updateLog(id: Long, targetId: Long, rootId: Long, createdAt: UInt, targetKind: UShort, reason: String) {
        val response = http.client.put("$url/log") {
            contentType(ContentType.Application.OctetStream)
            setBody(HistoryLogRef(ByteArray(HISTORY_LOG_STRIDE)).apply { write(id = id.toULong(), targetId = targetId.toULong(), rootId = rootId.toULong(), createdAt = createdAt, targetKind = targetKind, reason = reason) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateLog] ${response.status}" }
            error("[updateLog] ${response.status}")
        }
    }

    override suspend fun patchLogTargetId(id: Long, targetId: Long) {
        val response = http.client.patch("$url/log/target-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, targetId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchLogTargetId] ${response.status}" }
            error("[patchLogTargetId] ${response.status}")
        }
    }

    override suspend fun patchLogRootId(id: Long, rootId: Long) {
        val response = http.client.patch("$url/log/root-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, rootId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchLogRootId] ${response.status}" }
            error("[patchLogRootId] ${response.status}")
        }
    }

    override suspend fun patchLogCreatedAt(id: Long, createdAt: UInt) {
        val response = http.client.patch("$url/log/created-at") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(12).apply { writeLongLe(0, id); writeIntLe(8, createdAt.toInt()) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchLogCreatedAt] ${response.status}" }
            error("[patchLogCreatedAt] ${response.status}")
        }
    }

    override suspend fun patchLogTargetKind(id: Long, targetKind: UShort) {
        val response = http.client.patch("$url/log/target-kind") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(10).apply { writeLongLe(0, id); writeShortLe(8, targetKind.toShort()) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchLogTargetKind] ${response.status}" }
            error("[patchLogTargetKind] ${response.status}")
        }
    }

    override suspend fun patchLogReason(id: Long, reason: String) {
        val response = http.client.patch("$url/log/reason") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(34).apply { writeLongLe(0, id); writeText(8, 26, reason) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchLogReason] ${response.status}" }
            error("[patchLogReason] ${response.status}")
        }
    }
}
