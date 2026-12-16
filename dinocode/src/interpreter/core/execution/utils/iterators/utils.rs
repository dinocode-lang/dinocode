// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/interpreter/core/execution/utils/iterators/utils.rs
//  Desc:       Utils for iterators
//
//  Author:     Ismael Quiroz
//  Copyright:  (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use dinocode_core::{
    types::DinoRef,
    errors::Result,
    memory::MemoryManager,
};

#[inline(always)]
pub(super) fn iter_exhausted(memory: &mut MemoryManager) -> Result<bool> {
    memory.stack.push(DinoRef::FALSE);
    Ok(false)
}

#[inline(always)]
pub(super) fn push_iter_step(
    memory: &mut MemoryManager,
    var_idx: u32,
    next_idx: i64,
    val: DinoRef,
    key: DinoRef,
) -> Result<bool> {
    let extra = unsafe { memory.stack.get_local_unchecked(var_idx + 4) };
    unsafe { memory.stack.set_local_unchecked(var_idx + 1, DinoRef::int(next_idx)); }
    memory.stack.push(val);
    if extra == DinoRef::TRUE {
        memory.stack.push(key);
    }
    Ok(true)
}

macro_rules! iter_step_bounds {
    ($memory:expr, $var_idx:expr, |$target:ident, $idx:ident| $body:block) => {{
        let $idx = unsafe { $memory.stack.get_local_unchecked($var_idx + 1) }.as_int();
        let cnt_val = unsafe { $memory.stack.get_local_unchecked($var_idx + 2) }.as_int();

        if $idx >= cnt_val {
            return iter_exhausted($memory);
        }

        let $target = unsafe { $memory.stack.get_local_unchecked($var_idx) };
        $body
    }};
}

