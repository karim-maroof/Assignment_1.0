use rwetac::{lexer, parser, resolver, typecheck};

#[test]
fn nested_bodies_do_not_capture_source_identifiers() {
    let src = r#"
f(_do_flag_0: int): int {
    do {
        _do_flag_0 = _do_flag_0 + 1
        do {
            _do_flag_1: int = _do_flag_0
        } while false
    } while _do_flag_0 < 3
    return _do_flag_0
}
"#;
    let mut parser = parser::Parser::new(lexer::Lexer::new(src));
    let mut ast = parser.parse_program().expect("parse");
    resolver::Resolver::new().resolve(&mut ast).expect("resolve");
    typecheck::Typechecker::new().typecheck(&ast).expect("typecheck");
}

#[test]
fn lowering_does_not_define_a_source_name() {
    let src = "f() { do { _do_flag_0 = 1; } while false; }";
    let mut parser = parser::Parser::new(lexer::Lexer::new(src));
    let mut ast = parser.parse_program().expect("parse");
    let err = resolver::Resolver::new().resolve(&mut ast).unwrap_err();
    assert!(err.msg.contains("Undefined Variable _do_flag_0"), "{}", err.msg);
}

#[test]
fn guard_uses_outer_declaration_after_both_body_scopes() {
    let src = "f(x: bool) { do { x: int = 1; } while (x); }";
    let mut ast = parser::Parser::new(lexer::Lexer::new(src)).parse_program().unwrap();
    resolver::Resolver::new().resolve(&mut ast).unwrap();
    typecheck::Typechecker::new().typecheck(&ast).unwrap();
}

#[test]
fn always_returning_body_keeps_unreachable_diagnostic() {
    let src = "f(): int { do { return 1; } while (false); }";
    let mut ast = parser::Parser::new(lexer::Lexer::new(src)).parse_program().unwrap();
    resolver::Resolver::new().resolve(&mut ast).unwrap();
    let err = typecheck::Typechecker::new().typecheck(&ast).unwrap_err();
    assert!(err.to_string().contains("unreachable"), "{err}");
}
