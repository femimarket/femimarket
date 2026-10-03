use super::*;
pub fn template<'a>(
    elements: impl Iterator<Item = &'a Element>,
) -> Result<Value, &'static str> {
    let mut parts = json!([]);
    for element in elements {
        parts
            .as_array_mut()
            .ok_or("a tpl is not a list")?
            .push(
                match (element.as_literal(), element.as_interpolation()) {
                    (Some(literal), _) => json!({ "lit" : literal.as_str() }),
                    (_, Some(interpolation)) => {
                        json!({ "expr" : expr(& interpolation.expr) ? })
                    }
                    _ => return Err("a template directive is not supported"),
                },
            );
    }
    Ok(json!({ "tpl" : parts }))
}
