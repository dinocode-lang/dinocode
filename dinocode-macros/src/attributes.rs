// ═══════════════════════════════════════════════════════════
//  DinoCode – Language and Interpreter
//  
//  File:       src/attributes.rs
//  Desc:       Simple attribute macros (raw, getter, setter, dino_body)
//  
//  Author:     Ismael Quiroz
//  Copyright: (C) 2025-2026 Ismael Quiroz (@BlassGO)
//  License:    Apache License 2.0 (See 'LICENSE' file for full terms)
// ═══════════════════════════════════════════════════════════

use proc_macro::TokenStream;
use quote::quote;
use syn::{
    FnArg,
    ItemFn,
    LitStr,
    Pat,
    Token,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

struct DinoBodyArgs {
    key: LitStr,
    fallback: bool,
}

impl Parse for DinoBodyArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let key: LitStr = input.parse()?;
        let mut fallback = false;
        if input.peek(Token![,]) {
            let _: Token![,] = input.parse()?;
            let ident: syn::Ident = input.parse()?;
            if ident != "fallback" {
                return Err(syn::Error::new(ident.span(), "expected `fallback`"));
            }
            fallback = true;
        }
        Ok(Self { key, fallback })
    }
}

pub fn raw(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

pub fn getter(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

pub fn setter(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

pub fn symbol(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}

pub fn dino_body(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(attr as DinoBodyArgs);
    if !args.fallback {
        return item;
    }

    let mut func = parse_macro_input!(item as ItemFn);
    let key = &args.key;

    let runtime_ident = func
        .sig
        .inputs
        .first()
        .and_then(|arg| match arg {
            FnArg::Typed(pat_type) => match &*pat_type.pat {
                Pat::Ident(pat_ident) => Some(pat_ident.ident.clone()),
                _ => None,
            },
            _ => None,
        })
        .unwrap_or_else(|| quote::format_ident!("runtime"));

    let injected: syn::Stmt = syn::parse_quote! {
        const _DINO_FALLBACK_ID: u32 = crate::native::bytecode::resolve_fn_id(#key);
    };
    let injected_macro: syn::Stmt = syn::parse_quote! {
        #[allow(unused_macros)]
        macro_rules! dino_fallback {
            ($($arg:expr),* $(,)?) => {{
                $(#runtime_ident.memory.stack.push($arg);)*
                #runtime_ident.fallback_fn = Some(_DINO_FALLBACK_ID);
                return Ok(crate::types::DinoRef::NONE);
            }};
        }
    };

    func.block.stmts.insert(0, injected_macro);
    func.block.stmts.insert(0, injected);

    quote!(#func).into()
}
