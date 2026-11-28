package market.femi.ui

// Whether the device has a network connection; true where the platform can't tell.
expect fun deviceOnline(): Boolean

/** Returns when the device is online: at once if it is, else when the system says the connection is back (the
 *  browser's online event). Where the platform gives no such signal, it returns at once, as deviceOnline there is
 *  always true. */
expect suspend fun awaitOnline()
