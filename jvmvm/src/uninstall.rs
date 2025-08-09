use fs2::FileExt;
use jvmvm_api::models::Version;
use std::collections::HashMap;
use std::env::home_dir;
use std::fs;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Seek, SeekFrom, Write};

pub fn uninstall(
    candidate: &str,
    vendor: &str,
    version: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let installed_version = get_installed_version(candidate, vendor, version)?;
    match installed_version {
        Some(v) => {
            let mut path_to_delete = home_dir().ok_or(std::io::Error::new(
                ErrorKind::NotFound,
                "Not able to find home directory",
            ))?;
            path_to_delete.push(".jvmvm");
            path_to_delete.push(candidate);
            path_to_delete.push(vendor);
            path_to_delete.push(version);
            fs::remove_dir_all(path_to_delete)?;
            write_uninstalled(&v)?;
            println!(
                "Successfully uninstalled candidate: {candidate}, vendor: {vendor}, version: {version}"
            );
            Ok(())
        }
        None => {
            eprintln!("Candidate {candidate}, vendor {vendor}, version {version} is not installed");
            Ok(())
        }
    }
}

pub fn get_installed_version(
    candidate: &str,
    vendor: &str,
    version: &str,
) -> Result<Option<Version>, Box<dyn std::error::Error>> {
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
            Ok(existing_installs
                .iter()
                .find(|v| v.candidate == candidate && v.vendor == vendor && v.version == version)
                .cloned())
        }
        Err(_) => Ok(None),
    }
}

fn write_uninstalled(version: &Version) -> Result<(), Box<dyn std::error::Error>> {
    let mut path = home_dir().ok_or(std::io::Error::new(
        ErrorKind::NotFound,
        "Not able to find home directory",
    ))?;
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
        .truncate(false)
        .open(&path)?;

    file.lock_exclusive()?;

    let metadata = file.metadata()?;
    if metadata.len() > 0 {
        existing_installs = serde_json::from_reader(&file)?;
    }

    // Reset file cursor and truncate
    file.set_len(0)?;
    file.seek(SeekFrom::Start(0))?;

    if existing_installs.contains(version) {
        let ix = existing_installs.iter().position(|v| v == version).unwrap();
        existing_installs.remove(ix);
    }
    serde_json::to_writer(&file, &existing_installs)?;
    file.flush()?;
    fs2::FileExt::unlock(&file)?;

    // Also remove from defaults.json if it points to this exact version
    let mut defaults_dir = home_dir().ok_or(std::io::Error::new(
        ErrorKind::NotFound,
        "Not able to find home directory",
    ))?;
    defaults_dir.push(".jvmvm");

    if !defaults_dir.exists() {
        fs::create_dir_all(&defaults_dir)?;
    }

    let mut defaults_path = defaults_dir.clone();
    defaults_path.push("default.json");

    // If a directory exists at the file path, remove it
    if defaults_path.exists() && defaults_path.is_dir() {
        fs::remove_dir_all(&defaults_path)?;
    }

    let mut defaults_file = OpenOptions::new()
        .write(true)
        .read(true)
        .create(true)
        .truncate(false)
        .open(&defaults_path)?;

    defaults_file.lock_exclusive()?;

    let mut defaults: HashMap<String, Version> = HashMap::new();
    if defaults_file.metadata()?.len() > 0 {
        defaults = serde_json::from_reader(&defaults_file)?;
    }

    // Remove default only if it points to the same version
    if defaults.get(&version.candidate) == Some(version) {
        defaults.remove(&version.candidate);
    }

    // Truncate and write updated defaults
    defaults_file.set_len(0)?;
    defaults_file.seek(SeekFrom::Start(0))?;
    serde_json::to_writer(&defaults_file, &defaults)?;
    defaults_file.flush()?;
    fs2::FileExt::unlock(&defaults_file)?;

    Ok(())
}
