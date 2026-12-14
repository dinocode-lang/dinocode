// ═══════════════════════════════════════════════════════════
// DinoCode – Language and Interpreter
//
//  File:       src/builtins/enum/view.rs
//  Desc:       Wrapper for enum operations
//
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use crate::{
    builtins::{
        object::view::ObjectView,
        r#enum::prototype::Enum,
    },
    errors::{Result, RuntimeError},
    memory::{
        MemoryManager,
        heap::enums::VariantMeta,
        types::property_flags::{PROP_NORMAL, PROP_PROTOTYPE},
    },
    runtime::context::Runtime,
    types::{DinoRef, value_type},
    utils::TypeConverter,
};

#[derive(Debug, Clone, Copy)]
pub struct EnumView {
    pub enum_id: u16,
    pub variant_id: u8,
    pub indirect: bool,
    pub is_constructor: bool,
    pub slot: u32,
}

impl EnumView {
    #[inline(always)]
    pub fn from_ref(dref: DinoRef) -> Result<Self> {
        if !dref.is_enum() {
            return Err(RuntimeError::ExpectedInstance("enum"));
        }
        Ok(Self::from_ref_unchecked(dref))
    }

    #[inline(always)]
    pub fn from_ref_unchecked(dref: DinoRef) -> Self {
        Self {
            enum_id: dref.enum_id(),
            variant_id: dref.enum_variant_id(),
            indirect: dref.is_enum_indirect(),
            is_constructor: dref.is_enum_constructor(),
            slot: dref.enum_slot(),
        }
    }

    #[inline(always)]
    pub fn as_ref(&self) -> DinoRef {
        if self.is_constructor {
            DinoRef::enum_constructor(self.enum_id, self.variant_id)
        } else {
            DinoRef::enum_val(self.enum_id, self.variant_id, self.indirect, self.slot)
        }
    }

    #[inline(always)]
    pub fn proto(dref: DinoRef, memory: &mut MemoryManager) -> DinoRef {
        if let Some(m) = memory.enums.metas.get(dref.enum_id() as usize) {
            m.proto
        } else {
            Enum::as_ref(memory)
        }
    }

    pub fn new_from_stack(v_count: usize, m_count: usize, memory: &mut MemoryManager) -> Result<DinoRef> {
        let total = 1 + v_count * 2 + m_count * 2;
        let base = memory.stack.depth() - total;

        let name_ref = unsafe { memory.stack.get_unchecked(base) };
        let name = name_ref.try_as_string(memory)?;

        let proto = Enum::as_ref(memory);
        let obj = ObjectView::new_from_stack(proto, m_count * 2, PROP_PROTOTYPE, memory)?;

        let mut variants = Vec::with_capacity(v_count);
        for k in 0..v_count {
            let k_ref = unsafe { memory.stack.get_unchecked(base + 1 + k * 2) };
            let a_ref = unsafe { memory.stack.get_unchecked(base + 2 + k * 2) };
            let v_name = k_ref.try_as_string(memory)?;
            variants.push(VariantMeta { name: v_name, arity: a_ref.as_int() as u8 });
        }

        let enum_id = memory.enums.register(name, obj.as_class_ref(), variants);
        for k in 0..v_count {
            let k_ref = unsafe { memory.stack.get_unchecked(base + 1 + k * 2) };
            let arity = unsafe { memory.stack.get_unchecked(base + 2 + k * 2) }.as_int();
            let val = if arity == 0 {
                DinoRef::enum_val(enum_id, k as u8, false, 0)
            } else {
                DinoRef::enum_constructor(enum_id, k as u8)
            };
            obj.set(k_ref, val, PROP_NORMAL, memory)?;
        }

        Ok(obj.as_class_ref())
    }

    pub fn call(&self, args_start: usize, args_count: usize, pop_n: usize, runtime: &mut Runtime) -> Result<DinoRef> {
        let arity = self.arity(&runtime.memory) as usize;

        if !self.is_constructor && arity > 0 {
            return Err(RuntimeError::EnumNotConstructor {
                enum_name: self.enum_name(&runtime.memory).to_string(),
                variant_name: self.variant_name(&runtime.memory).to_string(),
            });
        }
        if args_count != arity {
            return Err(RuntimeError::EnumWrongArity {
                enum_name: self.enum_name(&runtime.memory).to_string(),
                variant_name: self.variant_name(&runtime.memory).to_string(),
                expected: arity,
                got: args_count,
            });
        }

        let res = if arity == 0 {
            DinoRef::enum_val(self.enum_id, self.variant_id, false, 0)
        } else {
            let fields = unsafe { std::slice::from_raw_parts(runtime.memory.stack.ptr.add(args_start), arity) };
            let slot = runtime.memory.enums.alloc(fields);
            DinoRef::enum_val(self.enum_id, self.variant_id, true, slot)
        };

        runtime.memory.stack.move_sp(args_start - pop_n);
        unsafe { runtime.memory.stack.push_unchecked(res); }
        Ok(res)
    }

    #[inline(always)]
    pub fn fields<'a>(&self, memory: &'a MemoryManager) -> &'a [DinoRef] {
        if !self.indirect {
            return &[];
        }
        memory.enums.slice(self.slot)
    }

    #[inline(always)]
    pub fn arity(&self, memory: &MemoryManager) -> u8 {
        memory.enums.metas.get(self.enum_id as usize)
            .and_then(|m| m.variants.get(self.variant_id as usize))
            .map_or(0, |v| v.arity)
    }

    #[inline(always)]
    pub fn enum_name<'a>(&self, memory: &'a MemoryManager) -> &'a str {
        memory.enums.metas.get(self.enum_id as usize)
            .map_or("<enum>", |m| m.name.as_str())
    }

    #[inline(always)]
    pub fn variant_name<'a>(&self, memory: &'a MemoryManager) -> &'a str {
        memory.enums.metas.get(self.enum_id as usize)
            .and_then(|m| m.variants.get(self.variant_id as usize))
            .map_or("<variant>", |v| v.name.as_str())
    }

    pub fn get(&self, idx: i64, memory: &MemoryManager) -> Result<DinoRef> {
        let fields = self.fields(memory);
        let len = fields.len() as i64;
        let real = if idx < 0 { len + idx } else { idx };
        if real < 0 || real >= len {
            return Err(RuntimeError::EnumIndexOutOfBounds {
                enum_name: self.enum_name(memory).to_string(),
                variant_name: self.variant_name(memory).to_string(),
            });
        }
        Ok(fields[real as usize])
    }

    pub fn to_display_string(&self, memory: &MemoryManager) -> Result<String> {
        let ename = self.enum_name(memory);
        let vname = self.variant_name(memory);
        let fields = self.fields(memory);
        if fields.is_empty() {
            return Ok(format!("{}.{}", ename, vname));
        }
        let mut parts = Vec::with_capacity(fields.len());
        for &f in fields {
            parts.push(TypeConverter::to_display_string(f, memory)?);
        }
        Ok(format!("{}.{}({})", ename, vname, parts.join(", ")))
    }

    #[inline(always)]
    pub fn to_key_string(&self, memory: &MemoryManager) -> String {
        format!("{}.{}", self.enum_name(memory), self.variant_name(memory))
    }

    pub fn eq(&self, other: Self, memory: &MemoryManager) -> bool {
        if self.enum_id != other.enum_id
            || self.variant_id != other.variant_id
            || self.is_constructor != other.is_constructor
        {
            return false;
        }
        if !self.indirect {
            return true;
        }
        let fa = self.fields(memory);
        let fb = other.fields(memory);
        if fa.len() != fb.len() {
            return false;
        }
        for (&x, &y) in fa.iter().zip(fb.iter()) {
            if !Self::field_eq(x, y, memory) {
                return false;
            }
        }
        true
    }
    
    // Well, this implementation is temporary
    fn field_eq(a: DinoRef, b: DinoRef, memory: &MemoryManager) -> bool {
        if a.raw() == b.raw() {
            return true;
        }
        match (a.decode_type(), b.decode_type()) {
            (value_type::INT, value_type::FLOAT) => (a.as_int() as f64) == b.as_float(),
            (value_type::FLOAT, value_type::INT) => a.as_float() == (b.as_int() as f64),
            (value_type::FLOAT, value_type::FLOAT) => a.as_float() == b.as_float(),
            (value_type::STRING, value_type::STRING) => {
                a.as_string_unchecked().eq(b.as_string_unchecked(), memory)
            }
            (value_type::BIGINT, value_type::BIGINT) => {
                a.as_bigint_unchecked().get(memory) == b.as_bigint_unchecked().get(memory)
            }
            (value_type::ENUM, value_type::ENUM) => {
                a.as_enum_unchecked().eq(b.as_enum_unchecked(), memory)
            }
            _ => false,
        }
    }
}
