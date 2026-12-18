// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/native/bytecode/types.rs
//  Desc:       Static precompiled builtin bytecode
//
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use crate::types::{DinoRef, UserFunction};

#[derive(Debug, Clone, Copy)]
pub struct BuiltinBytecode {
    pub instructions: &'static [u32],
    pub consts: &'static [DinoRef],
    pub const_strings: &'static [(u32, &'static str)],
    pub functions: &'static [UserFunction],
}

