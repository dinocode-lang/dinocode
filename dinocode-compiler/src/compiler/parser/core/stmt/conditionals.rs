// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/compiler/parser/core/stmt/conditionals.rs
//  Desc:       Conditional (if, elif, else, is, in) parsing utilities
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
        types::{ParserContext, frames::CondFrame},
        core::Parser,
    },
};

impl Parser {
    pub fn parse_match_header(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        token: &Token,
    ) -> Result<usize, ParseError> {
        let typ = token.typ;
        let match_count = ctx.cond_frames.last()
            .map_or(0, |f| f.expr_count);

        if match_count == 0 {
            let err_msg = if typ == TT::Is {
                "'Is' statement outside of conditional block"
            } else {
                "'In' statement outside of conditional block"
            };
            return Err(ParseError::from_token(
                ParseErrorType::InvalidControlFlow(err_msg),
                token
            ));
        }

        let mut match_token = token.clone();
        match_token.typ = if typ == TT::Is { TT::IsMatch } else { TT::InMatch };
        ctx.op_stack.push(token.clone());
        ctx.op_stack.push(match_token);

        if tokens.get(i + 1).map_or(false, |t| t.typ == TT::Comma) {
            // The comma indicates a next argument,
            // but in this particular case we need to prevent this comma from being processed
            // in order to keep the virtual delimiter (IsMatch) still on the stack
            ctx.counter.push(1);
            Ok(i + 1)
        } else {
            ctx.counter.push(0);
            Ok(i)
        }
    }

    pub fn enter_if_block(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        top: &Token,
    ) {
        let cond_idx = ctx.instructions.len();
        let is_match = tokens.get(i + 1).map_or(false, |t| t.typ == TT::Is || t.typ == TT::In);

        if !is_match {
            ctx.emit(Instruction::new_raw(opcode::JUMP_IF_NOT, 0).0, Some(top));
        }

        ctx.cond_frames.push(CondFrame {
            cond_jump: if is_match { None } else { Some(cond_idx) },
            exit_jumps: Vec::new(),
            if_jumps: Vec::new(),
            current_type: top.typ,
            loop_start: None,
            temp_vars_to_cleanup: Vec::new(),
            loop_key_var: None,
            expr_count: ctx.counter.get(),
            count: 0,
            pop_at_end: false,
        });
    }

    pub fn enter_elif_else_block(ctx: &mut ParserContext, top: &Token) {
        let typ = top.typ;
        if let Some(frame) = ctx.cond_frames.last_mut() {
            frame.current_type = typ;
            if typ == TT::Elif {
                frame.cond_jump = Some(ctx.instructions.len());
                ctx.emit(Instruction::new_raw(opcode::JUMP_IF_NOT, 0).0, Some(top));
            } else {
                frame.cond_jump = None;
            }
        }
    }

    pub fn enter_match_block(
        ctx: &mut ParserContext,
        top: &Token,
        token: &Token,
    ) -> Result<(), ParseError> {
        let typ = top.typ;
        if typ != TT::Is && typ != TT::In {
            /*
            * Shadowing of 'Is' by 'IsMatch'
            * ------------------------------------------------
            * The virtual delimiter 'IsMatch' duplicates itself for each matching case, 
            * meaning that in the previous pop_to_delim() it was auto-inserted.
            * 
            * It is necessary to manually discard the 'Is' delimiter.
            */
            ctx.op_stack.pop();
        }

        // Last Matching value
        ctx.emit(Instruction::new_raw(opcode::DUP, 0).0, Some(token));
        let opc = if typ == TT::Is || typ == TT::IsMatch { opcode::EQ } else { opcode::IN };
        ctx.emit(Instruction::simple_raw(opc).0, Some(token));

        let mut jump_idx = ctx.instructions.len();
        ctx.emit(Instruction::new_raw(opcode::JUMP_IF_NOT, 0).0, Some(token));

        let count = ctx.counter.pop();
        if count == 0 {
            return Err(ParseError::from_token(
                ParseErrorType::EmptyMatchComparison,
                top
            ));
        }

        if let Some(f) = ctx.cond_frames.last_mut() {
            f.cond_jump = Some(jump_idx);
            f.current_type = typ;
            f.count = 1;
            f.pop_at_end = true;
            let mut expr_count = f.expr_count;
            let is_single_match = if expr_count == 1 {
                true
            } else if expr_count == count {
                f.exit_jumps.extend(f.if_jumps.clone());
                false
            } else {
                return Err(ParseError::from_token(
                    ParseErrorType::MatchCorrespondenceError { expected_values: expr_count, actual_values: count },
                    top
                ));
            };

            f.if_jumps.push(jump_idx);

            expr_count += 1;    // REF_1 REF_2 DUP(2) EQ JUMP_IF*
            jump_idx += 1;      // After last JUMP_IF_NOT
            for if_idx in &f.if_jumps {
                let idx = *if_idx;
                let dup_idx = idx - 2;
                ctx.instructions[dup_idx] = Instruction(ctx.instructions[dup_idx]).with_payload((expr_count - 1) as u32).0;
                if is_single_match {
                    ctx.instructions[idx] = Instruction(ctx.instructions[idx]).with_payload(jump_idx as u32).0;
                } else {
                    ctx.instructions[idx] = Instruction::new_raw(opcode::JUMP_IF_NOT, 0).0;
                    expr_count -= 1;
                }
            }
            f.if_jumps.clear();
        }

        Ok(())
    }

    pub fn finish_conditional(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        token: &Token,
    ) {
        let next_is_continuation = tokens.get(i + 1).map_or(false, |t|
            matches!(t.typ, TT::Elif | TT::Else | TT::Is | TT::In)
        );

        let (cond_jump, is_else) = ctx.cond_frames.last()
            .map(|f| (
                f.cond_jump,
                f.current_type == TT::Else
            ))
            .unwrap_or((None, false));

        if !is_else && next_is_continuation {
            let exit_idx = ctx.instructions.len();
            ctx.emit(Instruction::new_raw(opcode::JUMP, 0).0, Some(token));
            if let Some(frame) = ctx.cond_frames.last_mut() {
                frame.exit_jumps.push(exit_idx);
            }
        }

        if let Some(idx) = cond_jump {
            let target = ctx.instructions.len() as u32;
            ctx.instructions[idx] = Instruction(ctx.instructions[idx]).with_payload(target).0;
        }

        if !next_is_continuation {
            let final_pos = ctx.instructions.len() as u32;
            if let Some(frame) = ctx.cond_frames.last_mut() {
                for exit_idx in &frame.exit_jumps {
                    ctx.instructions[*exit_idx] = Instruction(ctx.instructions[*exit_idx]).with_payload(final_pos).0;
                }

                if frame.count > 0 {
                    /*
                    * CondFrame Lifecycle
                    * ------------------------------
                    * In blocks like If-Is, a unique situation arises where a parent 
                    * conditional block (If) and its child block (Is) share a single CondFrame. 
                    * 
                    * For these cases, the count can be incremented to maintain the 
                    * frame until returning to the parent's Dedent.
                    */
                    frame.count -= 1;
                } else {
                    if frame.pop_at_end {
                        // If-Is uses: REF_1 REF_2 DUP(2) EQ JUMP_IF*
                        // POP is needed to clean up REF_1 at the end of the block
                        ctx.emit(Instruction::simple_raw(opcode::POP).0, Some(token));
                    }
                    ctx.cond_frames.pop();
                }
                ctx.counter.pop();
            }
        }
    }
}

