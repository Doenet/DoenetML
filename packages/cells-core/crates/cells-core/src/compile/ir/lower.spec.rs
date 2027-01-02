//! Math text parsed by the engine and lowered (ADR 0115): what each kind
//! of text lowers to, and the readings of the math corpora
//! (`tests/math-corpus/`), every text the core's tests parse and the math
//! of the JavaScript worker's tests, against a snapshot.

use super::*;

/// `text`'s tokens, a leaf `cellN<i>` the reference it spells. The
/// tokenizer refuses an author's word spelled as a leaf, so the leaves are
/// tokenized under another spelling and made references after.
fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let mut toks = Vec::new();
    super::super::expr::tokenize(&text.replace("cellN", "refQ"), &mut toks)?;
    Ok(toks
        .into_iter()
        .map(|t| match &t {
            Token::Ident(s) if s.starts_with("refQ") => s[4..]
                .parse()
                .map(|i| Token::Cell(RefId::new(i)))
                .unwrap_or(t),
            _ => t,
        })
        .collect())
}

/// `text` lowered, written back as a term: `Sub(Cell 0, Num 3)`.
fn lowered(text: &str) -> Result<String, String> {
    let mut arena = Arena::default();
    let id = parse(&tokens(text)?, &mut arena)?;
    Ok(show(&arena, id))
}

fn show(a: &Arena<RefId>, id: ExprId) -> String {
    let list = |xs: &[ExprId]| {
        xs.iter()
            .map(|&x| show(a, x))
            .collect::<Vec<_>>()
            .join(", ")
    };
    match a.get(id) {
        Expr::Num(v) => format!("{v}"),
        Expr::Sym(s) => s.clone(),
        Expr::Cell(c) => format!("${}", c.get()),
        Expr::Add(x, y) => format!("Add({}, {})", show(a, *x), show(a, *y)),
        Expr::Sub(x, y) => format!("Sub({}, {})", show(a, *x), show(a, *y)),
        Expr::Mul(x, y) => format!("Mul({}, {})", show(a, *x), show(a, *y)),
        Expr::Div(x, y) => format!("Div({}, {})", show(a, *x), show(a, *y)),
        Expr::Pow(x, y) => format!("Pow({}, {})", show(a, *x), show(a, *y)),
        Expr::Neg(x) => format!("Neg({})", show(a, *x)),
        Expr::Call(f, xs) => format!("{f:?}({})", list(xs)),
        Expr::Operator(xs) => format!("Operator({})", list(xs)),
        Expr::Shape(xs) => format!("Shape({})", list(xs)),
        Expr::Written(xs) => format!("Written({})", list(xs)),
    }
}

#[test]
fn arithmetic_lowers_to_the_chains_the_operators_invert_through() {
    let cases = [
        ("3 cellN0 + 2", "Add(Mul(3, $0), 2)"),
        ("cellN0 - cellN1", "Sub($0, $1)"),
        // The engine's `a + (-3)`, as written.
        ("cellN0 - 3", "Sub($0, 3)"),
        ("2 - cellN3 * cellN4", "Sub(2, Mul($3, $4))"),
        ("cellN0 + cellN1 + cellN2", "Add(Add($0, $1), $2)"),
        (
            "cellN0 cellN1 ( 1 - cellN1 )",
            "Mul(Mul($0, $1), Sub(1, $1))",
        ),
        ("cellN0 / 2", "Div($0, 2)"),
        ("- cellN0", "Neg($0)"),
        ("cellN0 ^ 2", "Pow($0, 2)"),
        // A power as the engine reads it, which the compile's parser refused.
        ("cellN0 ** 2", "Pow($0, 2)"),
        // Constants fold as they are pushed.
        ("1 + 2 * 3", "7"),
        ("2 pi", "6.283185307179586"),
    ];
    for (text, want) in cases {
        assert_eq!(lowered(text).as_deref(), Ok(want), "{text}");
    }
}

#[test]
fn symbols_constants_and_calls() {
    let cases = [
        // A subscripted symbol is one symbol (ADR 0081).
        ("x_1 + x_2", "Add(x_1, x_2)"),
        // The engine splits letters; each is a symbol.
        ("xy", "Mul(x, y)"),
        ("e", "e"),
        ("infinity", "inf"),
        ("sin( cellN0 )", "Sin($0)"),
        ("max( cellN0 , 2 , 3 )", "Max($0, 2, 3)"),
        ("clamp( cellN0 , - 1 , 1 )", "Clamp($0, -1, 1)"),
        // Rounding to places and a logarithm to a base: the engine's, as
        // the current core keeps them (CORE-REQUESTS row 195).
        ("round( cellN0 , 1 )", "Written($0)"),
        ("log( cellN0 , 2 )", "Written($0)"),
        ("nCr( cellN0 , 2 )", "NCr($0, 2)"),
        ("cellN0 !", "Factorial($0)"),
        // A call without parentheses, as the engine reads it.
        ("floor 3.9", "3"),
        ("( cellN0 , 2 )", "Shape($0, 2)"),
        ("[ 1 , 2 )", "Shape(1, 2)"),
        // What the arena has no node for: the engine's, over its leaves
        // and symbols.
        ("f ( cellN0 )", "Written($0)"),
        ("cellN0 = x", "Written($0, x)"),
        ("a implies b", "Written(a, b)"),
    ];
    for (text, want) in cases {
        assert_eq!(lowered(text).as_deref(), Ok(want), "{text}");
    }
}

/// `f` run on a stack of 8 MB: a chain at the limits, which a debug
/// build's frames read on a larger stack than a test thread's
/// (`tests/math_depth.rs`).
fn on_a_large_stack(f: fn()) {
    std::thread::Builder::new()
        .stack_size(8 << 20)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn what_is_refused() {
    on_a_large_stack(refusals);
}

fn refusals() {
    let refused = |text: &str| lowered(text).expect_err(text);
    // One term and a trailing sign lacks an operand, as `x + y +` does
    // (math.display-blanks, #3490), but in an exponent, where it is an
    // ion's charge.
    assert_eq!(refused("2 +"), "a missing operand");
    assert_eq!(refused("cellN0 -"), "a missing operand");
    assert_eq!(lowered("C ^ ( 2 + )").as_deref(), Ok("Pow(C, 2+)"));
    assert_eq!(refused("2 + * 3"), "a missing operand");
    assert_eq!(refused("x ^ ( ) + 1"), "a missing operand");
    assert_eq!(
        refused("clamp( cellN0 , 2 , 1 )"),
        "clamp's lower bound is above its upper"
    );
    assert_eq!(
        refused("clamp( cellN0 , cellN1 , 1 )"),
        "clamp's bounds must be numbers"
    );
    assert_eq!(
        refused("round( cellN0 , 1 , 2 )"),
        "round does not take 3 arguments"
    );
    assert!(refused("( 1 + 2").starts_with("Expecting )"));
    // The chain guard and the engine's nesting.
    let sum = |n: usize| vec!["x"; n].join(" + ");
    assert!(lowered(&sum(512)).is_ok());
    assert_eq!(refused(&sum(513)), too_deep(crate::limits::MAX_MATH_DEPTH));
    let nested = |n: usize| format!("{}x{}", "( ".repeat(n), " )".repeat(n));
    assert!(lowered(&nested(11)).is_ok());
    assert!(super::super::expr::is_too_deep(&refused(&nested(12))));
}

/// Each corpus text's reading: `N` numeric, `S` symbolic, or `!` and why
/// not, against `tests/math-corpus/<name>.readings`. `SPEC_UPDATE=1`
/// writes the snapshot.
#[test]
fn the_corpora_read_as_their_snapshots() {
    // The corpora hold the depth tests' texts at the limits.
    on_a_large_stack(corpora_read_as_their_snapshots);
}

fn corpora_read_as_their_snapshots() {
    let dir = format!("{}/tests/math-corpus", env!("CARGO_MANIFEST_DIR"));
    let mut changed = Vec::new();
    for name in ["core-tests", "js-tests"] {
        let texts = std::fs::read_to_string(format!("{dir}/{name}.txt")).unwrap();
        let readings: String = texts
            .lines()
            .map(|text| {
                let mut arena = Arena::default();
                let reading = match tokens(text).and_then(|t| parse(&t, &mut arena)) {
                    Ok(id) if arena.is_numeric(id) => "N".to_string(),
                    Ok(_) => "S".to_string(),
                    Err(why) => format!("! {}", why.chars().take(60).collect::<String>()),
                };
                format!("{reading}\t{}\n", text.chars().take(80).collect::<String>())
            })
            .collect();
        let path = format!("{dir}/{name}.readings");
        if std::env::var_os("SPEC_UPDATE").is_some() {
            std::fs::write(&path, &readings).unwrap();
        } else if std::fs::read_to_string(&path).ok().as_deref() != Some(&readings) {
            changed.push(path);
        }
    }
    assert!(
        changed.is_empty(),
        "readings changed: {changed:?}; rerun with SPEC_UPDATE=1 and commit them if intended"
    );
}

#[test]
fn texts_differing_in_their_numbers_share_one_parse() {
    PARSED.with(|p| p.borrow_mut().clear());
    let cases = [
        ("cellN0 + 3", "Add($0, 3)"),
        ("cellN1 + 4", "Add($1, 4)"),
        ("cellN7 + 2.5", "Add($7, 2.5)"),
    ];
    for (text, want) in cases {
        assert_eq!(lowered(text).as_deref(), Ok(want), "{text}");
    }
    PARSED.with(|p| assert_eq!(p.borrow().len(), 1));
    // A number repeated is one leaf; numbers that differ are two.
    assert_eq!(lowered("2 cellN0 + 2").as_deref(), Ok("Add(Mul(2, $0), 2)"));
    assert_eq!(lowered("2 cellN0 + 3").as_deref(), Ok("Add(Mul(2, $0), 3)"));
    // A number inside a symbol the engine makes (a trailing sign, as in an
    // ion's charge) is spelled back.
    assert_eq!(lowered("C ^ ( 2.5 + )").as_deref(), Ok("Pow(C, 2.5+)"));
}
