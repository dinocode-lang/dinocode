// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/compiler/parser/core/stmt/classes.rs
//  Desc:       Class parsing utilities
//  
//  Author:     Ismael Quiroz
//  Copyright:  (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use dinocode_core::types::{Instruction, opcode};
use crate::{
    shared::types::{Token, TokenType as TT},
    compiler::parser::{
        errors::{ParseError, ParseErrorType},
        types::{ParserContext, frames::ClassFrame},
        core::Parser,
    },
};

impl Parser {
    pub fn parse_class_header(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        token: &Token,
    ) -> Result<usize, ParseError> {
        let class_name = tokens.get(i + 1)
            .and_then(|t| t.value.as_identifier())
            .ok_or_else(|| ParseError::from_token(ParseErrorType::ExpectedIdentifier("class name"), token))?;

        ctx.value_pool.get_or_create_var_name(&class_name);

        let is_nested = ctx.is_class_depth();

        if is_nested {
            let const_idx = ctx.value_pool.get_or_create_key(&class_name, true, &mut ctx.memory_manager);
            ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, const_idx).0, Some(token));
            if let Some(parent_cf) = ctx.class_frames.last_mut() {
                parent_cf.count += 1;
            }
        }

        let parent_info = match (tokens.get(i + 2), tokens.get(i + 3)) {
            (Some(comma_token), Some(parent_token))
                if comma_token.typ == TT::Comma && parent_token.typ == TT::Identifier => {
                if let Some(parent_name) = parent_token.value.as_identifier() {
                    Some((parent_name, parent_token, i + 3))
                } else { None }
            }
            _ => None,
        };

        let next_i = if let Some((parent_name, parent_token, next_i)) = parent_info {
            Self::resolve_prototype(ctx, &parent_name, &parent_token)?;
            next_i
        } else {
            ctx.emit(Instruction::simple_raw(opcode::NONE).0, Some(token));
            i + 1
        };

        ctx.class_frames.push(ClassFrame {
            name: class_name,
            start_ip: ctx.instructions.len(),
            end_ip: 0,
            initial_depth: ctx.depth,
            count: 0,
        });

        Ok(next_i)
    }

    pub fn finish_class(ctx: &mut ParserContext, token: &Token) -> Result<bool, ParseError> {
        let Some(cf) = ctx.class_frames.last_mut().filter(|cf| ctx.depth == cf.initial_depth) else {
            return Ok(false);
        };

        let (count, c_name) = (cf.count, cf.name.clone());
        cf.end_ip = ctx.instructions.len();
        ctx.emit(Instruction::new_raw(opcode::MAKE_CLASS, count).0, Some(token));

        let is_nested = ctx.is_nested_class();

        if !is_nested {
            ctx.value_pool.get_or_create_var_name(&c_name);
            if let Some((op, idx)) = ctx.value_pool.get_var_assign_opcode(&c_name) {
                ctx.emit(Instruction::new_raw(op, idx).0, Some(token));
                ctx.emit(Instruction::simple_raw(opcode::POP).0, Some(token));
            }
        }

        ctx.class_frames.pop();
        Ok(true)
    }
}

