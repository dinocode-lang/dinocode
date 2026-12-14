// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/utils/dinojson.rs
//  Desc:       Utility for styling arrays and objects
//  
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use crate::{
    memory::MemoryManager,
    errors::RuntimeError,
    types::{DinoRef, value_type},
    utils::TypeConverter,
    builtins::{
        array::view::ArrayView,
        object::view::ObjectView,
    },
};

pub struct DinoJsonFormatter<'a> {
    memory: &'a MemoryManager,
    indent_size: usize,
    current_indent: usize,
}

impl<'a> DinoJsonFormatter<'a> {
    pub fn new(memory: &'a MemoryManager) -> Self {
        Self {
            memory,
            indent_size: 2,
            current_indent: 0,
        }
    }

    pub fn with_indent(mut self, size: usize) -> Self {
        self.indent_size = size;
        self
    }

    pub fn format(&self, value: DinoRef) -> Result<String, RuntimeError> {
        let mut result = String::with_capacity(256);
        self.format_value(value, self.current_indent, &mut result)?;
        Ok(result)
    }

    pub fn format_array(&self, array_view: &ArrayView) -> Result<String, RuntimeError> {
        let mut result = String::with_capacity(256);
        self.format_array_into(array_view, self.current_indent, &mut result)?;
        Ok(result)
    }

    pub fn format_object(&self, object_view: &ObjectView) -> Result<String, RuntimeError> {
        let mut result = String::with_capacity(256);
        self.format_object_into(object_view, self.current_indent, &mut result)?;
        Ok(result)
    }

    fn format_value(&self, value: DinoRef, indent: usize, result: &mut String) -> Result<(), RuntimeError> {
        match value.decode_type() {
            value_type::ARRAY => {
                let array_view = value.as_array_unchecked();
                self.format_array_into(&array_view, indent, result)
            }
            value_type::OBJECT => {
                let object_view = value.as_object_unchecked();
                self.format_object_into(&object_view, indent, result)
            }
            _ => {
                let formatted = value.to_display_string(self.memory)?;
                result.push_str(&formatted);
                Ok(())
            }
        }
    }

    fn format_array_into(&self, array_view: &ArrayView, indent: usize, result: &mut String) -> Result<(), RuntimeError> {
        let temp_indent = indent + 1;
        let array_len = array_view.len(self.memory);
        
        if array_len == 0 {
            result.push_str("[]");
            return Ok(());
        }

        result.push_str("[\n");
        result.push_str(&self.indent_string(temp_indent));

        for i in 0..array_len {
            let element = array_view.get(i, self.memory)?;
            self.format_value(element, temp_indent, result)?;
            
            if i < array_len - 1 {
                result.push_str(",\n");
                result.push_str(&self.indent_string(temp_indent));
            }
        }

        result.push('\n');
        result.push_str(&self.indent_string(indent));
        result.push(']');

        Ok(())
    }

    fn format_object_into(&self, object_view: &ObjectView, indent: usize, result: &mut String) -> Result<(), RuntimeError> {
        let temp_indent = indent + 1;
        let keys = object_view.keys(self.memory);
        let values = object_view.values(self.memory);
        
        if keys.is_empty() {
            result.push_str("{}");
            return Ok(());
        }

        let mut properties: Vec<(DinoRef, DinoRef)> = keys.iter().zip(values.iter()).map(|(&k, &v)| (k, v)).collect();
        properties.sort_by(|a, b| {
            let key_a = TypeConverter::to_key_string(a.0, self.memory).unwrap_or_default();
            let key_b = TypeConverter::to_key_string(b.0, self.memory).unwrap_or_default();
            key_a.cmp(&key_b)
        });

        result.push_str("{\n");
        result.push_str(&self.indent_string(temp_indent));

        for (i, (key_ref, value)) in properties.iter().enumerate() {
            let key_str = TypeConverter::to_key_string(*key_ref, self.memory)?;
            let key_vtype = key_ref.decode_type();
            if key_vtype == value_type::STRING {
                result.push('"');
                result.push_str(&key_str);
                result.push_str("\": ");
            } else {
                result.push_str(&key_str);
                result.push_str(": ");
            }

            self.format_value(*value, temp_indent, result)?;
            
            if i < properties.len() - 1 {
                result.push_str(",\n");
                result.push_str(&self.indent_string(temp_indent));
            }
        }

        result.push('\n');
        result.push_str(&self.indent_string(indent));
        result.push('}');

        Ok(())
    }

    fn indent_string(&self, level: usize) -> String {
        " ".repeat(level * self.indent_size)
    }
}

impl<'a> Clone for DinoJsonFormatter<'a> {
    fn clone(&self) -> Self {
        Self {
            memory: self.memory,
            indent_size: self.indent_size,
            current_indent: self.current_indent,
        }
    }
}
