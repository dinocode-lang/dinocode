// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/builtins/function/view.rs
//  Desc:       Wrapper for function memory operations
//
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use crate::{
    types::DinoRef,
    errors::{Result, RuntimeError},
    runtime::context::Runtime,
    native::registry::call_native_function,
};

#[derive(Clone, Copy)]
pub struct FunctionView {
    pub id: u32,
    pub is_native: bool,
}

impl FunctionView {
    #[inline(always)]
    pub fn as_id(&self) -> u32 {
        self.id
    }

    #[inline(always)]
    pub fn as_ref(&self) -> DinoRef {
        if self.is_native {
            DinoRef::native_fn(self.id)
        } else {
            DinoRef::function(self.id)
        }
    }

    #[inline(always)]
    pub fn from_ref(dinoref: DinoRef) -> Result<Self> {
        if !dinoref.is_function() {
            return Err(RuntimeError::ExpectedInstance("function"));
        }
        Ok(Self {
            id: dinoref.get_function_id(),
            is_native: dinoref.is_native_fn(),
        })
    }

    #[inline(always)]
    pub fn from_ref_unchecked(dinoref: DinoRef) -> Self {
        Self {
            id: dinoref.get_function_id(),
            is_native: dinoref.is_native_fn(),
        }
    }

    #[cold]
    #[inline(never)]
    fn call_fallback(
        fallback_id: u32,
        sp_before: usize,
        args_start: usize,
        args_count: usize,
        pop_n: usize,
        runtime: &mut Runtime,
    ) -> Result<DinoRef> {
        let extra_args = runtime.memory.stack.depth().saturating_sub(sp_before);
        let fallback_args_count = args_count + extra_args;
        if let Some(func) = runtime.functions.get(fallback_id as usize) {
            let start_ip = func.start_ip;
            runtime.memory.call_stack.push(
                (*runtime.ip + 1) as u32,
                fallback_id,
                func,
                args_start,
                fallback_args_count,
                pop_n as u8,
                &mut runtime.memory.stack,
            )?;
            *runtime.ip = start_ip as usize - 1;
            Ok(DinoRef::NONE)
        } else {
            Err(RuntimeError::FunctionNotFound)
        }
    }

    #[inline(always)]
    pub fn call(&self, args_start: usize, args_count: usize, pop_n: usize, runtime: &mut Runtime) -> Result<DinoRef> {
        if self.is_native {
            let sp_before = runtime.memory.stack.depth();
            let res = call_native_function(runtime, self.id, args_start, args_count)?;
            if let Some(fallback_id) = runtime.fallback_fn.take() {
                return Self::call_fallback(fallback_id, sp_before, args_start, args_count, pop_n, runtime);
            }
            if runtime.memory.stack.depth() == sp_before {
                runtime.memory.stack.move_sp(args_start - pop_n);
                unsafe { runtime.memory.stack.push_unchecked(res) };
            }
            return Ok(res);
        } else if let Some(func) = runtime.functions.get(self.id as usize) {
            let start_ip = func.start_ip;
            runtime.memory.call_stack.push(
                (*runtime.ip + 1) as u32,
                self.id,
                func,
                args_start,
                args_count,
                pop_n as u8,
                &mut runtime.memory.stack,
            )?;
            *runtime.ip = start_ip as usize - 1;
        } else {
            Err(RuntimeError::FunctionNotFound)?
        }
        Ok(DinoRef::NONE)
    }

    #[inline(always)]
    pub fn to_display_string(&self) -> String {
        if self.is_native {
            format!("[NativeFn:{}]", self.id)
        } else {
            format!("[UserFn:{}]", self.id)
        }
    }

    #[inline(always)]
    pub fn to_key_string(&self) -> String {
        if self.is_native {
            format!("[NativeFn:{}]", self.id)
        } else {
            format!("[UserFn:{}]", self.id)
        }
    }
}
