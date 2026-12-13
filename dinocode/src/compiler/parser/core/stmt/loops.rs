// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/compiler/parser/core/stmt/loops.rs
//  Desc:       Loop (while, for, break, continue) parsing utilities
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
        types::{ParserContext, frames::CondFrame},
        core::Parser,
    },
};

impl Parser {
    pub fn parse_while_header(ctx: &mut ParserContext, token: &Token) {
        let loop_start = ctx.instructions.len();
        ctx.cond_frames.push(CondFrame {
            cond_jump: None,
            exit_jumps: Vec::new(),
            if_jumps: Vec::new(),
            current_type: token.typ,
            loop_start: Some(loop_start),
            temp_vars_to_cleanup: Vec::new(),
            expr_count: 0,
            count: 0,
            pop_at_end: false,
        });

        ctx.op_stack.push(token.clone());
    }

    pub fn parse_for_header(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        token: &Token,
    ) -> Result<usize, ParseError> {
        let var_token = tokens.get(i + 1);
        let var_name = match var_token {
            Some(t) if matches!(t.typ, TT::Identifier) => t.value.as_identifier().ok_or_else(|| ParseError::from_token(
                ParseErrorType::MissingTokenValue,
                t
            ))?,
            _ => return Err(ParseError::new(
                ParseErrorType::ExpectedIdentifier("identifier after 'for'"),
                var_token.and_then(|t| t.line).unwrap_or(token.line.unwrap_or(1)),
                var_token.and_then(|t| t.column).unwrap_or(token.column.unwrap_or(1))
            )),
        };

        let in_token = tokens.get(i + 3);   // TT::Comma, TT::In
        if !matches!(in_token, Some(t) if matches!(t.typ, TT::In)) {
            return Err(ParseError::new(
                ParseErrorType::ExpectedToken("in"),
                in_token.and_then(|t| t.line).unwrap_or(token.line.unwrap_or(1)),
                in_token.and_then(|t| t.column).unwrap_or(token.column.unwrap_or(1))
            ));
        }

        ctx.value_pool.get_or_create_var_name(&var_name);

        ctx.cond_frames.push(CondFrame {
            cond_jump: None,
            exit_jumps: Vec::new(),
            if_jumps: Vec::new(),
            current_type: token.typ,
            loop_start: None,
            temp_vars_to_cleanup: Vec::new(),
            expr_count: 0,
            count: 0,
            pop_at_end: false,
        });

        let mut for_token = token.clone();
        for_token.value = TokenValue::String(var_name);
        ctx.op_stack.push(for_token);

        Ok(i + 3)
    }

    pub fn handle_break_statement(ctx: &mut ParserContext, token: &Token) -> Result<(), ParseError> {
        let loop_frame_idx = ctx.cond_frames.iter().rposition(|f| {
            f.current_type == TT::While || f.current_type == TT::For
        });

        if loop_frame_idx.is_none() {
            return Err(ParseError::from_token(
                ParseErrorType::InvalidControlFlow("break statement outside a loop"),
                token
            ));
        }

        let break_idx = ctx.instructions.len();
        ctx.emit(Instruction::new_raw(opcode::JUMP, 0).0, Some(token));

        if let Some(idx) = loop_frame_idx {
            ctx.cond_frames[idx].exit_jumps.push(break_idx);
        }

        Ok(())
    }

    pub fn handle_continue_statement(ctx: &mut ParserContext, token: &Token) -> Result<(), ParseError> {
        let loop_frame = ctx.cond_frames.iter().rev().find(|f| {
            (f.current_type == TT::While || f.current_type == TT::For) && f.loop_start.is_some()
        });

        if loop_frame.is_none() {
            return Err(ParseError::from_token(
                ParseErrorType::InvalidControlFlow("continue statement outside a loop"),
                token
            ));
        }

        let target = loop_frame.unwrap().loop_start.unwrap();
        ctx.emit(Instruction::new_raw(opcode::JUMP, target as u32).0, Some(token));

        Ok(())
    }

    pub fn enter_while_block(ctx: &mut ParserContext, top: &Token) {
        let cond_idx = ctx.instructions.len();
        ctx.emit(Instruction::new_raw(opcode::JUMP_IF_NOT, 0).0, Some(top));
        if let Some(frame) = ctx.cond_frames.last_mut() {
            frame.cond_jump = Some(cond_idx);
            frame.temp_vars_to_cleanup = Vec::new();
        }
    }

    pub fn enter_for_block(ctx: &mut ParserContext, top: &Token) -> Result<(), ParseError> {
        // [target, index, limit, step]
        let iter_var = ctx.value_pool.allocate_temp_var();
        let _iter_idx = ctx.value_pool.allocate_temp_var();
        let _iter_limit = ctx.value_pool.allocate_temp_var();
        let _iter_step = ctx.value_pool.allocate_temp_var();

        if let Some((_assign_opcode, iter_var_idx)) = ctx.value_pool.get_var_assign_opcode(&iter_var) {
            ctx.emit(Instruction::new_raw(opcode::FOR_INIT, iter_var_idx).0, Some(top));

            if let Some(frame) = ctx.cond_frames.last_mut() {
                frame.temp_vars_to_cleanup.push((opcode::FOR_DROP, iter_var_idx));
            }
        }

        let loop_start = ctx.instructions.len();

        if let Some((_access_opcode, iter_var_idx)) = ctx.value_pool.get_var_access_opcode(&iter_var) {
            ctx.emit(Instruction::new_raw(opcode::FOR_ITER, iter_var_idx).0, Some(top));
        }

        let exit_jump_idx = ctx.instructions.len();
        ctx.emit(Instruction::new_raw(opcode::JUMP_IF_NOT, 0).0, Some(top));

        let var_name = top.value.as_str().ok_or_else(|| ParseError::from_token(
            ParseErrorType::MissingTokenValue,
            top
        ))?.to_string();
        ctx.value_pool.get_or_create_var_name(&var_name);

        if let Some((assign_opcode, var_idx)) = ctx.value_pool.get_var_assign_opcode(&var_name) {
            ctx.emit(Instruction::new_raw(assign_opcode, var_idx).0, Some(top));
            ctx.emit(Instruction::simple_raw(opcode::POP).0, Some(top));
        }

        if let Some(frame) = ctx.cond_frames.last_mut() {
            frame.loop_start = Some(loop_start);
            frame.cond_jump = Some(exit_jump_idx);
        }

        Ok(())
    }

    pub fn finish_loop(ctx: &mut ParserContext, token: &Token) -> bool {
        let (is_loop, loop_start, cond_jump, temp_vars_to_cleanup) = ctx.cond_frames.last()
            .filter(|f| f.current_type == TT::While || f.current_type == TT::For)
            .map(|f| (true, f.loop_start, f.cond_jump, f.temp_vars_to_cleanup.clone()))
            .unwrap_or((false, None, None, Vec::new()));

        if !is_loop {
            return false;
        }

        if let Some(l_start) = loop_start {
            ctx.emit(Instruction::new_raw(opcode::JUMP, l_start as u32).0, Some(token));
        }

        // Patch exit jump
        let target_idx = ctx.instructions.len();
        if let Some(cond_idx) = cond_jump {
            ctx.instructions[cond_idx] = Instruction(ctx.instructions[cond_idx]).with_payload(target_idx as u32).0;
        }

        // Generate cleanup code for temporary variables
        if !temp_vars_to_cleanup.is_empty() {
            for (drop_opcode, var_idx) in temp_vars_to_cleanup {
                ctx.emit(Instruction::new_raw(drop_opcode, var_idx).0, Some(token));
            }
        }

        // Patch breaks
        if let Some(final_frame) = ctx.cond_frames.pop() {
            for exit_idx in final_frame.exit_jumps {
                ctx.instructions[exit_idx] = Instruction(ctx.instructions[exit_idx]).with_payload(target_idx as u32).0;
            }
        }

        true
    }
}

