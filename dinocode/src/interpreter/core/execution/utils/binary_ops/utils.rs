// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/interpreter/core/execution/utils/binary_ops/utils.rs
//  Desc:       Utils for binary operations
//
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use dinocode_core::{
    errors::{
        Result,
        RuntimeError,
    },
    memory::MemoryManager,
    types::DinoRef,
    utils::opcode::opcode_symbol,
};

#[inline(always)]
pub(super) fn push_result(memory: &mut MemoryManager, val: DinoRef, ip: usize) -> Result<usize> {
    unsafe {
        let slot = memory.stack.depth() - 2;
        memory.stack.set_unchecked(slot, val);
        memory.stack.pop_unchecked();
    }
    Ok(ip)
}

#[cold]
#[inline(never)]
pub(super) fn unsupported_op(op: u8, a: DinoRef, b: DinoRef) -> RuntimeError {
    RuntimeError::InvalidBinaryOperation {
        left: a.type_name(),
        op: opcode_symbol(op),
        right: b.type_name(),
    }
}

#[inline(always)]
pub(super) fn int_mod(a: i64, b: i64) -> Result<DinoRef> {
    if b == 0 {
        return Err(RuntimeError::DivisionByZero);
    }
    Ok(DinoRef::int(a % b))
}

#[inline(always)]
pub(super) fn concat_strings(a_str: &str, b_str: &str) -> String {
    let mut result = String::with_capacity(a_str.len() + b_str.len());
    result.push_str(a_str);
    result.push_str(b_str);
    result
}
