use crate::install::{get_arch, get_os};
use jvmvm_api::models::Version;
use std::collections::HashMap;
use std::env::home_dir;
use std::fs::File;
use std::io::ErrorKind;

pub async fn get_online_versions(
    all: bool,
    platform: &Option<String>,
) -> Result<Vec<Version>, reqwest::Error> {
    let client = reqwest::Client::new();

    let mut params = HashMap::new();
    params.insert("all", all.to_string());
    if let Some(platform) = platform {
        params.insert("platform", platform.to_string());
    }

    let url = env::var("JVMVM_API_URL").expect("JVMVM_API_URL must be set");

    client
        .get(format!("{url}/versions"))
        .query(&params)
        .send()
        .await?
        .json::<Vec<Version>>()
        .await
}

pub fn get_installed_versions() -> Result<Vec<Version>, Box<dyn std::error::Error>> {
    let mut path = home_dir().ok_or(std::io::Error::new(
        ErrorKind::NotFound,
        "Not able to find home directory",
    ))?;
    path.push(".jvmvm");
    path.push("installed.json");
    match File::open(&path) {
        Ok(f) => {
            fs2::FileExt::lock_shared(&f)?;
            let existing_installs: Vec<Version> = serde_json::from_reader(&f)?;
            fs2::FileExt::unlock(&f)?;
            Ok(existing_installs)
        }
        Err(_) => Ok(Vec::new()),
    }
}

pub async fn print_versions(all: bool, installed: bool) -> Result<(), Box<dyn std::error::Error>> {
    let platform = format!("{}-{}", get_os()?, get_arch()?);
    let mut versions = if installed {
        get_installed_versions()?
    } else {
        get_online_versions(all, &Some(platform)).await?
    };
    if versions.is_empty() {
        println!("No versions found.");
    } else {
        versions.sort_by(|v1, v2| {
            if v1.candidate == v2.candidate {
                if v1.vendor == v2.vendor {
                    v1.version.cmp(&v2.version)
                } else {
                    v1.vendor.cmp(&v2.vendor)
                }
            } else {
                v1.candidate.cmp(&v2.candidate)
            }
        });

        println!("+---------------------------------------+");
        println!("| Candidate | Vendor     | Version      |");
        println!("|-----------|------------|--------------|");
        versions.into_iter().for_each(|version| {
            println!(
                "| {:<9} | {:<10} | {:<12} |",
                version.candidate, version.vendor, version.version
            )
        });
        println!("+---------------------------------------+");
    }
    Ok(())
}
