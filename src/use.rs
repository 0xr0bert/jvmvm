use std::{env::home_dir, io::ErrorKind, path::PathBuf};

use regex::Regex;

pub fn get_use(candidate: &str, vendor: &str, version: &str) -> Result<(), std::io::Error> {
    let install_dir = get_install_dir(candidate, vendor, version)?;
    let path = env::var("PATH").unwrap_or("".to_string());
    let current_home = env::var("JVMVM_CURRENT_HOME").unwrap_or("".to_string()) + r"\:?";
    let re = Regex::new(&current_home).unwrap();
    let path_wo_current_home = re.replace_all(&path, "");
    output_use(
        &format!("{}:{}", install_dir.to_str().unwrap().to_string(), path_wo_current_home),
        &install_dir.join("bin").to_str().unwrap().to_string(),
    &install_dir.to_str().unwrap().to_string()
);
    Ok(())
}

#[cfg(target_family = "unix")]
fn output_use(path: &str, java_home: &str, jvmvm_current_home: &str) {
    println!("export PATH=\"{}\"", path);
    println!("export JAVA_HOME=\"{}\"", java_home);
    println!("export JVMVM_CURRENT_HOME=\"{}\"", jvmvm_current_home);
}


#[cfg(target_family = "windows")]
fn output_use(path: &str, java_home: &str, jvmvm_current_home: &str) {
    println!("$env:PATH=\"{}\"", path);
    println!("$env:JAVA_HOME=\"{}\"", java_home);
    println!("$env:JVMVM_CURRENT_HOME=\"{}\"", jvmvm_current_home);
}

fn get_install_dir(candidate: &str, vendor: &str, version: &str) -> Result<PathBuf, std::io::Error> {
    let mut path = home_dir().ok_or(std::io::Error::new(ErrorKind::NotFound, "Not able to find home directory"))?;
    path.push(".jvmvm");
    path.push(candidate);
    path.push(vendor);
    path.push(version);
    Ok(path)
}