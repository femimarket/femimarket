use axum::body::Bytes;
use crate::ui::hcl_to_ast::UiHclToAstDto;
pub(crate) fn hcl_to_ast(
    ui_hcl_to_ast_dto: UiHclToAstDto,
    source: &[u8],
) -> Result<Bytes, &'static str> {
    use tokio_util::bytes::BufMut;
    let text = std::str::from_utf8(source).map_err(|_| "the hcl is not utf-8")?;
    let mut out = tokio_util::bytes::BytesMut::new().writer();
    crate::commands::hcl_to_ast::command(text, &mut out)?;
    Ok(out.into_inner().freeze())
}
