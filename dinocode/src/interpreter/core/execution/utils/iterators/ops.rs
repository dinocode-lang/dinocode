// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/interpreter/core/execution/utils/iterators/ops.rs
//  Desc:       Iterator operations
//
//  Author:     Ismael Quiroz
//  Copyright:  (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use dinocode_core::{
    types::{DinoRef, value_type, opcode},
    errors::{Result, RuntimeError},
    builtins::{
        string::view::StringView,
        range::prototype::Range,
    },
    memory::{
        MemoryManager,
        types::object_types,
    },
};
use super::utils::{iter_exhausted, push_iter_step};

#[inline(always)]
pub fn for_init(memory: &mut MemoryManager, var_idx: u32, with_kv: bool) -> Result<u8> {
    let iterable = unsafe { memory.stack.peek_unchecked(0) };
    let extra = if with_kv { DinoRef::TRUE } else { DinoRef::FALSE };
    
    let (target, index, count, step, extra, next_opcode) = match iterable.decode_type() {
        value_type::ARRAY => {
            let len = iterable.as_array_unchecked().len(memory);
            (
                iterable,
                DinoRef::ZERO,
                DinoRef::int(len as i64),
                DinoRef::ONE,
                extra,
                opcode::FOR_ITER_ARRAY,
            )
        },
        value_type::STRING => {
            let len = iterable.as_string_unchecked().len(memory);
            (
                iterable,
                DinoRef::ZERO,
                DinoRef::int(len as i64),
                DinoRef::ONE,
                extra,
                opcode::FOR_ITER_STRING,
            )
        },
        value_type::ENUM => {
            let len = iterable.as_enum_unchecked().fields(memory).len();
            (
                iterable,
                DinoRef::ZERO,
                DinoRef::int(len as i64),
                DinoRef::ONE,
                extra,
                opcode::FOR_ITER_ENUM,
            )
        },
        value_type::OBJECT => {
            let object = iterable.as_object_unchecked();
            if object.has_type(object_types::RANGE, memory) {
                let index = object.get(Range::START(), memory)?;
                let count = object.get(Range::STOP(), memory)?;
                let step = object.get(Range::STEP_VAL(), memory)?;
                let range_extra = if with_kv { DinoRef::ZERO } else { DinoRef::NONE };
                (
                    DinoRef::NONE,
                    index,
                    count,
                    step,
                    range_extra,
                    opcode::FOR_ITER_RANGE,
                )
            } else {
                let cap = object.capacity(memory);
                (
                    iterable,
                    DinoRef::ZERO,
                    DinoRef::int(cap as i64),
                    DinoRef::ONE,
                    extra,
                    opcode::FOR_ITER_OBJECT,
                )
            }
        },
        _ => {
            return Err(RuntimeError::NotIterable(Some(iterable.type_name())));
        }
    };
    
    unsafe {
        memory.stack.set_local_unchecked(var_idx, target);
        memory.stack.set_local_unchecked(var_idx + 1, index);
        memory.stack.set_local_unchecked(var_idx + 2, count);
        memory.stack.set_local_unchecked(var_idx + 3, step);
        memory.stack.set_local_unchecked(var_idx + 4, extra);
        memory.stack.pop_unchecked(); 
    }
    
    Ok(next_opcode)
}

#[inline(always)]
pub fn for_iter_array(memory: &mut MemoryManager, var_idx: u32) -> Result<bool> {
    iter_step_bounds!(memory, var_idx, |target, idx_val| {
        let elem = target.as_array_unchecked().get(idx_val as u32, memory)?;
        push_iter_step(memory, var_idx, idx_val.wrapping_add(1), elem, DinoRef::int(idx_val))
    })
}

#[inline(always)]
pub fn for_iter_enum(memory: &mut MemoryManager, var_idx: u32) -> Result<bool> {
    iter_step_bounds!(memory, var_idx, |target, idx_val| {
        let elem = target.as_enum_unchecked().fields(memory)[idx_val as usize];
        push_iter_step(memory, var_idx, idx_val.wrapping_add(1), elem, DinoRef::int(idx_val))
    })
}

#[inline(always)]
pub fn for_iter_range(memory: &mut MemoryManager, var_idx: u32) -> Result<bool> {
    let idx_val = unsafe { memory.stack.get_local_unchecked(var_idx + 1) }.as_int();
    let cnt_val = unsafe { memory.stack.get_local_unchecked(var_idx + 2) }.as_int();
    let stp_val = unsafe { memory.stack.get_local_unchecked(var_idx + 3) }.as_int();
    let exhausted = if stp_val > 0 { idx_val >= cnt_val } else { idx_val <= cnt_val };

    if exhausted {
        return iter_exhausted(memory);
    }

    let extra = unsafe { memory.stack.get_local_unchecked(var_idx + 4) };
    unsafe { memory.stack.set_local_unchecked(var_idx + 1, DinoRef::int(idx_val.wrapping_add(stp_val))); }
    memory.stack.push(DinoRef::int(idx_val));
    if extra != DinoRef::NONE {
        let k_val = extra.as_int();
        unsafe { memory.stack.set_local_unchecked(var_idx + 4, DinoRef::int(k_val.wrapping_add(1))); }
        memory.stack.push(DinoRef::int(k_val));
    }
    Ok(true)
}

#[inline(always)]
pub fn for_iter_string(memory: &mut MemoryManager, var_idx: u32) -> Result<bool> {
    iter_step_bounds!(memory, var_idx, |target, idx_val| {
        if let Some(ch) = target.as_string_unchecked().char_at(idx_val, memory) {
            let char_str = ch.to_string();
            let str_ref = StringView::new(&char_str, memory).as_ref();
            push_iter_step(memory, var_idx, idx_val.wrapping_add(1), str_ref, DinoRef::int(idx_val))
        } else {
            iter_exhausted(memory)
        }
    })
}

#[inline(always)]
pub fn for_iter_object(memory: &mut MemoryManager, var_idx: u32) -> Result<bool> {
    let mut idx_val = unsafe { memory.stack.get_local_unchecked(var_idx + 1) }.as_int();
    let cnt_val = unsafe { memory.stack.get_local_unchecked(var_idx + 2) }.as_int();
    let target = unsafe { memory.stack.get_local_unchecked(var_idx) };
    let object = target.as_object_unchecked();

    while idx_val < cnt_val {
        if let Some((key, val)) = object.entry_at(idx_val as u32, memory) {
            return push_iter_step(memory, var_idx, idx_val.wrapping_add(1), val, key);
        }
        idx_val += 1;
    }

    unsafe { memory.stack.set_local_unchecked(var_idx + 1, DinoRef::int(idx_val)); }
    iter_exhausted(memory)
}

