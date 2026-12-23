// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/interpreter/core/execution/utils/binary_ops/ops.rs
//  Desc:       Fast path for binary operations
//
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use dinocode_core::{
    builtins::{
        array,
        string::view::StringView,
    },
    errors::Result,
    memory::MemoryManager,
    types::{
        DinoRef,
        UserFunction,
        opcode,
        value_type,
    },
};

use super::{
    slow::binary_op_slow,
    utils::{
        concat_strings,
        int_mod,
        push_result,
    },
};

#[inline(always)]
pub fn binary_add(
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    let b = unsafe { memory.stack.peek_unchecked(0) };
    let a = unsafe { memory.stack.peek_unchecked(1) };
    let a_type = a.decode_type();
    let b_type = b.decode_type();

    let result = match (a_type, b_type) {
        (value_type::INT, value_type::INT) => DinoRef::int(a.as_int().wrapping_add(b.as_int())),
        (value_type::FLOAT, value_type::FLOAT) => DinoRef::float(a.as_float() + b.as_float()),
        (value_type::INT, value_type::FLOAT) => DinoRef::float(a.as_int() as f64 + b.as_float()),
        (value_type::FLOAT, value_type::INT) => DinoRef::float(a.as_float() + b.as_int() as f64),
        _ => return binary_op_slow(opcode::ADD, a, b, a_type, b_type, memory, functions, ip),
    };

    push_result(memory, result, ip)
}

#[inline(always)]
pub fn binary_sub(
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    let b = unsafe { memory.stack.peek_unchecked(0) };
    let a = unsafe { memory.stack.peek_unchecked(1) };
    let a_type = a.decode_type();
    let b_type = b.decode_type();

    let result = match (a_type, b_type) {
        (value_type::INT, value_type::INT) => DinoRef::int(a.as_int().wrapping_sub(b.as_int())),
        (value_type::FLOAT, value_type::FLOAT) => DinoRef::float(a.as_float() - b.as_float()),
        (value_type::INT, value_type::FLOAT) => DinoRef::float(a.as_int() as f64 - b.as_float()),
        (value_type::FLOAT, value_type::INT) => DinoRef::float(a.as_float() - b.as_int() as f64),
        _ => return binary_op_slow(opcode::SUB, a, b, a_type, b_type, memory, functions, ip),
    };

    push_result(memory, result, ip)
}

#[inline(always)]
pub fn binary_mul(
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    let b = unsafe { memory.stack.peek_unchecked(0) };
    let a = unsafe { memory.stack.peek_unchecked(1) };
    let a_type = a.decode_type();
    let b_type = b.decode_type();

    let result = match (a_type, b_type) {
        (value_type::INT, value_type::INT) => DinoRef::int(a.as_int().wrapping_mul(b.as_int())),
        (value_type::FLOAT, value_type::FLOAT) => DinoRef::float(a.as_float() * b.as_float()),
        (value_type::INT, value_type::FLOAT) => DinoRef::float(a.as_int() as f64 * b.as_float()),
        (value_type::FLOAT, value_type::INT) => DinoRef::float(a.as_float() * b.as_int() as f64),
        _ => return binary_op_slow(opcode::MUL, a, b, a_type, b_type, memory, functions, ip),
    };

    push_result(memory, result, ip)
}

#[inline(always)]
pub fn binary_eq(
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    let b = unsafe { memory.stack.peek_unchecked(0) };
    let a = unsafe { memory.stack.peek_unchecked(1) };
    let a_type = a.decode_type();
    let b_type = b.decode_type();

    let result = match (a_type, b_type) {
        (value_type::INT, value_type::INT)
        | (value_type::BOOL, value_type::BOOL)
        | (value_type::ARRAY, value_type::ARRAY)
        | (value_type::FUNCTION, value_type::FUNCTION) => {
            if a.raw() == b.raw() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::FLOAT, value_type::FLOAT) => {
            if a.as_float() == b.as_float() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::INT, value_type::FLOAT) => {
            if (a.as_int() as f64) == b.as_float() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::FLOAT, value_type::INT) => {
            if a.as_float() == (b.as_int() as f64) { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::STRING, value_type::STRING) => {
            if a.as_string_unchecked().eq(b.as_string_unchecked(), memory) {
                DinoRef::TRUE
            } else {
                DinoRef::FALSE
            }
        }
        (value_type::ENUM, value_type::ENUM) => {
            if a.raw() == b.raw() {
                DinoRef::TRUE
            } else if !a.as_enum_unchecked().eq(b.as_enum_unchecked()) {
                DinoRef::FALSE
            } else if !a.is_enum_indirect() {
                DinoRef::TRUE
            } else {
                return binary_op_slow(opcode::EQ, a, b, a_type, b_type, memory, functions, ip);
            }
        }
        (value_type::NONE, value_type::NONE) => DinoRef::TRUE,
        (value_type::NONE, _) | (_, value_type::NONE) => DinoRef::FALSE,
        _ => return binary_op_slow(opcode::EQ, a, b, a_type, b_type, memory, functions, ip),
    };

    push_result(memory, result, ip)
}

#[inline(always)]
pub fn binary_ne(
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    let b = unsafe { memory.stack.peek_unchecked(0) };
    let a = unsafe { memory.stack.peek_unchecked(1) };
    let a_type = a.decode_type();
    let b_type = b.decode_type();

    let result = match (a_type, b_type) {
        (value_type::INT, value_type::INT)
        | (value_type::BOOL, value_type::BOOL)
        | (value_type::ARRAY, value_type::ARRAY)
        | (value_type::FUNCTION, value_type::FUNCTION) => {
            if a.raw() != b.raw() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::FLOAT, value_type::FLOAT) => {
            if a.as_float() != b.as_float() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::INT, value_type::FLOAT) => {
            if (a.as_int() as f64) != b.as_float() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::FLOAT, value_type::INT) => {
            if a.as_float() != (b.as_int() as f64) { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::STRING, value_type::STRING) => {
            if !a.as_string_unchecked().eq(b.as_string_unchecked(), memory) {
                DinoRef::TRUE
            } else {
                DinoRef::FALSE
            }
        }
        (value_type::ENUM, value_type::ENUM) => {
            if a.raw() == b.raw() {
                DinoRef::FALSE
            } else if !a.as_enum_unchecked().eq(b.as_enum_unchecked()) {
                DinoRef::TRUE
            } else if !a.is_enum_indirect() {
                DinoRef::FALSE
            } else {
                return binary_op_slow(opcode::NE, a, b, a_type, b_type, memory, functions, ip);
            }
        }
        (value_type::NONE, value_type::NONE) => DinoRef::FALSE,
        (value_type::NONE, _) | (_, value_type::NONE) => DinoRef::TRUE,
        _ => return binary_op_slow(opcode::NE, a, b, a_type, b_type, memory, functions, ip),
    };

    push_result(memory, result, ip)
}

#[inline(always)]
pub fn binary_lt(
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    let b = unsafe { memory.stack.peek_unchecked(0) };
    let a = unsafe { memory.stack.peek_unchecked(1) };
    let a_type = a.decode_type();
    let b_type = b.decode_type();

    let result = match (a_type, b_type) {
        (value_type::INT, value_type::INT) => {
            if a.as_int() < b.as_int() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::FLOAT, value_type::FLOAT) => {
            if a.as_float() < b.as_float() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::INT, value_type::FLOAT) => {
            if (a.as_int() as f64) < b.as_float() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::FLOAT, value_type::INT) => {
            if a.as_float() < (b.as_int() as f64) { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::BOOL, value_type::BOOL) => {
            if a.as_bool() < b.as_bool() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::STRING, value_type::STRING) => {
            if a.as_string_unchecked().cmp(b.as_string_unchecked(), memory).is_lt() {
                DinoRef::TRUE
            } else {
                DinoRef::FALSE
            }
        }
        (value_type::NONE, value_type::NONE) => DinoRef::FALSE,
        _ => return binary_op_slow(opcode::LT, a, b, a_type, b_type, memory, functions, ip),
    };

    push_result(memory, result, ip)
}

#[inline(always)]
pub fn binary_le(
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    let b = unsafe { memory.stack.peek_unchecked(0) };
    let a = unsafe { memory.stack.peek_unchecked(1) };
    let a_type = a.decode_type();
    let b_type = b.decode_type();

    let result = match (a_type, b_type) {
        (value_type::INT, value_type::INT) => {
            if a.as_int() <= b.as_int() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::FLOAT, value_type::FLOAT) => {
            if a.as_float() <= b.as_float() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::INT, value_type::FLOAT) => {
            if (a.as_int() as f64) <= b.as_float() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::FLOAT, value_type::INT) => {
            if a.as_float() <= (b.as_int() as f64) { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::BOOL, value_type::BOOL) => {
            if a.as_bool() <= b.as_bool() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::STRING, value_type::STRING) => {
            let cmp = a.as_string_unchecked().cmp(b.as_string_unchecked(), memory);
            if cmp.is_lt() || cmp.is_eq() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::NONE, value_type::NONE) => DinoRef::TRUE,
        _ => return binary_op_slow(opcode::LE, a, b, a_type, b_type, memory, functions, ip),
    };

    push_result(memory, result, ip)
}

#[inline(always)]
pub fn binary_gt(
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    let b = unsafe { memory.stack.peek_unchecked(0) };
    let a = unsafe { memory.stack.peek_unchecked(1) };
    let a_type = a.decode_type();
    let b_type = b.decode_type();

    let result = match (a_type, b_type) {
        (value_type::INT, value_type::INT) => {
            if a.as_int() > b.as_int() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::FLOAT, value_type::FLOAT) => {
            if a.as_float() > b.as_float() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::INT, value_type::FLOAT) => {
            if (a.as_int() as f64) > b.as_float() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::FLOAT, value_type::INT) => {
            if a.as_float() > (b.as_int() as f64) { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::BOOL, value_type::BOOL) => {
            if a.as_bool() > b.as_bool() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::STRING, value_type::STRING) => {
            if a.as_string_unchecked().cmp(b.as_string_unchecked(), memory).is_gt() {
                DinoRef::TRUE
            } else {
                DinoRef::FALSE
            }
        }
        (value_type::NONE, value_type::NONE) => DinoRef::FALSE,
        _ => return binary_op_slow(opcode::GT, a, b, a_type, b_type, memory, functions, ip),
    };

    push_result(memory, result, ip)
}

#[inline(always)]
pub fn binary_ge(
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    let b = unsafe { memory.stack.peek_unchecked(0) };
    let a = unsafe { memory.stack.peek_unchecked(1) };
    let a_type = a.decode_type();
    let b_type = b.decode_type();

    let result = match (a_type, b_type) {
        (value_type::INT, value_type::INT) => {
            if a.as_int() >= b.as_int() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::FLOAT, value_type::FLOAT) => {
            if a.as_float() >= b.as_float() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::INT, value_type::FLOAT) => {
            if (a.as_int() as f64) >= b.as_float() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::FLOAT, value_type::INT) => {
            if a.as_float() >= (b.as_int() as f64) { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::BOOL, value_type::BOOL) => {
            if a.as_bool() >= b.as_bool() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::STRING, value_type::STRING) => {
            let cmp = a.as_string_unchecked().cmp(b.as_string_unchecked(), memory);
            if cmp.is_gt() || cmp.is_eq() { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::NONE, value_type::NONE) => DinoRef::TRUE,
        _ => return binary_op_slow(opcode::GE, a, b, a_type, b_type, memory, functions, ip),
    };

    push_result(memory, result, ip)
}

#[inline(always)]
pub fn binary_op(
    op: u8,
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    let b = unsafe { memory.stack.peek_unchecked(0) };
    let a = unsafe { memory.stack.peek_unchecked(1) };
    let a_type = a.decode_type();
    let b_type = b.decode_type();

    let result = match (a_type, b_type, op) {
        // INT
        (value_type::INT, value_type::INT, opcode::DIV) => {
            DinoRef::float(a.as_int() as f64 / b.as_int() as f64)
        }
        (value_type::INT, value_type::INT, opcode::MOD) => {
            int_mod(a.as_int(), b.as_int())?
        }
        (value_type::INT, value_type::INT, opcode::FLOOR_DIV) => {
            DinoRef::float((a.as_int() as f64 / b.as_int() as f64).floor())
        }
        (value_type::INT, value_type::INT, opcode::POW) => {
            DinoRef::float((a.as_int() as f64).powf(b.as_int() as f64))
        }
        (value_type::INT, value_type::INT, opcode::BIT_AND) => {
            DinoRef::int(a.as_int() & b.as_int())
        }
        (value_type::INT, value_type::INT, opcode::BIT_OR) => {
            DinoRef::int(a.as_int() | b.as_int())
        }
        (value_type::INT, value_type::INT, opcode::BIT_XOR) => {
            DinoRef::int(a.as_int() ^ b.as_int())
        }

        // FLOAT
        (value_type::FLOAT, value_type::FLOAT, opcode::DIV) => {
            DinoRef::float(a.as_float() / b.as_float())
        }
        (value_type::FLOAT, value_type::FLOAT, opcode::FLOOR_DIV) => {
            DinoRef::float((a.as_float() / b.as_float()).floor())
        }
        (value_type::FLOAT, value_type::FLOAT, opcode::MOD) => {
            DinoRef::float(a.as_float() % b.as_float())
        }
        (value_type::FLOAT, value_type::FLOAT, opcode::POW) => {
            DinoRef::float(a.as_float().powf(b.as_float()))
        }

        // INT and FLOAT
        (value_type::INT, value_type::FLOAT, opcode::DIV) => {
            DinoRef::float(a.as_int() as f64 / b.as_float())
        }
        (value_type::FLOAT, value_type::INT, opcode::DIV) => {
            DinoRef::float(a.as_float() / b.as_int() as f64)
        }
        (value_type::INT, value_type::FLOAT, opcode::FLOOR_DIV) => {
            DinoRef::float((a.as_int() as f64 / b.as_float()).floor())
        }
        (value_type::FLOAT, value_type::INT, opcode::FLOOR_DIV) => {
            DinoRef::float((a.as_float() / b.as_int() as f64).floor())
        }
        (value_type::INT, value_type::FLOAT, opcode::MOD) => {
            DinoRef::float(a.as_int() as f64 % b.as_float())
        }
        (value_type::FLOAT, value_type::INT, opcode::MOD) => {
            DinoRef::float(a.as_float() % b.as_int() as f64)
        }
        (value_type::INT, value_type::FLOAT, opcode::POW) => {
            DinoRef::float((a.as_int() as f64).powf(b.as_float()))
        }
        (value_type::FLOAT, value_type::INT, opcode::POW) => {
            DinoRef::float(a.as_float().powf(b.as_int() as f64))
        }

        // STRING
        (value_type::STRING, value_type::STRING, opcode::DOT) => {
            let result = {
                let a_str = a.as_string_unchecked().get(memory);
                let b_str = b.as_string_unchecked().get(memory);
                concat_strings(a_str, b_str)
            };
            StringView::new(&result, memory).as_ref()
        }
        (value_type::STRING, value_type::STRING, opcode::IN) => {
            let a_str = a.as_string_unchecked().get(memory);
            let b_str = b.as_string_unchecked().get(memory);
            if a_str.contains(b_str) { DinoRef::TRUE } else { DinoRef::FALSE }
        }

        // ARRAY
        (value_type::ARRAY, _, opcode::IN) => {
            match a.as_array_unchecked().try_contains(b, memory) {
                Ok(true) => DinoRef::TRUE,
                Ok(false) => DinoRef::FALSE,
                Err(idx) => return array::fallback::contains(idx, memory, functions, ip),
            }
        }

        _ => return binary_op_slow(op, a, b, a_type, b_type, memory, functions, ip),
    };

    push_result(memory, result, ip)
}
