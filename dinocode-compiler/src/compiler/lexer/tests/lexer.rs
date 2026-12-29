use crate::{
    compiler::lexer::Lexer,
    shared::types::{Operator, TokenType, TokenValue},
};

#[test]
fn test_only_number() {
    let code = "10";
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert_eq!(tokens.len(), 2);
    let token = tokens.get(0).unwrap();
    assert!(matches!(token.typ, TokenType::Integer));
    assert!(matches!(&token.value, TokenValue::Integer(10)));
}

#[test]
fn test_only_identifier() {
    let code = "print";
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert_eq!(tokens.len(), 2);
    let token = tokens.get(0).unwrap();
    assert!(matches!(token.typ, TokenType::Identifier));
    assert!(matches!(&token.value, TokenValue::String(s) if s == "print"));
}

#[test]
fn test_simple_number() {
    let code = "print 42";
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert_eq!(tokens.len(), 4);
    assert!(matches!(tokens.get(0).unwrap().typ, TokenType::Identifier));
    let token = tokens.get(2).unwrap();
    assert!(matches!(token.typ, TokenType::Integer));
    assert!(matches!(&token.value, TokenValue::Integer(42)));
}

#[test]
fn test_negative_number() {
    let code = "print -1";
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert_eq!(tokens.len(), 4);
    let token = tokens.get(2).unwrap();
    assert!(matches!(token.typ, TokenType::Integer));
    assert!(matches!(&token.value, TokenValue::Integer(-1)));
}

#[test]
fn test_negative_bigint() {
    let code = "print -42n";
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert_eq!(tokens.len(), 4);
    let token = tokens.get(2).unwrap();
    assert!(matches!(token.typ, TokenType::BigInt));
    assert!(matches!(&token.value, TokenValue::BigInt(s) if s == "-42"));
}

#[test]
fn test_simple_assignment() {
    let code = "x = 10";
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert_eq!(tokens.len(), 4);
    let token = tokens.get(0).unwrap();
    assert!(matches!(token.typ, TokenType::Identifier));
    assert!(matches!(&token.value, TokenValue::String(s) if s == "x"));
    assert!(matches!(tokens.get(1).unwrap().typ, TokenType::Op(_)));
    assert!(matches!(tokens.get(2).unwrap().typ, TokenType::Integer));
}

#[test]
fn test_string() {
    let code = r#"print "hello""#;
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert_eq!(tokens.len(), 6);
    assert!(matches!(tokens.get(2).unwrap().typ, TokenType::LString));
    let token = tokens.get(3).unwrap();
    assert!(matches!(token.typ, TokenType::String));
    assert!(matches!(&token.value, TokenValue::String(s) if s == "hello"));
    assert!(matches!(tokens.get(4).unwrap().typ, TokenType::RString));
}

#[test]
fn test_print_with_parentheses() {
    let code = "print(10)";
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert_eq!(tokens.len(), 5);
    let token = tokens.get(0).unwrap();
    assert!(matches!(token.typ, TokenType::Identifier));
    assert!(matches!(&token.value, TokenValue::String(s) if s == "print"));
    assert!(matches!(tokens.get(1).unwrap().typ, TokenType::LParen));
    assert!(matches!(tokens.get(2).unwrap().typ, TokenType::Integer));
    assert!(matches!(tokens.get(3).unwrap().typ, TokenType::RParen));
}

#[test]
fn test_parentheses() {
    let code = "(5 + 5)";
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert_eq!(tokens.len(), 6);
    assert!(matches!(tokens.get(0).unwrap().typ, TokenType::LParen));
    let token = tokens.get(1).unwrap();
    assert!(matches!(token.typ, TokenType::Integer));
    assert!(matches!(token.value, TokenValue::Integer(5)));
    assert!(matches!(tokens.get(2).unwrap().typ, TokenType::Op(_)));
    let token = tokens.get(3).unwrap();
    assert!(matches!(token.typ, TokenType::Integer));
    assert!(matches!(token.value, TokenValue::Integer(5)));
    assert!(matches!(tokens.get(4).unwrap().typ, TokenType::RParen));
}
#[test]
fn test_print_multiple_args() {
    let code = "print 10 20";
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert_eq!(tokens.len(), 6);
    let token = tokens.get(0).unwrap();
    assert!(matches!(token.typ, TokenType::Identifier));
    assert!(matches!(&token.value, TokenValue::String(s) if s == "print"));
    assert!(matches!(tokens.get(1).unwrap().typ, TokenType::Comma));
    assert!(matches!(tokens.get(2).unwrap().typ, TokenType::Integer));
    assert!(matches!(tokens.get(3).unwrap().typ, TokenType::Comma));
}

#[test]
fn test_float_as_bigint() {
    let code = "print 256.0 as bigint";
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert_eq!(tokens.len(), 6);
    let token = tokens.get(0).unwrap();
    assert!(matches!(token.typ, TokenType::Identifier));
    assert!(matches!(&token.value, TokenValue::String(s) if s == "print"));
    assert!(matches!(tokens.get(2).unwrap().typ, TokenType::Float));
    assert!(matches!(tokens.get(3).unwrap().typ, TokenType::Op(_)));
    let token = tokens.get(4).unwrap();
    assert!(matches!(token.typ, TokenType::Identifier));
    assert!(matches!(&token.value, TokenValue::String(s) if s == "bigint"));
}

#[test]
fn test_interpolation() {
    let code = r#"print "hello ${name}""#;
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert_eq!(tokens.len(), 10);
    assert!(matches!(tokens.get(5).unwrap().typ, TokenType::LBraceExpr));
    let token = tokens.get(6).unwrap();
    assert!(matches!(token.typ, TokenType::Identifier));
    assert!(matches!(&token.value, TokenValue::String(s) if s == "name"));
    assert!(matches!(tokens.get(7).unwrap().typ, TokenType::RBraceExpr));
}

#[test]
fn test_function_declaration() {
    let code = r#"
:add a b
  return a + b"#;
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert!(matches!(tokens.get(0).unwrap().typ, TokenType::Function));
    let token = tokens.get(1).unwrap();
    assert!(matches!(token.typ, TokenType::Identifier));
    assert!(matches!(&token.value, TokenValue::String(s) if s == "add"));
    assert!(matches!(tokens.get(2).unwrap().typ, TokenType::Comma));
    assert!(matches!(tokens.get(6).unwrap().typ, TokenType::Indent));
    assert!(matches!(tokens.get(7).unwrap().typ, TokenType::Return));
    assert!(matches!(tokens.get(13).unwrap().typ, TokenType::Dedent));
}

#[test]
fn test_dot_access() {
    let code = "self.x = x";
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    let token = tokens.get(0).unwrap();
    assert!(matches!(token.typ, TokenType::Identifier));
    assert!(matches!(&token.value, TokenValue::String(s) if s == "self"));
    assert!(matches!(tokens.get(1).unwrap().typ, TokenType::DotAccess));
    assert!(matches!(tokens.get(2).unwrap().typ, TokenType::Op(_)));
}

#[test]
fn test_class_definition() {
    let code = r#"
::Point
  :new x y
    self.x = x"#;
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert!(matches!(tokens.get(0).unwrap().typ, TokenType::Class));
    let token = tokens.get(1).unwrap();
    assert!(matches!(token.typ, TokenType::Identifier));
    assert!(matches!(&token.value, TokenValue::String(s) if s == "Point"));
    assert!(matches!(tokens.get(2).unwrap().typ, TokenType::Indent));
    assert!(matches!(tokens.get(3).unwrap().typ, TokenType::Function));
    assert!(matches!(tokens.last().unwrap().typ, TokenType::Dedent));
}

#[test]
fn test_if_statement() {
    let code = r#"
if x > 0
  print "positive""#;
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    assert!(matches!(tokens.get(0).unwrap().typ, TokenType::If));
    let token = tokens.get(2).unwrap();
    assert!(matches!(token.typ, TokenType::Identifier));
    assert!(matches!(&token.value, TokenValue::String(s) if s == "x"));
    assert!(matches!(tokens.get(3).unwrap().typ, TokenType::Op(_)));
    assert!(matches!(tokens.get(5).unwrap().typ, TokenType::Indent));
    assert!(matches!(tokens.last().unwrap().typ, TokenType::Dedent));
}

#[test]
fn test_backtick_identifier() {
    let code = "print `foo`";
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    let token = tokens.get(2).unwrap();
    assert!(matches!(token.typ, TokenType::Identifier));
    assert!(token.is_backtick);
    assert!(matches!(&token.value, TokenValue::String(s) if s == "foo"));
}

#[test]
fn test_backtick_dot_access() {
    let code = "obj.`+` = 1";
    let result = Lexer::tokenize(code);
    assert!(result.is_ok());
    let tokens = result.unwrap();
    let token = tokens.get(0).unwrap();
    assert!(matches!(token.typ, TokenType::Identifier));
    assert!(matches!(&token.value, TokenValue::String(s) if s == "obj"));
    let dot_tok = tokens.get(1).unwrap();
    assert!(matches!(dot_tok.typ, TokenType::DotAccess));
    assert!(dot_tok.is_backtick);
    assert!(matches!(&dot_tok.value, TokenValue::String(s) if s == "+"));
    assert!(matches!(tokens.get(2).unwrap().typ, TokenType::Op(_)));
}

#[test]
fn test_lambda_inline() {
    let tokens = Lexer::tokenize("f = |x| x * 2").unwrap();
    assert!(matches!(tokens.get(2).unwrap().typ, TokenType::Op(Operator::BitOr)));
    assert!(tokens.get(2).unwrap().is_unary);
    assert!(matches!(tokens.get(4).unwrap().typ, TokenType::Op(Operator::BitOr)));
    assert!(!tokens.get(4).unwrap().is_unary);
}

#[test]
fn test_lambda_empty() {
    let tokens = Lexer::tokenize("g = || 42").unwrap();
    assert!(matches!(tokens.get(2).unwrap().typ, TokenType::Op(Operator::Or)));
    assert!(tokens.get(2).unwrap().is_unary);
}

#[test]
fn test_lambda_multiline_in_call() {
    let code = r#"
test(
    |res|
        return res + 1
    |err|
        return 0
)"#;
    let tokens = Lexer::tokenize(code).unwrap();
    let indent_count = tokens.iter().filter(|t| matches!(t.typ, TokenType::Indent)).count();
    let dedent_count = tokens.iter().filter(|t| matches!(t.typ, TokenType::Dedent)).count();
    let comma_count = tokens.iter().filter(|t| matches!(t.typ, TokenType::Comma)).count();
    assert_eq!(indent_count, 2);
    assert_eq!(dedent_count, 2);
    assert_eq!(comma_count, 1);
}
