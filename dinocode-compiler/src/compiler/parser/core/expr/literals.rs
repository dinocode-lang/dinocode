// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/compiler/parser/core/expr/literals.rs
//  Desc:       Literal and interpolated string parsing utilities
//  
//  Author:     Ismael Quiroz
//  Copyright:  (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use dinocode_core::types::{Instruction, opcode};
use crate::{
    shared::types::{Token, TokenType as TT, TokenValue},
    compiler::parser::{
        errors::{ParseError, ParseErrorType},
        types::ParserContext,
        core::Parser,
    },
};

impl Parser {
    pub fn parse_literal(ctx: &mut ParserContext, token: &Token) -> Result<(), ParseError> {
        match &token.value {
            TokenValue::Integer(val) => {
                let const_idx = ctx.value_pool.get_or_create_int(*val, &mut ctx.memory_manager);
                ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, const_idx).0, Some(token));
            }
            TokenValue::Float(f) => {
                let const_idx = ctx.value_pool.get_or_create_float(*f, &mut ctx.memory_manager);
                ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, const_idx).0, Some(token));
            }
            TokenValue::BigInt(bi) => {
                let const_idx = match ctx.value_pool.get_or_create_bigint(bi, &mut ctx.memory_manager) {
                    Ok(idx) => idx,
                    Err(e) => {
                        return Err(ParseError::from_token(
                            ParseErrorType::NumericParse(e),
                            token
                        ));
                    }
                };
                ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, const_idx).0, Some(token));
            }
            TokenValue::Bool(b) => {
                let opc = if *b { opcode::TRUE } else { opcode::FALSE };
                ctx.emit(Instruction::simple_raw(opc).0, Some(token));
            }
            TokenValue::String(s) => {
                let const_idx = ctx.value_pool.get_or_create_string(s, &mut ctx.memory_manager);
                ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, const_idx).0, Some(token));
            }
            TokenValue::None => {
                ctx.emit(Instruction::simple_raw(opcode::NONE).0, Some(token));
            }
            _ => {}
        }

        Ok(())
    }

    pub fn parse_string_start(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        token: &Token,
    ) -> usize {
        let is_empty = tokens.get(i + 1).map_or(false, |t| t.typ == TT::RString);
        if is_empty {
            ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, ctx.empty_str_idx).0, Some(token));
            return i + 1;
        }

        ctx.op_stack.push(token.clone());
        ctx.counter.push(0);
        ctx.depth += 1;
        i
    }

    pub fn parse_string_end(
        ctx: &mut ParserContext,
        token: &Token,
    ) -> Result<(), ParseError> {
        Self::pop_until_delim(ctx, TT::LString, token)?;
        let count = ctx.counter.pop();
        if count >= 1 {
            ctx.emit(Instruction::new_raw(opcode::STR_BUILD, count as u32 + 1).0, Some(token));
        }
        ctx.depth -= 1;
        Ok(())
    }
}

