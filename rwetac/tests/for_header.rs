use rwetac::{lexer::Lexer, parser::Parser};

#[test]
fn omitted_clauses_and_newline_separators() {
    for src in [
        "for (;;) {}",
        "for ;; {}",
        "for (start();; step())\n{}",
        "for i: int = 0\ni < 2\ni = i + 1\n{}",
    ] {
        Parser::new(Lexer::new(src)).parse_statement().expect(src);
    }
}

#[test]
fn malformed_headers_are_parser_errors() {
    for src in [
        "for return; true; {}",
        "for i: int = 0 i < 2; {}",
        "for (; true i = 1) {}",
        "for (; true; i = ) {}",
        "for (; true; step() {}",
        "for ;; i =",
    ] {
        assert!(Parser::new(Lexer::new(src)).parse_statement().is_err(), "{src}");
    }
}
