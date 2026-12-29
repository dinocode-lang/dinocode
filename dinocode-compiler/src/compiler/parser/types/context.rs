// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/compiler/parser/utils/context.rs
//  Desc:       Parser context for managing state during parsing.
//  
//  Author:     Ismael Quiroz
//  Copyright:  (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use dinocode_core::{
    utils::{
        value_pool::ValuePool,
        source_map::SourceMap,
    },
    memory::MemoryManager,
    native::bytecode::get_bytecode,
    types::DinoRef,
};
use crate::compiler::parser::types::frames::{
    CondFrame,
    FuncFrame,
    ArrayFrame,
    ObjectFrame,
    FunctionDefFrame,
    ClassFrame,
    EnumFrame,
    GroupFrame,
    LogicFrame,
};
use crate::shared::{
    types::Token,
    utils::{Counter, TypeResolver},
};

pub struct ParserContext<'a> {
    pub instructions: Vec<u32>,
    pub source_map: SourceMap,
    pub memory_manager: MemoryManager,
    pub value_pool: ValuePool,
    pub op_stack: Vec<Token>,
    pub cond_frames: Vec<CondFrame>,
    pub logic_frames: Vec<LogicFrame>,
    pub func_frames: Vec<FuncFrame>,
    pub function_def_frames: Vec<FunctionDefFrame>,
    pub array_frames: Vec<ArrayFrame>,
    pub object_frames: Vec<ObjectFrame>,
    pub class_frames: Vec<ClassFrame>,
    pub enum_frames: Vec<EnumFrame>,
    pub group_frames: Vec<GroupFrame>,
    pub type_resolver: TypeResolver,
    pub counter: Counter,
    pub source: &'a str,
    pub allow_main: bool,
    pub main_function: Option<DinoRef>,
    pub depth: u32,
    pub empty_str_idx: u32,
    pub one_idx: u32,
}

impl<'a> ParserContext<'a> {
    pub fn new(tokens_len: usize, source: &'a str) -> Self {
        let bytecode = get_bytecode();
        let mut instructions = Vec::with_capacity(bytecode.map_or(0, |b| b.instructions.len()) + tokens_len);
        let mut memory_manager = MemoryManager::new();
        let mut value_pool = ValuePool::with_capacity(tokens_len / 4);
        if let Some(b) = bytecode {
            instructions.extend_from_slice(b.instructions);
            value_pool.seed_bytecode(b, &mut memory_manager);
        }

        // Pre-allocate common constants
        let empty_str_idx = value_pool.get_or_create_string("", &mut memory_manager);
        let one_idx = value_pool.get_or_create_int(1, &mut memory_manager);

        Self {
            instructions,
            source_map: SourceMap::new(),
            memory_manager,
            value_pool,
            op_stack: Vec::with_capacity(32),
            cond_frames: Vec::with_capacity(8),
            logic_frames: Vec::with_capacity(8),
            func_frames: Vec::with_capacity(16),
            function_def_frames: Vec::with_capacity(16),
            array_frames: Vec::with_capacity(16),
            object_frames: Vec::with_capacity(16),
            class_frames: Vec::with_capacity(16),
            enum_frames: Vec::with_capacity(16),
            group_frames: Vec::with_capacity(16),
            type_resolver: TypeResolver::new(),
            counter: Counter::new(),
            source,
            allow_main: true,
            main_function: None,
            depth: 0,
            empty_str_idx,
            one_idx,
        }
    }

    pub fn call_with_depth(&mut self) -> Option<FuncFrame> {
        self.func_frames.last().filter(|f| f.depth == self.depth)?;
        self.func_frames.pop()
    }

    pub fn object_with_depth(&mut self) -> Option<ObjectFrame> {
        self.object_frames.last().filter(|f| f.depth == self.depth)?;
        self.object_frames.pop()
    }

    pub fn array_with_depth(&mut self) -> Option<ArrayFrame> {
        self.array_frames.last().filter(|f| f.depth == self.depth)?;
        self.array_frames.pop()
    }

    pub fn group_with_depth(&mut self) -> Option<GroupFrame> {
        self.group_frames.last().filter(|f| f.depth == self.depth)?;
        self.group_frames.pop()
    }

    pub fn is_call_depth(&self) -> bool {
        self.func_frames.last().map_or(false, |f| f.depth == self.depth)
    }

    pub fn is_object_depth(&self) -> bool {
        self.object_frames.last().map_or(false, |f| f.depth == self.depth)
    }

    pub fn is_array_depth(&self) -> bool {
        self.array_frames.last().map_or(false, |f| f.depth == self.depth)
    }

    pub fn is_group_depth(&self) -> bool {
        self.group_frames.last().map_or(false, |f| f.depth == self.depth)
    }

    pub fn is_logic_depth(&self) -> bool {
        self.logic_frames.last().map_or(false, |f| f.depth == self.depth)
    }

    pub fn is_lambda_depth(&self) -> bool {
        self.function_def_frames.last().map_or(false, |f| f.is_lambda && f.initial_depth == self.depth)
    }

    pub fn is_class_depth(&self) -> bool {
        self.class_frames.last().map_or(false, |f| self.depth == f.initial_depth + 1)
    }

    pub fn is_enum_depth(&self) -> bool {
        self.enum_frames.last().map_or(false, |f| self.depth == f.initial_depth + 1)
    }

    pub fn is_nested_class(&self) -> bool {
        self.class_frames.get(self.class_frames.len() - 2)
            .map_or(false, |parent_frame| self.depth - 1 == parent_frame.initial_depth)
    }

    pub fn allow_pop_end(&self) -> bool {
        !self.is_class_depth() && !self.is_enum_depth()
    }

    pub fn emit(&mut self, inst: u32, token: Option<&Token>) {
        if let Some(tok) = token {
            let line = tok.line.unwrap_or(0) as usize;
            let col = tok.column.unwrap_or(0) as usize;
            
            if line > 0 && col > 0 {
                self.source_map.insert_mapping(self.instructions.len(), line, col);
            }
        }
        self.instructions.push(inst);
    }
}
