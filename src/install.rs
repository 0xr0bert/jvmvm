use std::{env::{home_dir, temp_dir}, fs, path::Path};

use futures_util::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use sha2::{Sha256, Digest};
use std::fs::File;
use std::cmp::min;
use std::io::Write;
use std::io::Read;

use crate::models::Version;

#[derive(Debug)]
pub struct Sha256SumNotMatch;

impl std::fmt::Display for Sha256SumNotMatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl std::error::Error for Sha256SumNotMatch {}

pub async fn get_version(candidate: &str, vendor: &str, version: &str) -> Result<Version, reqwest::Error> {
    let request_url = format!(
        "http://127.0.0.1:8000/version/{candidate}/{vendor}/{version}",
        candidate = candidate,
        vendor = vendor,
        version = version
    );

    reqwest::get(request_url)
        .await?
        .json::<Version>()
        .await
}

pub async fn install_version(version: &Version) -> Result<(), Box<dyn std::error::Error>>{
    let res = reqwest::Client::new().get(&version.url).send().await?;
    let total_size = res.content_length().ok_or("Failed to get content length")?;
    let pb = ProgressBar::new(total_size);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{msg}\n{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {bytes}/{total_bytes} ({bytes_per_sec}, {eta})")
            .unwrap()
            .progress_chars("#>-")
    );
    pb.set_message(format!("Downloading {}", &version.url));

    let mut path = home_dir().expect("Could not find home directory");
    path.push(".jvmvm");
    path.push(&version.candidate);
    path.push(&version.vendor);
    path.push(&version.version);
    fs::create_dir_all(&path)?;

    let mut tmpdir = temp_dir();
    tmpdir.push(format!(
        "{candidate}-{vendor}-{version}.tar.gz",
        candidate = &version.candidate,
        vendor = &version.vendor,
        version = &version.version,
    ));

    let mut file = File::create(&tmpdir)?;

    let mut downloaded = 0u64;
    let mut stream = res.bytes_stream();

    while let Some(item) = stream.next().await {
        let chunk = item?;
        file.write_all(&chunk)?;
        downloaded = min(downloaded + chunk.len() as u64, total_size);
        pb.set_position(downloaded);
    }

    pb.finish_with_message(format!("Downloaded {}", &version.url));

    let hash = compute_sha256_hash_of_file(&tmpdir)?;
    
    if version.sha256sum.is_some() && &hash == version.sha256sum.as_ref().unwrap() {
        Err(Box::new(Sha256SumNotMatch {}))
    } else {
        Ok(())
    }
}

fn compute_sha256_hash_of_file(path: &Path) -> Result<String, std::io::Error> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0; 4096];

    loop {
        let bytes_read = file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    Ok(format!("{:x}", hasher.finalize()))
}