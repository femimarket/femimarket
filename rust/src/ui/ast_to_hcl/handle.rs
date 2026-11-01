use crate::ui::ast_to_hcl::UiAstToHclDto;
use axum::body::Bytes;
pub(crate) fn ast_to_hcl(
    _ui_ast_to_hcl_dto: UiAstToHclDto,
    tree: &[u8],
) -> Result<Bytes, &'static str> {
    use tokio_util::bytes::BufMut;
    let mut out = tokio_util::bytes::BytesMut::new().writer();
    crate::commands::ast_to_hcl::command(tree, &mut out)?;
    Ok(out.into_inner().freeze())
}
