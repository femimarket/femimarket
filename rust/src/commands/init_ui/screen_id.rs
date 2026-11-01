pub fn screen_id(text: &str) -> Result<Option<u64>, &'static str> {
    let Some(rest) = text.strip_prefix("id = ") else {
        return Ok(None);
    };
    let line = rest
        .split('\n')
        .next()
        .ok_or("a screen's id line is empty")?;
    line.trim_end()
        .parse::<u64>()
        .map(Some)
        .map_err(|_| "a screen's id line is not a number")
}
