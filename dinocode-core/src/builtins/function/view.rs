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
    types::{DinoRef, value_type},
    errors::{Result, RuntimeError},
    memory::{
        manager::MemoryManager,
        types::{
            object_types,
            pool_types::{NativeArray, PoolSlot, PoolSlotData},
        },
    },
    runtime::context::Runtime,
    native::registry::call_native_function,
};
use std::alloc::{alloc, Layout};

#[derive(Clone, Copy)]
pub struct FunctionView {
    pub id: u32,
    pub is_native: bool,
    pub is_closure: bool,
}

impl FunctionView {
    #[inline(always)]
    pub fn as_id(&self) -> u32 {
        self.id
    }

    #[inline(always)]
    pub fn as_ref(&self) -> DinoRef {
        if self.is_closure {
            DinoRef::closure(self.id)
        } else if self.is_native {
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
            is_closure: dinoref.is_closure(),
        })
    }

    #[inline(always)]
    pub fn from_ref_unchecked(dinoref: DinoRef) -> Self {
        Self {
            id: dinoref.get_function_id(),
            is_native: dinoref.is_native_fn(),
            is_closure: dinoref.is_closure(),
        }
    }

    pub fn alloc_fn_slot(
        fn_ref: DinoRef,
        subkind: u16,
        values: &[DinoRef],
        memory: &mut MemoryManager,
    ) -> Self {
        memory.record_pool_alloc();
        let handle = memory.object_pool.alloc_slot().expect("Pool full");
        let count = values.len();

        let elements = if count > 0 {
            let layout = Layout::array::<DinoRef>(count).unwrap();
            let elements = unsafe { alloc(layout) } as *mut DinoRef;
            unsafe {
                std::ptr::copy_nonoverlapping(values.as_ptr(), elements, count);
            }
            elements
        } else {
            std::ptr::null_mut()
        };

        let slot = memory.object_pool.get_slot_mut(handle);
        *slot = PoolSlot {
            kind: value_type::FUNCTION,
            subkind,
            proto: fn_ref,
            data: PoolSlotData {
                array: NativeArray {
                    capacity: count as u32,
                    count: count as u32,
                    elements,
                },
            },
        };

        Self {
            id: handle,
            is_native: false,
            is_closure: true,
        }
    }

    pub fn new_closure_from_stack(count: usize, memory: &mut MemoryManager) -> Result<Self> {
        let depth = memory.stack.depth();
        let fn_ref = unsafe { memory.stack.get_unchecked(depth - count - 1) };
        let captures = unsafe { std::slice::from_raw_parts(memory.stack.ptr.add(depth - count), count) };
        Ok(Self::alloc_fn_slot(fn_ref, object_types::CLOSURE, captures, memory))
    }

    pub fn new_bound_from_stack(size: usize, memory: &mut MemoryManager) -> Result<Self> {
        let depth = memory.stack.depth();
        let start = depth - size;
        let fn_ref = unsafe { memory.stack.get_unchecked(start) };
        let bound_args = unsafe { std::slice::from_raw_parts(memory.stack.ptr.add(start + 1), size - 1) };
        Ok(Self::alloc_fn_slot(fn_ref, object_types::BOUND_FN, bound_args, memory))
    }

    #[inline(always)]
    pub fn new_bound_from_slice(fn_ref: DinoRef, bound_args: &[DinoRef], memory: &mut MemoryManager) -> Result<Self> {
        Ok(Self::alloc_fn_slot(fn_ref, object_types::BOUND_FN, bound_args, memory))
    }

    fn invoke_bound(handle: u32, args_start: usize, args_count: usize, pop_n: usize, runtime: &mut Runtime) -> Result<DinoRef> {
        let slot = runtime.memory.object_pool.get_slot(handle);
        let target = slot.proto;
        let bound_count = unsafe { slot.data.array.count as usize };
        let bound_elements = unsafe { slot.data.array.elements };

        let current_size = runtime.memory.stack.depth();
        let target_size = args_start + args_count + bound_count;
        if target_size > current_size {
            runtime.memory.stack.push_n(target_size - current_size, DinoRef::NONE);
        }

        if bound_count > 0 {
            unsafe {
                let args_ptr = runtime.memory.stack.ptr.add(args_start);
                if args_count > 0 {
                    std::ptr::copy(args_ptr, args_ptr.add(bound_count), args_count);
                }
                std::ptr::copy_nonoverlapping(bound_elements, args_ptr, bound_count);
            }
        }

        target.as_function_unchecked().invoke(args_start, bound_count + args_count, pop_n, runtime)
    }

    #[inline(always)]
    pub fn get_closure_capture(handle: u32, idx: usize, memory: &MemoryManager) -> DinoRef {
        let slot = memory.object_pool.get_slot(handle);
        unsafe { *slot.data.array.elements.add(idx) }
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
                u32::MAX,
                &mut runtime.memory.stack,
            )?;
            *runtime.ip = start_ip as usize - 1;
            Ok(DinoRef::NONE)
        } else {
            Err(RuntimeError::FunctionNotFound)
        }
    }

    #[inline(always)]
    pub fn invoke(&self, args_start: usize, args_count: usize, pop_n: usize, runtime: &mut Runtime) -> Result<DinoRef> {
        if self.is_native {
            let sp_before = runtime.memory.stack.depth();
            let res = call_native_function(runtime, self.id, args_start, args_count)?;
            if let Some(fallback_id) = runtime.fallback_fn.take() {
                return Self::call_fallback(fallback_id, sp_before, args_start, args_count, pop_n, runtime);
            }
            if runtime.tail_called {
                runtime.tail_called = false;
                return Ok(res);
            }
            runtime.memory.stack.move_sp(args_start - pop_n);
            unsafe { runtime.memory.stack.push_unchecked(res) };
            return Ok(res);
        } else {
            let (function_id, closure_handle) = if self.is_closure {
                let slot = runtime.memory.object_pool.get_slot(self.id);
                if slot.subkind == object_types::BOUND_FN {
                    return Self::invoke_bound(self.id, args_start, args_count, pop_n, runtime);
                }
                (slot.proto.get_function_id(), self.id)
            } else {
                (self.id, u32::MAX)
            };

            if let Some(func) = runtime.functions.get(function_id as usize) {
                let start_ip = func.start_ip;
                runtime.memory.call_stack.push(
                    (*runtime.ip + 1) as u32,
                    function_id,
                    func,
                    args_start,
                    args_count,
                    pop_n as u8,
                    closure_handle,
                    &mut runtime.memory.stack,
                )?;
                *runtime.ip = start_ip as usize - 1;
            } else {
                Err(RuntimeError::FunctionNotFound)?
            }
        }
        Ok(DinoRef::NONE)
    }

    #[inline(always)]
    pub fn call(&self, args_start: usize, args_count: usize, pop_n: usize, runtime: &mut Runtime) -> Result<DinoRef> {
        let res = self.invoke(args_start, args_count, pop_n, runtime)?;
        runtime.tail_called = true;
        Ok(res)
    }

    pub fn to_display_string(&self, memory: &MemoryManager) -> String {
        let name = if self.is_closure {
            let slot = memory.object_pool.get_slot(self.id);
            if slot.subkind == object_types::BOUND_FN { "BoundFn" } else { "Closure" }
        } else if self.is_native {
            "NativeFn"
        } else {
            "UserFn"
        };
        format!("[{}:{}]", name, self.id)
    }

    #[inline(always)]
    pub fn to_key_string(&self, memory: &MemoryManager) -> String {
        self.to_display_string(memory)
    }
}
