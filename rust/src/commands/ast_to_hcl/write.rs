use super::*;
pub fn write(out: &mut impl std::io::Write, text: &str) -> Result<(), &'static str> {
    out.write_all(text.as_bytes()).map_err(|_| "the hcl could not be written")
}
