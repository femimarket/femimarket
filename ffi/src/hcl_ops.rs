//! HCL text to the tree the reader draws, inside the app.
//!
//! The converter is the server's own file, taken in here as that one file and not as a copy, so the app and the
//! server turn a page into the same tree.
#[path = "../../rust/src/core/hcl.rs"]
mod hcl;

/// HCL text in, the page's tree out as its JSON text. A text that does not parse is refused with the line and the
/// parser's own words, as the server's route answers it, so whoever wrote the text can mend it.
pub fn to_ast(source: &str) -> Result<Vec<u8>, String> {
    let mut tree = Vec::new();
    match hcl::command(source, &mut tree) {
        Ok(()) => Ok(tree),
        Err(message) => Err(match hcl_edit::parser::parse_body(source) {
            Err(error) => format!("the hcl does not parse at line {}: {}", error.location().line(), error.message()),
            Ok(_) => message.to_string(),
        }),
    }
}
