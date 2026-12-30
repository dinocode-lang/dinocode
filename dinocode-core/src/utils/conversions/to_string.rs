// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/utils/conversions/to_string.rs
//  Desc:       String type conversions for TypeConverter.
//  
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use crate::{
    memory::MemoryManager,
    errors::RuntimeError,
    types::{DinoRef, value_type, Symbol},
    builtins::string::view::StringView,
};
use super::TypeConverter;

impl TypeConverter {
    pub fn to_primitive_string(value: DinoRef, vtype: u16, memory: &mut MemoryManager) -> Result<String, RuntimeError> {
        match vtype {
            value_type::INT => Ok(value.as_int().to_string()),
            value_type::FLOAT => Ok(value.as_float().to_string()),
            value_type::BIGINT => Ok(value.as_bigint_unchecked().get(memory).to_string()),
            value_type::STRING => Ok(value.as_string_unchecked().get(memory).to_string()),
            value_type::BOOL => Ok(value.as_bool().to_string()),
            value_type::NONE => Ok("none".to_string()),
            value_type::SYMBOL => Ok(Symbol::to_name(value)),
            _ => Err(RuntimeError::CannotConvert {
                from: value.type_name(),
                to: "string",
                help: Some("only int, float, bigint, string, bool, none and symbol can be converted to string"),
                info: None,
            }),
        }
    }

    pub fn to_string(value: DinoRef, memory: &mut MemoryManager) -> Result<DinoRef, RuntimeError> {
        let vtype = value.decode_type();
        if vtype == value_type::STRING { return Ok(value); }
        let s = Self::to_primitive_string(value, vtype, memory)?;
        Ok(StringView::new(&s, memory).as_ref())
    }

    pub fn to_display_string(value: DinoRef, memory: &MemoryManager) -> Result<String, RuntimeError> {
        match value.decode_type() {
            value_type::INT => Ok(value.as_int().to_string()),
            value_type::FLOAT => Ok(value.as_float().to_string()),
            value_type::BIGINT => Ok(value.as_bigint_unchecked().get(memory).to_string()),
            value_type::STRING => Ok(value.as_string_unchecked().get(memory).to_string()),
            value_type::BOOL => Ok(value.as_bool().to_string()),
            value_type::NONE => Ok("none".to_string()),
            value_type::SYMBOL => Ok(Symbol::to_name(value)),
            value_type::ARRAY => value.as_array_unchecked().to_display_string(memory),
            value_type::OBJECT => value.as_object_unchecked().to_display_string(memory),
            value_type::ENUM => value.as_enum_unchecked().to_display_string(memory),
            value_type::FUNCTION => Ok(value.as_function_unchecked().to_display_string(memory)),
            _ => Err(RuntimeError::CannotConvert {
                from: value.type_name(),
                to: "output",
                help: None,
                info: None,
            }),
        }
    }

    pub fn to_key_string(value: DinoRef, memory: &MemoryManager) -> Result<String, RuntimeError> {
        match value.decode_type() {
            value_type::INT => Ok(value.as_int().to_string()),
            value_type::FLOAT => Ok(value.as_float().to_string()),
            value_type::BIGINT => Ok(value.as_bigint_unchecked().get(memory).to_string()),
            value_type::STRING => Ok(value.as_string_unchecked().get(memory).to_string()),
            value_type::BOOL => Ok(value.as_bool().to_string()),
            value_type::NONE => Ok("none".to_string()),
            value_type::SYMBOL => Ok(Symbol::to_name(value)),
            value_type::ARRAY => Ok(value.as_array_unchecked().to_key_string()),
            value_type::OBJECT => Ok(value.as_object_unchecked().to_key_string()),
            value_type::FUNCTION => Ok(value.as_function_unchecked().to_key_string(memory)),
            value_type::ENUM => Ok(value.as_enum_unchecked().to_key_string(memory)),
            _ => Err(RuntimeError::CannotConvert {
                from: value.type_name(),
                to: "key",
                help: None,
                info: None,
            }),
        }
    }
}
