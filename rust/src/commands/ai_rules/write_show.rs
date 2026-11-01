use super::*;
pub fn write_show(text: &[u8], show: Show, out: &mut impl Write) -> std::fmt::Result {
    match show {
        Show::Nothing => Ok(()),
        Show::Kind(kind) => out.write_str(KIND_TEXTS[usize::from(kind)]),
        Show::Static(word) => write!(out, "\"{}\"", word),
        Show::Plain(word) => out.write_str(word),
        Show::Quoted(start, end) => write!(out, "\"{}\"", text_of(text, (start, end))),
        Show::Raw(start, end) => out.write_str(text_of(text, (start, end))),
        Show::Day(day) => out.write_str(DAYS[usize::from(day)]),
    }
}
