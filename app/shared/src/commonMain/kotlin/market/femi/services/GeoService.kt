//package market.femi.services
//
//import io.ktor.client.request.get
//import io.ktor.client.request.header
//import io.ktor.client.request.patch
//import io.ktor.client.request.post
//import io.ktor.client.request.put
//import io.ktor.client.request.setBody
//import io.ktor.client.statement.bodyAsText
//import io.ktor.client.statement.readRawBytes
//import io.ktor.http.ContentType
//import io.ktor.http.contentType
//import io.ktor.http.isSuccess
//import market.femi.models.GeoListGeoRef
//import market.femi.models.GeoListTrackerRef
//import market.femi.models.writeLongLe
//import market.femi.models.writeText
//
//interface GeoService {
//    object ListGeo {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_LAT_EQ: ULong = 0x8uL
//        const val OPS_LAT_GT: ULong = 0x10uL
//        const val OPS_LAT_GTE: ULong = 0x18uL
//        const val OPS_LAT_LT: ULong = 0x20uL
//        const val OPS_LAT_LTE: ULong = 0x28uL
//        const val OPS_LONG_EQ: ULong = 0x40uL
//        const val OPS_LONG_GT: ULong = 0x80uL
//        const val OPS_LONG_GTE: ULong = 0xC0uL
//        const val OPS_LONG_LT: ULong = 0x100uL
//        const val OPS_LONG_LTE: ULong = 0x140uL
//        const val OPS_COUNTRY_EQ: ULong = 0x200uL
//        const val OPS_COUNTRY_STARTS_WITH: ULong = 0xC00uL
//        const val OPS_COUNTRY_CONTAINS: ULong = 0xE00uL
//        const val OPS_POSTCODE_EQ: ULong = 0x1000uL
//        const val OPS_POSTCODE_STARTS_WITH: ULong = 0x6000uL
//        const val OPS_POSTCODE_CONTAINS: ULong = 0x7000uL
//    }
//    suspend fun listGeo(
//        namespace: String,
//        id: Long = 0,
//        lat: Double = 0.0,
//        long: Double = 0.0,
//        country: String = "",
//        postcode: String = "",
//        ops: ULong = 0uL,
//    ): GeoListGeoRef
//    suspend fun createListGeo(
//        namespace: String,
//        lat: Double,
//        long: Double,
//        country: String,
//        postcode: String,
//    ): GeoListGeoRef
//    suspend fun updateListGeo(
//        namespace: String,
//        id: Long,
//        lat: Double,
//        long: Double,
//        country: String,
//        postcode: String,
//    )
//    suspend fun patchListGeoLat(
//        namespace: String,
//        id: Long,
//        lat: Double,
//    )
//    suspend fun patchListGeoLong(
//        namespace: String,
//        id: Long,
//        long: Double,
//    )
//    suspend fun patchListGeoCountry(
//        namespace: String,
//        id: Long,
//        country: String,
//    )
//    suspend fun patchListGeoPostcode(
//        namespace: String,
//        id: Long,
//        postcode: String,
//    )
//    object ListTracker {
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
//        const val OPS_LAT_EQ: ULong = 0x40uL
//        const val OPS_LAT_GT: ULong = 0x80uL
//        const val OPS_LAT_GTE: ULong = 0xC0uL
//        const val OPS_LAT_LT: ULong = 0x100uL
//        const val OPS_LAT_LTE: ULong = 0x140uL
//        const val OPS_LONG_EQ: ULong = 0x200uL
//        const val OPS_LONG_GT: ULong = 0x400uL
//        const val OPS_LONG_GTE: ULong = 0x600uL
//        const val OPS_LONG_LT: ULong = 0x800uL
//        const val OPS_LONG_LTE: ULong = 0xA00uL
//        const val OPS_TIMESTAMP_EQ: ULong = 0x1000uL
//        const val OPS_TIMESTAMP_GT: ULong = 0x2000uL
//        const val OPS_TIMESTAMP_GTE: ULong = 0x3000uL
//        const val OPS_TIMESTAMP_LT: ULong = 0x4000uL
//        const val OPS_TIMESTAMP_LTE: ULong = 0x5000uL
//    }
//    suspend fun listTracker(
//        namespace: String,
//        id: Long = 0,
//        userId: Long = 0,
//        lat: Double = 0.0,
//        long: Double = 0.0,
//        timestamp: Long = 0,
//        ops: ULong = 0uL,
//    ): GeoListTrackerRef
//    suspend fun createListTracker(
//        namespace: String,
//        userId: Long,
//        lat: Double,
//        long: Double,
//        timestamp: Long,
//    ): GeoListTrackerRef
//    suspend fun updateListTracker(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        lat: Double,
//        long: Double,
//        timestamp: Long,
//    )
//    suspend fun patchListTrackerUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    )
//    suspend fun patchListTrackerLat(
//        namespace: String,
//        id: Long,
//        lat: Double,
//    )
//    suspend fun patchListTrackerLong(
//        namespace: String,
//        id: Long,
//        long: Double,
//    )
//    suspend fun patchListTrackerTimestamp(
//        namespace: String,
//        id: Long,
//        timestamp: Long,
//    )
//}
//
//fun createRealGeoService(kv: KvService, http: HttpService): GeoService = RealGeoService(kv, http)
//
//class RealGeoService(
//    private val kv: KvService,
//    private val http: HttpService,
//    private val logger: LoggerService = createRealLoggerService("RealGeoService"),
//    private val url: String = kv.apiUrl,
//) : GeoService {
//
//    override suspend fun listGeo(
//        namespace: String,
//        id: Long,
//        lat: Double,
//        long: Double,
//        country: String,
//        postcode: String,
//        ops: ULong,
//    ): GeoListGeoRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, lat.toRawBits())
//        filter.writeLongLe(24, long.toRawBits())
//        filter.writeText(32, 2, country)
//        filter.writeText(34, 10, postcode)
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/geo/list-geo") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listGeo] ${response.status}: $reason" }
//            error("[listGeo] ${response.status}: $reason")
//        }
//        return GeoListGeoRef(response.readRawBytes())
//    }
//
//    override suspend fun createListGeo(
//        namespace: String,
//        lat: Double,
//        long: Double,
//        country: String,
//        postcode: String,
//    ): GeoListGeoRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, lat.toRawBits())
//        body.writeLongLe(24, long.toRawBits())
//        body.writeText(32, 2, country)
//        body.writeText(34, 10, postcode)
//        val response = http.client.post("$url/api/$namespace/geo/list-geo") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListGeo] ${response.status}: $reason" }
//            error("[createListGeo] ${response.status}: $reason")
//        }
//        return GeoListGeoRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListGeo(
//        namespace: String,
//        id: Long,
//        lat: Double,
//        long: Double,
//        country: String,
//        postcode: String,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, lat.toRawBits())
//        body.writeLongLe(24, long.toRawBits())
//        body.writeText(32, 2, country)
//        body.writeText(34, 10, postcode)
//        val response = http.client.put("$url/api/$namespace/geo/list-geo") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListGeo] ${response.status}: $reason" }
//            error("[updateListGeo] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListGeoLat(
//        namespace: String,
//        id: Long,
//        lat: Double,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, lat.toRawBits())
//        val response = http.client.patch("$url/api/$namespace/geo/list-geo/lat") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListGeoLat] ${response.status}: $reason" }
//            error("[patchListGeoLat] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListGeoLong(
//        namespace: String,
//        id: Long,
//        long: Double,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, long.toRawBits())
//        val response = http.client.patch("$url/api/$namespace/geo/list-geo/long") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListGeoLong] ${response.status}: $reason" }
//            error("[patchListGeoLong] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListGeoCountry(
//        namespace: String,
//        id: Long,
//        country: String,
//    ) {
//        val body = ByteArray(10)
//        body.writeLongLe(0, id)
//        body.writeText(8, 2, country)
//        val response = http.client.patch("$url/api/$namespace/geo/list-geo/country") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListGeoCountry] ${response.status}: $reason" }
//            error("[patchListGeoCountry] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListGeoPostcode(
//        namespace: String,
//        id: Long,
//        postcode: String,
//    ) {
//        val body = ByteArray(18)
//        body.writeLongLe(0, id)
//        body.writeText(8, 10, postcode)
//        val response = http.client.patch("$url/api/$namespace/geo/list-geo/postcode") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListGeoPostcode] ${response.status}: $reason" }
//            error("[patchListGeoPostcode] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun listTracker(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        lat: Double,
//        long: Double,
//        timestamp: Long,
//        ops: ULong,
//    ): GeoListTrackerRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, userId)
//        filter.writeLongLe(24, lat.toRawBits())
//        filter.writeLongLe(32, long.toRawBits())
//        filter.writeLongLe(40, timestamp)
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/geo/list-tracker") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listTracker] ${response.status}: $reason" }
//            error("[listTracker] ${response.status}: $reason")
//        }
//        return GeoListTrackerRef(response.readRawBytes())
//    }
//
//    override suspend fun createListTracker(
//        namespace: String,
//        userId: Long,
//        lat: Double,
//        long: Double,
//        timestamp: Long,
//    ): GeoListTrackerRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, userId)
//        body.writeLongLe(24, lat.toRawBits())
//        body.writeLongLe(32, long.toRawBits())
//        body.writeLongLe(40, timestamp)
//        val response = http.client.post("$url/api/$namespace/geo/list-tracker") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListTracker] ${response.status}: $reason" }
//            error("[createListTracker] ${response.status}: $reason")
//        }
//        return GeoListTrackerRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListTracker(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        lat: Double,
//        long: Double,
//        timestamp: Long,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, userId)
//        body.writeLongLe(24, lat.toRawBits())
//        body.writeLongLe(32, long.toRawBits())
//        body.writeLongLe(40, timestamp)
//        val response = http.client.put("$url/api/$namespace/geo/list-tracker") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListTracker] ${response.status}: $reason" }
//            error("[updateListTracker] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListTrackerUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, userId)
//        val response = http.client.patch("$url/api/$namespace/geo/list-tracker/user-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListTrackerUserId] ${response.status}: $reason" }
//            error("[patchListTrackerUserId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListTrackerLat(
//        namespace: String,
//        id: Long,
//        lat: Double,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, lat.toRawBits())
//        val response = http.client.patch("$url/api/$namespace/geo/list-tracker/lat") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListTrackerLat] ${response.status}: $reason" }
//            error("[patchListTrackerLat] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListTrackerLong(
//        namespace: String,
//        id: Long,
//        long: Double,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, long.toRawBits())
//        val response = http.client.patch("$url/api/$namespace/geo/list-tracker/long") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListTrackerLong] ${response.status}: $reason" }
//            error("[patchListTrackerLong] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListTrackerTimestamp(
//        namespace: String,
//        id: Long,
//        timestamp: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, timestamp)
//        val response = http.client.patch("$url/api/$namespace/geo/list-tracker/timestamp") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListTrackerTimestamp] ${response.status}: $reason" }
//            error("[patchListTrackerTimestamp] ${response.status}: $reason")
//        }
//    }
//}
//