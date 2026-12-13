//! Lists the services in the workspace that RENDER_API_KEY belongs to. Read-only.
//!
//!     RENDER_API_KEY=rnd_… cargo run --example list_services

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let key = std::env::var("RENDER_API_KEY").map_err(|_| "set RENDER_API_KEY")?;
    let client = render_api::Client::with_api_key(&key)?;

    let mut cursor: Option<String> = None;
    let mut total = 0;
    loop {
        let mut request = client.list_services().limit(100);
        if let Some(c) = &cursor {
            request = request.cursor(c.clone());
        }
        let page = request.send().await?.into_inner();
        for entry in page.iter() {
            println!("{:<28} {}", entry.service.id.as_str(), entry.service.name);
        }
        total += page.len();
        match page.last() {
            Some(last) if page.len() == 100 => cursor = Some(last.cursor.to_string()),
            _ => break,
        }
    }
    println!("{total} services");
    Ok(())
}
