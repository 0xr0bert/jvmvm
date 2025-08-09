use std::collections::HashMap;
use std::env::home_dir;
use std::fs::File;
use std::io::ErrorKind;
use jvmvm_api::models::Version;
use crate::install::{get_arch, get_os};

pub async fn get_online_versions(all: bool, platform: &Option<String>) -> Result<Vec<Version>, reqwest::Error> {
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

pub fn get_installed_versions() -> Result<Vec<Version>, Box<dyn std::error::Error>> {
    let mut path = home_dir().ok_or(std::io::Error::new(ErrorKind::NotFound, "Not able to find home directory"))?;
    path.push(".jvmvm");
    path.push("installed.json");
    match File::open(&path) {
        Ok(f) => {
            fs2::FileExt::lock_shared(&f)?;
            let existing_installs: Vec<Version> = serde_json::from_reader(&f)?;
            fs2::FileExt::unlock(&f)?;
            Ok(existing_installs)
        },
        Err(_) => Ok(Vec::new())
    }
}

pub async fn print_versions(all: bool, installed: bool) -> Result<(), Box<dyn std::error::Error>> {
    let platform = format!("{}-{}", get_os()?, get_arch()?);
    let versions = if installed {
        get_installed_versions()?
    } else {
        get_online_versions(all, &Some(platform)).await?
    };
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