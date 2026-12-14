// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/memory/heap/enums/pool.rs
//  Desc:       Enum pool allocator
//  
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use crate::types::DinoRef;
use super::meta::{EnumMeta, VariantMeta};

#[derive(Debug, Clone, Copy)]
pub struct EnumSlot {
    pub offset: u32,
    pub arity: u8,
    pub alive: bool,
    pub marked: bool,
}

#[derive(Debug)]
pub struct EnumPool {
    pub metas: Vec<EnumMeta>,
    pub slots: Vec<DinoRef>,
    pub headers: Vec<EnumSlot>,
    free_by_arity: Vec<Vec<u32>>,
}

impl EnumPool {
    pub fn new() -> Self {
        Self {
            metas: Vec::new(),
            slots: Vec::new(),
            headers: Vec::new(),
            free_by_arity: Vec::new(),
        }
    }

    pub fn register(&mut self, name: String, proto: DinoRef, variants: Vec<VariantMeta>) -> u16 {
        let id = self.metas.len() as u16;
        self.metas.push(EnumMeta { name, proto, variants });
        id
    }

    pub fn alloc(&mut self, fields: &[DinoRef]) -> u32 {
        let arity = fields.len();
        if arity < self.free_by_arity.len() {
            if let Some(idx) = self.free_by_arity[arity].pop() {
                let h = &mut self.headers[idx as usize];
                let start = h.offset as usize;
                self.slots[start..start + arity].copy_from_slice(fields);
                h.alive = true;
                h.marked = false;
                return idx;
            }
        }
        let offset = self.slots.len() as u32;
        self.slots.extend_from_slice(fields);
        let idx = self.headers.len() as u32;
        self.headers.push(EnumSlot {
            offset,
            arity: arity as u8,
            alive: true,
            marked: false,
        });
        idx
    }

    #[inline(always)]
    pub fn slice(&self, slot_idx: u32) -> &[DinoRef] {
        let Some(h) = self.headers.get(slot_idx as usize) else {
            return &[];
        };
        if !h.alive {
            return &[];
        }
        let start = h.offset as usize;
        &self.slots[start..start + h.arity as usize]
    }

    #[inline(always)]
    pub fn mark(&mut self, slot_idx: u32) -> Option<(usize, usize)> {
        let h = self.headers.get_mut(slot_idx as usize)?;
        if !h.alive || h.marked {
            return None;
        }
        h.marked = true;
        Some((h.offset as usize, h.arity as usize))
    }

    pub fn sweep(&mut self) {
        for (idx, h) in self.headers.iter_mut().enumerate() {
            if h.alive {
                if h.marked {
                    h.marked = false;
                } else {
                    h.alive = false;
                    let arity = h.arity as usize;
                    if self.free_by_arity.len() <= arity {
                        self.free_by_arity.resize_with(arity + 1, Vec::new);
                    }
                    self.free_by_arity[arity].push(idx as u32);
                }
            }
        }
    }
}
