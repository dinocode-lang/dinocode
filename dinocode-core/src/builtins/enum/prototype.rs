// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/builtins/enum/prototype.rs
//  Desc:       Enum prototype
//
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use dinocode_macros::{
    dino_body,
    dinoclass,
    dinomethods,
    raw,
    symbol,
};
use crate::{
    builtins::string::view::StringView,
    errors::{
        Result,
        RuntimeError,
    },
    runtime::context::Runtime,
    types::DinoRef,
};
use super::utils::enum_eq;

crate::register_module! {
    name: init_enum,
    classes: [Enum]
}

#[dinoclass]
pub struct Enum;

#[dinomethods]
impl Enum {
    #[raw]
    pub fn variant(runtime: &mut Runtime, args_start: usize, _args_count: usize) -> Result<DinoRef> {
        let this = unsafe { runtime.memory.stack.get_unchecked(args_start) };
        let view = this.as_enum()?;
        let name = view.variant_name(&runtime.memory).to_string();
        Ok(StringView::new(&name, &mut runtime.memory).as_ref())
    }

    #[raw]
    pub fn arity(runtime: &mut Runtime, args_start: usize, _args_count: usize) -> Result<DinoRef> {
        let this = unsafe { runtime.memory.stack.get_unchecked(args_start) };
        let view = this.as_enum()?;
        Ok(DinoRef::int(view.arity(&runtime.memory) as i64))
    }

    #[raw]
    pub fn get(runtime: &mut Runtime, args_start: usize, args_count: usize) -> Result<DinoRef> {
        if args_count < 2 {
            return Err(RuntimeError::MissingArgument { func: "get", expected: 1, got: args_count - 1 });
        }
        let (this, idx_ref) = unsafe {
            (
                runtime.memory.stack.get_unchecked(args_start),
                runtime.memory.stack.get_unchecked(args_start + 1),
            )
        };
        let view = this.as_enum()?;
        let idx = idx_ref.try_as_int(&mut runtime.memory)?;
        view.get(idx, &runtime.memory)
    }

    #[raw]
    pub fn is_variant(runtime: &mut Runtime, args_start: usize, args_count: usize) -> Result<DinoRef> {
        if args_count < 2 {
            return Err(RuntimeError::MissingArgument { func: "is_variant", expected: 1, got: args_count - 1 });
        }
        let (this, target) = unsafe {
            (
                runtime.memory.stack.get_unchecked(args_start),
                runtime.memory.stack.get_unchecked(args_start + 1),
            )
        };
        let view = this.as_enum()?;
        if !target.is_enum() {
            return Ok(DinoRef::FALSE);
        }
        let same = view.enum_id == target.enum_id() && view.variant_id == target.enum_variant_id();
        Ok(DinoRef::bool(same))
    }

    #[raw]
    #[symbol(name = "==")]
    #[dino_body("shared/dino/seq_eq", fallback)]
    pub fn eq(runtime: &mut Runtime, args_start: usize, args_count: usize) -> Result<DinoRef> {
        if args_count < 2 {
            return Err(RuntimeError::MissingArgument { func: "==", expected: 1, got: args_count - 1 });
        }
        let (this, other) = unsafe {
            (
                runtime.memory.stack.get_unchecked(args_start),
                runtime.memory.stack.get_unchecked(args_start + 1),
            )
        };
        match enum_eq(this, other, &runtime.memory) {
            Some(eq) => Ok(DinoRef::bool(eq)),
            None => dino_fallback!(),
        }
    }

    #[raw]
    #[symbol(name = "!=")]
    #[dino_body("shared/dino/seq_ne", fallback)]
    pub fn ne(runtime: &mut Runtime, args_start: usize, args_count: usize) -> Result<DinoRef> {
        if args_count < 2 {
            return Err(RuntimeError::MissingArgument { func: "!=", expected: 1, got: args_count - 1 });
        }
        let (this, other) = unsafe {
            (
                runtime.memory.stack.get_unchecked(args_start),
                runtime.memory.stack.get_unchecked(args_start + 1),
            )
        };
        match enum_eq(this, other, &runtime.memory) {
            Some(eq) => Ok(DinoRef::bool(!eq)),
            None => dino_fallback!(),
        }
    }
}
