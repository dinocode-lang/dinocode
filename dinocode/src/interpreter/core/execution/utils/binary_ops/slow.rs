// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/interpreter/core/execution/utils/binary_ops/slow.rs
//  Desc:       Slow path for binary operations
//
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use dinocode_core::{
    builtins::{
        bigint::view::BigIntView,
        string::view::StringView,
    },
    errors::{
        Result,
        RuntimeError,
    },
    memory::MemoryManager,
    types::{
        DinoRef,
        UserFunction,
        opcode,
        value_type,
    },
};

use super::{
    arithmetic,
    comparisons,
    magic::dispatch_magic,
    utils::{
        concat_strings,
        push_result,
        unsupported_op,
    },
};

#[inline(never)]
pub(super) fn binary_op_slow(
    op: u8,
    a: DinoRef,
    b: DinoRef,
    a_type: u16,
    b_type: u16,
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    let result = match (a_type, b_type, op) {
        // NONE
        (value_type::NONE, _, opcode::GT | opcode::LT | opcode::GE | opcode::LE)
        | (_, value_type::NONE, opcode::GT | opcode::LT | opcode::GE | opcode::LE) => {
            DinoRef::FALSE
        }

        // BIGINT
        (value_type::BIGINT, value_type::BIGINT, opcode::ADD) => {
            let a_bigint = a.as_bigint_unchecked().get(memory);
            let b_bigint = b.as_bigint_unchecked().get(memory);
            let result = &a_bigint + &b_bigint;
            BigIntView::new(&result, memory).as_ref()
        }
        (value_type::BIGINT, value_type::BIGINT, opcode::SUB) => {
            let a_bigint = a.as_bigint_unchecked().get(memory);
            let b_bigint = b.as_bigint_unchecked().get(memory);
            let result = &a_bigint - &b_bigint;
            BigIntView::new(&result, memory).as_ref()
        }
        (value_type::BIGINT, value_type::BIGINT, opcode::MUL) => {
            let a_bigint = a.as_bigint_unchecked().get(memory);
            let b_bigint = b.as_bigint_unchecked().get(memory);
            let result = &a_bigint * &b_bigint;
            BigIntView::new(&result, memory).as_ref()
        }
        (value_type::BIGINT, value_type::BIGINT, opcode::DIV | opcode::FLOOR_DIV) => {
            let b_bigint = b.as_bigint_unchecked().get(memory);
            if b_bigint.is_zero() {
                return Err(RuntimeError::DivisionByZero);
            }
            let a_bigint = a.as_bigint_unchecked().get(memory);
            let result = &a_bigint / &b_bigint;
            BigIntView::new(&result, memory).as_ref()
        }
        (value_type::BIGINT, value_type::BIGINT, opcode::MOD) => {
            let b_bigint = b.as_bigint_unchecked().get(memory);
            if b_bigint.is_zero() {
                return Err(RuntimeError::DivisionByZero);
            }
            let a_bigint = a.as_bigint_unchecked().get(memory);
            let result = &a_bigint % &b_bigint;
            BigIntView::new(&result, memory).as_ref()
        }
        (value_type::BIGINT, value_type::BIGINT, opcode::POW) => {
            let a_bigint = a.as_bigint_unchecked().get(memory);
            let b_bigint = b.as_bigint_unchecked().get(memory);
            let result = a_bigint.pow(&b_bigint);
            BigIntView::new(&result, memory).as_ref()
        }
        (value_type::BIGINT, value_type::BIGINT, opcode::EQ) => {
            if a.raw() == b.raw() {
                DinoRef::TRUE
            } else {
                let a_bigint = a.as_bigint_unchecked().get(memory);
                let b_bigint = b.as_bigint_unchecked().get(memory);
                if a_bigint == b_bigint { DinoRef::TRUE } else { DinoRef::FALSE }
            }
        }
        (value_type::BIGINT, value_type::BIGINT, opcode::NE) => {
            if a.raw() == b.raw() {
                DinoRef::FALSE
            } else {
                let a_bigint = a.as_bigint_unchecked().get(memory);
                let b_bigint = b.as_bigint_unchecked().get(memory);
                if a_bigint != b_bigint { DinoRef::TRUE } else { DinoRef::FALSE }
            }
        }
        (value_type::BIGINT, value_type::BIGINT, opcode::GT) => {
            let a_bigint = a.as_bigint_unchecked().get(memory);
            let b_bigint = b.as_bigint_unchecked().get(memory);
            if a_bigint > b_bigint { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::BIGINT, value_type::BIGINT, opcode::LT) => {
            let a_bigint = a.as_bigint_unchecked().get(memory);
            let b_bigint = b.as_bigint_unchecked().get(memory);
            if a_bigint < b_bigint { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::BIGINT, value_type::BIGINT, opcode::GE) => {
            let a_bigint = a.as_bigint_unchecked().get(memory);
            let b_bigint = b.as_bigint_unchecked().get(memory);
            if a_bigint >= b_bigint { DinoRef::TRUE } else { DinoRef::FALSE }
        }
        (value_type::BIGINT, value_type::BIGINT, opcode::LE) => {
            let a_bigint = a.as_bigint_unchecked().get(memory);
            let b_bigint = b.as_bigint_unchecked().get(memory);
            if a_bigint <= b_bigint { DinoRef::TRUE } else { DinoRef::FALSE }
        }

        // STRING
        (value_type::STRING, _, opcode::DOT) => {
            let b_str = b.try_as_string(memory)?;
            let result = {
                let a_str = a.as_string_unchecked().get(memory);
                concat_strings(a_str, &b_str)
            };
            StringView::new(&result, memory).as_ref()
        }
        (_, value_type::STRING, opcode::DOT) => {
            let a_str = a.try_as_string(memory)?;
            let result = {
                let b_str = b.as_string_unchecked().get(memory);
                concat_strings(&a_str, b_str)
            };
            StringView::new(&result, memory).as_ref()
        }
        (_, _, opcode::DOT) => {
            let a_str = a.try_as_string(memory)?;
            let b_str = b.try_as_string(memory)?;
            let result = concat_strings(&a_str, &b_str);
            StringView::new(&result, memory).as_ref()
        }
        (value_type::STRING, _, opcode::IN) => {
            let string = a.as_string_unchecked();
            let substr = b.try_as_string(memory)?;
            if string.contains(&substr, memory) { DinoRef::TRUE } else { DinoRef::FALSE }
        }

        // ENUM and OBJECT
        (value_type::ENUM | value_type::OBJECT, _, _)
        | (_, value_type::ENUM | value_type::OBJECT, _) => {
            return dispatch_magic(op, a, b, a_type, b_type, memory, functions, ip);
        }

        // Dynamic comparisons
        (_, _, opcode::EQ) => {
            if comparisons::dyn_equal(a, b, a_type, b_type, memory)? {
                DinoRef::TRUE
            } else {
                DinoRef::FALSE
            }
        }
        (_, _, opcode::NE) => {
            if !comparisons::dyn_equal(a, b, a_type, b_type, memory)? {
                DinoRef::TRUE
            } else {
                DinoRef::FALSE
            }
        }
        (_, _, opcode::GT) => {
            if comparisons::dyn_greater(a, b, a_type, b_type, memory)? {
                DinoRef::TRUE
            } else {
                DinoRef::FALSE
            }
        }
        (_, _, opcode::LT) => {
            if comparisons::dyn_less(a, b, a_type, b_type, memory)? {
                DinoRef::TRUE
            } else {
                DinoRef::FALSE
            }
        }
        (_, _, opcode::GE) => {
            if comparisons::dyn_greater_eq(a, b, a_type, b_type, memory)? {
                DinoRef::TRUE
            } else {
                DinoRef::FALSE
            }
        }
        (_, _, opcode::LE) => {
            if comparisons::dyn_less_eq(a, b, a_type, b_type, memory)? {
                DinoRef::TRUE
            } else {
                DinoRef::FALSE
            }
        }

        // Dynamic arithmetic operations
        (_, _, opcode::ADD) => arithmetic::dyn_add(a, b, a_type, b_type, memory)?,
        (_, _, opcode::SUB) => arithmetic::dyn_sub(a, b, a_type, b_type, memory)?,
        (_, _, opcode::MUL) => arithmetic::dyn_mul(a, b, a_type, b_type, memory)?,
        (_, _, opcode::DIV) => arithmetic::dyn_div(a, b, a_type, b_type, memory)?,
        (_, _, opcode::MOD) => arithmetic::dyn_mod(a, b, a_type, b_type, memory)?,
        (_, _, opcode::FLOOR_DIV) => arithmetic::dyn_floor_div(a, b, a_type, b_type, memory)?,
        (_, _, opcode::POW) => arithmetic::dyn_pow(a, b, a_type, b_type, memory)?,

        _ => return Err(unsupported_op(op, a, b)),
    };

    push_result(memory, result, ip)
}
