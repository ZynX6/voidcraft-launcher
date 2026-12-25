use macroquad::prelude::*;
use serde::Deserialize;
use std::sync::{Arc, Mutex};
use std::io::Write;

const MANIFEST: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const BASE: &str = "/sdcard/Download/VoidLauncher";

#[derive(Deserialize)]
struct Manifest { versions: Vec<Version> }
#[derive(Deserialize)]
struct Version { id: String, url: String }
#[derive(Deserialize)]
struct VersionInfo {
    downloads: Downloads,
    libraries: Vec<Library>,
}
#[derive(Deserialize)]
struct Downloads { client: FileInfo }
#[derive(Deserialize)]
struct FileInfo { url: String, size: u64 }
#[derive(Deserialize)]
struct Library { downloads: Option<LibraryDownloads> }
#[derive(Deserialize)]
struct LibraryDownloads { artifact: Option<Artifact> }
#[derive(Deserialize)]
struct Artifact { path: String, url: String }

fn download_26_3(status: Arc<Mutex<String>>) {
    let set = |s: String| *status.lock().unwrap() = s;

    let result = (|| -> anyhow::Result<()> {
        set("Searching 26.3...".into());
        let manifest: Manifest = reqwest::blocking::get(MANIFEST)?.json()?;
        let version = manifest.versions.iter()
            .find(|v| v.id == "26.3")
            .ok_or_else(|| anyhow::anyhow!("26.3 not found"))?;

        let info: VersionInfo =
            reqwest::blocking::get(&version.url)?.json()?;

        // 1) client.jar
        set("Downloading client.jar...".into());
        let bytes = reqwest::blocking::get(&info.downloads.client.url)?
            
