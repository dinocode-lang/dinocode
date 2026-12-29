// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/interpreter/core/execution/utils/dispatch.rs
//  Desc:       Type dispatch operations
//
//  Author:     Ismael Quiroz
//  Copyright:  (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use dinocode_core::{
    types::{DinoRef, value_type},
    errors::{Result, RuntimeError},
    builtins::{
        object::view::ObjectView,
        array::prototype::Array,
        string::{
            view::StringView,
            prototype::String,
        },
        function::prototype::Function,
        r#enum::view::EnumView,
    },
    memory::{
        manager::MemoryManager,
        types::property_flags::PROP_NORMAL,
    },
    runtime::context::Runtime,
};

pub fn as_object(dinoref: DinoRef, memory: &mut MemoryManager) -> Result<ObjectView> {
    let dinoref = match dinoref.decode_type() {
        value_type::OBJECT => dinoref,
        value_type::ARRAY => Array::as_ref(memory),
        value_type::STRING => String::as_ref(memory),
        value_type::FUNCTION => Function::as_ref(memory),
        value_type::ENUM => EnumView::proto(dinoref, memory),
        _ => return Err(RuntimeError::ExpectedInstance("object"))
    };
    Ok(dinoref.as_object_unchecked())
}

pub fn get_index(object: DinoRef, index: DinoRef, memory: &mut MemoryManager) -> Result<DinoRef> {
    match object.decode_type() {
        value_type::OBJECT => {
            let object = object.as_object_unchecked();
            object.get(index, memory)
        }
        value_type::ARRAY => {
            let array = object.as_array_unchecked();
            let idx = index.try_as_int(memory)?;
            array.get(idx as u32, memory)
        }
        value_type::STRING => {
            let string = object.as_string_unchecked();
            let idx = index.try_as_int(memory)?;
            if let Some(char) = string.char_at(idx, memory) {
                Ok(StringView::new(&char.to_string(), memory).as_ref())
            } else {
                Err(RuntimeError::IndexOutOfBounds)
            }
        }
        value_type::ENUM => {
            let idx = index.try_as_int(memory)?;
            object.as_enum_unchecked().get(idx, memory)
        }
        _ => Err(RuntimeError::IndexOutOfBounds),
    }
}

pub fn set_index(object: DinoRef, index: DinoRef, value: DinoRef, memory: &mut MemoryManager) -> Result<DinoRef> {
    match object.decode_type() {
        value_type::OBJECT => {
            let object = object.as_object_unchecked();
            object.set(index, value, PROP_NORMAL, memory)?;
            Ok(value)
        }
        value_type::ARRAY => {
            let array = object.as_array_unchecked();
            let idx = index.try_as_int(memory)?;
            array.set(idx as u32, value, memory)?;
            Ok(value)
        }
        value_type::STRING => {
            Err(RuntimeError::Immutable("string"))
        }
        value_type::ENUM => {
            Err(RuntimeError::Immutable("enum"))
        }
        _ => Err(RuntimeError::IndexOutOfBounds),
    }
}

pub fn call(runtime: &mut Runtime, args_start: usize, args_count: usize) -> Result<()> {
    let callee = unsafe { runtime.memory.stack.get_unchecked(args_start - 1) };

    match callee.decode_type() {
        value_type::FUNCTION => {
            let func = callee.as_function_unchecked();
            func.invoke(args_start, args_count, 1, runtime)?;
        }
        value_type::OBJECT => {
            let object = callee.as_object_unchecked();
            object.call(args_start - 1, args_count + 1, 0, runtime)?;
        }
        value_type::ENUM => {
            let enum_view = callee.as_enum_unchecked();
            enum_view.call(args_start, args_count, 1, runtime)?;
        }
        _ => Err(RuntimeError::CallNotFunction(callee.type_name()))?,
    }

    Ok(())
}

pub fn call_method(runtime: &mut Runtime, args_start: usize, args_count: usize) -> Result<()> {
    let key_pos = args_start - 1;
    let obj_pos = args_start - 2;
    let key = unsafe { runtime.memory.stack.get_unchecked(key_pos) };
    let obj = unsafe { runtime.memory.stack.get_unchecked(obj_pos) };
    
    let object = as_object(obj, &mut runtime.memory)?;
    let method = object.get(key, &mut runtime.memory)?;
    
    unsafe {
        runtime.memory.stack.set_unchecked(key_pos, obj);
        runtime.memory.stack.set_unchecked(obj_pos, method);
    }

    match method.decode_type() {
        value_type::FUNCTION => {
            let func = method.as_function_unchecked();
            func.invoke(args_start - 1, args_count + 1, 1, runtime)?;
        }
        value_type::OBJECT => {
            let object = method.as_object_unchecked();
            object.call(args_start - 1, args_count + 1, 1, runtime)?;
        }
        value_type::ENUM => {
            let enum_view = method.as_enum_unchecked();
            enum_view.call(args_start, args_count, 2, runtime)?;
        }
        _ => Err(RuntimeError::CallNotFunction(method.type_name()))?,
    }
    
    Ok(())
}

