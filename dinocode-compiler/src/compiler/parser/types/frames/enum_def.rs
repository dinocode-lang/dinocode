// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/compiler/parser/types/frames/enum_def.rs
//  Desc:       Frame for parsing enum definitions
//  
//  Author:     Ismael Quiroz
//  Copyright:  (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

#[derive(Debug, Clone)]
pub struct EnumFrame {
    pub name: String,
    pub initial_depth: u32,
    pub variants: u32,
    pub methods: u32,
    pub pending_methods: Vec<(u32, u32)>,
}

