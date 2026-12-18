// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       build.rs
//  Desc:       Auto-discovers builtin .dino bodies and generates KEYS
//
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use std::{
    env,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
};

fn collect_dino_files(dir: &Path, out: &mut Vec<PathBuf>) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("Failed to read {}: {}", dir.display(), e))
        .map(|e| e.expect("Failed to read dir entry").path())
        .collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_dino_files(&path, out);
        } else if path.extension().and_then(|s| s.to_str()) == Some("dino") {
            println!("cargo:rerun-if-changed={}", path.display());
            out.push(path);
        }
    }
}

fn extract_top_level_fns(source: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in source.lines() {
        if line.starts_with(':') && !line.starts_with("::") {
            let name: String = line[1..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() {
                names.push(name);
            }
        }
    }
    names
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let builtins_root = manifest_dir.join("src").join("builtins");

    let mut files = Vec::new();
    collect_dino_files(&builtins_root, &mut files);

    let mut out = String::from("pub const KEYS: &[&str] = &[\n");
    for file in files {
        let rel = file.strip_prefix(&builtins_root).unwrap();
        let subdir = rel.parent().unwrap().to_str().unwrap().replace('\\', "/");
        let source = fs::read_to_string(&file).expect("Failed to read builtin .dino file");
        for fn_name in extract_top_level_fns(&source) {
            let _ = writeln!(out, "    \"{}/{}\",", subdir, fn_name);
        }
    }
    out.push_str("];\n");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(out_dir.join("builtin_keys.rs"), out).expect("Failed to write builtin_keys.rs");
}
