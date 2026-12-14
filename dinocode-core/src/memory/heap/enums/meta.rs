// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/memory/heap/enums/meta.rs
//  Desc:       Enum metadata
//  
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use crate::types::DinoRef;

#[derive(Debug, Clone)]
pub struct VariantMeta {
    pub name: String,
    pub arity: u8,
}

#[derive(Debug, Clone)]
pub struct EnumMeta {
    pub name: String,
    pub proto: DinoRef,
    pub variants: Vec<VariantMeta>,
}

