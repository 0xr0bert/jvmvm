use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct Version {
    pub id: i32,
    pub candidate: String,
    pub version: String,
    pub vendor: String,
    pub platform: String,
    pub url: String,
    pub visible: bool,
    pub sha256sum: Option<String>,
}