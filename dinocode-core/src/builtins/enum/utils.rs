// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/builtins/enum/utils.rs
//  Desc:       Utils for enum prototype
//
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use crate::{
    memory::MemoryManager,
    types::DinoRef,
    utils::fast_ops,
};

#[inline(always)]
pub(super) fn enum_eq(this: DinoRef, other: DinoRef, memory: &MemoryManager) -> Option<bool> {
    if this.raw() == other.raw() {
        return Some(true);
    }
    if !this.is_enum() || !other.is_enum() {
        return Some(false);
    }
    if !this.as_enum_unchecked().eq(other.as_enum_unchecked()) {
        return Some(false);
    }
    if !this.is_enum_indirect() {
        return Some(true);
    }

    let a_fields = memory.enums.slice(this.enum_slot());
    let b_fields = memory.enums.slice(other.enum_slot());
    if a_fields.len() != b_fields.len() {
        return Some(false);
    }

    for (&a_f, &b_f) in a_fields.iter().zip(b_fields.iter()) {
        match fast_ops::eq(a_f, b_f, memory) {
            Some(true) => {}
            Some(false) => return Some(false),
            None => return None,
        }
    }

    Some(true)
}
