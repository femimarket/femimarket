use super::*;
pub fn command(source: &str, out: &mut impl std::io::Write) -> Result<(), &'static str> {
    let parsed = hcl_edit::parser::parse_body(source)
        .map_err(|error| {
            tracing::Span::current()
                .record(
                    "message",
                    tracing::field::display(
                        format_args!(
                            "the hcl does not parse at line {}: {}", error.location()
                            .line(), error.message()
                        ),
                    ),
                );
            "the hcl does not parse"
        })?;
    serde_json::to_writer(out, &body(source, &parsed)?)
        .map_err(|_| "the tree could not be written as json")
}
