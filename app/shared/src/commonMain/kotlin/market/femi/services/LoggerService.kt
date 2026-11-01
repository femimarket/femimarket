//package market.femi.services
//
//import co.touchlab.kermit.Logger
//
//interface LoggerService {
//    fun i(throwable: Throwable? = null, tag: String? = null, message: () -> String)
//    fun w(throwable: Throwable? = null, tag: String? = null, message: () -> String)
//    fun e(throwable: Throwable? = null, tag: String? = null, message: () -> String)
//    fun d(throwable: Throwable? = null, tag: String? = null, message: () -> String)
//}
//
//fun createRealLoggerService(tag: String? = null): LoggerService =
//    RealKermitLogService(if (tag != null) Logger.withTag(tag) else Logger)
//
//class RealKermitLogService(private val logger: Logger = Logger) : LoggerService {
//    override fun i(throwable: Throwable?, tag: String?, message: () -> String) =
//        if (tag != null) logger.i(throwable, tag) { message() } else logger.i(throwable) { message() }
//
//    override fun w(throwable: Throwable?, tag: String?, message: () -> String) =
//        if (tag != null) logger.w(throwable, tag) { message() } else logger.w(throwable) { message() }
//
//    override fun e(throwable: Throwable?, tag: String?, message: () -> String) =
//        if (tag != null) logger.e(throwable, tag) { message() } else logger.e(throwable) { message() }
//
//    override fun d(throwable: Throwable?, tag: String?, message: () -> String) =
//        if (tag != null) logger.d(throwable, tag) { message() } else logger.d(throwable) { message() }
//}
//