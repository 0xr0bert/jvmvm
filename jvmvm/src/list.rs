use std::collections::HashMap;
use jvmvm_api::models::Version;
use crate::install::{get_arch, get_os};

pub async fn get_versions(all: bool, platform: &Option<String>) -> Result<Vec<Version>, reqwest::Error> {
    let client = reqwest::Client::new();

    let mut params = HashMap::new();
    params.insert("all", all.to_string());
    if let Some(platform) = platform {
        params.insert("platform", platform.to_string());
    }

    client
        .get("http://127.0.0.1:8000/versions")
        .query(&params)
        .send()
        .await?
        .json::<Vec<Version>>()
        .await
}

pub async fn print_versions(all: bool) -> Result<(), Box<dyn std::error::Error>> {
    let platform = format!("{}-{}", get_os()?, get_arch()?);
    let versions = get_versions(all, &Some(platform)).await?;
    if versions.is_empty() {
        println!("No versions found.");
    } else {
        println!("+------------------------------+");
        println!("| Candidate | Vendor | Version |");
        println!("|-----------|--------|---------|");
        versions
            .into_iter()
            .for_each(|version| println!(
                "| {:<9} | {:<6} | {:<7} |",
                version.candidate, version.vendor, version.version
            ));
        println!("+------------------------------+");
    }
    Ok(())
}