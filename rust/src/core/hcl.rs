// HCL text to the JSON tree the reader draws: blocks, attributes and expressions, each with its line.
use hcl_edit::Span;
use hcl_edit::expr::{Expression, TraversalOperator, UnaryOperator};
use hcl_edit::structure::{Body, Structure};
use hcl_edit::template::Element;
use serde_json::{Value, json};

pub fn command(source: &str, out: &mut impl std::io::Write) -> Result<(), &'static str> {
    let parsed = hcl_edit::parser::parse_body(source).map_err(|error| {
        tracing::Span::current().record(
            "message",
            tracing::field::display(format_args!(
                "the hcl does not parse at line {}: {}",
                error.location().line(),
                error.message()
            )),
        );
        "the hcl does not parse"
    })?;
    serde_json::to_writer(out, &body(source, &parsed)?)
        .map_err(|_| "the tree could not be written as json")
}

fn body(source: &str, parsed: &Body) -> Result<Value, &'static str> {
    let mut items = json!([]);
    for structure in parsed.iter() {
        items
            .as_array_mut()
            .ok_or("a body is not a list")?
            .push(match structure {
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
            });
    }
    Ok(items)
}

fn expr(e: &Expression) -> Result<Value, &'static str> {
    if e.is_null() {
        Ok(json!({ "null" : null }))
    } else if let Some(b) = e.as_bool() {
        Ok(json!({ "bool" : b }))
    } else if let Some(n) = e.as_number() {
        Ok(json!({ "num" : n.as_f64().ok_or("a number is not a float") ? }))
    } else if let Some(text) = e.as_str() {
        Ok(json!({ "str" : text }))
    } else if let Some(t) = e.as_string_template() {
        template(t.iter())
    } else if let Some(heredoc) = e.as_heredoc_template() {
        template(heredoc.template.iter())
    } else if let Some(items) = e.as_array() {
        Ok(json!({ "list" : list(items.iter()) ? }))
    } else if let Some(entries) = e.as_object() {
        let mut obj = json!([]);
        for (key, value) in entries.iter() {
            let name = match key.as_ident() {
                Some(ident) => ident.as_str(),
                None => key
                    .as_expr()
                    .and_then(|k| k.as_str())
                    .ok_or("an object key is neither a name nor text")?,
            };
            obj.as_array_mut()
                .ok_or("an obj is not a list")?
                .push(json!({ "key" : name, "expr" : expr(value.expr()) ? }));
        }
        Ok(json!({ "obj" : obj }))
    } else if let Some(parenthesis) = e.as_parenthesis() {
        expr(parenthesis.inner())
    } else if let Some(name) = e.as_variable() {
        Ok(json!({ "var" : name.as_str() }))
    } else if let Some(call) = e.as_func_call() {
        if !call.name.namespace.is_empty() || call.args.expand_final() {
            return Err("a namespaced call or an expanded last argument is not supported");
        }
        Ok(json!(
            { "call" : { "name" : call.name.name.as_str(), "args" : list(call.args
            .iter()) ? } }
        ))
    } else if let Some(traversal) = e.as_traversal() {
        traversal
            .operators
            .iter()
            .try_fold(expr(&traversal.expr)?, |of, operator| {
                match operator.value() {
                    TraversalOperator::GetAttr(key) => {
                        Ok(json!({ "get" : { "of" : of, "key" : key.as_str() } }))
                    }
                    TraversalOperator::Index(at) => {
                        Ok(json!({ "index" : { "of" : of, "at" : expr(at) ? } }))
                    }
                    TraversalOperator::LegacyIndex(at) => Ok(json!(
                        { "index" : { "of" : of, "at" : { "num" : * at.value() as
                        f64 } } }
                    )),
                    TraversalOperator::AttrSplat(_) | TraversalOperator::FullSplat(_) => {
                        Err("a splat is not supported")
                    }
                }
            })
    } else if let Some(unary) = e.as_unary_op() {
        Ok(match unary.operator.value() {
            UnaryOperator::Not => json!({ "not" : expr(& unary.expr) ? }),
            UnaryOperator::Neg => json!({ "neg" : expr(& unary.expr) ? }),
        })
    } else if let Some(binary) = e.as_binary_op() {
        Ok(json!(
            { "op" : { "op" : binary.operator.as_str(), "left" : expr(& binary
            .lhs_expr) ?, "right" : expr(& binary.rhs_expr) ? } }
        ))
    } else if let Some(c) = e.as_conditional() {
        Ok(json!(
            { "cond" : { "if" : expr(& c.cond_expr) ?, "then" : expr(& c.true_expr)
            ?, "else" : expr(& c.false_expr) ? } }
        ))
    } else {
        Err("a for expression is not supported")
    }
}

fn list<'a>(items: impl Iterator<Item = &'a Expression>) -> Result<Value, &'static str> {
    let mut values = json!([]);
    for item in items {
        values
            .as_array_mut()
            .ok_or("a list is not a list")?
            .push(expr(item)?);
    }
    Ok(values)
}

fn template<'a>(elements: impl Iterator<Item = &'a Element>) -> Result<Value, &'static str> {
    let mut parts = json!([]);
    for element in elements {
        parts.as_array_mut().ok_or("a tpl is not a list")?.push(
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

fn line(source: &str, name: &impl Span) -> Result<usize, &'static str> {
    let span = name.span().ok_or("a name has no place in the text")?;
    Ok(source[..span.start]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        + 1)
}
