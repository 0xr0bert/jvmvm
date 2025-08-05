use jvmvm_api::models::Version;

pub async fn get_versions(all: bool) -> Result<Vec<Version>, reqwest::Error> {
    let request_url = format!(
        "http://127.0.0.1:8000/versions?all={all}"
    );

    reqwest::get(&request_url)
        .await?
        .json::<Vec<Version>>()
        .await
}

pub async fn print_versions(all: bool) -> Result<(), Box<dyn std::error::Error>> {
    let versions = get_versions(all).await?;
    println!("{}", serde_json::to_string(&versions).unwrap());
    Ok(())
}