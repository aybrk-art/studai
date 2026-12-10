use std::fs;
use std::path::Path;

// Minimal valid 1x1 transparent PNG used only as a fallback when private brand
// icon assets are intentionally excluded from source control.
const FALLBACK_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, 0xAE,
    0x42, 0x60, 0x82,
];

fn ensure_icons(manifest_dir: &Path) {
    let icons_dir = manifest_dir.join("icons");
    let _ = fs::create_dir_all(&icons_dir);
    let png_path = icons_dir.join("icon.png");
    let ico_path = icons_dir.join("icon.ico");
    println!("cargo:rerun-if-changed={}", png_path.display());
    println!("cargo:rerun-if-changed={}", ico_path.display());
    if !png_path.exists() {
        fs::write(&png_path, FALLBACK_PNG).expect("write fallback icon.png");
    }
    if !ico_path.exists() {
        let mut ico = Vec::with_capacity(22 + FALLBACK_PNG.len());
        ico.extend_from_slice(&[0, 0, 1, 0, 1, 0]);
        ico.extend_from_slice(&[1, 1, 0, 0, 1, 0, 32, 0]);
        ico.extend_from_slice(&(FALLBACK_PNG.len() as u32).to_le_bytes());
        ico.extend_from_slice(&(22u32).to_le_bytes());
        ico.extend_from_slice(FALLBACK_PNG);
        fs::write(&ico_path, ico).expect("write fallback icon.ico");
    }
}

fn sync_frontend(manifest_dir: &Path) {
    let root = manifest_dir.parent().expect("workspace root");
    let ui_dir = root.join("ui");
    let ui_assets = ui_dir.join("assets");
    fs::create_dir_all(&ui_assets).expect("create ui/assets");

    let copies = [
        ("workspace.html", "index.html"),
        ("workspace.css", "workspace.css"),
        ("workspace.js", "workspace.js"),
    ];
    for (src_name, dst_name) in copies {
        let src = root.join(src_name);
        println!("cargo:rerun-if-changed={}", src.display());
        fs::copy(&src, ui_dir.join(dst_name)).expect("copy frontend file");
    }

    let assets_src = root.join("assets");
    println!("cargo:rerun-if-changed={}", assets_src.display());
    let mut copied_logo = false;
    if let Ok(entries) = fs::read_dir(&assets_src) {
        for entry in entries.flatten() {
            let path = entry.path();
            let ext = path.extension().and_then(|e| e.to_str());
            if matches!(ext, Some("woff2") | Some("png")) {
                if let Some(name) = path.file_name() {
                    if name == "logo.png" {
                        copied_logo = true;
                    }
                    println!("cargo:rerun-if-changed={}", path.display());
                    fs::copy(&path, ui_assets.join(name)).expect("copy asset");
                }
            }
        }
    }
    if !copied_logo {
        fs::write(ui_assets.join("logo.png"), FALLBACK_PNG).expect("write fallback logo.png");
    }
}

fn main() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    ensure_icons(manifest_dir);
    sync_frontend(manifest_dir);
    tauri_build::build();
}
