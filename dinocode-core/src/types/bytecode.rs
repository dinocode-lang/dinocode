// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
// File:       src/types/bytecode.rs
//  Desc:       Bytecode intermediate representation
//  
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use crate::{
    memory::MemoryManager,
    types::{DinoRef, UserFunction},
};

#[derive(Debug)]
pub struct Bytecode {
    pub instructions:   Vec<u32>,
    pub memory_manager: MemoryManager,
    pub const_pool:     Vec<DinoRef>,
    pub functions:      Vec<UserFunction>,
    pub global_count:   u32,
    pub main_function:  Option<DinoRef>,
}

impl Bytecode {
    pub fn new(
        instructions:   Vec<u32>,
        memory_manager: MemoryManager,
        const_pool:     Vec<DinoRef>,
        functions:      Vec<UserFunction>,
        global_count:   u32,
        main_function:  Option<DinoRef>,
    ) -> Self {
        Self {
            instructions,
            memory_manager,
            const_pool,
            functions,
            global_count,
            main_function,
        }
    }
}
