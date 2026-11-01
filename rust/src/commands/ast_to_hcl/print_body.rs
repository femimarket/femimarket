use super::*;
pub fn print_body(
    body: &Value,
    out: &mut impl std::io::Write,
    depth: usize,
) -> Result<(), &'static str> {
    for item in body.as_array().ok_or("a body is not a list")? {
        if let Some(block) = item.get("block") {
            indent(out, depth)?;
            write(out, block["kind"].as_str().ok_or("a block has no kind")?)?;
            for label in block["labels"].as_array().ok_or("a block has no labels")? {
                write(out, " \"")?;
                print_text(label.as_str().ok_or("a label is not text")?, out)?;
                write(out, "\"")?;
            }
            if block["body"]
                .as_array()
                .ok_or("a block has no body")?
                .is_empty()
            {
                write(out, " {}\n")?;
            } else {
                write(out, " {\n")?;
                print_body(&block["body"], out, depth + 1)?;
                indent(out, depth)?;
                write(out, "}\n")?;
            }
        } else if let Some(attr) = item.get("attr") {
            indent(out, depth)?;
            write(
                out,
                attr["name"].as_str().ok_or("an attribute has no name")?,
            )?;
            write(out, " = ")?;
            print_expr(&attr["expr"], out)?;
            write(out, "\n")?;
        } else {
            return Err("a body item is neither a block nor an attribute");
        }
    }
    Ok(())
}
