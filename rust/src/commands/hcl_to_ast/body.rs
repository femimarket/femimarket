use super::*;
pub fn body(source: &str, parsed: &Body) -> Result<Value, &'static str> {
    let mut items = json!([]);
    for structure in parsed.iter() {
        items
            .as_array_mut()
            .ok_or("a body is not a list")?
            .push(
                match structure {
                    Structure::Attribute(attribute) => {
                        json!(
                            { "attr" : { "name" : attribute.key.as_str(), "line" :
                            line(source, & attribute.key) ?, "expr" : expr(& attribute
                            .value) ? } }
                        )
                    }
                    Structure::Block(block) => {
                        let mut labels = json!([]);
                        for label in block.labels.iter() {
                            labels
                                .as_array_mut()
                                .ok_or("labels are not a list")?
                                .push(json!(label.as_str()));
                        }
                        json!(
                            { "block" : { "kind" : block.ident.as_str(), "labels" :
                            labels, "line" : line(source, & block.ident) ?, "body" :
                            body(source, & block.body) ? } }
                        )
                    }
                },
            );
    }
    Ok(items)
}
