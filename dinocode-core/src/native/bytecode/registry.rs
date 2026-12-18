// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/native/bytecode/registry.rs
//  Desc:       Builtin bytecode registry and key resolution
//
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use std::sync::OnceLock;
use super::types::BuiltinBytecode;

include!(concat!(env!("OUT_DIR"), "/builtin_keys.rs"));

static BYTECODE: OnceLock<&'static BuiltinBytecode> = OnceLock::new();

#[inline(always)]
const fn str_eq(a: &str, b: &str) -> bool {
    let (ab, bb) = (a.as_bytes(), b.as_bytes());
    if ab.len() != bb.len() {
        return false;
    }
    let mut i = 0;
    while i < ab.len() {
        if ab[i] != bb[i] {
            return false;
        }
        i += 1;
    }
    true
}

pub const fn resolve_fn_id(key: &str) -> u32 {
    let mut i = 0;
    while i < KEYS.len() {
        if str_eq(KEYS[i], key) {
            return i as u32;
        }
        i += 1;
    }
    panic!("Unknown builtin dino_body key");
}

#[inline]
pub fn set_bytecode(bytecode: &'static BuiltinBytecode) {
    let _ = BYTECODE.set(bytecode);
}

#[inline(always)]
pub fn get_bytecode() -> Option<&'static BuiltinBytecode> {
    BYTECODE.get().copied()
}

#[inline(always)]
pub const fn fn_count() -> usize {
    KEYS.len()
}
