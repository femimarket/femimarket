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
import market.femi.models.GEO_LIST_GEO_RECORD_STRIDE
import market.femi.models.GeoListGeoRef
import market.femi.models.writeLongLe
import market.femi.models.writeText

interface GeoService {
    object ListGeo {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_LAT_EQ: ULong = 0x8uL
        const val OPS_LAT_GT: ULong = 0x10uL
        const val OPS_LAT_GTE: ULong = 0x18uL
        const val OPS_LAT_LT: ULong = 0x20uL
        const val OPS_LAT_LTE: ULong = 0x28uL
        const val OPS_LONG_EQ: ULong = 0x40uL
        const val OPS_LONG_GT: ULong = 0x80uL
        const val OPS_LONG_GTE: ULong = 0xC0uL
        const val OPS_LONG_LT: ULong = 0x100uL
        const val OPS_LONG_LTE: ULong = 0x140uL
        const val OPS_COUNTRY_EQ: ULong = 0x200uL
        const val OPS_COUNTRY_STARTS_WITH: ULong = 0xC00uL
        const val OPS_COUNTRY_CONTAINS: ULong = 0xE00uL
        const val OPS_POSTCODE_EQ: ULong = 0x1000uL
        const val OPS_POSTCODE_STARTS_WITH: ULong = 0x6000uL
        const val OPS_POSTCODE_CONTAINS: ULong = 0x7000uL
    }
    }

fun createRealGeoService(kv: KvService, http: HttpService): GeoService = RealGeoService(kv, http)

class RealGeoService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealGeoService"),
    private val url: String = "${kv.apiUrl}/api/geo",
) : GeoService {

    }
