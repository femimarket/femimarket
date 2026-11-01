pub fn text_of(text: &[u8], span: (usize, usize)) -> &str {
    match std::str::from_utf8(&text[span.0..span.1]) {
        Ok(found) => found,
        Err(_) => "",
    }
}
