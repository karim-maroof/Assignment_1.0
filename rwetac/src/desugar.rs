//! Lower surface loops before name resolution, while both body copies still use
//! source names. Nested `do` loops double the lowered body at each level.
//!
//! An always-returning `do` body makes the generated `while` unreachable;
//! likewise an always-returning `for` body makes a supplied update unreachable.
//! Eta's ordinary block typecheck rejects these cases. Dropping the guard or
//! update would also drop its name and type checks.

use crate::ast::{Block, Expression, Statement, StatementKind};
use logos::Span;

fn compound(stmts: Vec<Statement>, span: Span) -> Statement {
    Statement {
        kind: StatementKind::Compound(Block { stmts }),
        span,
    }
}

fn scoped(body: Statement) -> Statement {
    if matches!(body.kind, StatementKind::Compound(_)) {
        body
    } else {
        let span = body.span.clone();
        compound(vec![body], span)
    }
}

pub(crate) fn lower_for(
    initializer: Option<Statement>,
    guard: Expression,
    update: Option<Statement>,
    body: Statement,
    span: Span,
) -> Statement {
    let mut iteration = vec![scoped(body)];
    iteration.extend(update);
    let mut stmts: Vec<_> = initializer.into_iter().collect();
    stmts.push(Statement {
        kind: StatementKind::While {
            guard,
            body: Box::new(compound(iteration, span.clone())),
        },
        span: span.clone(),
    });
    compound(stmts, span)
}

pub(crate) fn lower_do_while(body: Statement, guard: Expression, span: Span) -> Statement {
    let first = scoped(body);
    let repeat = Statement {
        span: guard.span.clone(),
        kind: StatementKind::While {
            guard,
            body: Box::new(first.clone()),
        },
    };
    compound(vec![first, repeat], span)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::ExpressionKind;

    fn call(name: &str, span: Span) -> Statement {
        Statement {
            kind: StatementKind::Procedure {
                name: name.to_owned(),
                args: vec![],
            },
            span,
        }
    }

    fn guard(span: Span) -> Expression {
        Expression {
            kind: ExpressionKind::Bool(false),
            span,
        }
    }

    fn statements(stmt: &Statement) -> &[Statement] {
        let StatementKind::Compound(block) = &stmt.kind else {
            panic!("expected block")
        };
        &block.stmts
    }

    #[test]
    fn for_update_is_outside_body_scope() {
        let lowered = lower_for(
            Some(call("init", 4..7)),
            guard(9..14),
            Some(call("step", 16..22)),
            call("work", 24..30),
            0..30,
        );
        let [init, repeat] = statements(&lowered) else {
            panic!("expected initializer and loop")
        };
        assert_eq!(init.span, 4..7);
        let StatementKind::While { body, guard } = &repeat.kind else {
            panic!("expected while")
        };
        assert_eq!(guard.span, 9..14);
        let [work, step] = statements(body) else {
            panic!("expected scoped body then update")
        };
        assert_eq!(statements(work)[0].span, 24..30);
        assert_eq!(step.span, 16..22);
    }

    #[test]
    fn do_copies_scoped_body_before_testing_guard() {
        let body = compound(vec![call("work", 5..11)], 3..14);
        let lowered = lower_do_while(body, guard(21..26), 0..27);
        let [first, repeat] = statements(&lowered) else {
            panic!("expected first body and loop")
        };
        let StatementKind::While { guard, body } = &repeat.kind else {
            panic!("expected while")
        };
        assert!(matches!(guard.kind, ExpressionKind::Bool(false)));
        for copy in [first, body.as_ref()] {
            assert_eq!(copy.span, 3..14);
            let [work] = statements(copy) else {
                panic!("expected original statement")
            };
            assert_eq!(work.span, 5..11);
            assert!(matches!(&work.kind, StatementKind::Procedure { name, .. } if name == "work"));
        }
    }
}
