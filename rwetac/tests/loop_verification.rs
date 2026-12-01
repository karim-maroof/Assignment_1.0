use rwetac::{
    ast::{ExpressionKind, Statement, StatementKind},
    lexer::Lexer,
    parser::Parser,
    resolver::Resolver,
    typecheck::Typechecker,
};

fn parse_statement(src: &str) -> Statement {
    let mut parser = Parser::new(Lexer::new(src));
    let stmt = parser.parse_statement().expect(src);
    assert!(parser.is_eof(), "unconsumed tokens in {src}");
    stmt
}

#[test]
fn do_while_accepts_explicit_and_inserted_separators() {
    for src in [
        "do {} while (false);",
        "do {}; while (false);",
        "do {}\nwhile (false)\n",
        "do f(); while (false);",
    ] {
        parse_statement(src);
    }
}

#[test]
fn do_while_requires_the_keyword_and_a_guard() {
    for src in [
        "do {}",
        "do {} if (false);",
        "do {} while",
        "do {} while ();",
    ] {
        assert!(
            Parser::new(Lexer::new(src)).parse_statement().is_err(),
            "{src}"
        );
    }
}

#[test]
fn loop_guards_must_be_boolean() {
    for src in ["f() { for ; 1; {}; }", "f() { do {} while (1); }"] {
        let mut program = Parser::new(Lexer::new(src)).parse_program().unwrap();
        Resolver::new().resolve(&mut program).unwrap();
        let error = Typechecker::new().typecheck(&program).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("Guard of While has to have Type bool"),
            "{error}"
        );
    }
}

#[test]
fn for_initializer_is_out_of_scope_after_the_loop() {
    let src = "f(): int { for i: int = 0; false; i = i + 1 {}; return i; }";
    let mut program = Parser::new(Lexer::new(src)).parse_program().unwrap();
    let error = Resolver::new().resolve(&mut program).unwrap_err();
    assert!(error.msg.contains("Undefined Variable i"), "{}", error.msg);
}

fn statements(stmt: &Statement) -> &[Statement] {
    let StatementKind::Compound(block) = &stmt.kind else {
        panic!("expected a block")
    };
    &block.stmts
}

#[test]
fn cloned_declarations_and_their_uses_resolve_independently() {
    let mut stmt = parse_statement("do { x: int = 1; use_x(x); } while (false);");
    // Resolve a complete function so the procedure call has a declaration.
    let mut program = Parser::new(Lexer::new("use_x(arg: int) {}"))
        .parse_program()
        .unwrap();
    let mut resolver = Resolver::new();
    resolver.resolve(&mut program).unwrap();
    resolver.resolve_stmt(&mut stmt).unwrap();
    let [first, repeat] = statements(&stmt) else {
        panic!("expected first body and loop")
    };
    let StatementKind::While { body, .. } = &repeat.kind else {
        panic!("expected while")
    };

    fn resolved_name(copy: &Statement) -> &str {
        let [decl, call] = statements(copy) else {
            panic!("expected declaration and use")
        };
        let StatementKind::LocalDecl(local) = &decl.kind else {
            panic!("expected local")
        };
        let StatementKind::Procedure { args, .. } = &call.kind else {
            panic!("expected call")
        };
        assert!(matches!(&args[0].kind, ExpressionKind::Var(name) if name == &local.name));
        &local.name
    }
    assert_ne!(resolved_name(first), resolved_name(body));
}

#[test]
fn nested_do_statement_count() {
    fn count(stmt: &Statement) -> usize {
        match &stmt.kind {
            StatementKind::Compound(block) => 1 + block.stmts.iter().map(count).sum::<usize>(),
            StatementKind::While { body, .. } => 1 + count(body),
            StatementKind::Procedure { .. } => 1,
            other => panic!("unexpected lowered node: {other:?}"),
        }
    }
    let mut src = String::from("work();");
    for depth in 1..=12 {
        src = format!("do {{\n{src}\n}} while (false);");
        // Outer block, while, and two scoped body blocks, each containing
        // the entire previous tree: S(0) = 1, S(d) = 4 + 2*S(d-1).
        assert_eq!(count(&parse_statement(&src)), 5 * (1 << depth) - 4);
    }
}
