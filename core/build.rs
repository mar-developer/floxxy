//! Checks the chicken files, and lists them so the core can build them in.

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::{env, fs, process};

/// The parts of the core that read a chicken file. The build uses the very same
/// code, so a file that passes here is one that the core can read.
#[path = "src/chickens/data.rs"]
#[allow(dead_code)]
mod data;
#[path = "src/maths.rs"]
#[allow(dead_code)]
mod maths;

/// The bodies there must be, and no others.
const BODIES: [&str; 3] = ["hen", "rooster", "chick"];

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src/chickens/data.rs");
    println!("cargo::rerun-if-changed=src/maths.rs");
    match list() {
        Ok(code) => {
            let out = Path::new(&env::var("OUT_DIR").unwrap()).join("chicken_files.rs");
            fs::write(out, code).unwrap();
        }
        Err(problem) => {
            for line in problem.lines() {
                println!("cargo::error={line}");
            }
            process::exit(1);
        }
    }
}

/// The code that builds the files in. Paths in it start from the core's own
/// folder, so it is the same wherever the project is.
fn list() -> Result<String, String> {
    let mut code = String::new();
    let mut breeds = Vec::new();
    let mut bodies = Vec::new();
    for (list, folder) in [("BODIES", "bodies"), ("BREEDS", "breeds")] {
        writeln!(code, "pub(super) const {list}: &[(&str, &str)] = &[").unwrap();
        for (name, text) in files(folder)? {
            let file = format!("chickens/{folder}/{name}.toml");
            if folder == "bodies" {
                if !BODIES.contains(&&*name) {
                    return Err(format!("{file}: there is no body called `{name}`"));
                }
                data::body(&file, &text)?;
                bodies.push(name.clone());
            } else {
                breeds.push((name.clone(), data::breed(&file, &text)?));
            }
            let path = format!("/../{file}");
            writeln!(
                code,
                "    ({name:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {path:?}))),"
            )
            .unwrap();
        }
        writeln!(code, "];").unwrap();
    }
    for body in BODIES {
        if !bodies.iter().any(|name| name == body) {
            return Err(format!("chickens/bodies/{body}.toml is missing"));
        }
    }
    if data::in_order(breeds)?.is_empty() {
        return Err("chickens/breeds has no breeds in it".to_string());
    }
    Ok(code)
}

/// The name and contents of every file in a folder of chicken files.
fn files(folder: &str) -> Result<Vec<(String, String)>, String> {
    let shown = format!("chickens/{folder}");
    let folder = PathBuf::from("../chickens").join(folder);
    println!("cargo::rerun-if-changed={}", folder.display());
    let problem = |error: std::io::Error| format!("cannot read {shown}: {error}");
    let mut files = Vec::new();
    for entry in fs::read_dir(&folder).map_err(problem)? {
        let path = entry.map_err(problem)?.path();
        if path.extension().is_none_or(|extension| extension != "toml") {
            continue;
        }
        println!("cargo::rerun-if-changed={}", path.display());
        let name = path.file_stem().and_then(|name| name.to_str());
        let name = name.ok_or_else(|| format!("{shown} has a file with an unreadable name"))?;
        let text =
            fs::read_to_string(&path).map_err(|error| format!("{shown}/{name}.toml: {error}"))?;
        files.push((name.to_string(), text));
    }
    // Folders list their files in a different order on each system.
    files.sort();
    Ok(files)
}
