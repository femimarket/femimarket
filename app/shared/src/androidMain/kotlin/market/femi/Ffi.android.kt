package market.femi

// The Rust FFI's class on Android: its native methods are the `Java_market_femi_Ffi_*` functions of ffi/src/jni.rs,
// in libffi.so, which build.sh puts in jniLibs.
object Ffi {
    init {
        System.loadLibrary("ffi")
    }

    // HCL text in, the page's tree out as its JSON text. A text that is not a page throws a RuntimeException that
    // carries the converter's own words.
    external fun hclToAst(text: String): String

    // The metadata calls (ffi/src/id3_ops.rs and ffi/src/xmp_ops.rs), each under its own name. Each takes the file's
    // full path: Rust opens the file and does all the work, and a write is renamed over the file in one step. A failure
    // throws a RuntimeException that carries the function's own words.
    external fun readId3(path: String): String
    external fun writeId3(path: String, patch: String)
    external fun readXmp(path: String): String
    external fun writeXmp(path: String, namespace: String, key: String, value: String)
    external fun deleteXmp(path: String, namespace: String, key: String)
    external fun extractId3Picture(path: String, kind: String, outPath: String)
    external fun extractId3Object(path: String, description: String, outPath: String)
    external fun embedId3Picture(path: String, inPath: String, mime: String, kind: String, description: String)
    external fun embedId3Object(path: String, inPath: String, mime: String, fileName: String, description: String)
}
