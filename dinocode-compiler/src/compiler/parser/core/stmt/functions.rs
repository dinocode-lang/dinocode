// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/compiler/parser/core/stmt/functions.rs
//  Desc:       Function parsing and loading utilities.
//  
//  Author:     Ismael Quiroz
//  Copyright:  (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use dinocode_core::{
    types::{
        Instruction,
        DinoRef,
        opcode,
        UserFunction,
    },
    native::registry::is_native_function,
};
use crate::{
    shared::types::{Operator, Token, TokenType as TT},
    compiler::parser::{
        errors::{
            ParseError,
            ParseErrorType,
        },
        types::{
            ParserContext,
            frames::FunctionDefFrame,
        },
        core::Parser,
    },
};

impl Parser {
    pub fn load_function(ctx: &mut ParserContext, name: &str, token: &Token) -> Result<(), ParseError> {
        if let Some((access_opcode, var_idx)) = ctx.value_pool.get_var_access_opcode(name) {
            ctx.emit(Instruction::new_raw(access_opcode, var_idx).0, Some(token));
        } else if let Some(native_id) = is_native_function(name) {
            let const_idx = ctx.value_pool.get_or_create_native_fn(native_id);
            ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, const_idx).0, Some(token));
        } else if let Some(global_idx) = ctx.value_pool.get_bootstrap_global_index_by_name(name) {
            ctx.emit(Instruction::new_raw(opcode::GET_GLOBAL, global_idx).0, Some(token));
        } else {
            return Err(ParseError::from_token(ParseErrorType::FunctionResolutionError("function not found"), token));
        }
        Ok(())
    }
    
    pub fn create_function_call(ctx: &mut ParserContext, args: usize, is_method: bool) -> Result<(), ParseError> {
        // Check if we're in global scope and making a function call
        // If so, disable main registration since this indicates global code execution
        let current_scope_depth = ctx.value_pool.get_current_scope_depth();
        if current_scope_depth == 0 {
            ctx.allow_main = false;
        }
        
        if is_method {
            ctx.emit(Instruction::new_raw(opcode::CALL_METHOD, args as u32).0, None);
        } else {
            ctx.emit(Instruction::new_raw(opcode::CALL, args as u32).0, None);
        }
        Ok(())
    }
    
    pub fn handle_return_statement(ctx: &mut ParserContext, token: &Token, args: usize) -> Result<(), ParseError> {
        if args > 1 {
            return Err(ParseError::from_token(
                ParseErrorType::MultipleReturnValues,
                token
            ));
        }
        
        if ctx.function_def_frames.is_empty() {
            return Err(ParseError::from_token(
                ParseErrorType::InvalidControlFlow("return statement outside function"),
                token
            ));
        }
                
        if args > 0 {
            ctx.emit(Instruction::simple_raw(opcode::RETURN_REF).0, Some(token));
        } else {
            ctx.emit(Instruction::simple_raw(opcode::RETURN).0, Some(token));
        }
        
        Ok(())
    }

    pub fn register_main_if_allowed(ctx: &mut ParserContext) -> Result<bool, ParseError> {
        if !ctx.allow_main {
            return Ok(false);
        }
        
        let main_functions: Vec<(u32, &UserFunction)> = ctx.value_pool.get_functions().iter()
            .enumerate()
            .filter(|(_, func)| func.is_main)
            .map(|(index, func)| (index as u32, func))
            .collect();
        
        if main_functions.len() > 1 {
            return Err(ParseError::new(ParseErrorType::MultipleMainFunction, 1, 1));
        }
        
        if let Some((function_id, _function)) = main_functions.first() {
            let main_dinoref = DinoRef::function(*function_id);
            ctx.main_function = Some(main_dinoref);
            return Ok(true);
        }
        
        Ok(false)
    }

    pub fn parse_function_header(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        token: &Token,
    ) -> Result<usize, ParseError> {
        let is_method = ctx.is_class_depth() || ctx.is_enum_depth();
        let func_name = Self::expect_ident_at(tokens, i + 1, token, "function name")?;

        let is_main = func_name == "main";
        let is_global = ctx.depth == 0;

        let function_id = ctx.value_pool.register_function_placeholder(is_main);
        ctx.value_pool.get_or_create_function(function_id);
        ctx.value_pool.get_or_create_var_name(&func_name);
        ctx.value_pool.push_scope();

        let mut param_count = if is_method {
            ctx.value_pool.get_or_create_var_name("self");
            1
        } else {
            0
        };

        let mut j = i + 2;
        while let Some(t) = tokens.get(j) {
            match t.typ {
                TT::Comma => param_count += 1,
                TT::Identifier => {
                    if let Some(id) = t.value.as_identifier() {
                        ctx.value_pool.get_or_create_var_name(&id);
                    }
                }
                TT::Indent => break,
                _ => return Err(ParseError::from_token(
                    ParseErrorType::UnexpectedToken("unexpected token in parameter list"),
                    t
                )),
            }
            j += 1;
        }

        ctx.emit(Instruction::new_raw(opcode::JUMP, 0).0, Some(token));

        ctx.function_def_frames.push(FunctionDefFrame {
            name: func_name,
            start_ip: ctx.instructions.len(),
            end_ip: 0,
            param_count,
            return_count: 1,
            initial_depth: ctx.depth,
            function_id,
            is_global,
            is_method,
            is_lambda: false,
        });

        Ok(j - 1)
    }

    pub fn parse_lambda_header(
        ctx: &mut ParserContext,
        tokens: &[Token],
        i: usize,
        token: &Token,
    ) -> Result<usize, ParseError> {
        let function_id = ctx.value_pool.register_function_placeholder(false);
        ctx.value_pool.get_or_create_function(function_id);
        ctx.value_pool.push_scope();

        let mut param_count = 0;
        let mut j = i + 1;

        if token.typ != TT::Op(Operator::Or) {
            loop {
                let t = tokens.get(j).ok_or_else(|| Self::expected_token_err("|", None, token))?;
                j += 1;
                match t.typ {
                    TT::Op(Operator::BitOr) => break,
                    TT::Comma => {}
                    TT::Identifier => {
                        ctx.value_pool.get_or_create_var_name(&Self::read_ident_value(t)?);
                        param_count += 1;
                    }
                    _ => return Err(ParseError::from_token(
                        ParseErrorType::UnexpectedToken("unexpected token in lambda parameter list"),
                        t
                    )),
                }
            }
        }

        ctx.emit(Instruction::new_raw(opcode::JUMP, 0).0, Some(token));

        ctx.function_def_frames.push(FunctionDefFrame {
            name: String::new(),
            start_ip: ctx.instructions.len(),
            end_ip: 0,
            param_count,
            return_count: 1,
            initial_depth: ctx.depth,
            function_id,
            is_global: ctx.depth == 0,
            is_method: false,
            is_lambda: true,
        });

        // Closes an inline body when popped
        ctx.op_stack.push(Token::delim(TT::Function, token.pos()));

        Ok(j - 1)
    }

    fn close_function_def(ctx: &mut ParserContext, token: &Token, ret_opcode: u8) -> Option<(FunctionDefFrame, Vec<(u8, u32)>)> {
        ctx.emit(Instruction::simple_raw(ret_opcode).0, Some(token));

        let f = ctx.function_def_frames.pop()?;
        let jump_idx = f.start_ip - 1;
        let target = ctx.instructions.len();
        ctx.instructions[jump_idx] = Instruction(ctx.instructions[jump_idx]).with_payload(target as u32).0;

        ctx.value_pool.update_function(
            f.function_id,
            f.start_ip,
            target - 1,
            f.param_count,
            f.return_count
        );
        let captures = ctx.value_pool.take_current_captures();
        ctx.value_pool.pop_scope();

        Some((f, captures))
    }

    fn emit_function_value(ctx: &mut ParserContext, function_id: u32, captures: &[(u8, u32)], token: &Token) {
        let const_idx = ctx.value_pool.get_or_create_function(function_id);
        ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, const_idx).0, Some(token));
        if !captures.is_empty() {
            for &(cap_op, cap_idx) in captures {
                ctx.emit(Instruction::new_raw(cap_op, cap_idx).0, Some(token));
            }
            ctx.emit(Instruction::new_raw(opcode::MAKE_CLOSURE, captures.len() as u32).0, Some(token));
        }
    }

    pub fn finish_lambda(ctx: &mut ParserContext, token: &Token, ret_opcode: u8) {
        if let Some((f, captures)) = Self::close_function_def(ctx, token, ret_opcode) {
            Self::emit_function_value(ctx, f.function_id, &captures, token);
        }
    }

    pub fn finish_function(ctx: &mut ParserContext, token: &Token) -> Result<bool, ParseError> {
        let (is_func_dedent, is_method) = ctx.function_def_frames.last()
            .map(|f| (ctx.depth == f.initial_depth, f.is_method))
            .unwrap_or((false, false));

        if !is_func_dedent {
            return Ok(false);
        }

        let ret_opcode = if is_method { opcode::RETURN_SELF } else { opcode::RETURN };
        let Some((f, captures)) = Self::close_function_def(ctx, token, ret_opcode) else {
            return Ok(false);
        };

        let in_enum = ctx.is_enum_depth();

        if in_enum {
            let key_idx = ctx.value_pool.get_or_create_key(&f.name, true, &mut ctx.memory_manager);
            let fn_idx = ctx.value_pool.get_or_create_function(f.function_id);
            if let Some(ef) = ctx.enum_frames.last_mut() {
                ef.methods += 1;
                ef.pending_methods.push((key_idx, fn_idx));
            }
            return Ok(true);
        }

        let in_class = ctx.is_class_depth();

        if in_class {
            if let Some(cf) = ctx.class_frames.last_mut() {
                cf.count += 1;
            }
            let const_idx = ctx.value_pool.get_or_create_key(&f.name, true, &mut ctx.memory_manager);
            ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, const_idx).0, Some(token));
            let fn_idx = ctx.value_pool.get_or_create_function(f.function_id);
            ctx.emit(Instruction::new_raw(opcode::LOAD_CONST, fn_idx).0, Some(token));
            return Ok(true);
        }

        Self::emit_function_value(ctx, f.function_id, &captures, token);
        if !Self::emit_assign(ctx, &f.name, token) {
            return Err(ParseError::new(ParseErrorType::FunctionResolutionError("Failed to resolve function variable scope after creation"), 1, 1));
        }

        Ok(true)
    }
}
