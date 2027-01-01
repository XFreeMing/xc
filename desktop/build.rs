use std::{env, fs, path::PathBuf, process::Command};

fn find_rc() -> Option<PathBuf> {
    let arch = match env::consts::ARCH {
        "aarch64" => "arm64",
        "x86" => "x86",
        _ => "x64",
    };
    let mut candidates = Vec::new();
    if let Some(path) = env::var_os("RC") {
        candidates.push(path.into());
    }
    if let Some(path) = env::var_os("PATH") {
        candidates.extend(env::split_paths(&path).map(|p| p.join("rc.exe")));
    }
    if let Some(bin) = env::var_os("WindowsSdkVerBinPath") {
        candidates.push(PathBuf::from(bin).join(arch).join("rc.exe"));
    }
    let roots = [
        env::var_os("WindowsSdkDir").map(PathBuf::from),
        env::var_os("ProgramFiles(x86)").map(|p| PathBuf::from(p).join("Windows Kits/10")),
    ];
    for root in roots.into_iter().flatten() {
        let Ok(entries) = fs::read_dir(root.join("bin")) else {
            continue;
        };
        let mut versions: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
        versions.sort_by_cached_key(|dir| {
            dir.file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .split('.')
                .filter_map(|part| part.parse::<u32>().ok())
                .collect::<Vec<_>>()
        });
        candidates.extend(
            versions
                .into_iter()
                .rev()
                .map(|dir| dir.join(arch).join("rc.exe")),
        );
    }
    candidates.into_iter().find(|path| path.is_file())
}

#[cfg(target_os = "macos")]
fn build_macos() {
    println!("cargo:rerun-if-changed=src/camera/macos.m");
    cc::Build::new()
        .file("src/camera/macos.m")
        .flag("-fobjc-arc")
        .compile("word_army_camera");
    for framework in [
        "AVFoundation",
        "CoreMedia",
        "CoreVideo",
        "CoreGraphics",
        "Foundation",
        "Vision",
    ] {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
    println!("cargo:rustc-link-lib=objc");

    // cargo run also needs the camera purpose string outside an .app bundle.
    println!("cargo:rerun-if-changed=assets/Info.plist");
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("Info.plist");
    let plist = fs::read_to_string("assets/Info.plist").unwrap();
    fs::write(
        &path,
        plist.replace("{{VERSION}}", env!("CARGO_PKG_VERSION")),
    )
    .unwrap();
    println!(
        "cargo:rustc-link-arg-bins=-Wl,-sectcreate,__TEXT,__info_plist,{}",
        path.display()
    );
}

fn main() {
    #[cfg(target_os = "macos")]
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        return build_macos();
    }
    for input in ["assets/app.rc", "assets/word-army.ico"] {
        println!("cargo:rerun-if-changed={input}");
    }
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    for name in ["RC", "PATH", "WindowsSdkDir", "WindowsSdkVerBinPath"] {
        println!("cargo:rerun-if-env-changed={name}");
    }
    let Some(rc) = find_rc() else {
        println!(
            "cargo:warning=Windows SDK rc.exe not found. Skipping application icon and version resources."
        );
        return;
    };
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("word-army.res");
    let status = Command::new(&rc)
        .current_dir("assets")
        .args(["/nologo", "/c65001", "/fo"])
        .arg(&out)
        .arg("app.rc")
        .status()
        .expect("Could not execute Windows SDK resource compiler");
    assert!(
        status.success(),
        "{} failed to compile app.rc",
        rc.display()
    );
    println!("cargo:rustc-link-arg-bins={}", out.display());
}
