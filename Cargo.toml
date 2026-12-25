include!("main.rs");
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
let mut options = eframe::NativeOptions::default();
options.android_app = Some(app);
let _ = eframe::run_native("Void Launcher", options, Box::new(|_| Ok(Box::new(Void::default()))));
}
