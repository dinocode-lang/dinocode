// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/builtins/array/fallback.rs
//  Desc:       Bytecode fallbacks for array operations
//
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use crate::{
    errors::Result,
    memory::MemoryManager,
    native::bytecode::resolve_fn_id,
    runtime::context::Runtime,
    types::{
        DinoRef,
        UserFunction,
    },
};

pub const CONTAINS: DinoRef = DinoRef::function(resolve_fn_id("shared/dino/seq_contains_from"));

#[inline(never)]
pub fn contains(
    idx: usize,
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    let depth = memory.stack.depth() - 2;
    memory.stack.push(DinoRef::int(idx as i64));
    let mut ip = ip;
    let mut runtime = Runtime::new(memory, functions, &mut ip);
    CONTAINS.as_function_unchecked().invoke(depth, 3, 0, &mut runtime)?;
    Ok(ip)
}

