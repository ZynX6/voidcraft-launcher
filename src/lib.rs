use macroquad::prelude::*;
use serde::Deserialize;
use std::sync::{Arc, Mutex};

#[derive(Deserialize)]
struct Manifest { versions: Vec<Version> }
#[derive(Deserialize)]
struct Version { id: String, url: String }
#[derive(Deserialize)]
struct Info { downloads: Downloads, libraries: Vec<Library> }
#[derive(Deserialize)]
struct Downloads { client: FileInfo }
#[derive(Deserialize)]
struct FileInfo { url: String }
#[derive(Deserialize)]
struct Library { downloads: Option<LibDl> }
#[derive(Deserialize)]
struct LibDl { artifact: Option<Artifact> }
#[derive(Deserialize)]
struct Artifact { path: String, url: String }

fn download(status: Arc<Mutex<String>>) {
    let set = |s: String| *status.lock().unwrap() = s;
    let run = || -> anyhow::Result<()> {
        set("Searching 26.3...".into());
        let m: Manifest = reqwest::blocking::get(
            "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"
        )?.json()?;
        let v = m.versions.iter().find(|v| v.id == "26.3")
            .ok_or_else(|| anyhow::anyhow!("not found"))?;
        let info: Info = reqwest::blocking::get(&v.url)?.json()?;

        set("Downloading client.jar...".into());
        let base = "/sdcard/Download/VoidLauncher";
        std::fs::create_dir_all(format!("{base}/26.3"))?;
        let bytes = reqwest::blocking::get(&info.downloads.client.url)?.bytes()?;
        std::fs::write(format!("{base}/26.3/client.jar"), &bytes)?;

        let total = info.libraries.len();
        for (i, l
