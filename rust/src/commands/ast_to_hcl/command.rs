use super::*;
pub fn command(tree: &[u8], out: &mut impl std::io::Write) -> Result<(), &'static str> {
    let value: Value = serde_json::from_slice(tree)
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "the tree is not json"
        })?;
    print_body(&value, out, 0)
}
