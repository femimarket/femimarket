//package market.femi.services
//
//import io.ktor.client.request.post
//import io.ktor.client.request.setBody
//import io.ktor.client.statement.readRawBytes
//import io.ktor.http.ContentType
//import io.ktor.http.contentType
//import io.ktor.http.isSuccess
//import market.femi.models.TravelComputeJourneyRef
//import market.femi.models.writeIntLe
//import market.femi.models.writeLongLe
//
//interface TravelService {
//    suspend fun computeJourney(
//        fromLat: Double,
//        fromLong: Double,
//        toLat: Double,
//        toLong: Double,
//        date: Int,
//        travelMins: Int,
//        transport: UByte,
//    ): TravelComputeJourneyRef
//}
//
//fun createRealTravelService(kv: KvService, http: HttpService): TravelService = RealTravelService(kv, http)
//
//class RealTravelService(
//    private val kv: KvService,
//    private val http: HttpService,
//    private val logger: LoggerService = createRealLoggerService("RealTravelService"),
//    private val url: String = "${kv.apiUrl}/api/travel",
//) : TravelService {
//
//    override suspend fun computeJourney(
//        fromLat: Double,
//        fromLong: Double,
//        toLat: Double,
//        toLong: Double,
//        date: Int,
//        travelMins: Int,
//        transport: UByte,
//    ): TravelComputeJourneyRef {
//        val body = ByteArray(64)
//        body.writeLongLe(8, fromLat.toRawBits())
//        body.writeLongLe(16, fromLong.toRawBits())
//        body.writeLongLe(24, toLat.toRawBits())
//        body.writeLongLe(32, toLong.toRawBits())
//        body.writeIntLe(48, date)
//        body.writeIntLe(52, travelMins)
//        body[56] = transport.toByte()
//        val response = http.client.post("$url/compute-journey") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            logger.e { "[computeJourney] ${response.status}" }
//            error("[computeJourney] ${response.status}")
//        }
//        return TravelComputeJourneyRef(response.readRawBytes())
//    }
//}
//