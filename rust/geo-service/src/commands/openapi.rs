use utoipa::OpenApi;

pub fn openapi() -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", crate::commands::serve::ApiDoc::openapi().to_pretty_json()?);
    Ok(())
}
