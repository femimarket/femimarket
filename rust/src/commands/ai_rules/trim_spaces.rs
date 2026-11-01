pub(super) fn trim_spaces(bytes: &[u8]) -> &[u8] {
    let start = match bytes
        .iter()
        .position(|&b| b != b' ' && b != b'\t' && b != b'\r')
    {
        Some(start) => start,
        None => return &bytes[..0],
    };
    let end = match bytes
        .iter()
        .rposition(|&b| b != b' ' && b != b'\t' && b != b'\r')
    {
        Some(end) => end + 1,
        None => return &bytes[..0],
    };
    &bytes[start..end]
}
