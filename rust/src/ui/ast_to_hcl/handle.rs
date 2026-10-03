use axum::body::Bytes;
use crate::ui::ast_to_hcl::UiAstToHclDto;
pub(crate) fn ast_to_hcl(
    ui_ast_to_hcl_dto: UiAstToHclDto,
    tree: &[u8],
) -> Result<Bytes, &'static str> {
    use tokio_util::bytes::BufMut;
    let mut out = tokio_util::bytes::BytesMut::new().writer();
    crate::commands::ast_to_hcl::command(tree, &mut out)?;
    Ok(out.into_inner().freeze())
}
