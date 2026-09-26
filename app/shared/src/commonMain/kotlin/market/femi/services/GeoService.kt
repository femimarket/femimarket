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
    suspend fun listGeo(
        id: Long = 0,
        lat: Double = 0.0,
        long: Double = 0.0,
        country: String = "",
        postcode: String = "",
        ops: ULong = 0uL,
    ): GeoListGeoRef
    suspend fun createListGeo(lat: Double, long: Double, country: String, postcode: String): GeoListGeoRef
    suspend fun updateListGeo(id: Long, lat: Double, long: Double, country: String, postcode: String)
    suspend fun patchListGeoLat(id: Long, lat: Double)
    suspend fun patchListGeoLong(id: Long, long: Double)
    suspend fun patchListGeoCountry(id: Long, country: String)
    suspend fun patchListGeoPostcode(id: Long, postcode: String)
}

fun createRealGeoService(kv: KvService, http: HttpService): GeoService = RealGeoService(kv, http)

class RealGeoService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealGeoService"),
    private val url: String = "${kv.apiUrl}/api/geo",
) : GeoService {

    override suspend fun listGeo(
        id: Long,
        lat: Double,
        long: Double,
        country: String,
        postcode: String,
        ops: ULong,
    ): GeoListGeoRef {
        val filter = GeoListGeoRef(ByteArray(GEO_LIST_GEO_RECORD_STRIDE)).apply { write(id = id.toULong(), lat = lat, long = long, country = country, postcode = postcode) }.bytes
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-geo") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listGeo] ${response.status}" }
            error("[listGeo] ${response.status}")
        }
        return GeoListGeoRef(response.readRawBytes())
    }

    override suspend fun createListGeo(lat: Double, long: Double, country: String, postcode: String): GeoListGeoRef {
        val response = http.client.post("$url/list-geo") {
            contentType(ContentType.Application.OctetStream)
            setBody(GeoListGeoRef(ByteArray(GEO_LIST_GEO_RECORD_STRIDE)).apply { write(lat = lat, long = long, country = country, postcode = postcode) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListGeo] ${response.status}" }
            error("[createListGeo] ${response.status}")
        }
        return GeoListGeoRef(response.readRawBytes())
    }

    override suspend fun updateListGeo(id: Long, lat: Double, long: Double, country: String, postcode: String) {
        val response = http.client.put("$url/list-geo") {
            contentType(ContentType.Application.OctetStream)
            setBody(GeoListGeoRef(ByteArray(GEO_LIST_GEO_RECORD_STRIDE)).apply { write(id = id.toULong(), lat = lat, long = long, country = country, postcode = postcode) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListGeo] ${response.status}" }
            error("[updateListGeo] ${response.status}")
        }
    }

    override suspend fun patchListGeoLat(id: Long, lat: Double) {
        val response = http.client.patch("$url/list-geo/lat") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, lat.toRawBits()) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListGeoLat] ${response.status}" }
            error("[patchListGeoLat] ${response.status}")
        }
    }

    override suspend fun patchListGeoLong(id: Long, long: Double) {
        val response = http.client.patch("$url/list-geo/long") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, long.toRawBits()) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListGeoLong] ${response.status}" }
            error("[patchListGeoLong] ${response.status}")
        }
    }

    override suspend fun patchListGeoCountry(id: Long, country: String) {
        val response = http.client.patch("$url/list-geo/country") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(10).apply { writeLongLe(0, id); writeText(8, 2, country) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListGeoCountry] ${response.status}" }
            error("[patchListGeoCountry] ${response.status}")
        }
    }

    override suspend fun patchListGeoPostcode(id: Long, postcode: String) {
        val response = http.client.patch("$url/list-geo/postcode") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(18).apply { writeLongLe(0, id); writeText(8, 10, postcode) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListGeoPostcode] ${response.status}" }
            error("[patchListGeoPostcode] ${response.status}")
        }
    }
}
