use super::*;
pub(super) fn show_of(token: &Token) -> Show {
    match token.kind {
        KIND_WORD | KIND_NAME if token.end > token.start => Show::Quoted(token.start, token.end),
        kind => Show::Kind(kind),
    }
}
