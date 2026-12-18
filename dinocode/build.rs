// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       build.rs
//  Desc:       Precompiles builtin .dino bodies into static bytecode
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
use dinocode_compiler::{
    lexer::Lexer,
    parser::Parser,
};
use dinocode_core::types::{
    DinoRef,
    Instruction,
    UserFunction,
    opcode,
    value_type,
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

fn main() {
    dinocode_core::init();

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let builtins_root = manifest_dir
        .parent()
        .unwrap()
        .join("dinocode-core")
        .join("src")
        .join("builtins");

    let mut files = Vec::new();
    collect_dino_files(&builtins_root, &mut files);

    let mut instructions: Vec<u32> = vec![Instruction::new_raw(opcode::JUMP, 0).0];
    let mut consts: Vec<DinoRef> = Vec::new();
    let mut const_strings: Vec<(u32, String)> = Vec::new();
    let mut functions: Vec<UserFunction> = Vec::new();

    for file in files {
        let source = fs::read_to_string(&file).expect("Failed to read builtin .dino file");
        let tokens = Lexer::tokenize(&source)
            .unwrap_or_else(|e| panic!("Lexer error in {}: {:?}", file.display(), e));
        let (bytecode, _) = Parser::compile(tokens.as_slice(), &source)
            .unwrap_or_else(|e| panic!("Compile error in {}: {:?}", file.display(), e));

        for func in bytecode.functions.iter().filter(|f| !f.is_main) {
            let new_start = instructions.len();
            let ip_offset = new_start as isize - func.start_ip as isize;

            for &raw in &bytecode.instructions[func.start_ip..=func.end_ip] {
                let instr = Instruction(raw);
                let op = instr.opcode_byte();
                let payload = instr.payload();

                let patched = match op {
                    opcode::JUMP | opcode::JUMP_IF | opcode::JUMP_IF_NOT => {
                        let target = (payload as isize + ip_offset) as u32;
                        Instruction::new_raw(op, target).0
                    }
                    opcode::LOAD_CONST => {
                        let dref = bytecode.const_pool[payload as usize];
                        let ty = dref.decode_type();
                        let idx = if ty == value_type::STRING {
                            let s = dref.as_string_unchecked().get(&bytecode.memory_manager).to_string();
                            if let Some(&(existing_idx, _)) = const_strings.iter().find(|(_, existing)| existing == &s) {
                                existing_idx
                            } else {
                                let pos = consts.len() as u32;
                                consts.push(DinoRef::NONE);
                                const_strings.push((pos, s));
                                pos
                            }
                        } else if ty == value_type::BIGINT {
                            panic!(
                                "BigInt constant not supported in static builtin {}",
                                file.display()
                            );
                        } else if let Some(pos) = consts
                            .iter()
                            .enumerate()
                            .position(|(i, &x)| x.raw() == dref.raw() && !const_strings.iter().any(|(si, _)| *si == i as u32))
                        {
                            pos as u32
                        } else {
                            let pos = consts.len() as u32;
                            consts.push(dref);
                            pos
                        };
                        Instruction::new_raw(op, idx).0
                    }
                    opcode::GET_GLOBAL | opcode::SET_GLOBAL | opcode::DROP_GLOBAL => {
                        panic!("Builtin {} must not access globals", file.display());
                    }
                    _ => raw,
                };

                instructions.push(patched);
            }

            let new_end = instructions.len() - 1;
            functions.push(UserFunction {
                is_main: false,
                start_ip: new_start,
                end_ip: new_end,
                param_count: func.param_count,
                return_count: func.return_count,
                local_count: func.local_count,
            });
        }
    }

    let entry_ip = instructions.len() as u32;
    instructions[0] = Instruction::new_raw(opcode::JUMP, entry_ip).0;

    let mut out = String::new();
    out.push_str("const BYTECODE: dinocode_core::native::bytecode::BuiltinBytecode = dinocode_core::native::bytecode::BuiltinBytecode {\n");
    out.push_str("    instructions: &[\n");
    for instr in &instructions {
        let _ = writeln!(out, "        0x{:08X},", instr);
    }
    out.push_str("    ],\n");

    out.push_str("    consts: &[\n");
    for c in &consts {
        let _ = writeln!(out, "        dinocode_core::types::DinoRef::from_raw(0x{:016X}),", c.raw());
    }
    out.push_str("    ],\n");

    out.push_str("    const_strings: &[\n");
    for (idx, s) in &const_strings {
        let _ = writeln!(out, "        ({}, {:?}),", idx, s);
    }
    out.push_str("    ],\n");

    out.push_str("    functions: &[\n");
    for f in &functions {
        let _ = writeln!(
            out,
            "        dinocode_core::types::UserFunction {{ is_main: false, start_ip: {}, end_ip: {}, param_count: {}, return_count: {}, local_count: {} }},",
            f.start_ip, f.end_ip, f.param_count, f.return_count, f.local_count
        );
    }
    out.push_str("    ],\n");
    out.push_str("};\n");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(out_dir.join("builtins.rs"), out).expect("Failed to write OUT_DIR/builtins.rs");
}
