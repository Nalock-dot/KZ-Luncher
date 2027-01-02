use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn copy_webview2_loader_dll(out_dir: &PathBuf) {
    // OUT_DIR = .../target/<profile>/build/kz-luncher-<hash>/out (or .../build/kz-luncher/<hash>/out)
    // Walk ancestors until we find the <profile> directory (debug or release) containing `build/`.
    let mut profile_dir: Option<PathBuf> = None;
    for anc in out_dir.ancestors() {
        let name = anc.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name == "debug" || name == "release" {
            profile_dir = Some(anc.to_path_buf());
            break;
        }
    }
    let Some(prof) = profile_dir else {
        return;
    };
    let build_dir = prof.join("build");
    let arch_folder = match env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default().as_str() {
        "x86" => "x86",
        "aarch64" => "arm64",
        _ => "x64",
    };

    // Search build_dir and cargo registry for WebView2Loader.dll under <arch_folder>
    let mut search_roots = vec![build_dir];
    if let Ok(cargo_home) = env::var("CARGO_HOME") {
        search_roots.push(PathBuf::from(cargo_home).join("registry/src"));
    } else if let Ok(profile) = env::var("USERPROFILE") {
        search_roots.push(PathBuf::from(profile).join(".cargo/registry/src"));
    }

    let mut found: Option<PathBuf> = None;
    for root in search_roots {
        let mut stack = vec![root];
        while let Some(dir) = stack.pop() {
            let Ok(rd) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in rd.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
                    // Inside registry/src/<index>/, only descend into webview2-com-sys-* folders
                    let parent_is_index = p
                        .parent()
                        .and_then(|pp| pp.parent())
                        .and_then(|ppp| ppp.file_name())
                        .and_then(|s| s.to_str())
                        == Some("src");
                    if !parent_is_index || fname.starts_with("webview2-com-sys-") {
                        stack.push(p);
                    }
                } else if p.file_name().and_then(|s| s.to_str()) == Some("WebView2Loader.dll") {
                    if p.parent().and_then(|pp| pp.file_name()).and_then(|s| s.to_str())
                        == Some(arch_folder)
                    {
                        found = Some(p);
                        break;
                    }
                }
            }
            if found.is_some() {
                break;
            }
        }
        if found.is_some() {
            break;
        }
    }

    // The GNU build embeds the loader (src/webview2_loader.rs), so the exe starts on its own.
    let embedded = found
        .as_ref()
        .is_some_and(|src| fs::copy(src, out_dir.join("WebView2Loader.dll")).is_ok());
    if !embedded && env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        panic!("WebView2Loader.dll introuvable dans le registre cargo (webview2-com-sys)");
    }
    if let Some(src) = found {
        let dest = prof.join("WebView2Loader.dll");
        let _ = fs::copy(src, dest);
    }
}

fn main() {
    println!("cargo:rerun-if-changed=../frontend/assets/icon.ico");
    println!("cargo:rerun-if-changed=../frontend/index.html");
    println!("cargo:rerun-if-changed=../frontend/app.js");
    println!("cargo:rerun-if-changed=../frontend/styles.css");
    println!("cargo:rerun-if-changed=../frontend/skin3d.js");
    println!("cargo:rerun-if-changed=resources/kz-client-1.21.4.jar");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    copy_webview2_loader_dll(&out_dir);

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let icon_path = manifest_dir.join("../frontend/assets/icon.ico");
    if !icon_path.exists() {
        return;
    }

    let rc_path = out_dir.join("kz_luncher.rc");
    let res_obj = out_dir.join("kz_luncher_res.o");

    let icon_escaped = icon_path.to_string_lossy().replace('\\', "/");
    let rc_content = format!(
        "1 ICON \"{}\"\n\
1 VERSIONINFO\n\
FILEVERSION 2,3,10,0\n\
PRODUCTVERSION 2,3,10,0\n\
BEGIN\n\
  BLOCK \"StringFileInfo\"\n\
  BEGIN\n\
    BLOCK \"040C04B0\"\n\
    BEGIN\n\
      VALUE \"CompanyName\", \"K4ZOKU\"\n\
      VALUE \"FileDescription\", \"KZ-Luncher v2.3 - Native Rust Minecraft Launcher\"\n\
      VALUE \"FileVersion\", \"2.3.10.0\"\n\
      VALUE \"InternalName\", \"KZ-Luncher\"\n\
      VALUE \"OriginalFilename\", \"KZ-Luncher.exe\"\n\
      VALUE \"ProductName\", \"KZ-Luncher\"\n\
      VALUE \"ProductVersion\", \"2.3.10\"\n\
    END\n\
  END\n\
  BLOCK \"VarFileInfo\"\n\
  BEGIN\n\
    VALUE \"Translation\", 0x040C, 1200\n\
  END\n\
END\n",
        icon_escaped
    );

    if fs::write(&rc_path, rc_content).is_err() {
        return;
    }

    let mut windres_candidates = vec![PathBuf::from("windres.exe"), PathBuf::from("windres")];
    if let Ok(profile) = env::var("USERPROFILE") {
        windres_candidates.push(PathBuf::from(profile).join(".cargo/w64devkit/bin/windres.exe"));
    }

    for candidate in windres_candidates {
        let status = Command::new(&candidate)
            .args([
                "-i",
                rc_path.to_str().unwrap_or_default(),
                "-o",
                res_obj.to_str().unwrap_or_default(),
                "-O",
                "coff",
            ])
            .status();
        if let Ok(s) = status {
            if s.success() && res_obj.exists() {
                println!("cargo:rustc-link-arg={}", res_obj.display());
                return;
            }
        }
    }
}
