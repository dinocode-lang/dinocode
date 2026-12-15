// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/compiler/parser/core/stmt/enums.rs
//  Desc:       Enum parsing utilities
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
        types::{ParserContext, EnumFrame},
        core::Parser,
    },
};

impl Parser {
    pub fn parse_enum_header(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        token: &Token,
    ) -> Result<usize, ParseError> {
        let name = tokens.get(i + 1)
            .and_then(|t| t.value.as_identifier())
            .ok_or_else(|| ParseError::from_token(
                ParseErrorType::ExpectedIdentifier("enum name"),
                tokens.get(i + 1).unwrap_or(token),
            ))?;

        ctx.value_pool.get_or_create_var_name(&name);

        if ctx.is_class_depth() {
            let key_idx = ctx.value_pool.get_or_create_key(&name, true, &mut ctx.memory_manager);
            ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, key_idx).0, Some(token));
            if let Some(cf) = ctx.class_frames.last_mut() {
                cf.count += 1;
            }
        }

        let name_idx = ctx.value_pool.get_or_create_string(&name, &mut ctx.memory_manager);
        ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, name_idx).0, Some(token));

        ctx.enum_frames.push(EnumFrame {
            name,
            initial_depth: ctx.depth,
            variants: 0,
            methods: 0,
            pending_methods: Vec::new(),
        });

        Ok(i + 1)
    }

    pub fn parse_enum_variant(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
    ) -> Result<usize, ParseError> {
        let token = &tokens[i];
        let v_name = token.as_identifier()
            .ok_or_else(|| ParseError::from_token(
                ParseErrorType::ExpectedIdentifier("enum variant name"),
                token,
            ))?;

        let mut arity: u32 = 0;
        let mut in_parens = false;
        let mut closed_parens = false;
        let mut j = i + 1;
        while let Some(t) = tokens.get(j) {
            match t.typ {
                TT::End | TT::Dedent | TT::Indent => break,
                TT::Comma => {
                    if closed_parens {
                        return Err(ParseError::from_token(
                            ParseErrorType::UnexpectedTokenAfterEnumVariant { variant: v_name },
                            t,
                        ));
                    }
                }
                TT::LParen => {
                    if in_parens || closed_parens || arity > 0 {
                        return Err(ParseError::from_token(
                            ParseErrorType::UnexpectedLParenInEnumVariant { variant: v_name },
                            t,
                        ));
                    }
                    in_parens = true;
                }
                TT::RParen => {
                    if !in_parens {
                        return Err(ParseError::from_token(
                            ParseErrorType::MismatchedDelimiter("mismatched delimiter"),
                            t,
                        ));
                    }
                    in_parens = false;
                    closed_parens = true;
                }
                TT::Identifier => {
                    if closed_parens {
                        return Err(ParseError::from_token(
                            ParseErrorType::UnexpectedTokenAfterEnumVariant { variant: v_name },
                            t,
                        ));
                    }
                    arity += 1;
                }
                _ => {
                    return Err(ParseError::from_token(
                        ParseErrorType::InvalidEnumVariantField { variant: v_name },
                        t,
                    ));
                }
            }
            j += 1;
        }

        if in_parens {
            return Err(ParseError::from_token(
                ParseErrorType::ExpectedToken(")"),
                tokens.get(j - 1).unwrap_or(token),
            ));
        }

        if arity > 255 {
            return Err(ParseError::from_token(
                ParseErrorType::TooManyEnumVariantFields { variant: v_name, count: arity },
                token,
            ));
        }

        let name_idx = ctx.value_pool.get_or_create_string(&v_name, &mut ctx.memory_manager);
        ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, name_idx).0, Some(token));

        let arity_idx = ctx.value_pool.get_or_create_int(arity as i64, &mut ctx.memory_manager);
        ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, arity_idx).0, Some(token));

        if let Some(ef) = ctx.enum_frames.last_mut() {
            ef.variants += 1;
        }

        Ok(j - 1)
    }

    pub fn finish_enum(ctx: &mut ParserContext, token: &Token) -> Result<bool, ParseError> {
        let should_close = ctx.enum_frames.last().map_or(false, |ef| ctx.depth == ef.initial_depth);
        if !should_close {
            return Ok(false);
        }

        let ef = ctx.enum_frames.pop().unwrap();
        for (key_idx, fn_idx) in ef.pending_methods {
            ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, key_idx).0, Some(token));
            ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, fn_idx).0, Some(token));
        }

        let payload = ((ef.variants & 0xFFF) << 12) | (ef.methods & 0xFFF);
        ctx.emit(Instruction::new_raw(opcode::MAKE_ENUM, payload).0, Some(token));

        if !ctx.is_class_depth() {
            ctx.value_pool.get_or_create_var_name(&ef.name);
            if let Some((op, idx)) = ctx.value_pool.get_var_assign_opcode(&ef.name) {
                ctx.emit(Instruction::new_raw(op, idx).0, Some(token));
                ctx.emit(Instruction::simple_raw(opcode::POP).0, Some(token));
            }
        }

        Ok(true)
    }
}
