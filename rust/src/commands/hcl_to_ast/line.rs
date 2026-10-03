use super::*;
pub fn line(source: &str, name: &impl Span) -> Result<usize, &'static str> {
    let span = name.span().ok_or("a name has no place in the text")?;
    Ok(source[..span.start].bytes().filter(|byte| *byte == b'\n').count() + 1)
}
