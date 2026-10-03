use super::*;
pub fn list<'a>(
    items: impl Iterator<Item = &'a Expression>,
) -> Result<Value, &'static str> {
    let mut values = json!([]);
    for item in items {
        values.as_array_mut().ok_or("a list is not a list")?.push(expr(item)?);
    }
    Ok(values)
}
