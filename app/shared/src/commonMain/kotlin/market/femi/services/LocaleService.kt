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
import market.femi.models.LocaleListLangRef
import market.femi.models.LocaleListWordRef
import market.femi.models.writeLongLe
import market.femi.models.writeText

interface LocaleService {
    object ListLang {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_CODE2_EQ: ULong = 0x8uL
        const val OPS_CODE2_STARTS_WITH: ULong = 0x30uL
        const val OPS_CODE2_CONTAINS: ULong = 0x38uL
    }
    suspend fun listLang(
        id: Long = 0,
        code2: String = "",
        ops: ULong = 0uL,
    ): LocaleListLangRef
    suspend fun createListLang(
        code2: String,
    ): LocaleListLangRef
    suspend fun updateListLang(
        id: Long,
        code2: String,
    )
    suspend fun patchListLangCode2(
        id: Long,
        code2: String,
    )
    object ListWord {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_LANG_ID_EQ: ULong = 0x8uL
        const val OPS_LANG_ID_GT: ULong = 0x10uL
        const val OPS_LANG_ID_GTE: ULong = 0x18uL
        const val OPS_LANG_ID_LT: ULong = 0x20uL
        const val OPS_LANG_ID_LTE: ULong = 0x28uL
        const val OPS_TEXT_EQ: ULong = 0x40uL
        const val OPS_TEXT_STARTS_WITH: ULong = 0x180uL
        const val OPS_TEXT_CONTAINS: ULong = 0x1C0uL
    }
    suspend fun listWord(
        id: Long = 0,
        langId: Long = 0,
        text: String = "",
        ops: ULong = 0uL,
    ): LocaleListWordRef
    suspend fun createListWord(
        langId: Long,
        text: String,
    ): LocaleListWordRef
    suspend fun updateListWord(
        id: Long,
        langId: Long,
        text: String,
    )
    suspend fun patchListWordLangId(
        id: Long,
        langId: Long,
    )
    suspend fun patchListWordText(
        id: Long,
        text: String,
    )
}

fun createRealLocaleService(kv: KvService, http: HttpService): LocaleService = RealLocaleService(kv, http)

class RealLocaleService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealLocaleService"),
    private val url: String = "${kv.apiUrl}/api/locale",
) : LocaleService {

    override suspend fun listLang(
        id: Long,
        code2: String,
        ops: ULong,
    ): LocaleListLangRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeText(16, 2, code2)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-lang") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listLang] ${response.status}" }
            error("[listLang] ${response.status}")
        }
        return LocaleListLangRef(response.readRawBytes())
    }

    override suspend fun createListLang(
        code2: String,
    ): LocaleListLangRef {
        val body = ByteArray(64)
        body.writeText(16, 2, code2)
        val response = http.client.post("$url/list-lang") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListLang] ${response.status}" }
            error("[createListLang] ${response.status}")
        }
        return LocaleListLangRef(response.readRawBytes())
    }

    override suspend fun updateListLang(
        id: Long,
        code2: String,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeText(16, 2, code2)
        val response = http.client.put("$url/list-lang") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListLang] ${response.status}" }
            error("[updateListLang] ${response.status}")
        }
    }

    override suspend fun patchListLangCode2(
        id: Long,
        code2: String,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeText(8, 2, code2)
        val response = http.client.patch("$url/list-lang/code2") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListLangCode2] ${response.status}" }
            error("[patchListLangCode2] ${response.status}")
        }
    }

    override suspend fun listWord(
        id: Long,
        langId: Long,
        text: String,
        ops: ULong,
    ): LocaleListWordRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, langId)
        filter.writeText(24, 40, text)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-word") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listWord] ${response.status}" }
            error("[listWord] ${response.status}")
        }
        return LocaleListWordRef(response.readRawBytes())
    }

    override suspend fun createListWord(
        langId: Long,
        text: String,
    ): LocaleListWordRef {
        val body = ByteArray(64)
        body.writeLongLe(16, langId)
        body.writeText(24, 40, text)
        val response = http.client.post("$url/list-word") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListWord] ${response.status}" }
            error("[createListWord] ${response.status}")
        }
        return LocaleListWordRef(response.readRawBytes())
    }

    override suspend fun updateListWord(
        id: Long,
        langId: Long,
        text: String,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, langId)
        body.writeText(24, 40, text)
        val response = http.client.put("$url/list-word") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListWord] ${response.status}" }
            error("[updateListWord] ${response.status}")
        }
    }

    override suspend fun patchListWordLangId(
        id: Long,
        langId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, langId)
        val response = http.client.patch("$url/list-word/lang-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWordLangId] ${response.status}" }
            error("[patchListWordLangId] ${response.status}")
        }
    }

    override suspend fun patchListWordText(
        id: Long,
        text: String,
    ) {
        val body = ByteArray(48)
        body.writeLongLe(0, id)
        body.writeText(8, 40, text)
        val response = http.client.patch("$url/list-word/text") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWordText] ${response.status}" }
            error("[patchListWordText] ${response.status}")
        }
    }
}
