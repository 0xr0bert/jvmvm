use crate::r#use::get_use;
use crate::uninstall::get_installed_version;
use fs2::FileExt;
use jvmvm_api::models::Version;
use std::collections::HashMap;
use std::env::home_dir;
use std::fs;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Seek, SeekFrom, Write};

pub fn set_default(
    candidate: &str,
    vendor: &str,
    version: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let installed_version = get_installed_version(candidate, vendor, version)?;
    match installed_version {
        Some(v) => {
            write_default(&v)?;
            println!(
                "Default has been set. Run `jvmvm use-default` to change to this in the current terminal"
            );
            Ok(())
        }
        None => {
            eprintln!("Candidate {candidate}, vendor {vendor}, version {version} is not installed");
            Ok(())
        }
    }
}

pub fn write_default(version: &Version) -> Result<(), Box<dyn std::error::Error>> {
    // Build ~/.jvmvm/default.json
    let mut dir = home_dir().ok_or(std::io::Error::new(
        ErrorKind::NotFound,
        "Not able to find home directory",
    ))?;
    dir.push(".jvmvm");

    // Ensure parent directory exists
    if !dir.exists() {
        fs::create_dir_all(&dir)?;
    }

    let mut path = dir.clone();
    path.push("default.json");

    // If a directory mistakenly exists at the file path, remove it
    if path.exists() && path.is_dir() {
        fs::remove_dir_all(&path)?;
    }

    // Open for read/write, create if missing
    let mut file = OpenOptions::new()
        .write(true)
        .read(true)
        .create(true)
        .truncate(false)
        .open(&path)?;

    // Exclusive lock while we read-modify-write
    file.lock_exclusive()?;

    // Load existing map if file has content
    let mut defaults: HashMap<String, Version> = HashMap::new();
    if file.metadata()?.len() > 0 {
        defaults = serde_json::from_reader(&file)?;
    }

    // Truncate and reset cursor before writing
    file.set_len(0)?;
    file.seek(SeekFrom::Start(0))?;

    // Update mapping for this candidate
    defaults.insert(version.candidate.clone(), version.clone());

    // Persist updated map
    serde_json::to_writer(&file, &defaults)?;
    file.flush()?;

    // Release lock
    fs2::FileExt::unlock(&file)?;
    Ok(())
}

pub fn use_defaults() -> Result<(), Box<dyn std::error::Error>> {
    // Build ~/.jvmvm/default.json
    let mut path = home_dir().ok_or(std::io::Error::new(
        ErrorKind::NotFound,
        "Not able to find home directory",
    ))?;
    path.push(".jvmvm");
    path.push("default.json");

    // If the file doesn't exist, there are no defaults to apply
    let file = match File::open(&path) {
        Ok(f) => f,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(Box::new(e)),
    };

    // Shared lock while reading
    fs2::FileExt::lock_shared(&file)?;

    // Read existing defaults; treat empty or malformed JSON as empty
    let defaults: HashMap<String, Version> = match file.metadata()?.len() {
        0 => HashMap::new(),
        _ => serde_json::from_reader(&file).unwrap_or_default(),
    };

    // Release lock before executing get_use
    fs2::FileExt::unlock(&file)?;

    // Apply each default by invoking get_use
    for v in defaults.values() {
        // Module named `use` must be referenced as a raw identifier.
        get_use(&v.candidate, &v.vendor, &v.version)?;
    }

    Ok(())
}
