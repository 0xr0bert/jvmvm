use std::{env::{home_dir, temp_dir}, fs, io::ErrorKind, path::{Path, PathBuf}};

use colored::Colorize;
use flate2::read::GzDecoder;
use futures_util::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use sha2::{Sha256, Digest};
use tar::Archive;
use std::fs::{File, OpenOptions};
use std::cmp::min;
use std::fmt::Formatter;
use std::io::{Seek, SeekFrom, Write};
use std::io::Read;
use fs2::FileExt;
use jvmvm_api::models::Version;

#[derive(Debug)]
pub struct Sha256SumNotMatch;

impl std::fmt::Display for Sha256SumNotMatch {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("SHA256 checksum did not match")
    }
}

impl std::error::Error for Sha256SumNotMatch {}

#[derive(Debug)]
pub struct UnsupportedOS;

impl std::fmt::Display for UnsupportedOS {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("Unsupported Operating System")
    }
}

impl std::error::Error for UnsupportedOS {}

#[derive(Debug)]
pub struct UnsupportedArchitecture;

impl std::fmt::Display for UnsupportedArchitecture {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str("Unsupported Architecture")
    }
}

impl std::error::Error for UnsupportedArchitecture {}

pub async fn get_version(candidate: &str, vendor: &str, platform: &str, version: &str) -> Result<Version, reqwest::Error> {
    let url = std::env::var("JVMVM_API_URL").expect("JVMVM_API_URL must be set");
    let request_url = format!(
        "{url}/version/{candidate}/{vendor}/{platform}/{version}"
    );

    reqwest::get(request_url)
        .await?
        .json::<Version>()
        .await
}

pub async fn install_version(version: &Version, force: bool) -> Result<(), Box<dyn std::error::Error>> {
    if !force && check_installed(version)? {
        eprintln!(
            "{} by {} version {} is already installed, use force flag to overwrite",
            version.candidate, version.vendor, version.version
        );
        Ok(())
    } else {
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

        let path = create_install_dir(version)?;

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

        println!(
            "{}",
            "Verifying sha256sum".bold()
        );

        let hash = compute_sha256_hash_of_file(&tmpdir)?;

        if version.sha256sum.is_some() && &hash != version.sha256sum.as_ref().unwrap() {
            Err(Box::new(Sha256SumNotMatch {}))
        } else {
            println!(
                "{}",
                "sha256sum OK".green()
            );
            println!("{}", "Installing...".bold());
            extract_tar_gz(&tmpdir, &path)?;
            write_installed(version)?;
            println!("{}", "Installed".green());
            Ok(())
        }
    }
}

fn create_install_dir(version: &Version) -> Result<PathBuf, std::io::Error> {
    let mut path = home_dir().ok_or(std::io::Error::new(ErrorKind::NotFound, "Not able to find home directory"))?;
    path.push(".jvmvm");
    path.push(&version.candidate);
    path.push(&version.vendor);
    path.push(&version.version);
    if path.exists() {
        fs::remove_dir_all(&path)?;
    }
    fs::create_dir_all(&path)?;
    Ok(path)
}

fn extract_tar_gz(path: &Path, out_path: &Path) -> Result<(), std::io::Error> {
    let tar_gz = File::open(path)?;
    let tar = GzDecoder::new(tar_gz);
    let mut archive = Archive::new(tar);

    for entry in archive.entries()? {
        let mut entry = entry?;
        let path = entry.path()?;
        let mut comps = path.components();
        comps.next();
        let stripped = comps.as_path();

        if !stripped.as_os_str().is_empty() && stripped != Path::new("../..") {
            let out_path_joined = out_path.join(stripped);
            if let Some(parent) = out_path_joined.parent() {
                std::fs::create_dir_all(parent)?;
            }
            entry.unpack(out_path_joined)?;
        }
    }

    Ok(())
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


#[allow(unreachable_code)]
pub fn get_os() -> Result<String, Box<dyn std::error::Error>> {
    #[cfg(target_os = "windows")]
    return Ok("windows".to_string());

    #[cfg(target_os = "macos")]
    return Ok("macos".to_string());

    #[cfg(target_os = "linux")]
    return Ok("linux".to_string());

    return Err(UnsupportedOS.into());
}

#[allow(unreachable_code)]
pub fn get_arch() -> Result<String, Box<dyn std::error::Error>> {
    #[cfg(target_arch = "x86_64")]
    return Ok("x86_64".to_string());

    #[cfg(target_arch = "aarch64")]
    return Ok("aarch64".to_string());

    return Err(UnsupportedArchitecture.into());
}

fn write_installed(version: &Version) -> Result<(), Box<dyn std::error::Error>> {
    let mut path = home_dir().ok_or(std::io::Error::new(ErrorKind::NotFound, "Not able to find home directory"))?;
    path.push(".jvmvm");
    path.push("installed.json");
    let mut existing_installs: Vec<Version> = Vec::new();

    if path.exists() && path.is_dir() {
        fs::remove_dir_all(&path)?;
    }

    let mut file = OpenOptions::new()
        .write(true)
        .read(true)
        .create(true)
        .truncate(true)
        .open(&path)?;

    file.lock_exclusive()?;

    let metadata = file.metadata()?;
    if metadata.len() > 0 {
        existing_installs = serde_json::from_reader(&file)?;
    }

    // Reset file cursor and truncate
    file.set_len(0)?;
    file.seek(SeekFrom::Start(0))?;

    if !existing_installs.contains(version) {
        existing_installs.push(version.clone());
    }
    serde_json::to_writer(&file, &existing_installs)?;
    file.flush()?;
    fs2::FileExt::unlock(&file)?;
    Ok(())
}

pub fn check_installed(version: &Version) -> Result<bool, Box<dyn std::error::Error>> {
    let mut path = home_dir().ok_or(std::io::Error::new(ErrorKind::NotFound, "Not able to find home directory"))?;
    path.push(".jvmvm");
    path.push("installed.json");
    match File::open(&path) {
        Ok(f) => {
            fs2::FileExt::lock_shared(&f)?;
            let existing_installs: Vec<Version> = serde_json::from_reader(&f)?;
            fs2::FileExt::unlock(&f)?;
            Ok(existing_installs.contains(version))
        },
        Err(_) => Ok(false)
    }
}