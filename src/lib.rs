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
        let bytes = reqwest::blocking::get(
            &info.downloads.client.url)?.bytes()?;
        std::fs::write(
            format!("{base}/26.3/client.jar"), &bytes)?;

        let total = info.libraries.len();
        for (i, lib) in info.libraries.iter().enumerate() {
            if let Some(a) = lib.downloads.as_ref()
                .and_then(|d| d.artifact.as_ref()) {
                set(format!("Libraries {}/{}", i + 1, total));
                let path = format!("{base}/libraries/{}", a.path);
                if std::path::Path::new(&path).exists() {
                    continue;
                }
                std::fs::create_dir_all(
                    std::path::Path::new(&path).parent().unwrap())?;
                let b = reqwest::blocking::get(&a.url)?.bytes()?;
                std::fs::write(&path, &b)?;
            }
        }
        set("Done! 26.3 downloaded".into());
        Ok(())
    };
    if let Err(e) = run() {
        set(format!("Error: {e}"));
    }
}
#[macroquad::main("Void Launcher")]
async fn main() {
    let status = Arc::new(Mutex::new(
        "Minecraft 26.3".to_string()));
    let mut started = false;
    loop {
        clear_background(BLACK);
        let (w, h) = (screen_width(), screen_height());
        draw_text("VOID LAUNCHER",
            w/2.0-150.0, h*0.3, 42.0, WHITE);
        draw_text(&status.lock().unwrap().clone(),
            w/2.0-160.0, h*0.4, 22.0, GRAY);
        let btn = Rect::new(w/2.0-110.0, h*0.55, 220.0, 65.0);
        let m = mouse_position();
        let hover = btn.contains(vec2(m.0, m.1));
        draw_rectangle(btn.x, btn.y, btn.w, btn.h,
            if hover { GREEN } else { DARKGREEN });
        draw_text("PLAY", btn.x+75.0, btn.y+42.0, 32.0, WHITE);
        if hover && !started
            && is_mouse_button_pressed(MouseButton::Left) {
            started = true;
            let s = status.clone();
            std::thread::spawn(move || download(s));
        }
        next_frame().await;
    }
}
