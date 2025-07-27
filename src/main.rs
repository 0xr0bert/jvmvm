use crate::models::Version;

mod models;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>{
    let request_url = format!(
        "http://127.0.0.1:8000/versions/{candidate}/{vendor}",
        candidate = "jdk",
        vendor = "ms"
    );

    let resp = reqwest::get(request_url)
        .await?
        .json::<Vec<Version>>()
        .await?;

    println!("{resp:#?}");
    Ok(())
}
