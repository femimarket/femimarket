package market.femi.ui

actual fun deviceOnline(): Boolean = true

// This platform gives the reader no connectivity signal yet, and deviceOnline is always true here, so the wait is none.
actual suspend fun awaitOnline() {}
