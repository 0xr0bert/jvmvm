use std::env;

use crate::install::{get_version, install_version};

mod install;
mod models;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>{
    let resp = get_version("jdk", "ms", "21.0.8").await?;
    install_version(&resp).await?;

    unsafe {
        env::set_var("JAVA_HOME_TST", "TST");
    }

    Ok(())
}
