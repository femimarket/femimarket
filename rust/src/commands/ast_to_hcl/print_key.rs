use super::*;
pub fn print_key(key: &str, out: &mut impl std::io::Write) -> Result<(), &'static str> {
    if hcl_edit::Ident::try_new(key).is_ok() {
        write(out, key)
    } else {
        write(out, "\"")?;
        print_text(key, out)?;
        write(out, "\"")
    }
}
