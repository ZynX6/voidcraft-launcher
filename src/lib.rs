use macroquad::prelude::*;
use serde::Deserialize;
use std::sync::{Arc, Mutex};
use std::io::Write;

const MANIFEST: &str =
    "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[derive(Deserialize)]
struct Manifest { versions: Vec<Version> }
#[derive(Deserialize)]
struct Version { id: String, url: String }
#[derive(Deserialize)]
struct VersionInfo { downloads: Downloads }
#[derive(Deserialize)]
struct Downloads { client: FileInfo }
#[derive(Deserialize)]
struct FileInfo { url: String, size: u64 }

fn download_26_3(status: Arc<Mutex<String>>) {
    let set = |s: &str| *status.lock().unwrap() = s.to_string();

    let result = (|| -> anyhow::Result<()> {
        set("Searching 26.3...");
        let manifest: Manifest = reqwest::blocking::get(MANIFEST)?.json()?;
        let version = manifest.versions.iter()
            .find(|v| v.id == "26.3")
            .ok_or_else(|| anyhow::anyhow!("26.3 not found"))?;

        let info: VersionInfo =
            reqwest::blocking::get(&version.url)?.json()?;

        set("Downloading client.jar...");
        let bytes = reqwest::blocking::get(&info.downloads.client.url)?
            .bytes()?;

        if bytes.len() as u64 != info.downloads.client.size {
            anyhow::bail!("Download incomplete");
        }

        let dir = "/sdcard/Download/VoidLauncher/26.3";
        std::fs::create_dir_all(dir)?;
        let mut file = std::fs::File::create(format!("{dir}/client.jar"))?;
        file.write_all(&bytes)?;

