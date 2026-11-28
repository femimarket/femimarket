// Before the crate compiles, each lyrics screen becomes the JSON the app reads, written into OUT_DIR, the build's own
// folder, where lyrics' get_file bakes it in with include_bytes!. A screen that does not turn stops the build.
#[path = "src/core/hcl.rs"]
mod hcl;

fn main() {
    let out = std::env::var("OUT_DIR").expect("cargo sets OUT_DIR for a build script");
    for name in ["lyrics", "write", "language", "line", "time", "sync"] {
        let source_path = format!("src/lyrics/{name}.hcl");
        // Run again only when this screen changes.
        println!("cargo:rerun-if-changed={source_path}");
        let source = std::fs::read_to_string(&source_path).expect("could not read a lyrics screen");
        let mut json = std::fs::File::create(format!("{out}/lyrics_{name}.json"))
            .expect("could not write a lyrics screen's JSON");
        hcl::command(&source, &mut json)
            .unwrap_or_else(|error| panic!("{source_path} does not turn into JSON: {error}"));
        // The screen's ETag, FNV-1a of its JSON as a quoted hex string, so an unchanged screen answers 304.
        let json = std::fs::read(format!("{out}/lyrics_{name}.json")).expect("could not read a screen's JSON back");
        let hash = json.iter().fold(0xcbf29ce484222325u64, |hash, byte| (hash ^ *byte as u64).wrapping_mul(0x100000001b3));
        std::fs::write(format!("{out}/lyrics_{name}.etag"), format!("\"{hash:016x}\""))
            .expect("could not write a lyrics screen's ETag");
    }
}
