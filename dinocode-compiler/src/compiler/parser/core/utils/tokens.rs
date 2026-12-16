// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//
//  File:       src/compiler/parser/core/utils/tokens.rs
//  Desc:       General token helpers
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
        types::ParserContext,
        core::Parser,
    },
};

impl Parser {
    #[inline(always)]
    pub fn read_ident_value(token: &Token) -> Result<String, ParseError> {
        token.value.as_identifier().ok_or_else(|| ParseError::from_token(
            ParseErrorType::MissingTokenValue,
            token,
        ))
    }

    #[inline(always)]
    pub fn expect_ident_at(
        tokens: &[Token],
        idx: usize,
        fallback: &Token,
        msg: &'static str,
    ) -> Result<String, ParseError> {
        match tokens.get(idx) {
            Some(t) if t.typ == TT::Identifier => Self::read_ident_value(t),
            other => {
                let loc = other.unwrap_or(fallback);
                Err(ParseError::new(
                    ParseErrorType::ExpectedIdentifier(msg),
                    loc.line.unwrap_or(1),
                    loc.column.unwrap_or(1),
                ))
            }
        }
    }

    #[inline(always)]
    pub fn expected_token_err(
        expected: &'static str,
        found: Option<&Token>,
        fallback: &Token,
    ) -> ParseError {
        let loc = found.unwrap_or(fallback);
        ParseError::new(
            ParseErrorType::ExpectedToken(expected),
            loc.line.unwrap_or(1),
            loc.column.unwrap_or(1),
        )
    }

    #[inline(always)]
    pub fn emit_assign(ctx: &mut ParserContext, name: &str, token: &Token) -> bool {
        ctx.value_pool.get_or_create_var_name(name);
        if let Some((assign_opcode, var_idx)) = ctx.value_pool.get_var_assign_opcode(name) {
            ctx.emit(Instruction::new_raw(assign_opcode, var_idx).0, Some(token));
            ctx.emit(Instruction::simple_raw(opcode::POP).0, Some(token));
            true
        } else {
            false
        }
    }
}

