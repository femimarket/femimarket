pub(super) fn hours_kept(minutes: u32, share: u8) -> u32 {
    ((f64::from(minutes) * f64::from(share) / 100.0) / 60.0).round() as u32
}
