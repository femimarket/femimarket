use utoipa::OpenApi;

pub fn openapi() -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", crate::server::ApiDoc::openapi().to_pretty_json()?);
    Ok(())
}
