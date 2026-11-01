use super::*;
pub fn write_refusal(
    path: &str,
    text: &[u8],
    refused: &Refused,
    out: &mut impl Write,
) -> std::fmt::Result {
    match refused.place {
        WHERE_LINE => write!(out, "{}:{}:{}: ", path, refused.line, refused.column)?,
        WHERE_FILE => write!(out, "{}: ", path)?,
        _ => {}
    }
    out.write_str(refused.head)?;
    write_show(text, refused.a, out)?;
    out.write_str(refused.middle)?;
    write_show(text, refused.b, out)?;
    out.write_str(refused.tail)
}
