pub(super) fn scaled(count: &str, factor: f64) -> Option<u64> {
    match count.trim().parse::<u64>() {
        Ok(count) => Some(((count as f64) * factor).round() as u64),
        Err(_) => None,
    }
}
