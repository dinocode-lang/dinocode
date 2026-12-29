// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/compiler/parser/core/parser.rs
//  Desc:       Handles parsing of tokens into bytecode.
//  
//  Author:     Ismael Quiroz
//  Copyright:  (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use dinocode_core::{
    types::{
        opcode,
        Instruction,
        Bytecode,
    },
    utils::source_map::SourceMap,
};
use crate::{
    shared::types::{
        TokenType,
        Token,
    },
    compiler::parser::{
        errors::ParseError,
        types::ParserContext,
    },
};

use TokenType as TT;

pub struct Parser;

impl Parser {
    pub const STACK_DELIMITERS: [TokenType; 18] = [
        TT::LParen, TT::LBracket, TT::LBrace, TT::LString, TT::LBraceExpr,
        TT::Indent, TT::End, TT::If, TT::Else, TT::Elif, TT::While, TT::For,
        TT::Return, TT::Break, TT::Continue, TT::Class, TT::Is, TT::In,
    ];

    pub fn compile(tokens: &[Token], source: &str) -> Result<(Bytecode, SourceMap), ParseError> {
        let mut main = true;
        let mut i = 0;
        let tokens_len = tokens.len();
        let mut ctx = ParserContext::new(tokens_len, source);

        while i < tokens_len {
            let token = &tokens[i];
            let typ = token.typ;

            match typ {
                _ if ctx.is_enum_depth() && !matches!(typ, TT::Indent | TT::Dedent | TT::End | TT::Function) => {
                    i = Self::parse_enum_variant(&mut ctx, tokens, i)?;
                }

                TT::Integer | TT::BigInt | TT::Float | TT::Bool | TT::String => {
                    Self::parse_literal(&mut ctx, token)?;
                }

                TT::Identifier => {
                    i = Self::parse_identifier(&mut ctx, tokens, i, main, token)?;
                }

                TT::DollarCall | TT::DotAccess => {
                    Self::resolve_identifier(token, tokens, i, main, &mut ctx)?;
                }

                TT::Comma => {
                    Self::pop_to_any_delim(&mut ctx)?;
                    ctx.counter.add();
                }

                TT::Op(op) => {
                    i = Self::resolve_operator(op, token, tokens, i, &mut ctx, source)?;
                }

                TT::LParen => Self::parse_group_open(&mut ctx, tokens, i, token),
                TT::RParen => Self::parse_group_close(&mut ctx, token)?,

                TT::LBraceExpr => Self::parse_brace_expr_open(&mut ctx, token),
                TT::RBraceExpr => Self::parse_brace_expr_close(&mut ctx, token)?,

                TT::LBracket => Self::parse_array_open(&mut ctx, tokens, i, token),
                TT::RBracket => Self::parse_array_close(&mut ctx, tokens, i, token)?,

                TT::LBrace => Self::parse_object_open(&mut ctx, tokens, i, token),
                TT::RBrace => Self::parse_object_close(&mut ctx, token)?,

                TT::LString => {
                    i = Self::parse_string_start(&mut ctx, tokens, i, token);
                }
                TT::RString => Self::parse_string_end(&mut ctx, token)?,

                TT::If | TT::Elif | TT::Else => {
                    ctx.op_stack.push(token.clone());
                    ctx.counter.push(0);
                }

                TT::Is | TT::In => {
                    i = Self::parse_match_header(&mut ctx, tokens, i, token)?;
                }

                TT::While => Self::parse_while_header(&mut ctx, token),
                TT::For => {
                    i = Self::parse_for_header(&mut ctx, tokens, i, token)?;
                }

                TT::Return => {
                    ctx.op_stack.push(token.clone());
                    ctx.counter.push(0);
                }

                TT::Break => {
                    Self::handle_break_statement(&mut ctx, token)?;
                    i += 2;
                    continue;
                }

                TT::Continue => {
                    Self::handle_continue_statement(&mut ctx, token)?;
                    i += 2;
                    continue;
                }

                TT::Class => {
                    i = Self::parse_class_header(&mut ctx, tokens, i, token)?;
                }

                TT::Enum => {
                    i = Self::parse_enum_header(&mut ctx, tokens, i, token)?;
                }

                TT::Function => {
                    i = Self::parse_function_header(&mut ctx, tokens, i, token)?;
                }

                TT::Indent => {
                    Self::handle_indent(&mut ctx, tokens, i, token)?;
                    main = true;
                    i += 1;
                    continue;
                }
                TT::Dedent => {
                    Self::handle_dedent(&mut ctx, tokens, i, token)?;
                    main = true;
                    i += 1;
                    continue;
                }
                TT::End => {
                    Self::handle_end(&mut ctx, token)?;
                    main = true;
                    i += 1;
                    continue;
                }

                _ => {}
            }
            main = false;
            i += 1;
        }
        
        while let Some(item) = ctx.op_stack.pop() {
            if Parser::STACK_DELIMITERS.contains(&item.typ) {
                let error_type = Parser::get_delimiter_error_message(item.typ);
                return Err(ParseError::from_token(error_type, &item));
            }
            Self::process_op(item, &mut ctx)?;
        }

        Self::register_main_if_allowed(&mut ctx)?;

        #[cfg(not(target_arch = "wasm32"))]
        dinocode_core::native::free_info();

        Ok((
            Bytecode {
                instructions: ctx.instructions,
                memory_manager: ctx.memory_manager,
                const_pool: ctx.value_pool.get_const_pool().to_vec(),
                functions: ctx.value_pool.get_functions().to_vec(),
                global_count: ctx.value_pool.get_global_scope().len() as u32,
                main_function: ctx.main_function,
            },
            ctx.source_map,
        ))
    }

    fn handle_indent(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        token: &Token,
    ) -> Result<(), ParseError> {
        ctx.depth += 1;
        Self::pop_to_delim(ctx, |t| {
            matches!(
                t,
                TT::If | TT::Elif | TT::Else | TT::While | TT::For | TT::Function | TT::Is | TT::IsMatch | TT::In | TT::InMatch
            )
        })?;

        if let Some(top) = ctx.op_stack.pop() {
            match top.typ {
                TT::If => Self::enter_if_block(ctx, tokens, i, &top),
                TT::Elif | TT::Else => Self::enter_elif_else_block(ctx, &top),
                TT::While => Self::enter_while_block(ctx, &top),
                TT::For => Self::enter_for_block(ctx, &top)?,
                TT::Is | TT::IsMatch | TT::In | TT::InMatch => {
                    Self::enter_match_block(ctx, &top, token)?;
                }
                TT::Function => {
                    // Lambda block
                    ctx.op_stack.push(token.clone());
                }
                _ => {}
            }
        }

        Ok(())
    }

    fn handle_dedent(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        token: &Token,
    ) -> Result<(), ParseError> {
        ctx.depth -= 1;

        if Self::finish_loop(ctx, token) {
            return Ok(());
        }

        if ctx.is_lambda_depth() {
            ctx.op_stack.pop(); // Indent
            Self::finish_lambda(ctx, token, opcode::RETURN);
            // Outside of a group, the blocks Dedent also terminates the statement
            if !ctx.op_stack.last().map_or(false, |t| matches!(t.typ, TT::LParen | TT::LBracket | TT::LBrace)) {
                Self::handle_end(ctx, token)?;
            }
            return Ok(());
        }

        if Self::finish_function(ctx, token)? {
            return Ok(());
        }

        if Self::finish_class(ctx, token)? {
            return Ok(());
        }

        if Self::finish_enum(ctx, token)? {
            return Ok(());
        }

        Self::finish_conditional(ctx, tokens, i, token);
        Ok(())
    }

    fn handle_end(
        ctx: &mut ParserContext,
        token: &Token,
    ) -> Result<(), ParseError> {
        Self::pop_to_any_delim(ctx)?;
        if let Some(top) = ctx.op_stack.pop_if(|t| t.typ != TT::Indent) {
            if top.typ == TT::Return {
                let args = ctx.counter.pop();
                Self::handle_return_statement(ctx, &top, args)?;
                return Ok(());
            } else {
                let error_type = Parser::get_delimiter_error_message(top.typ);
                return Err(ParseError::from_token(error_type, &top));
            }
        } else if let Some(f) = ctx.call_with_depth() {
            let args = ctx.counter.pop();
            let is_method = f.is_method;
            Self::create_function_call(ctx, args, is_method)?;
        }

        if ctx.allow_pop_end() {
            ctx.emit(Instruction::simple_raw(opcode::POP).0, Some(token));
        }

        Ok(())
    }
}
