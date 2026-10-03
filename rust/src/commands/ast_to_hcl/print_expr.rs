use super::*;
pub fn print_expr(
    expr: &Value,
    out: &mut impl std::io::Write,
) -> Result<(), &'static str> {
    if let Some(text) = expr.get("str") {
        write(out, "\"")?;
        print_text(text.as_str().ok_or("a str is not text")?, out)?;
        write(out, "\"")
    } else if let Some(parts) = expr.get("tpl") {
        write(out, "\"")?;
        for part in parts.as_array().ok_or("a tpl is not a list")? {
            if let Some(lit) = part.get("lit") {
                print_text(lit.as_str().ok_or("a lit is not text")?, out)?;
            } else if let Some(inner) = part.get("expr") {
                write(out, "${")?;
                print_expr(inner, out)?;
                write(out, "}")?;
            } else {
                return Err("a tpl part is neither lit nor expr");
            }
        }
        write(out, "\"")
    } else if let Some(n) = expr.get("num") {
        let n = n.as_f64().ok_or("a num is not a number")?;
        if n.fract() == 0.0 && n.abs() < 9007199254740992.0 {
            out.write_fmt(format_args!("{}", n as i64))
                .map_err(|_| "the hcl could not be written")
        } else {
            out.write_fmt(format_args!("{n}"))
                .map_err(|_| "the hcl could not be written")
        }
    } else if let Some(b) = expr.get("bool") {
        write(
            out,
            if b.as_bool().ok_or("a bool is not true or false")? {
                "true"
            } else {
                "false"
            },
        )
    } else if expr.get("null").is_some() {
        write(out, "null")
    } else if let Some(items) = expr.get("list") {
        write(out, "[")?;
        for (index, item) in items
            .as_array()
            .ok_or("a list is not a list")?
            .iter()
            .enumerate()
        {
            if index > 0 {
                write(out, ", ")?;
            }
            print_expr(item, out)?;
        }
        write(out, "]")
    } else if let Some(entries) = expr.get("obj") {
        write(out, "{ ")?;
        for (index, entry) in entries
            .as_array()
            .ok_or("an obj is not a list")?
            .iter()
            .enumerate()
        {
            if index > 0 {
                write(out, ", ")?;
            }
            print_key(entry["key"].as_str().ok_or("an obj key is not text")?, out)?;
            write(out, " = ")?;
            print_expr(&entry["expr"], out)?;
        }
        write(out, " }")
    } else if let Some(name) = expr.get("var") {
        write(out, name.as_str().ok_or("a var is not text")?)
    } else if let Some(get) = expr.get("get") {
        print_expr(&get["of"], out)?;
        write(out, ".")?;
        write(out, get["key"].as_str().ok_or("a get key is not text")?)
    } else if let Some(index) = expr.get("index") {
        print_expr(&index["of"], out)?;
        write(out, "[")?;
        print_expr(&index["at"], out)?;
        write(out, "]")
    } else if let Some(call) = expr.get("call") {
        write(out, call["name"].as_str().ok_or("a call name is not text")?)?;
        write(out, "(")?;
        for (index, arg) in call["args"]
            .as_array()
            .ok_or("call args are not a list")?
            .iter()
            .enumerate()
        {
            if index > 0 {
                write(out, ", ")?;
            }
            print_expr(arg, out)?;
        }
        write(out, ")")
    } else if let Some(op) = expr.get("op") {
        write(out, "(")?;
        print_expr(&op["left"], out)?;
        write(out, " ")?;
        write(out, op["op"].as_str().ok_or("an op is not text")?)?;
        write(out, " ")?;
        print_expr(&op["right"], out)?;
        write(out, ")")
    } else if let Some(of) = expr.get("not") {
        write(out, "!(")?;
        print_expr(of, out)?;
        write(out, ")")
    } else if let Some(of) = expr.get("neg") {
        write(out, "-(")?;
        print_expr(of, out)?;
        write(out, ")")
    } else if let Some(cond) = expr.get("cond") {
        write(out, "(")?;
        print_expr(&cond["if"], out)?;
        write(out, " ? ")?;
        print_expr(&cond["then"], out)?;
        write(out, " : ")?;
        print_expr(&cond["else"], out)?;
        write(out, ")")
    } else {
        Err("an expression has no known kind")
    }
}
