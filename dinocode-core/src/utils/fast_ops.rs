// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/utils/fast_ops.rs
//  Desc:       Shared fast-path operations
//
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use crate::{
    memory::MemoryManager,
    types::{
        DinoRef,
        value_type,
    },
};

#[inline(always)]
pub fn eq(a: DinoRef, b: DinoRef, memory: &MemoryManager) -> Option<bool> {
    match (a.decode_type(), b.decode_type()) {
        (value_type::INT, value_type::INT)
        | (value_type::BOOL, value_type::BOOL)
        | (value_type::ARRAY, value_type::ARRAY)
        | (value_type::FUNCTION, value_type::FUNCTION) => Some(a.raw() == b.raw()),
        (value_type::FLOAT, value_type::FLOAT) => Some(a.as_float() == b.as_float()),
        (value_type::STRING, value_type::STRING) => {
            Some(a.as_string_unchecked().eq(b.as_string_unchecked(), memory))
        }
        (value_type::NONE, value_type::NONE) => Some(true),
        (value_type::NONE, _) | (_, value_type::NONE) => Some(false),
        _ => None,
    }
}

