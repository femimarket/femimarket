@file:OptIn(ExperimentalWasmJsInterop::class)

package market.femi.ui

import kotlin.js.ExperimentalWasmJsInterop
import kotlin.js.Promise
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.await

// The FFI's WASM (ffi_bg.wasm) and the script wasm-pack makes for it (ffi.js), both beside the app's own files. The
// script is taken in at the first call and the WASM started once; every call after that goes straight to hcl_to_ast.
@JsFun("""(text) => {
    const app = globalThis;
    if (!app.ffiStarted) app.ffiStarted = import(/* webpackIgnore: true */ "/ffi.js").then((ffi) => ffi.default().then(() => ffi));
    return app.ffiStarted.then((ffi) => ffi.hcl_to_ast(text));
}""")
private external fun ffiHclToAst(text: String): Promise<JsString>

actual suspend fun hclToAst(text: String): String =
    try {
        ffiHclToAst(text).await<JsString>().toString()
    } catch (e: CancellationException) {
        throw e
    } catch (e: Throwable) {
        error(e.message ?: "the hcl could not be turned into a tree")
    }
