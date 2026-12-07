/* @ts-self-types="./ffi.d.ts" */

/**
 * Built-in XMP namespaces (enum for JavaScript)
 *
 * These enum values can be used in JavaScript to reference standard XMP namespaces.
 *
 * # Example
 *
 * ```javascript
 * import { Namespace, namespace_uri } from './pkg/xmpkit.js';
 * meta.set_property(namespace_uri(Namespace.Xmp), "CreatorTool", "MyApp");
 * ```
 * @enum {0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21}
 */
export const Namespace = Object.freeze({
    /**
     * XMP Basic namespace
     */
    Xmp: 0, "0": "Xmp",
    /**
     * Dublin Core namespace
     */
    Dc: 1, "1": "Dc",
    /**
     * EXIF namespace
     */
    Exif: 2, "2": "Exif",
    /**
     * EXIF Aux namespace
     */
    ExifAux: 3, "3": "ExifAux",
    /**
     * EXIF 2.32 Extension namespace
     */
    ExifEx: 4, "4": "ExifEx",
    /**
     * IPTC Core namespace
     */
    IptcCore: 5, "5": "IptcCore",
    /**
     * IPTC Extension namespace
     */
    IptcExt: 6, "6": "IptcExt",
    /**
     * Photoshop namespace
     */
    Photoshop: 7, "7": "Photoshop",
    /**
     * Camera Raw namespace
     */
    CameraRaw: 8, "8": "CameraRaw",
    /**
     * XMP Rights namespace
     */
    XmpRights: 9, "9": "XmpRights",
    /**
     * XMP Media Management namespace
     */
    XmpMm: 10, "10": "XmpMm",
    /**
     * XMP Basic Job Ticket namespace
     */
    XmpBj: 11, "11": "XmpBj",
    /**
     * TIFF namespace
     */
    Tiff: 12, "12": "Tiff",
    /**
     * PDF namespace
     */
    Pdf: 13, "13": "Pdf",
    /**
     * PDF/X namespace
     */
    Pdfx: 14, "14": "Pdfx",
    /**
     * PDF/A namespace
     */
    Pdfa: 15, "15": "Pdfa",
    /**
     * XMP Dynamic Media namespace
     */
    XmpDm: 16, "16": "XmpDm",
    /**
     * XMP PagedText namespace
     */
    XmpPaged: 17, "17": "XmpPaged",
    /**
     * XMP Graphics namespace
     */
    XmpGraphics: 18, "18": "XmpGraphics",
    /**
     * XMP Image namespace
     */
    XmpImage: 19, "19": "XmpImage",
    /**
     * RDF namespace
     */
    Rdf: 20, "20": "Rdf",
    /**
     * XML namespace
     */
    Xml: 21, "21": "Xml",
});

/**
 * A qualifier for an XMP property
 *
 * Qualifiers provide additional information about XMP properties.
 * They can be used to add language information, type information, etc.
 */
export class Qualifier {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        QualifierFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_qualifier_free(ptr, 0);
    }
    /**
     * Get the name of the qualifier
     * @returns {string}
     */
    get name() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.qualifier_name(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Get the namespace URI of the qualifier
     * @returns {string}
     */
    get namespace() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.qualifier_namespace(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Create a new qualifier
     *
     * # Arguments
     * * `namespace` - Namespace URI (e.g., "http://ns.adobe.com/xap/1.0/")
     * * `name` - Qualifier name (e.g., "lang")
     * * `value` - Qualifier value (e.g., "en-US")
     * @param {string} namespace
     * @param {string} name
     * @param {string} value
     */
    constructor(namespace, name, value) {
        const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ptr2 = passStringToWasm0(value, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len2 = WASM_VECTOR_LEN;
        const ret = wasm.qualifier_new(ptr0, len0, ptr1, len1, ptr2, len2);
        this.__wbg_ptr = ret;
        QualifierFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * Get the full path of the qualifier (namespace:name)
     * @returns {string}
     */
    path() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.qualifier_path(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Get the value of the qualifier
     * @returns {string}
     */
    get value() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.qualifier_value(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
}
if (Symbol.dispose) Qualifier.prototype[Symbol.dispose] = Qualifier.prototype.free;

/**
 * Format that each sample has. Usually, this corresponds to the sampling
 * depth of the audio source. For example, 16 bit quantized samples can be
 * encoded in `i16` or `u16`. Note that the quantized sampling depth is not
 * directly visible for formats where [`is_float`] is true.
 *
 * Also note that the backend must support the encoding of the quantized
 * samples in the given format, as there is no generic transformation from one
 * format into the other done inside the frontend-library code. You can query
 * the supported formats by using [`supported_input_configs`].
 *
 * A good rule of thumb is to use [`SampleFormat::I16`] as this covers typical
 * music (WAV, MP3) as well as typical audio input devices on most platforms,
 *
 * [`is_float`]: SampleFormat::is_float
 * [`supported_input_configs`]: crate::traits::DeviceTrait::supported_input_configs
 * @enum {0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14}
 */
export const SampleFormat = Object.freeze({
    /**
     * `i8` with a valid range of `i8::MIN..=i8::MAX` with `0` being the origin.
     */
    I8: 0, "0": "I8",
    /**
     * `i16` with a valid range of `i16::MIN..=i16::MAX` with `0` being the origin.
     */
    I16: 1, "1": "I16",
    /**
     * `I24` with a valid range of `-(1 << 23)..=((1 << 23) - 1)` with `0` being the origin.
     *
     * This format uses 4 bytes of storage but only 24 bits are significant.
     */
    I24: 2, "2": "I24",
    /**
     * `i32` with a valid range of `i32::MIN..=i32::MAX` with `0` being the origin.
     */
    I32: 3, "3": "I32",
    /**
     * `i64` with a valid range of `i64::MIN..=i64::MAX` with `0` being the origin.
     */
    I64: 4, "4": "I64",
    /**
     * `u8` with a valid range of `u8::MIN..=u8::MAX` with `1 << 7 == 128` being the origin.
     */
    U8: 5, "5": "U8",
    /**
     * `u16` with a valid range of `u16::MIN..=u16::MAX` with `1 << 15 == 32768` being the origin.
     */
    U16: 6, "6": "U16",
    /**
     * `U24` with a valid range of `0..=((1 << 24) - 1)` with `1 << 23 == 8388608` being the origin.
     *
     * This format uses 4 bytes of storage but only 24 bits are significant.
     */
    U24: 7, "7": "U24",
    /**
     * `u32` with a valid range of `u32::MIN..=u32::MAX` with `1 << 31` being the origin.
     */
    U32: 8, "8": "U32",
    /**
     * `U48` with a valid range of '0..(1 << 48)' with `1 << 47` being the origin
     * `u64` with a valid range of `u64::MIN..=u64::MAX` with `1 << 63` being the origin.
     */
    U64: 9, "9": "U64",
    /**
     * `f32` with a valid range of `-1.0..=1.0` with `0.0` being the origin.
     */
    F32: 10, "10": "F32",
    /**
     * `f64` with a valid range of `-1.0..=1.0` with `0.0` being the origin.
     */
    F64: 11, "11": "F64",
    /**
     * DSD 1-bit stream in u8 container (8 bits = 8 DSD samples) with 0x69 being the silence byte pattern.
     */
    DsdU8: 12, "12": "DsdU8",
    /**
     * DSD 1-bit stream in u16 container (16 bits = 16 DSD samples) with 0x69 being the silence byte pattern.
     */
    DsdU16: 13, "13": "DsdU16",
    /**
     * DSD 1-bit stream in u32 container (32 bits = 32 DSD samples) with 0x69 being the silence byte pattern.
     */
    DsdU32: 14, "14": "DsdU32",
});

/**
 * The set of parameters used to describe how to open a stream.
 *
 * The sample format is omitted in favour of using a sample type.
 *
 * See also [`BufferSize`] for details on buffer size behavior and latency considerations.
 */
export class StreamConfig {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        StreamConfigFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_streamconfig_free(ptr, 0);
    }
    /**
     * @returns {number | undefined}
     */
    get buffer_size() {
        const ret = wasm.__wbg_get_streamconfig_buffer_size(this.__wbg_ptr);
        return ret === Number.MAX_SAFE_INTEGER ? undefined : ret;
    }
    /**
     * @returns {number}
     */
    get channels() {
        const ret = wasm.__wbg_get_streamconfig_channels(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    get sample_rate() {
        const ret = wasm.__wbg_get_streamconfig_sample_rate(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {number | null} [arg0]
     */
    set buffer_size(arg0) {
        wasm.__wbg_set_streamconfig_buffer_size(this.__wbg_ptr, isLikeNone(arg0) ? Number.MAX_SAFE_INTEGER : (arg0) >>> 0);
    }
    /**
     * @param {number} arg0
     */
    set channels(arg0) {
        wasm.__wbg_set_streamconfig_channels(this.__wbg_ptr, arg0);
    }
    /**
     * @param {number} arg0
     */
    set sample_rate(arg0) {
        wasm.__wbg_set_streamconfig_sample_rate(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) StreamConfig.prototype[Symbol.dispose] = StreamConfig.prototype.free;

/**
 * XMP Date/Time structure
 *
 * Represents a date/time value with optional components.
 * XMP supports partial dates (e.g., just year, or year-month).
 */
export class XmpDateTime {
    static __wrap(ptr) {
        const obj = Object.create(XmpDateTime.prototype);
        obj.__wbg_ptr = ptr;
        XmpDateTimeFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        XmpDateTimeFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_xmpdatetime_free(ptr, 0);
    }
    /**
     * Get the day (1-31, 0 means not set)
     * @returns {number}
     */
    get day() {
        const ret = wasm.xmpdatetime_day(this.__wbg_ptr);
        return ret;
    }
    /**
     * Format as XMP date/time string
     * @returns {string}
     */
    format() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.xmpdatetime_format(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Whether date components are present
     * @returns {boolean}
     */
    get has_date() {
        const ret = wasm.xmpdatetime_has_date(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Whether time components are present
     * @returns {boolean}
     */
    get has_time() {
        const ret = wasm.xmpdatetime_has_time(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Whether timezone is present
     * @returns {boolean}
     */
    get has_timezone() {
        const ret = wasm.xmpdatetime_has_timezone(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Get the hour (0-23)
     * @returns {number}
     */
    get hour() {
        const ret = wasm.xmpdatetime_hour(this.__wbg_ptr);
        return ret;
    }
    /**
     * Get the minute (0-59)
     * @returns {number}
     */
    get minute() {
        const ret = wasm.xmpdatetime_minute(this.__wbg_ptr);
        return ret;
    }
    /**
     * Get the month (1-12, 0 means not set)
     * @returns {number}
     */
    get month() {
        const ret = wasm.xmpdatetime_month(this.__wbg_ptr);
        return ret;
    }
    /**
     * Get the nanoseconds (0-999999999)
     * @returns {number}
     */
    get nanosecond() {
        const ret = wasm.xmpdatetime_nanosecond(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * Create a new empty XMP date/time
     */
    constructor() {
        const ret = wasm.xmpdatetime_new();
        this.__wbg_ptr = ret;
        XmpDateTimeFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * Parse an XMP date/time string
     *
     * XMP date/time format:
     * - `YYYY` - year only
     * - `YYYY-MM` - year and month
     * - `YYYY-MM-DD` - date only
     * - `YYYY-MM-DDThh:mm:ss` - date and time
     * - `YYYY-MM-DDThh:mm:ss.sss` - with fractional seconds
     * - `YYYY-MM-DDThh:mm:ssZ` - UTC timezone
     * - `YYYY-MM-DDThh:mm:ss+hh:mm` - timezone offset
     *
     * # Example
     *
     * ```javascript
     * import { XmpDateTime } from './pkg/xmpkit.js';
     * const dt = XmpDateTime.parse("2023-12-25T10:30:00Z");
     * console.log(dt.year); // 2023
     * ```
     * @param {string} s
     * @returns {XmpDateTime}
     */
    static parse(s) {
        const ptr0 = passStringToWasm0(s, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.xmpdatetime_parse(ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return XmpDateTime.__wrap(ret[0]);
    }
    /**
     * Get the second (0-59)
     * @returns {number}
     */
    get second() {
        const ret = wasm.xmpdatetime_second(this.__wbg_ptr);
        return ret;
    }
    /**
     * Timezone hour offset (0-23)
     * @returns {number}
     */
    get tz_hour() {
        const ret = wasm.xmpdatetime_tz_hour(this.__wbg_ptr);
        return ret;
    }
    /**
     * Timezone minute offset (0-59)
     * @returns {number}
     */
    get tz_minute() {
        const ret = wasm.xmpdatetime_tz_minute(this.__wbg_ptr);
        return ret;
    }
    /**
     * Timezone sign: -1 (west), 0 (UTC), +1 (east)
     * @returns {number}
     */
    get tz_sign() {
        const ret = wasm.xmpdatetime_tz_sign(this.__wbg_ptr);
        return ret;
    }
    /**
     * Get the year
     * @returns {number}
     */
    get year() {
        const ret = wasm.xmpdatetime_year(this.__wbg_ptr);
        return ret;
    }
}
if (Symbol.dispose) XmpDateTime.prototype[Symbol.dispose] = XmpDateTime.prototype.free;

/**
 * WebAssembly error type for XMP operations
 *
 * This provides structured error information that JavaScript can inspect.
 *
 * # Example
 *
 * ```javascript
 * import { XmpErrorKind } from './pkg/xmpkit.js';
 * try {
 *     file.from_bytes(data);
 * } catch (error) {
 *     if (error instanceof XmpError) {
 *         if (error.kind === XmpErrorKind.BadParam) {
 *             console.log("Bad parameter error:", error.message);
 *         }
 *     }
 * }
 * ```
 */
export class XmpError {
    static __wrap(ptr) {
        const obj = Object.create(XmpError.prototype);
        obj.__wbg_ptr = ptr;
        XmpErrorFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        XmpErrorFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_xmperror_free(ptr, 0);
    }
    /**
     * Get the error kind enum value
     * @returns {XmpErrorKind}
     */
    get kind() {
        const ret = wasm.xmperror_kind(this.__wbg_ptr);
        return ret;
    }
    /**
     * Get the error message
     * @returns {string}
     */
    get message() {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.xmperror_message(this.__wbg_ptr);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
}
if (Symbol.dispose) XmpError.prototype[Symbol.dispose] = XmpError.prototype.free;

/**
 * XMP Error kinds (exported enum for JavaScript)
 *
 * These enum values can be used in JavaScript to check error types:
 *
 * ```javascript
 * import { XmpErrorKind } from './pkg/xmpkit.js';
 * try {
 *     file.from_bytes(data);
 * } catch (error) {
 *     if (error.kind() === XmpErrorKind.BadParam) {
 *         console.log("Bad parameter error");
 *     }
 * }
 * ```
 * @enum {0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9}
 */
export const XmpErrorKind = Object.freeze({
    /**
     * Bad parameter error
     */
    BadParam: 0, "0": "BadParam",
    /**
     * Bad value error
     */
    BadValue: 1, "1": "BadValue",
    /**
     * Bad schema error
     */
    BadSchema: 2, "2": "BadSchema",
    /**
     * Bad XPath error
     */
    BadXPath: 3, "3": "BadXPath",
    /**
     * Parse error
     */
    ParseError: 4, "4": "ParseError",
    /**
     * Serialization error
     */
    SerializationError: 5, "5": "SerializationError",
    /**
     * IO error
     */
    IoError: 6, "6": "IoError",
    /**
     * Internal error
     */
    InternalError: 7, "7": "InternalError",
    /**
     * Not found error
     */
    NotFound: 8, "8": "NotFound",
    /**
     * Not supported error
     */
    NotSupported: 9, "9": "NotSupported",
});

/**
 * XmpFile for WebAssembly
 *
 * Provides the same API as Rust's `XmpFile`.
 *
 * # Example
 *
 * ```javascript
 * import init, { XmpFile, XmpOptions } from './pkg/xmpkit.js';
 * await init();
 *
 * // Read-only mode (memory efficient)
 * const file = new XmpFile();
 * file.from_bytes(fileData);
 * const meta = file.get_xmp();
 *
 * // Read and write mode
 * const file2 = new XmpFile();
 * const options = new XmpOptions();
 * options.for_update();  // Required for write_to_bytes()
 * file2.from_bytes_with(fileData, options);
 * const meta2 = file2.get_xmp();
 * if (meta2) {
 *     meta2.set_property("http://ns.adobe.com/xap/1.0/", "CreatorTool", "MyApp");
 *     file2.put_xmp(meta2);
 * }
 * const modifiedData = file2.write_to_bytes();
 * ```
 */
export class XmpFile {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        XmpFileFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_xmpfile_free(ptr, 0);
    }
    /**
     * Load XMP from file bytes
     * @param {Uint8Array} data
     */
    from_bytes(data) {
        const ptr0 = passArray8ToWasm0(data, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.xmpfile_from_bytes(this.__wbg_ptr, ptr0, len0);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * Load XMP from file bytes with options
     *
     * # Arguments
     * * `data` - File data as Uint8Array
     * * `options` - Opening options (e.g., use_packet_scanning, limited_scanning)
     *
     * # Example
     *
     * ```javascript
     * const options = new XmpOptions();
     * options.use_packet_scanning();
     * file.from_bytes_with(data, options);
     * ```
     * @param {Uint8Array} data
     * @param {XmpOptions} options
     */
    from_bytes_with(data, options) {
        const ptr0 = passArray8ToWasm0(data, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        _assertClass(options, XmpOptions);
        const ret = wasm.xmpfile_from_bytes_with(this.__wbg_ptr, ptr0, len0, options.__wbg_ptr);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * Get XMP metadata (returns an XmpMeta instance)
     * @returns {XmpMeta | undefined}
     */
    get_xmp() {
        const ret = wasm.xmpfile_get_xmp(this.__wbg_ptr);
        return ret === 0 ? undefined : XmpMeta.__wrap(ret);
    }
    /**
     * Create a new XmpFile instance
     */
    constructor() {
        const ret = wasm.xmpfile_new();
        this.__wbg_ptr = ret;
        XmpFileFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * Set XMP metadata
     * @param {XmpMeta} meta
     */
    put_xmp(meta) {
        _assertClass(meta, XmpMeta);
        var ptr0 = meta.__destroy_into_raw();
        wasm.xmpfile_put_xmp(this.__wbg_ptr, ptr0);
    }
    /**
     * Write file to bytes
     * @returns {Uint8Array}
     */
    write_to_bytes() {
        const ret = wasm.xmpfile_write_to_bytes(this.__wbg_ptr);
        if (ret[3]) {
            throw takeFromExternrefTable0(ret[2]);
        }
        var v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        return v1;
    }
}
if (Symbol.dispose) XmpFile.prototype[Symbol.dispose] = XmpFile.prototype.free;

/**
 * XmpMeta for WebAssembly
 *
 * Provides the same API as Rust's `XmpMeta`.
 *
 * # Example
 *
 * ```javascript
 * import init, { XmpMeta } from './pkg/xmpkit.js';
 * await init();
 *
 * const meta = XmpMeta.parse(xmpPacketString);
 * const creatorTool = meta.get_property("http://ns.adobe.com/xap/1.0/", "CreatorTool");
 * meta.set_property("http://ns.adobe.com/xap/1.0/", "CreatorTool", "MyApp");
 * const serialized = meta.serialize();
 * ```
 */
export class XmpMeta {
    static __wrap(ptr) {
        const obj = Object.create(XmpMeta.prototype);
        obj.__wbg_ptr = ptr;
        XmpMetaFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        XmpMetaFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_xmpmeta_free(ptr, 0);
    }
    /**
     * Get the about URI
     * @returns {string | undefined}
     */
    about_uri() {
        const ret = wasm.xmpmeta_about_uri(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]).slice();
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * Append an item to an array property
     * @param {string} namespace
     * @param {string} path
     * @param {string} value
     */
    append_array_item(namespace, path, value) {
        const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ptr2 = passStringToWasm0(value, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len2 = WASM_VECTOR_LEN;
        const ret = wasm.xmpmeta_append_array_item(this.__wbg_ptr, ptr0, len0, ptr1, len1, ptr2, len2);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * Delete an item from an array property
     * @param {string} namespace
     * @param {string} path
     * @param {number} index
     */
    delete_array_item(namespace, path, index) {
        const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ret = wasm.xmpmeta_delete_array_item(this.__wbg_ptr, ptr0, len0, ptr1, len1, index);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * Delete a property
     * @param {string} namespace
     * @param {string} path
     */
    delete_property(namespace, path) {
        const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ret = wasm.xmpmeta_delete_property(this.__wbg_ptr, ptr0, len0, ptr1, len1);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * Delete a struct field
     * @param {string} namespace
     * @param {string} struct_path
     * @param {string} field
     */
    delete_struct_field(namespace, struct_path, field) {
        const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(struct_path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ptr2 = passStringToWasm0(field, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len2 = WASM_VECTOR_LEN;
        const ret = wasm.xmpmeta_delete_struct_field(this.__wbg_ptr, ptr0, len0, ptr1, len1, ptr2, len2);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * Get an array item by index
     * @param {string} namespace
     * @param {string} path
     * @param {number} index
     * @returns {string | undefined}
     */
    get_array_item(namespace, path, index) {
        const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ret = wasm.xmpmeta_get_array_item(this.__wbg_ptr, ptr0, len0, ptr1, len1, index);
        let v3;
        if (ret[0] !== 0) {
            v3 = getStringFromWasm0(ret[0], ret[1]).slice();
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v3;
    }
    /**
     * Get the size of an array property
     * @param {string} namespace
     * @param {string} path
     * @returns {number | undefined}
     */
    get_array_size(namespace, path) {
        const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ret = wasm.xmpmeta_get_array_size(this.__wbg_ptr, ptr0, len0, ptr1, len1);
        return ret === Number.MAX_SAFE_INTEGER ? undefined : ret;
    }
    /**
     * Get a property value
     *
     * Returns the property value as a string, or null if not found.
     * For complex types, returns a JSON string representation.
     *
     * # Arguments
     * * `namespace` - Namespace URI (e.g., "http://ns.adobe.com/xap/1.0/")
     * * `property` - Property name (e.g., "CreatorTool", "title")
     * @param {string} namespace
     * @param {string} property
     * @returns {string | undefined}
     */
    get_property(namespace, property) {
        const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(property, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ret = wasm.xmpmeta_get_property(this.__wbg_ptr, ptr0, len0, ptr1, len1);
        let v3;
        if (ret[0] !== 0) {
            v3 = getStringFromWasm0(ret[0], ret[1]).slice();
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v3;
    }
    /**
     * Get a struct field value
     * @param {string} namespace
     * @param {string} struct_path
     * @param {string} field
     * @returns {string | undefined}
     */
    get_struct_field(namespace, struct_path, field) {
        const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(struct_path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ptr2 = passStringToWasm0(field, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len2 = WASM_VECTOR_LEN;
        const ret = wasm.xmpmeta_get_struct_field(this.__wbg_ptr, ptr0, len0, ptr1, len1, ptr2, len2);
        let v4;
        if (ret[0] !== 0) {
            v4 = getStringFromWasm0(ret[0], ret[1]).slice();
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v4;
    }
    /**
     * Check if a property exists
     * @param {string} namespace
     * @param {string} path
     * @returns {boolean}
     */
    has_property(namespace, path) {
        const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ret = wasm.xmpmeta_has_property(this.__wbg_ptr, ptr0, len0, ptr1, len1);
        return ret !== 0;
    }
    /**
     * Insert an item into an array property at a specific index
     * @param {string} namespace
     * @param {string} path
     * @param {number} index
     * @param {string} value
     */
    insert_array_item(namespace, path, index, value) {
        const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ptr2 = passStringToWasm0(value, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len2 = WASM_VECTOR_LEN;
        const ret = wasm.xmpmeta_insert_array_item(this.__wbg_ptr, ptr0, len0, ptr1, len1, index, ptr2, len2);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * Create a new empty XmpMeta instance
     */
    constructor() {
        const ret = wasm.xmpmeta_new();
        this.__wbg_ptr = ret;
        XmpMetaFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * Parse XMP packet string
     * @param {string} xmp_packet
     * @returns {XmpMeta}
     */
    static parse(xmp_packet) {
        const ptr0 = passStringToWasm0(xmp_packet, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.xmpmeta_parse(ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return XmpMeta.__wrap(ret[0]);
    }
    /**
     * Serialize to RDF/XML string
     * @returns {string}
     */
    serialize() {
        let deferred2_0;
        let deferred2_1;
        try {
            const ret = wasm.xmpmeta_serialize(this.__wbg_ptr);
            var ptr1 = ret[0];
            var len1 = ret[1];
            if (ret[3]) {
                ptr1 = 0; len1 = 0;
                throw takeFromExternrefTable0(ret[2]);
            }
            deferred2_0 = ptr1;
            deferred2_1 = len1;
            return getStringFromWasm0(ptr1, len1);
        } finally {
            wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
        }
    }
    /**
     * Serialize to XMP packet string (with <?xpacket> wrapper)
     * @returns {string}
     */
    serialize_packet() {
        let deferred2_0;
        let deferred2_1;
        try {
            const ret = wasm.xmpmeta_serialize_packet(this.__wbg_ptr);
            var ptr1 = ret[0];
            var len1 = ret[1];
            if (ret[3]) {
                ptr1 = 0; len1 = 0;
                throw takeFromExternrefTable0(ret[2]);
            }
            deferred2_0 = ptr1;
            deferred2_1 = len1;
            return getStringFromWasm0(ptr1, len1);
        } finally {
            wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
        }
    }
    /**
     * Set the about URI
     * @param {string} uri
     */
    set_about_uri(uri) {
        const ptr0 = passStringToWasm0(uri, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.xmpmeta_set_about_uri(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Set a property value
     *
     * # Arguments
     * * `namespace` - Namespace URI (e.g., "http://ns.adobe.com/xap/1.0/")
     * * `property` - Property name (e.g., "CreatorTool", "title")
     * * `value` - Property value as string
     * @param {string} namespace
     * @param {string} property
     * @param {string} value
     */
    set_property(namespace, property, value) {
        const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(property, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ptr2 = passStringToWasm0(value, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len2 = WASM_VECTOR_LEN;
        const ret = wasm.xmpmeta_set_property(this.__wbg_ptr, ptr0, len0, ptr1, len1, ptr2, len2);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * Set a struct field value
     * @param {string} namespace
     * @param {string} struct_path
     * @param {string} field
     * @param {string} value
     */
    set_struct_field(namespace, struct_path, field, value) {
        const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(struct_path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ptr2 = passStringToWasm0(field, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len2 = WASM_VECTOR_LEN;
        const ptr3 = passStringToWasm0(value, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len3 = WASM_VECTOR_LEN;
        const ret = wasm.xmpmeta_set_struct_field(this.__wbg_ptr, ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
}
if (Symbol.dispose) XmpMeta.prototype[Symbol.dispose] = XmpMeta.prototype.free;

/**
 * Options for reading XMP metadata from files or memory (WebAssembly)
 *
 * Configure how XMP data is read and processed.
 *
 * # Example
 *
 * ```javascript
 * // For read-only operations (memory efficient)
 * const file = new XmpFile();
 * file.from_bytes(data);
 * const meta = file.get_xmp();
 *
 * // For read and write operations
 * const options = new XmpOptions();
 * options.for_update();  // Required if you want to write changes
 * file.from_bytes_with(data, options);
 * // ... modify metadata ...
 * const modifiedData = file.write_to_bytes();
 * ```
 */
export class XmpOptions {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        XmpOptionsFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_xmpoptions_free(ptr, 0);
    }
    /**
     * Open for reading and writing
     *
     * This option is **required** if you want to use `write_to_bytes()` later.
     * When enabled, the original file data is stored in memory for later writing.
     *
     * If you only need to read XMP metadata, you can skip this option to save memory.
     */
    for_update() {
        wasm.xmpoptions_for_update(this.__wbg_ptr);
    }
    /**
     * Only packet scan files "known" to need scanning
     */
    limited_scanning() {
        wasm.xmpoptions_limited_scanning(this.__wbg_ptr);
    }
    /**
     * Create default options
     */
    constructor() {
        const ret = wasm.xmpoptions_new();
        this.__wbg_ptr = ret;
        XmpOptionsFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * Only the XMP is wanted (allows optimizations)
     */
    only_xmp() {
        wasm.xmpoptions_only_xmp(this.__wbg_ptr);
    }
    /**
     * Be strict about only attempting to use the designated file handler
     */
    strict() {
        wasm.xmpoptions_strict(this.__wbg_ptr);
    }
    /**
     * Force packet scanning (do not use smart handler)
     */
    use_packet_scanning() {
        wasm.xmpoptions_use_packet_scanning(this.__wbg_ptr);
    }
    /**
     * Require the use of a smart handler
     */
    use_smart_handler() {
        wasm.xmpoptions_use_smart_handler(this.__wbg_ptr);
    }
}
if (Symbol.dispose) XmpOptions.prototype[Symbol.dispose] = XmpOptions.prototype.free;

/**
 * XMP property value types
 *
 * Represents different types of values that can be stored in XMP properties.
 */
export class XmpValue {
    static __wrap(ptr) {
        const obj = Object.create(XmpValue.prototype);
        obj.__wbg_ptr = ptr;
        XmpValueFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        XmpValueFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_xmpvalue_free(ptr, 0);
    }
    /**
     * Get the value as a boolean, if it is a boolean type
     * @returns {boolean | undefined}
     */
    as_boolean() {
        const ret = wasm.xmpvalue_as_boolean(this.__wbg_ptr);
        return ret === 0xFFFFFF ? undefined : ret !== 0;
    }
    /**
     * Get the value as a date/time string, if it is a date/time type
     * @returns {string | undefined}
     */
    as_date_time() {
        const ret = wasm.xmpvalue_as_date_time(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]).slice();
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * Get the value as an integer, if it is an integer type
     * @returns {bigint | undefined}
     */
    as_integer() {
        const ret = wasm.xmpvalue_as_integer(this.__wbg_ptr);
        return ret[0] === 0 ? undefined : ret[1];
    }
    /**
     * Get the value as a string, if it is a string type
     * @returns {string | undefined}
     */
    as_string() {
        const ret = wasm.xmpvalue_as_string(this.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]).slice();
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * Create a boolean value
     * @param {boolean} b
     * @returns {XmpValue}
     */
    static boolean(b) {
        const ret = wasm.xmpvalue_boolean(b);
        return XmpValue.__wrap(ret);
    }
    /**
     * Create a date/time value
     * @param {string} dt
     * @returns {XmpValue}
     */
    static date_time(dt) {
        const ptr0 = passStringToWasm0(dt, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.xmpvalue_date_time(ptr0, len0);
        return XmpValue.__wrap(ret);
    }
    /**
     * Create an integer value
     * @param {bigint} i
     * @returns {XmpValue}
     */
    static integer(i) {
        const ret = wasm.xmpvalue_integer(i);
        return XmpValue.__wrap(ret);
    }
    /**
     * Get the value kind
     * @returns {XmpValueKind}
     */
    get kind() {
        const ret = wasm.xmpvalue_kind(this.__wbg_ptr);
        return ret;
    }
    /**
     * Create a string value
     * @param {string} s
     */
    constructor(s) {
        const ptr0 = passStringToWasm0(s, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.xmpvalue_string(ptr0, len0);
        this.__wbg_ptr = ret;
        XmpValueFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
}
if (Symbol.dispose) XmpValue.prototype[Symbol.dispose] = XmpValue.prototype.free;

/**
 * XMP value type kind
 * @enum {0 | 1 | 2 | 3}
 */
export const XmpValueKind = Object.freeze({
    /**
     * String value
     */
    String: 0, "0": "String",
    /**
     * Integer value
     */
    Integer: 1, "1": "Integer",
    /**
     * Boolean value
     */
    Boolean: 2, "2": "Boolean",
    /**
     * Date/time value
     */
    DateTime: 3, "3": "DateTime",
});

/**
 * @param {bigint} handle
 */
export function aud_clear_loop(handle) {
    wasm.aud_clear_loop(handle);
}

/**
 * @param {string} _input_path
 * @param {string} _out_pcm_path
 * @returns {bigint}
 */
export function aud_decode_to_16k_mono_f32(_input_path, _out_pcm_path) {
    const ptr0 = passStringToWasm0(_input_path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ptr1 = passStringToWasm0(_out_pcm_path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    const ret = wasm.aud_decode_to_16k_mono_f32(ptr0, len0, ptr1, len1);
    return ret;
}

/**
 * @param {bigint} handle
 */
export function aud_free(handle) {
    wasm.aud_free(handle);
}

/**
 * @param {bigint} handle
 * @param {Uint8Array} bytes
 * @returns {number}
 */
export function aud_load(handle, bytes) {
    const ptr0 = passArray8ToWasm0(bytes, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.aud_load(handle, ptr0, len0);
    return ret;
}

/**
 * @param {bigint} _handle
 * @param {string} _path
 * @returns {number}
 */
export function aud_load_path(_handle, _path) {
    const ptr0 = passStringToWasm0(_path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.aud_load_path(_handle, ptr0, len0);
    return ret;
}

/**
 * @returns {bigint}
 */
export function aud_new() {
    const ret = wasm.aud_new();
    return ret;
}

/**
 * @param {bigint} handle
 */
export function aud_pause(handle) {
    wasm.aud_pause(handle);
}

/**
 * @param {bigint} handle
 * @param {number} from_sec
 */
export function aud_play(handle, from_sec) {
    wasm.aud_play(handle, from_sec);
}

/**
 * @param {bigint} handle
 * @returns {number}
 */
export function aud_position(handle) {
    const ret = wasm.aud_position(handle);
    return ret;
}

/**
 * @param {bigint} handle
 */
export function aud_resume(handle) {
    wasm.aud_resume(handle);
}

/**
 * @param {bigint} handle
 * @param {number} sec
 */
export function aud_seek_by(handle, sec) {
    wasm.aud_seek_by(handle, sec);
}

/**
 * @param {bigint} handle
 * @param {number} sec
 */
export function aud_seek_to(handle, sec) {
    wasm.aud_seek_to(handle, sec);
}

/**
 * @param {bigint} handle
 * @param {number} a_sec
 * @param {number} b_sec
 */
export function aud_set_loop(handle, a_sec, b_sec) {
    wasm.aud_set_loop(handle, a_sec, b_sec);
}

/**
 * @param {bigint} handle
 * @returns {number}
 */
export function aud_state(handle) {
    const ret = wasm.aud_state(handle);
    return ret;
}

/**
 * @param {string} input_path
 * @param {string} output_path
 */
export function cod_extract_rgba(input_path, output_path) {
    const ptr0 = passStringToWasm0(input_path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ptr1 = passStringToWasm0(output_path, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    wasm.cod_extract_rgba(ptr0, len0, ptr1, len1);
}

/**
 * @param {FileSystemSyncAccessHandle} file
 * @param {FileSystemSyncAccessHandle} to
 * @param {string} namespace
 * @param {string} key
 */
export function delete_xmp(file, to, namespace, key) {
    const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ptr1 = passStringToWasm0(key, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    const ret = wasm.delete_xmp(file, to, ptr0, len0, ptr1, len1);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {FileSystemSyncAccessHandle} file
 * @param {FileSystemSyncAccessHandle} data
 * @param {FileSystemSyncAccessHandle} to
 * @param {string} mime
 * @param {string} file_name
 * @param {string} description
 */
export function embed_id3_object(file, data, to, mime, file_name, description) {
    const ptr0 = passStringToWasm0(mime, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ptr1 = passStringToWasm0(file_name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    const ptr2 = passStringToWasm0(description, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len2 = WASM_VECTOR_LEN;
    const ret = wasm.embed_id3_object(file, data, to, ptr0, len0, ptr1, len1, ptr2, len2);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {FileSystemSyncAccessHandle} file
 * @param {FileSystemSyncAccessHandle} data
 * @param {FileSystemSyncAccessHandle} to
 * @param {string} mime
 * @param {string} kind
 * @param {string} description
 */
export function embed_id3_picture(file, data, to, mime, kind, description) {
    const ptr0 = passStringToWasm0(mime, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ptr1 = passStringToWasm0(kind, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    const ptr2 = passStringToWasm0(description, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len2 = WASM_VECTOR_LEN;
    const ret = wasm.embed_id3_picture(file, data, to, ptr0, len0, ptr1, len1, ptr2, len2);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {FileSystemSyncAccessHandle} file
 * @param {FileSystemSyncAccessHandle} to
 * @param {string} description
 */
export function extract_id3_object(file, to, description) {
    const ptr0 = passStringToWasm0(description, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.extract_id3_object(file, to, ptr0, len0);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {FileSystemSyncAccessHandle} file
 * @param {FileSystemSyncAccessHandle} to
 * @param {string} kind
 */
export function extract_id3_picture(file, to, kind) {
    const ptr0 = passStringToWasm0(kind, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.extract_id3_picture(file, to, ptr0, len0);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * Get all registered namespaces
 *
 * Returns a JavaScript object mapping URI to prefix.
 * # Example
 *
 * ```javascript
 * import { get_all_registered_namespaces } from './pkg/xmpkit.js';
 * const namespaces = get_all_registered_namespaces();
 * // namespaces is an object like { "http://ns.adobe.com/xap/1.0/": "xmp", ... }
 * ```
 * @returns {any}
 */
export function get_all_registered_namespaces() {
    const ret = wasm.get_all_registered_namespaces();
    return ret;
}

/**
 * Get all built-in namespace URIs
 *
 * Returns a JavaScript array of built-in namespace URIs.
 * # Example
 *
 * ```javascript
 * import { get_builtin_namespace_uris } from './pkg/xmpkit.js';
 * const builtinUris = get_builtin_namespace_uris();
 * // builtinUris is an array like ["http://ns.adobe.com/xap/1.0/", ...]
 * ```
 * @returns {string[]}
 */
export function get_builtin_namespace_uris() {
    const ret = wasm.get_builtin_namespace_uris();
    var v1 = getArrayJsValueFromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
    return v1;
}

/**
 * Get the prefix for a namespace URI
 * @param {string} uri
 * @returns {string | undefined}
 */
export function get_namespace_prefix(uri) {
    const ptr0 = passStringToWasm0(uri, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.get_namespace_prefix(ptr0, len0);
    let v2;
    if (ret[0] !== 0) {
        v2 = getStringFromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
    }
    return v2;
}

/**
 * Get the URI for a namespace prefix
 * @param {string} prefix
 * @returns {string | undefined}
 */
export function get_namespace_uri(prefix) {
    const ptr0 = passStringToWasm0(prefix, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.get_namespace_uri(ptr0, len0);
    let v2;
    if (ret[0] !== 0) {
        v2 = getStringFromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
    }
    return v2;
}

/**
 * HCL text in, the page's tree out as its JSON text. A text that is not a page throws an `Error` that carries the
 * line and the parser's own words.
 * @param {string} text
 * @returns {string}
 */
export function hcl_to_ast(text) {
    let deferred3_0;
    let deferred3_1;
    try {
        const ptr0 = passStringToWasm0(text, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.hcl_to_ast(ptr0, len0);
        var ptr2 = ret[0];
        var len2 = ret[1];
        if (ret[3]) {
            ptr2 = 0; len2 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred3_0 = ptr2;
        deferred3_1 = len2;
        return getStringFromWasm0(ptr2, len2);
    } finally {
        wasm.__wbindgen_free(deferred3_0, deferred3_1, 1);
    }
}

/**
 * @param {Uint8Array} bytes
 * @returns {string | undefined}
 */
export function inf_read_extension(bytes) {
    const ptr0 = passArray8ToWasm0(bytes, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.inf_read_extension(ptr0, len0);
    let v2;
    if (ret[0] !== 0) {
        v2 = getStringFromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
    }
    return v2;
}

/**
 * Check if a namespace URI is registered
 * @param {string} uri
 * @returns {boolean}
 */
export function is_namespace_registered(uri) {
    const ptr0 = passStringToWasm0(uri, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.is_namespace_registered(ptr0, len0);
    return ret !== 0;
}

/**
 * Get the namespace prefix for a Namespace enum value
 * @param {Namespace} ns
 * @returns {string}
 */
export function namespace_prefix(ns) {
    let deferred1_0;
    let deferred1_1;
    try {
        const ret = wasm.namespace_prefix(ns);
        deferred1_0 = ret[0];
        deferred1_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

/**
 * Get the namespace URI for a Namespace enum value
 *
 * # Example
 *
 * ```javascript
 * import { Namespace, namespace_uri } from './pkg/xmpkit.js';
 * meta.set_property(namespace_uri(Namespace.Xmp), "CreatorTool", "MyApp");
 * ```
 * @param {Namespace} ns
 * @returns {string}
 */
export function namespace_uri(ns) {
    let deferred1_0;
    let deferred1_1;
    try {
        const ret = wasm.namespace_uri(ns);
        deferred1_0 = ret[0];
        deferred1_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

/**
 * @param {FileSystemSyncAccessHandle} file
 * @returns {string}
 */
export function read_id3(file) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ret = wasm.read_id3(file);
        var ptr1 = ret[0];
        var len1 = ret[1];
        if (ret[3]) {
            ptr1 = 0; len1 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred2_0 = ptr1;
        deferred2_1 = len1;
        return getStringFromWasm0(ptr1, len1);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * @param {FileSystemSyncAccessHandle} file
 * @returns {string}
 */
export function read_xmp(file) {
    let deferred2_0;
    let deferred2_1;
    try {
        const ret = wasm.read_xmp(file);
        var ptr1 = ret[0];
        var len1 = ret[1];
        if (ret[3]) {
            ptr1 = 0; len1 = 0;
            throw takeFromExternrefTable0(ret[2]);
        }
        deferred2_0 = ptr1;
        deferred2_1 = len1;
        return getStringFromWasm0(ptr1, len1);
    } finally {
        wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
    }
}

/**
 * Register a namespace URI with a prefix
 *
 * # Arguments
 * * `uri` - Namespace URI (e.g., "http://ns.adobe.com/xap/1.0/")
 * * `prefix` - Namespace prefix (e.g., "xmp")
 *
 * # Example
 *
 * ```javascript
 * import { register_namespace } from './pkg/xmpkit.js';
 * register_namespace("http://ns.adobe.com/xap/1.0/", "xmp");
 * ```
 * @param {string} uri
 * @param {string} prefix
 */
export function register_namespace(uri, prefix) {
    const ptr0 = passStringToWasm0(uri, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ptr1 = passStringToWasm0(prefix, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    const ret = wasm.register_namespace(ptr0, len0, ptr1, len1);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {FileSystemSyncAccessHandle} file
 * @param {FileSystemSyncAccessHandle} to
 * @param {string} patch
 */
export function write_id3(file, to, patch) {
    const ptr0 = passStringToWasm0(patch, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.write_id3(file, to, ptr0, len0);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * @param {FileSystemSyncAccessHandle} file
 * @param {FileSystemSyncAccessHandle} to
 * @param {string} namespace
 * @param {string} key
 * @param {string} value
 */
export function write_xmp(file, to, namespace, key, value) {
    const ptr0 = passStringToWasm0(namespace, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ptr1 = passStringToWasm0(key, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len1 = WASM_VECTOR_LEN;
    const ptr2 = passStringToWasm0(value, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len2 = WASM_VECTOR_LEN;
    const ret = wasm.write_xmp(file, to, ptr0, len0, ptr1, len1, ptr2, len2);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg_Error_92b29b0548f8b746: function(arg0, arg1) {
            const ret = Error(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg___wbindgen_debug_string_c25d447a39f5578f: function(arg0, arg1) {
            const ret = debugString(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_is_falsy_a6dfe792ff282f10: function(arg0) {
            const ret = !arg0;
            return ret;
        },
        __wbg___wbindgen_is_undefined_c05833b95a3cf397: function(arg0) {
            const ret = arg0 === undefined;
            return ret;
        },
        __wbg___wbindgen_number_get_394265ed1e1b84ee: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'number' ? obj : undefined;
            getDataViewMemory0().setFloat64(arg0 + 8 * 1, isLikeNone(ret) ? 0 : ret, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, !isLikeNone(ret), true);
        },
        __wbg___wbindgen_throw_344f42d3211c4765: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbg__wbg_cb_unref_fffb441def202758: function(arg0) {
            arg0._wbg_cb_unref();
        },
        __wbg_addEventListener_d85450ee1320c989: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            arg0.addEventListener(getStringFromWasm0(arg1, arg2), arg3);
        }, arguments); },
        __wbg_close_886ba3a68ebe947b: function() { return handleError(function (arg0) {
            const ret = arg0.close();
            return ret;
        }, arguments); },
        __wbg_connect_d4827f2479dd71e1: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.connect(arg1);
            return ret;
        }, arguments); },
        __wbg_copyToChannel_aa9f5237dd25a018: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            arg0.copyToChannel(getArrayF32FromWasm0(arg1, arg2), arg3);
        }, arguments); },
        __wbg_createBufferSource_b29772e399f58437: function() { return handleError(function (arg0) {
            const ret = arg0.createBufferSource();
            return ret;
        }, arguments); },
        __wbg_createBuffer_531b11bced993e64: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = arg0.createBuffer(arg1 >>> 0, arg2 >>> 0, arg3);
            return ret;
        }, arguments); },
        __wbg_currentTime_3b15b3e8a4843dce: function(arg0) {
            const ret = arg0.currentTime;
            return ret;
        },
        __wbg_destination_961d9432c10b46a1: function(arg0) {
            const ret = arg0.destination;
            return ret;
        },
        __wbg_flush_a4bd8d4e05ad23f6: function() { return handleError(function (arg0) {
            arg0.flush();
        }, arguments); },
        __wbg_getRandomValues_cc7f052a444bb2ce: function() { return handleError(function (arg0, arg1) {
            globalThis.crypto.getRandomValues(getArrayU8FromWasm0(arg0, arg1));
        }, arguments); },
        __wbg_getSize_29187e13478442fb: function() { return handleError(function (arg0) {
            const ret = arg0.getSize();
            return ret;
        }, arguments); },
        __wbg_get_78f252d074a84d0b: function() { return handleError(function (arg0, arg1) {
            const ret = Reflect.get(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_instanceof_Window_05ba1ee4f6781663: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Window;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_maxChannelCount_aa4d23d8cf2cb49d: function(arg0) {
            const ret = arg0.maxChannelCount;
            return ret;
        },
        __wbg_new_da52cf8fe3429cb2: function() {
            const ret = new Object();
            return ret;
        },
        __wbg_new_with_context_options_396aa350eb70fd88: function() { return handleError(function (arg0) {
            const ret = new lAudioContext(arg0);
            return ret;
        }, arguments); },
        __wbg_read_27d98fb08886b1fc: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = arg0.read(getArrayU8FromWasm0(arg1, arg2), arg3);
            return ret;
        }, arguments); },
        __wbg_resume_e06014a2f25921a6: function() { return handleError(function (arg0) {
            const ret = arg0.resume();
            return ret;
        }, arguments); },
        __wbg_setTimeout_cfa2cf195c3738db: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.setTimeout(arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_set_8535240470bf2500: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = Reflect.set(arg0, arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_set_at_674f6538cd77adef: function(arg0, arg1) {
            arg0.at = arg1;
        },
        __wbg_set_buffer_abc0373627cc3560: function(arg0, arg1) {
            arg0.buffer = arg1;
        },
        __wbg_set_channelCount_69fb75b560e38dfe: function(arg0, arg1) {
            arg0.channelCount = arg1 >>> 0;
        },
        __wbg_set_sample_rate_020944197d0f0a52: function(arg0, arg1) {
            arg0.sampleRate = arg1;
        },
        __wbg_start_e8f81a3e03a87c7b: function() { return handleError(function (arg0, arg1) {
            arg0.start(arg1);
        }, arguments); },
        __wbg_static_accessor_GLOBAL_4ef717fb391d88b7: function() {
            const ret = typeof global === 'undefined' ? null : global;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_GLOBAL_THIS_8d1badc68b5a74f4: function() {
            const ret = typeof globalThis === 'undefined' ? null : globalThis;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_SELF_146583524fe1469b: function() {
            const ret = typeof self === 'undefined' ? null : self;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_WINDOW_f2829a2234d7819e: function() {
            const ret = typeof window === 'undefined' ? null : window;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_write_e557b5312ec23477: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = arg0.write(getArrayU8FromWasm0(arg1, arg2), arg3);
            return ret;
        }, arguments); },
        __wbg_xmperror_new: function(arg0) {
            const ret = XmpError.__wrap(arg0);
            return ret;
        },
        __wbindgen_cast_0000000000000001: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [], shim_idx: 483, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen__convert__closures_____invoke__h6267187b89c58fa6);
            return ret;
        },
        __wbindgen_cast_0000000000000002: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            const offset = table.grow(4);
            table.set(0, undefined);
            table.set(offset + 0, undefined);
            table.set(offset + 1, null);
            table.set(offset + 2, true);
            table.set(offset + 3, false);
        },
    };
    return {
        __proto__: null,
        "./ffi_bg.js": import0,
    };
}

const lAudioContext = (typeof AudioContext !== 'undefined' ? AudioContext : (typeof webkitAudioContext !== 'undefined' ? webkitAudioContext : undefined));
function wasm_bindgen__convert__closures_____invoke__h6267187b89c58fa6(arg0, arg1) {
    wasm.wasm_bindgen__convert__closures_____invoke__h6267187b89c58fa6(arg0, arg1);
}

const QualifierFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_qualifier_free(ptr, 1));
const StreamConfigFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_streamconfig_free(ptr, 1));
const XmpDateTimeFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_xmpdatetime_free(ptr, 1));
const XmpErrorFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_xmperror_free(ptr, 1));
const XmpFileFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_xmpfile_free(ptr, 1));
const XmpMetaFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_xmpmeta_free(ptr, 1));
const XmpOptionsFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_xmpoptions_free(ptr, 1));
const XmpValueFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_xmpvalue_free(ptr, 1));

function addToExternrefTable0(obj) {
    const idx = wasm.__externref_table_alloc();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
}

function _assertClass(instance, klass) {
    if (!(instance instanceof klass)) {
        throw new Error(`expected instance of ${klass.name}`);
    }
}

const CLOSURE_DTORS = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(state => wasm.__wbindgen_destroy_closure(state.a, state.b));

function debugString(val) {
    // primitive types
    const type = typeof val;
    if (type == 'number' || type == 'boolean' || val == null) {
        return  `${val}`;
    }
    if (type == 'string') {
        return `"${val}"`;
    }
    if (type == 'symbol') {
        const description = val.description;
        if (description == null) {
            return 'Symbol';
        } else {
            return `Symbol(${description})`;
        }
    }
    if (type == 'function') {
        const name = val.name;
        if (typeof name == 'string' && name.length > 0) {
            return `Function(${name})`;
        } else {
            return 'Function';
        }
    }
    // objects
    if (Array.isArray(val)) {
        const length = val.length;
        let debug = '[';
        if (length > 0) {
            debug += debugString(val[0]);
        }
        for(let i = 1; i < length; i++) {
            debug += ', ' + debugString(val[i]);
        }
        debug += ']';
        return debug;
    }
    // Test for built-in
    const builtInMatches = /\[object ([^\]]+)\]/.exec(toString.call(val));
    let className;
    if (builtInMatches && builtInMatches.length > 1) {
        className = builtInMatches[1];
    } else {
        // Failed to match the standard '[object ClassName]'
        return toString.call(val);
    }
    if (className == 'Object') {
        // we're a user defined class or Object
        // JSON.stringify avoids problems with cycles, and is generally much
        // easier than looping through ownProperties of `val`.
        try {
            return 'Object(' + JSON.stringify(val) + ')';
        } catch (_) {
            return 'Object';
        }
    }
    // errors
    if (val instanceof Error) {
        return `${val.name}: ${val.message}\n${val.stack}`;
    }
    // TODO we could test for more things here, like `Set`s and `Map`s.
    return className;
}

function getArrayF32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

function getArrayJsValueFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    const mem = getDataViewMemory0();
    const result = [];
    for (let i = ptr; i < ptr + 4 * len; i += 4) {
        result.push(wasm.__wbindgen_externrefs.get(mem.getUint32(i, true)));
    }
    wasm.__externref_drop_slice(ptr, len);
    return result;
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

let cachedDataViewMemory0 = null;
function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer.detached === true || (cachedDataViewMemory0.buffer.detached === undefined && cachedDataViewMemory0.buffer !== wasm.memory.buffer)) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
}

let cachedFloat32ArrayMemory0 = null;
function getFloat32ArrayMemory0() {
    if (cachedFloat32ArrayMemory0 === null || cachedFloat32ArrayMemory0.byteLength === 0) {
        cachedFloat32ArrayMemory0 = new Float32Array(wasm.memory.buffer);
    }
    return cachedFloat32ArrayMemory0;
}

function getStringFromWasm0(ptr, len) {
    return decodeText(ptr >>> 0, len);
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function handleError(f, args) {
    try {
        return f.apply(this, args);
    } catch (e) {
        const idx = addToExternrefTable0(e);
        wasm.__wbindgen_exn_store(idx);
    }
}

function isLikeNone(x) {
    return x === undefined || x === null;
}

function makeMutClosure(arg0, arg1, f) {
    const state = { a: arg0, b: arg1, cnt: 1 };
    const real = (...args) => {

        // First up with a closure we increment the internal reference
        // count. This ensures that the Rust closure environment won't
        // be deallocated while we're invoking it.
        state.cnt++;
        const a = state.a;
        state.a = 0;
        try {
            return f(a, state.b, ...args);
        } finally {
            state.a = a;
            real._wbg_cb_unref();
        }
    };
    real._wbg_cb_unref = () => {
        if (--state.cnt === 0) {
            wasm.__wbindgen_destroy_closure(state.a, state.b);
            state.a = 0;
            CLOSURE_DTORS.unregister(state);
        }
    };
    CLOSURE_DTORS.register(real, state, state);
    return real;
}

function passArray8ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 1, 1) >>> 0;
    getUint8ArrayMemory0().set(arg, ptr / 1);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true, fatal: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(ptr, len) {
    numBytesDecoded += len;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true, fatal: true });
        cachedTextDecoder.decode();
        numBytesDecoded = len;
    }
    return cachedTextDecoder.decode(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedDataViewMemory0 = null;
    cachedFloat32ArrayMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = module.ok && expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;


    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('ffi_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
