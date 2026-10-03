use super::*;
pub fn indent(out: &mut impl std::io::Write, depth: usize) -> Result<(), &'static str> {
    for _ in 0..depth {
        write(out, "    ")?;
    }
    Ok(())
}
