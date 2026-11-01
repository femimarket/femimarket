use super::*;
pub(super) fn journey(journeys: &Journeys, transport: u8, here: usize, there: usize) -> u32 {
    let ways = journeys.minutes[here][there];
    let minutes = match transport {
        1 | 2 => ways[0],
        3 => ways[1],
        _ => match (ways[2], ways[3]) {
            (ABSENT, public) => public,
            (walk, ABSENT) => walk,
            (walk, public) => walk.min(public),
        },
    };
    match minutes == ABSENT {
        true => 0,
        false => u32::from(minutes),
    }
}
