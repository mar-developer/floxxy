fn main() {
    if std::env::var("TARGET").as_deref() == Ok("x86_64-pc-windows-msvc") {
        // Cargo's profile directory contains the executable. Stage the
        // reserved WAV resources there, never inside the Rust source tree.
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        if cfg!(windows) {
            resources(&out);
        }
        let profile = out.ancestors().nth(3).unwrap();
        println!("cargo::rerun-if-changed=../sounds");
        for entry in std::fs::read_dir("../sounds").unwrap() {
            let entry = entry.unwrap();
            if entry.path().extension().is_some_and(|ext| ext == "wav") {
                std::fs::copy(entry.path(), profile.join(entry.file_name())).unwrap();
            }
        }
        // Use the user's current Windows theme for standard controls.
        println!("cargo::rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo::rerun-if-changed=floxxy.manifest");
        println!(
            "cargo::rustc-link-arg=/MANIFESTINPUT:{}/floxxy.manifest",
            env!("CARGO_MANIFEST_DIR")
        );
        println!(
            "cargo::rustc-link-arg=/MANIFESTDEPENDENCY:type='win32' name='Microsoft.Windows.Common-Controls' version='6.0.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'"
        );
    }
}

// Use the Windows SDK already required by the native MSVC build. Cross
// checks on other systems type-check the app without a resource compiler.
fn resources(out: &std::path::Path) {
    use std::{env, fs, path::PathBuf, process::Command};
    println!("cargo::rerun-if-changed=floxxy.rc");
    println!("cargo::rerun-if-changed=../art/icon/windows");
    let mut kit_tools = env::var_os("ProgramFiles(x86)")
        .map(|root| PathBuf::from(root).join("Windows Kits/10/bin"))
        .and_then(|dir| fs::read_dir(dir).ok())
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path().join("x64/rc.exe"))
        .filter(|path| path.is_file())
        .collect::<Vec<_>>();
    kit_tools.sort();
    let resource = out.join("floxxy.res");
    let script = out.join("floxxy.rc");
    let source = fs::read_to_string("floxxy.rc")
        .unwrap()
        .replace(
            "VERSION_NUMBERS",
            &format!("{},0", env!("CARGO_PKG_VERSION").replace('.', ",")),
        )
        .replace(
            "VERSION_STRING",
            &format!("\"{}\"", env!("CARGO_PKG_VERSION")),
        );
    fs::write(&script, source).unwrap();
    let result = Command::new(kit_tools.pop().unwrap_or_else(|| "rc.exe".into()))
        .arg("/nologo")
        .arg("/fo")
        .arg(&resource)
        .arg(script)
        .status()
        .expect("Run the Windows SDK resource compiler");
    assert!(result.success(), "Compiling the Windows icons failed");
    println!("cargo::rustc-link-arg={}", resource.display());
    println!("cargo::rustc-link-arg=/PDBALTPATH:%_PDB%");
}
