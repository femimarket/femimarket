use super::*;
pub fn print_text(
    text: &str,
    out: &mut impl std::io::Write,
) -> Result<(), &'static str> {
    for (index, part) in text.split("${").enumerate() {
        if index > 0 {
            write(out, "$${")?;
        }
        for c in part.chars() {
            match c {
                '"' => write(out, "\\\"")?,
                '\\' => write(out, "\\\\")?,
                '\n' => write(out, "\\n")?,
                '\t' => write(out, "\\t")?,
                _ => {
                    out.write_fmt(format_args!("{c}"))
                        .map_err(|_| "the hcl could not be written")?
                }
            }
        }
    }
    Ok(())
}
