use super::*;
pub(super) async fn dial(
    rules_path: &str,
    rules_bytes: &[u8],
    records: Option<&[u8]>,
    strictness: u8,
    favor: u8,
    lawless: u8,
) -> Result<(), &'static str> {
    let mut out_bytes = [0u8; MAX_TEXT_BYTES];
    let mut out = Written {
        bytes: &mut out_bytes,
        len: 0,
    };
    apply_dials(rules_bytes, records, strictness, favor, lawless, &mut out)?;
    {
        let mut said_bytes = [0u8; MAX_TEXT_BYTES];
        let mut said = Written {
            bytes: &mut said_bytes,
            len: 0,
        };
        if !check_rules(&out.bytes[..out.len], &mut said)? {
            tracing::Span::current().record("message", tracing::field::display(said.text()));
            return Err(
                "the rules file with the dials applied does not parse; the server log has the line",
            );
        }
    }
    tokio::fs::write(rules_path, &out.bytes[..out.len])
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "the rules file could not be written"
        })?;
    Ok(())
}
