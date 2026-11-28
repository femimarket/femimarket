package market.femi.ui

import kotlin.js.Promise
import kotlinx.coroutines.await

@JsFun("() => navigator.onLine ? Promise.resolve() : new Promise((done) => window.addEventListener('online', () => done(), { once: true }))")
private external fun onlineAgain(): Promise<JsAny?>

actual fun deviceOnline(): Boolean = kotlinx.browser.window.navigator.onLine

actual suspend fun awaitOnline() {
    onlineAgain().await<JsAny?>()
}
