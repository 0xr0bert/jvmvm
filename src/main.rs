use std::env;

use crate::{install::{get_version, install_version}, r#use::get_use};

mod install;
mod models;
mod r#use;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>{
    let resp = get_use("jdk", "ms", "21.0.8")?;
    // install_version(&resp).await?;

    // unsafe {
    //     env::set_var("JAVA_HOME_TST", "TST");
    // }

    Ok(())
}
