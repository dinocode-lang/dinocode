// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/compiler/parser/core/expr/collections.rs
//  Desc:       Parentheses, array, object, and interpolation group parsing
//  
//  Author:     Ismael Quiroz
//  Copyright:  (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use dinocode_core::types::{Instruction, opcode};
use crate::{
    shared::{
        types::{Token, TokenType as TT},
        utils::Operators,
    },
    compiler::parser::{
        errors::{ParseError, ParseErrorType},
        types::{
            ParserContext,
            frames::{ArrayFrame, FuncFrame, GroupFrame, ObjectFrame},
        },
        core::Parser,
    },
};

impl Parser {
    pub fn parse_group_open(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        token: &Token,
    ) {
        ctx.counter.push(0);
        ctx.depth += 1;
        ctx.op_stack.push(token.clone());
        if !ctx.is_call_depth() {
            let is_dynamic_call = Self::is_continuous(i, tokens);
            if is_dynamic_call {
                ctx.func_frames.push(FuncFrame {
                    name: None,
                    depth: ctx.depth,
                    output_len: ctx.instructions.len(),
                    is_method: false,
                    is_dollar: false,
                    is_explicit_call: true,
                });
            } else {
                ctx.group_frames.push(GroupFrame {
                    depth: ctx.depth,
                    output_len: ctx.instructions.len(),
                });
            }
        }
    }

    pub fn parse_group_close(
        ctx: &mut ParserContext,
        token: &Token,
    ) -> Result<(), ParseError> {
        let count = ctx.counter.pop();
        Self::pop_until_delim(ctx, TT::LParen, token)?;
        if let Some(f) = ctx.call_with_depth() {
            let args = if !f.is_dollar && ctx.instructions.len() > f.output_len { count + 1 } else { count };
            Self::create_function_call(ctx, args, f.is_method)?;
        } else if let Some(frame) = ctx.group_with_depth() {
            if ctx.instructions.len() == frame.output_len {
                return Err(ParseError::from_token(
                    ParseErrorType::ExpectedExpression("()"),
                    token
                ));
            }
        }

        ctx.depth -= 1;
        Ok(())
    }

    pub fn parse_brace_expr_open(
        ctx: &mut ParserContext,
        token: &Token,
    ) {
        ctx.counter.push(0);
        ctx.depth += 1;
        ctx.op_stack.push(token.clone());
        ctx.group_frames.push(GroupFrame {
            depth: ctx.depth,
            output_len: ctx.instructions.len(),
        });
    }

    pub fn parse_brace_expr_close(
        ctx: &mut ParserContext,
        token: &Token,
    ) -> Result<(), ParseError> {
        ctx.counter.pop();
        if let Some(frame) = ctx.group_with_depth() {
            if ctx.instructions.len() == frame.output_len {
                return Err(ParseError::from_token(
                    ParseErrorType::ExpectedExpression("${}"),
                    token
                ));
            }
        }
        Self::pop_until_delim(ctx, TT::LBraceExpr, token)?;
        ctx.depth -= 1;
        Ok(())
    }

    pub fn parse_array_open(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        token: &Token,
    ) {
        ctx.op_stack.push(token.clone());
        ctx.counter.push(0);
        ctx.depth += 1;
        let create = !Self::is_continuous(i, tokens);
        ctx.array_frames.push(ArrayFrame {
            depth: ctx.depth,
            output_len: ctx.instructions.len(),
            create,
        });
    }

    pub fn parse_array_close(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        token: &Token,
    ) -> Result<(), ParseError> {
        Self::pop_until_delim(ctx, TT::LBracket, token)?;
        if let Some(a) = ctx.array_with_depth() {
            let count = ctx.counter.pop() + if ctx.instructions.len() > a.output_len { 1 } else { 0 };
            if a.create {
                ctx.emit(Instruction::new_raw(opcode::MAKE_ARRAY, count as u32).0, Some(token));
            } else {
                let next_is_assign = tokens.get(i + 1).map_or(false, |t| Operators::is_assign_token(t.typ));
                if !next_is_assign {
                    ctx.emit(Instruction::simple_raw(opcode::GET_INDEX).0, Some(token));
                }
            }
        }
        ctx.depth -= 1;
        Ok(())
    }

    pub fn parse_object_open(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        token: &Token,
    ) {
        ctx.op_stack.push(token.clone());
        ctx.counter.push(0);
        ctx.depth += 1;
        let create = !Self::is_continuous(i, tokens);
        ctx.object_frames.push(ObjectFrame {
            depth: ctx.depth,
            output_len: ctx.instructions.len(),
            create,
        });
    }

    pub fn parse_object_close(
        ctx: &mut ParserContext,
        token: &Token,
    ) -> Result<(), ParseError> {
        Self::pop_until_delim(ctx, TT::LBrace, token)?;
        if let Some(o) = ctx.object_with_depth() {
            let count = ctx.counter.pop() + if ctx.instructions.len() > o.output_len { 1 } else { 0 };
            if o.create {
                ctx.emit(Instruction::new_raw(opcode::MAKE_OBJECT, count as u32).0, Some(token));
            }
        }
        ctx.depth -= 1;
        Ok(())
    }
}

