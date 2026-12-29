// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/interpreter/core/execution/utils/binary_ops/magic.rs
//  Desc:       Magic method dispatch for objects and enums
//
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use dinocode_core::{
    builtins::r#enum::view::EnumView,
    errors::Result,
    memory::MemoryManager,
    runtime::context::Runtime,
    types::{
        DinoRef,
        Symbol,
        UserFunction,
        opcode,
        value_type,
    },
};

use super::utils::{
    push_result,
    unsupported_op,
};

#[inline(always)]
fn invoke_magic<const IS_ENUM: bool, const SWAP: bool>(
    target: DinoRef,
    a: DinoRef,
    b: DinoRef,
    symbol: DinoRef,
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<Option<usize>> {
    let object = if IS_ENUM {
        EnumView::proto(target, memory).as_object_unchecked()
    } else {
        target.as_object_unchecked()
    };

    if let Ok(magic_method) = object.get(symbol, memory) {
        let depth = memory.stack.depth() - 2;
        if SWAP {
            unsafe {
                memory.stack.set_unchecked(depth, b);
                memory.stack.set_unchecked(depth + 1, a);
            }
        }
        let mut ip = ip;
        let mut runtime = Runtime::new(memory, functions, &mut ip);
        let func = magic_method.as_function_unchecked();
        func.invoke(depth, 2, 0, &mut runtime)?;
        return Ok(Some(ip));
    }

    Ok(None)
}

#[inline(always)]
fn try_pair<const A_ENUM: bool, const B_ENUM: bool>(
    op: u8,
    a: DinoRef,
    b: DinoRef,
    fwd: DinoRef,
    swap: DinoRef,
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    if let Some(new_ip) = invoke_magic::<A_ENUM, false>(a, a, b, fwd, memory, functions, ip)? {
        return Ok(new_ip);
    }
    if let Some(new_ip) = invoke_magic::<B_ENUM, true>(b, a, b, swap, memory, functions, ip)? {
        return Ok(new_ip);
    }
    Err(unsupported_op(op, a, b))
}

#[inline(always)]
fn try_left<const A_ENUM: bool>(
    op: u8,
    a: DinoRef,
    b: DinoRef,
    fwd: DinoRef,
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    if let Some(new_ip) = invoke_magic::<A_ENUM, false>(a, a, b, fwd, memory, functions, ip)? {
        return Ok(new_ip);
    }
    Err(unsupported_op(op, a, b))
}

#[inline(always)]
fn try_right<const B_ENUM: bool>(
    op: u8,
    a: DinoRef,
    b: DinoRef,
    swap: DinoRef,
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    if let Some(new_ip) = invoke_magic::<B_ENUM, true>(b, a, b, swap, memory, functions, ip)? {
        return Ok(new_ip);
    }
    Err(unsupported_op(op, a, b))
}

#[inline(always)]
pub(super) fn dispatch_magic(
    op: u8,
    a: DinoRef,
    b: DinoRef,
    a_type: u16,
    b_type: u16,
    memory: &mut MemoryManager,
    functions: &Vec<UserFunction>,
    ip: usize,
) -> Result<usize> {
    match (a_type, b_type, op) {
        // ENUM and ENUM
        (value_type::ENUM, value_type::ENUM, opcode::ADD) => try_pair::<true, true>(op, a, b, Symbol::ADD, Symbol::RADD, memory, functions, ip),
        (value_type::ENUM, value_type::ENUM, opcode::SUB) => try_pair::<true, true>(op, a, b, Symbol::SUB, Symbol::RSUB, memory, functions, ip),
        (value_type::ENUM, value_type::ENUM, opcode::MUL) => try_pair::<true, true>(op, a, b, Symbol::MUL, Symbol::RMUL, memory, functions, ip),
        (value_type::ENUM, value_type::ENUM, opcode::DIV) => try_pair::<true, true>(op, a, b, Symbol::DIV, Symbol::RDIV, memory, functions, ip),
        (value_type::ENUM, value_type::ENUM, opcode::MOD) => try_pair::<true, true>(op, a, b, Symbol::MOD, Symbol::RMOD, memory, functions, ip),
        (value_type::ENUM, value_type::ENUM, opcode::POW) => try_pair::<true, true>(op, a, b, Symbol::POW, Symbol::RPOW, memory, functions, ip),
        (value_type::ENUM, value_type::ENUM, opcode::LT) => try_pair::<true, true>(op, a, b, Symbol::LT, Symbol::GT, memory, functions, ip),
        (value_type::ENUM, value_type::ENUM, opcode::LE) => try_pair::<true, true>(op, a, b, Symbol::LE, Symbol::GE, memory, functions, ip),
        (value_type::ENUM, value_type::ENUM, opcode::GT) => try_pair::<true, true>(op, a, b, Symbol::GT, Symbol::LT, memory, functions, ip),
        (value_type::ENUM, value_type::ENUM, opcode::GE) => try_pair::<true, true>(op, a, b, Symbol::GE, Symbol::LE, memory, functions, ip),
        (value_type::ENUM, value_type::ENUM, opcode::EQ) => {
            if let Some(new_ip) = invoke_magic::<true, false>(a, a, b, Symbol::EQ, memory, functions, ip)? {
                return Ok(new_ip);
            }
            if let Some(new_ip) = invoke_magic::<true, true>(b, a, b, Symbol::EQ, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::FALSE, ip)
        }
        (value_type::ENUM, value_type::ENUM, opcode::NE) => {
            if let Some(new_ip) = invoke_magic::<true, false>(a, a, b, Symbol::NE, memory, functions, ip)? {
                return Ok(new_ip);
            }
            if let Some(new_ip) = invoke_magic::<true, true>(b, a, b, Symbol::NE, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::TRUE, ip)
        }

        // OBJECT and OBJECT
        (value_type::OBJECT, value_type::OBJECT, opcode::ADD) => try_pair::<false, false>(op, a, b, Symbol::ADD, Symbol::RADD, memory, functions, ip),
        (value_type::OBJECT, value_type::OBJECT, opcode::SUB) => try_pair::<false, false>(op, a, b, Symbol::SUB, Symbol::RSUB, memory, functions, ip),
        (value_type::OBJECT, value_type::OBJECT, opcode::MUL) => try_pair::<false, false>(op, a, b, Symbol::MUL, Symbol::RMUL, memory, functions, ip),
        (value_type::OBJECT, value_type::OBJECT, opcode::DIV) => try_pair::<false, false>(op, a, b, Symbol::DIV, Symbol::RDIV, memory, functions, ip),
        (value_type::OBJECT, value_type::OBJECT, opcode::MOD) => try_pair::<false, false>(op, a, b, Symbol::MOD, Symbol::RMOD, memory, functions, ip),
        (value_type::OBJECT, value_type::OBJECT, opcode::POW) => try_pair::<false, false>(op, a, b, Symbol::POW, Symbol::RPOW, memory, functions, ip),
        (value_type::OBJECT, value_type::OBJECT, opcode::LT) => try_pair::<false, false>(op, a, b, Symbol::LT, Symbol::GT, memory, functions, ip),
        (value_type::OBJECT, value_type::OBJECT, opcode::LE) => try_pair::<false, false>(op, a, b, Symbol::LE, Symbol::GE, memory, functions, ip),
        (value_type::OBJECT, value_type::OBJECT, opcode::GT) => try_pair::<false, false>(op, a, b, Symbol::GT, Symbol::LT, memory, functions, ip),
        (value_type::OBJECT, value_type::OBJECT, opcode::GE) => try_pair::<false, false>(op, a, b, Symbol::GE, Symbol::LE, memory, functions, ip),
        (value_type::OBJECT, value_type::OBJECT, opcode::EQ) => {
            if let Some(new_ip) = invoke_magic::<false, false>(a, a, b, Symbol::EQ, memory, functions, ip)? {
                return Ok(new_ip);
            }
            if let Some(new_ip) = invoke_magic::<false, true>(b, a, b, Symbol::EQ, memory, functions, ip)? {
                return Ok(new_ip);
            }
            let val = if a.raw() == b.raw() { DinoRef::TRUE } else { DinoRef::FALSE };
            push_result(memory, val, ip)
        }
        (value_type::OBJECT, value_type::OBJECT, opcode::NE) => {
            if let Some(new_ip) = invoke_magic::<false, false>(a, a, b, Symbol::NE, memory, functions, ip)? {
                return Ok(new_ip);
            }
            if let Some(new_ip) = invoke_magic::<false, true>(b, a, b, Symbol::NE, memory, functions, ip)? {
                return Ok(new_ip);
            }
            let val = if a.raw() != b.raw() { DinoRef::TRUE } else { DinoRef::FALSE };
            push_result(memory, val, ip)
        }

        // OBJECT and ENUM
        (value_type::OBJECT, value_type::ENUM, opcode::ADD) => try_pair::<false, true>(op, a, b, Symbol::ADD, Symbol::RADD, memory, functions, ip),
        (value_type::OBJECT, value_type::ENUM, opcode::SUB) => try_pair::<false, true>(op, a, b, Symbol::SUB, Symbol::RSUB, memory, functions, ip),
        (value_type::OBJECT, value_type::ENUM, opcode::MUL) => try_pair::<false, true>(op, a, b, Symbol::MUL, Symbol::RMUL, memory, functions, ip),
        (value_type::OBJECT, value_type::ENUM, opcode::DIV) => try_pair::<false, true>(op, a, b, Symbol::DIV, Symbol::RDIV, memory, functions, ip),
        (value_type::OBJECT, value_type::ENUM, opcode::MOD) => try_pair::<false, true>(op, a, b, Symbol::MOD, Symbol::RMOD, memory, functions, ip),
        (value_type::OBJECT, value_type::ENUM, opcode::POW) => try_pair::<false, true>(op, a, b, Symbol::POW, Symbol::RPOW, memory, functions, ip),
        (value_type::OBJECT, value_type::ENUM, opcode::LT) => try_pair::<false, true>(op, a, b, Symbol::LT, Symbol::GT, memory, functions, ip),
        (value_type::OBJECT, value_type::ENUM, opcode::LE) => try_pair::<false, true>(op, a, b, Symbol::LE, Symbol::GE, memory, functions, ip),
        (value_type::OBJECT, value_type::ENUM, opcode::GT) => try_pair::<false, true>(op, a, b, Symbol::GT, Symbol::LT, memory, functions, ip),
        (value_type::OBJECT, value_type::ENUM, opcode::GE) => try_pair::<false, true>(op, a, b, Symbol::GE, Symbol::LE, memory, functions, ip),
        (value_type::OBJECT, value_type::ENUM, opcode::EQ) => {
            if let Some(new_ip) = invoke_magic::<false, false>(a, a, b, Symbol::EQ, memory, functions, ip)? {
                return Ok(new_ip);
            }
            if let Some(new_ip) = invoke_magic::<true, true>(b, a, b, Symbol::EQ, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::FALSE, ip)
        }
        (value_type::OBJECT, value_type::ENUM, opcode::NE) => {
            if let Some(new_ip) = invoke_magic::<false, false>(a, a, b, Symbol::NE, memory, functions, ip)? {
                return Ok(new_ip);
            }
            if let Some(new_ip) = invoke_magic::<true, true>(b, a, b, Symbol::NE, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::TRUE, ip)
        }

        // ENUM and OBJECT
        (value_type::ENUM, value_type::OBJECT, opcode::ADD) => try_pair::<true, false>(op, a, b, Symbol::ADD, Symbol::RADD, memory, functions, ip),
        (value_type::ENUM, value_type::OBJECT, opcode::SUB) => try_pair::<true, false>(op, a, b, Symbol::SUB, Symbol::RSUB, memory, functions, ip),
        (value_type::ENUM, value_type::OBJECT, opcode::MUL) => try_pair::<true, false>(op, a, b, Symbol::MUL, Symbol::RMUL, memory, functions, ip),
        (value_type::ENUM, value_type::OBJECT, opcode::DIV) => try_pair::<true, false>(op, a, b, Symbol::DIV, Symbol::RDIV, memory, functions, ip),
        (value_type::ENUM, value_type::OBJECT, opcode::MOD) => try_pair::<true, false>(op, a, b, Symbol::MOD, Symbol::RMOD, memory, functions, ip),
        (value_type::ENUM, value_type::OBJECT, opcode::POW) => try_pair::<true, false>(op, a, b, Symbol::POW, Symbol::RPOW, memory, functions, ip),
        (value_type::ENUM, value_type::OBJECT, opcode::LT) => try_pair::<true, false>(op, a, b, Symbol::LT, Symbol::GT, memory, functions, ip),
        (value_type::ENUM, value_type::OBJECT, opcode::LE) => try_pair::<true, false>(op, a, b, Symbol::LE, Symbol::GE, memory, functions, ip),
        (value_type::ENUM, value_type::OBJECT, opcode::GT) => try_pair::<true, false>(op, a, b, Symbol::GT, Symbol::LT, memory, functions, ip),
        (value_type::ENUM, value_type::OBJECT, opcode::GE) => try_pair::<true, false>(op, a, b, Symbol::GE, Symbol::LE, memory, functions, ip),
        (value_type::ENUM, value_type::OBJECT, opcode::EQ) => {
            if let Some(new_ip) = invoke_magic::<true, false>(a, a, b, Symbol::EQ, memory, functions, ip)? {
                return Ok(new_ip);
            }
            if let Some(new_ip) = invoke_magic::<false, true>(b, a, b, Symbol::EQ, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::FALSE, ip)
        }
        (value_type::ENUM, value_type::OBJECT, opcode::NE) => {
            if let Some(new_ip) = invoke_magic::<true, false>(a, a, b, Symbol::NE, memory, functions, ip)? {
                return Ok(new_ip);
            }
            if let Some(new_ip) = invoke_magic::<false, true>(b, a, b, Symbol::NE, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::TRUE, ip)
        }

        // ENUM and ANY
        (value_type::ENUM, _, opcode::ADD) => try_left::<true>(op, a, b, Symbol::ADD, memory, functions, ip),
        (value_type::ENUM, _, opcode::SUB) => try_left::<true>(op, a, b, Symbol::SUB, memory, functions, ip),
        (value_type::ENUM, _, opcode::MUL) => try_left::<true>(op, a, b, Symbol::MUL, memory, functions, ip),
        (value_type::ENUM, _, opcode::DIV) => try_left::<true>(op, a, b, Symbol::DIV, memory, functions, ip),
        (value_type::ENUM, _, opcode::MOD) => try_left::<true>(op, a, b, Symbol::MOD, memory, functions, ip),
        (value_type::ENUM, _, opcode::POW) => try_left::<true>(op, a, b, Symbol::POW, memory, functions, ip),
        (value_type::ENUM, _, opcode::LT) => try_left::<true>(op, a, b, Symbol::LT, memory, functions, ip),
        (value_type::ENUM, _, opcode::LE) => try_left::<true>(op, a, b, Symbol::LE, memory, functions, ip),
        (value_type::ENUM, _, opcode::GT) => try_left::<true>(op, a, b, Symbol::GT, memory, functions, ip),
        (value_type::ENUM, _, opcode::GE) => try_left::<true>(op, a, b, Symbol::GE, memory, functions, ip),
        (value_type::ENUM, _, opcode::EQ) => {
            if let Some(new_ip) = invoke_magic::<true, false>(a, a, b, Symbol::EQ, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::FALSE, ip)
        }
        (value_type::ENUM, _, opcode::NE) => {
            if let Some(new_ip) = invoke_magic::<true, false>(a, a, b, Symbol::NE, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::TRUE, ip)
        }
        (value_type::ENUM, _, opcode::IN) => {
            if let Some(new_ip) = invoke_magic::<true, false>(a, a, b, Symbol::IN, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::FALSE, ip)
        }

        // OBJECT and ANY
        (value_type::OBJECT, _, opcode::ADD) => try_left::<false>(op, a, b, Symbol::ADD, memory, functions, ip),
        (value_type::OBJECT, _, opcode::SUB) => try_left::<false>(op, a, b, Symbol::SUB, memory, functions, ip),
        (value_type::OBJECT, _, opcode::MUL) => try_left::<false>(op, a, b, Symbol::MUL, memory, functions, ip),
        (value_type::OBJECT, _, opcode::DIV) => try_left::<false>(op, a, b, Symbol::DIV, memory, functions, ip),
        (value_type::OBJECT, _, opcode::MOD) => try_left::<false>(op, a, b, Symbol::MOD, memory, functions, ip),
        (value_type::OBJECT, _, opcode::POW) => try_left::<false>(op, a, b, Symbol::POW, memory, functions, ip),
        (value_type::OBJECT, _, opcode::LT) => try_left::<false>(op, a, b, Symbol::LT, memory, functions, ip),
        (value_type::OBJECT, _, opcode::LE) => try_left::<false>(op, a, b, Symbol::LE, memory, functions, ip),
        (value_type::OBJECT, _, opcode::GT) => try_left::<false>(op, a, b, Symbol::GT, memory, functions, ip),
        (value_type::OBJECT, _, opcode::GE) => try_left::<false>(op, a, b, Symbol::GE, memory, functions, ip),
        (value_type::OBJECT, _, opcode::EQ) => {
            if let Some(new_ip) = invoke_magic::<false, false>(a, a, b, Symbol::EQ, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::FALSE, ip)
        }
        (value_type::OBJECT, _, opcode::NE) => {
            if let Some(new_ip) = invoke_magic::<false, false>(a, a, b, Symbol::NE, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::TRUE, ip)
        }
        (value_type::OBJECT, _, opcode::IN) => {
            if let Some(new_ip) = invoke_magic::<false, false>(a, a, b, Symbol::IN, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::FALSE, ip)
        }

        // ANY and ENUM
        (_, value_type::ENUM, opcode::ADD) => try_right::<true>(op, a, b, Symbol::RADD, memory, functions, ip),
        (_, value_type::ENUM, opcode::SUB) => try_right::<true>(op, a, b, Symbol::RSUB, memory, functions, ip),
        (_, value_type::ENUM, opcode::MUL) => try_right::<true>(op, a, b, Symbol::RMUL, memory, functions, ip),
        (_, value_type::ENUM, opcode::DIV) => try_right::<true>(op, a, b, Symbol::RDIV, memory, functions, ip),
        (_, value_type::ENUM, opcode::MOD) => try_right::<true>(op, a, b, Symbol::RMOD, memory, functions, ip),
        (_, value_type::ENUM, opcode::POW) => try_right::<true>(op, a, b, Symbol::RPOW, memory, functions, ip),
        (_, value_type::ENUM, opcode::LT) => try_right::<true>(op, a, b, Symbol::GT, memory, functions, ip),
        (_, value_type::ENUM, opcode::LE) => try_right::<true>(op, a, b, Symbol::GE, memory, functions, ip),
        (_, value_type::ENUM, opcode::GT) => try_right::<true>(op, a, b, Symbol::LT, memory, functions, ip),
        (_, value_type::ENUM, opcode::GE) => try_right::<true>(op, a, b, Symbol::LE, memory, functions, ip),
        (_, value_type::ENUM, opcode::EQ) => {
            if let Some(new_ip) = invoke_magic::<true, true>(b, a, b, Symbol::EQ, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::FALSE, ip)
        }
        (_, value_type::ENUM, opcode::NE) => {
            if let Some(new_ip) = invoke_magic::<true, true>(b, a, b, Symbol::NE, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::TRUE, ip)
        }

        // ANY and OBJECT
        (_, value_type::OBJECT, opcode::ADD) => try_right::<false>(op, a, b, Symbol::RADD, memory, functions, ip),
        (_, value_type::OBJECT, opcode::SUB) => try_right::<false>(op, a, b, Symbol::RSUB, memory, functions, ip),
        (_, value_type::OBJECT, opcode::MUL) => try_right::<false>(op, a, b, Symbol::RMUL, memory, functions, ip),
        (_, value_type::OBJECT, opcode::DIV) => try_right::<false>(op, a, b, Symbol::RDIV, memory, functions, ip),
        (_, value_type::OBJECT, opcode::MOD) => try_right::<false>(op, a, b, Symbol::RMOD, memory, functions, ip),
        (_, value_type::OBJECT, opcode::POW) => try_right::<false>(op, a, b, Symbol::RPOW, memory, functions, ip),
        (_, value_type::OBJECT, opcode::LT) => try_right::<false>(op, a, b, Symbol::GT, memory, functions, ip),
        (_, value_type::OBJECT, opcode::LE) => try_right::<false>(op, a, b, Symbol::GE, memory, functions, ip),
        (_, value_type::OBJECT, opcode::GT) => try_right::<false>(op, a, b, Symbol::LT, memory, functions, ip),
        (_, value_type::OBJECT, opcode::GE) => try_right::<false>(op, a, b, Symbol::LE, memory, functions, ip),
        (_, value_type::OBJECT, opcode::EQ) => {
            if let Some(new_ip) = invoke_magic::<false, true>(b, a, b, Symbol::EQ, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::FALSE, ip)
        }
        (_, value_type::OBJECT, opcode::NE) => {
            if let Some(new_ip) = invoke_magic::<false, true>(b, a, b, Symbol::NE, memory, functions, ip)? {
                return Ok(new_ip);
            }
            push_result(memory, DinoRef::TRUE, ip)
        }

        _ => Err(unsupported_op(op, a, b)),
    }
}
