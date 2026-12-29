// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/compiler/lexer/types/token_list.rs
//  Desc:       Token collection and management utilities.
//  
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use crate::shared::types::{
    Token,
    TokenType,
};
use crate::compiler::lexer::types::LexerContext;

#[derive(Debug, Clone, Default)]
pub struct TokenList {
    tokens: Vec<Token>,
}

impl TokenList {
    pub fn new() -> Self {
        Self { tokens: Vec::new() }
    }

    pub fn handle_virtual_delims(
        &mut self,
        is_delimiter: bool,
        pos: Option<(u32, u32, usize)>,
        ctx: &mut LexerContext,
    ) {
        if self.tokens.is_empty() || ctx.is_continuous {
            return;
        }

        if is_delimiter {
            if ctx.is_leading && ctx.is_block_depth() {
                self.tokens.push(Token::end(pos));
                while ctx.pop_block_depth() {
                    ctx.indent_counter.leave();
                    self.tokens.push(Token::delim(TokenType::Dedent, pos));
                }
            }
            return;
        }

        if ctx.is_leading {
            if ctx.allow_indent && ctx.current_indent > ctx.indent_counter.get() {
                ctx.indent_counter.push(ctx.current_indent);
                self.tokens.push(Token::delim(TokenType::Indent, pos));
                ctx.stop_indent();
                ctx.push_block_depth();
            } else {
                self.tokens.push(Token::end(pos));
                let mut left_block = false;
                while ctx.current_indent < ctx.indent_counter.get() {
                    ctx.indent_counter.leave();
                    self.tokens.push(Token::delim(TokenType::Dedent, pos));
                    left_block |= ctx.pop_block_depth();
                }
                if left_block && !ctx.is_block_depth() {
                    self.tokens.push(Token::comma(pos));
                }
            }
        } else {
            self.tokens.push(Token::comma(pos));
        }
        ctx.discard_break();
    }

    pub fn push(&mut self, token: Token, ctx: &mut LexerContext) {
        ctx.pending_indent = false;
        self.handle_virtual_delims(token.is_delimiter(), token.pos(), ctx);
        ctx.is_continuous = token.is_continuous();
        ctx.is_leading = false;
        self.tokens.push(token);
    }

    pub fn push_raw(&mut self, token: Token) {
        self.tokens.push(token);
    }

    pub fn len(&self) -> usize {
        self.tokens.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    pub fn last(&self) -> Option<&Token> {
        self.tokens.last()
    }

    pub fn is_new_line(&self, line: u32) -> bool {
        self.tokens.last().and_then(|t| t.line) != Some(line)
    }

    pub fn get(&self, index: usize) -> Option<&Token> {
        self.tokens.get(index)
    }
    
    pub fn iter(&self) -> std::slice::Iter<'_, Token> {
        self.tokens.iter()
    }

    pub fn as_slice(&self) -> &[Token] {
        &self.tokens
    }

    pub fn pop(&mut self) -> Option<Token> {
        self.tokens.pop()
    }
}
