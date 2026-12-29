//! `<math>`: numeric expressions lower to operators at build time; symbolic
//! ones are math cells holding engine handles, instantiated and evaluated by
//! symbolic instructions.

mod common;

use cells_core::Document;
use cells_core::program::Op;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::{req, set_unchecked};

/// Whether the program runs the engine, other than for a lowered math's
/// expression, made only while the value is missing (ADR 0046), and the
/// text as written it shows (`written`, #3471): its display alone.
fn has_symbolic(doc: &Document) -> bool {
    let written: Vec<_> = cells_core::CompIdx::below(doc.n_components())
        .filter_map(|c| {
            let pi = doc.component_type(c).prop_index("written")?;
            doc.comp_cells(c).get(pi).copied()
        })
        .collect();
    doc.program.instrs.iter().any(|i| {
        matches!(i.op, Op::Sym(..))
            && !written.contains(&i.out)
            && !matches!(
                doc.program.sym_kind(&i.op),
                Some(cells_core::program::SymKind::InstantiateBlank { .. })
            )
    })
}

#[test]
fn numeric_math_lowers_to_operators_and_inverts_through_them() {
    let mut doc =
        load(r#"<numberInput name="a" value="2"/><math name="m">3$a + 2</math>"#).unwrap();
    assert_eq!(doc.value("m", "value"), Some(8.0));
    assert!(!has_symbolic(&doc), "a numeric math is plain operators");
    // Mul then Add: two instructions, reading the literals' constants;
    // the expression shown while the value is missing (ADR 0046); and the
    // text as written, the number in it, it shows (#3471).
    assert_eq!(doc.program.len(), 4);
    assert_eq!(
        doc.n_const, 8,
        "the document's two credit cells, 3 and 2, the anchor a math has outside a graph, \
         and the document's check work's `justSubmitted`, 0 and infinity (ADR 0097)"
    );
    assert_eq!(
        doc.rendered_text(doc.resolve_path("m").unwrap()),
        "3 * 2 + 2"
    );
    // Dragging the math's value inverts through the lowered chain.
    set_unchecked(&mut doc, "m", "value", 14.0);
    assert_eq!(doc.value("a", "value"), Some(4.0));
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_literal_operand_is_one_cell_for_every_iteration() {
    // A literal is a constant, and the build keeps one per value, not
    // one per iteration.
    let body = |n: &str| {
        format!(
            r#"<repeatForSequence name="r" length="5" valueName="v"><number name="n">{n}</number></repeatForSequence>"#
        )
    };
    // Unfolded: every iteration's `$v` is computed from its index, so the
    // operators run; folded, they read only constants (ADR 0028).
    let unfolded = |src: &str| {
        let options = cells_core::LoadOptions {
            fold: false,
            ..Default::default()
        };
        let json = cells_core::testing::test_utils::dast_json(src);
        cells_core::Document::load(json.as_bytes(), options)
            .unwrap()
            .0
    };
    let doc = unfolded(&body("$v^2 + max($v, 3)"));
    let plain = unfolded(&body("$v"));
    assert_eq!(doc.n_const, plain.n_const + 2, "one cell for 2, one for 3");
    let value = |doc: &cells_core::Document| {
        let n = doc.resolve_path("r[4].n").unwrap();
        doc.cells[doc.prop_cells(n, "value").unwrap()[0].index()]
    };
    assert_eq!(value(&doc), 20.0);
    assert_eq!(reference::check(&doc), None);
    let folded = load(&body("$v^2 + max($v, 3)")).unwrap();
    assert_eq!(value(&folded), 20.0);
    assert!(folded.program.is_empty(), "every operator folds");
}

#[test]
fn a_numbers_math_text_runs_no_engine() {
    // Its values are in `number.spec.rs`.
    let doc = load(r#"<numberInput name="a" value="3"/><number name="n">2$a^2 - (1 + $a)/2</number><number name="k">4 * pi</number>"#).unwrap();
    assert!(!has_symbolic(&doc));
}

#[test]
fn symbolic_math_is_a_handle_and_evaluates_to_nan() {
    let doc = load(r#"<numberInput name="a" value="2"/><math name="f">x^2 + $a</math><number name="n">$f</number>"#).unwrap();
    assert!(doc.value("f", "value").unwrap().is_nan());
    assert!(doc.value("n", "value").unwrap().is_nan());
    assert!(has_symbolic(&doc));
    let handle = doc.value("f", "expr").unwrap();
    assert!(handle.fract() == 0.0 && handle >= 0.0);
    // The handle is derived from the template and `a`: no inverse.
    let mut doc = doc;
    let tick = doc.request(&[req(&doc, "f", "expr", 0.0)]);
    assert_eq!(tick.dropped.len(), 1);
    assert_eq!(doc.math_text(doc.cell("f", "expr").unwrap()), "x^2 + 2");
    doc.request(&[req(&doc, "a", "value", 5.0)]);
    assert_eq!(doc.math_text(doc.cell("f", "expr").unwrap()), "x^2 + 5");
}

#[test]
fn function_calls_lower_to_their_operators_and_a_clamp_inverts_by_projection() {
    // Their values are in `number.spec.rs`.
    let mut doc = load(
        r#"<numberInput name="a" value="2.6"/><numberInput name="b" value="-4"/>
<number name="r">round($a)</number>
<number name="f">floor($a) + 1</number>
<number name="lo">min($a, $b, 0)</number>
<number name="hi">max($a, 2$b)</number>
<number name="c">clamp(3$a, -2*3, 6)</number>
<number name="k">max(1, round(2.5)) + floor(-0.5)</number>"#,
    )
    .unwrap();
    assert!(!has_symbolic(&doc));
    // A clamp inverts by projection: asking for 9 asks for 6, so a = 2.
    set_unchecked(&mut doc, "c", "value", 9.0);
    assert_eq!(doc.value("a", "value"), Some(2.0));
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_nested_call_builds_the_same_operators_as_a_chain_of_numbers() {
    let ops = |src: &str| {
        let doc = load(src).unwrap();
        doc.program
            .instrs
            .iter()
            .map(|i| match (i.op, doc.program.vec_op(&i.op)) {
                (_, Some(v)) => format!("{v:?}"),
                (Op::Min(..), _) => "Min".to_string(),
                (other, _) => format!("{other:?}"),
            })
            .collect::<Vec<_>>()
    };
    let a = r#"<numberInput name="a" value="2"/><numberInput name="b" value="1"/>"#;
    assert_eq!(
        ops(&format!(
            "{a}<number name='c'>clamp(min($a, $b), -9, 9)</number>"
        )),
        ops(&format!(
            r#"{a}<number name="m">min($a, $b)</number><number name="c">clamp($m, -9, 9)</number>"#
        )),
    );
}

#[test]
fn a_math_is_written_in_latex_rounded_as_the_current_core_writes_it() {
    // math.test.ts, "display digits and decimals": 3 digits and at least 2
    // decimals by default, the display's only.
    use cells_core::sym::Display;
    let doc = load(r#"<math name="m">31.3835205397397634 x + 4pi</math>"#).unwrap();
    let expr = doc.cell("m", "expr").unwrap();
    let latex = |d: &Display| doc.display_latex(expr, d).replace(' ', "");
    assert_eq!(latex(&Display::default()), "31.38x+4\\pi");
    let five = Display {
        digits: 5.0,
        decimals: f64::NEG_INFINITY,
        ..Display::default()
    };
    assert_eq!(latex(&five), "31.384x+4\\pi");
    assert!(
        doc.math_text(expr).contains("31.38352"),
        "the value keeps its digits"
    );
}

/// A math whose value is a number writes its text's scripts in Unicode, as
/// one holding an expression does and as the current core's math writes
/// it (`1.54 * 10⁻¹⁷`); a `<number>` writes its own as written.
#[test]
fn a_numbers_scripts_in_a_maths_text_are_unicode() {
    let doc = load(
        r#"<math name="m" displaySmallAsZero="false">0.000000000000000015382487</math><p name="p">$m.text</p>
<number name="n" displaySmallAsZero="false">0.000000000000000015382487</number><p name="q">$n.text</p>"#,
    )
    .unwrap();
    let text = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(text("p"), "1.54 * 10⁻¹⁷");
    assert_eq!(text("q"), "1.54 * 10^(-17)");
}

/// `%` after what it follows reads as text notation's percent where the
/// math holds a reference or a component too (`$n%`, `<number>50</number>%`,
/// `$mi = 40% and …`), as it does after a number (math.notation,
/// CORE-REQUESTS row 11): it parses, shows, and an answer it writes is
/// built and grades a percent as its share.
#[test]
fn a_percent_after_a_reference_or_a_component_is_read() {
    let src = r#"<number name="n">3</number><p name="p"><math>40% + 1</math>|<math>$n%</math>|<math><number>50</number>%</math></p>"#;
    let doc = load(src).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "40 % + 1|3 %|50 %");

    let graded = |src: &str, latex: &str| {
        let mut doc = load(src).unwrap();
        assert!(
            !doc.diagnostics()
                .iter()
                .any(|d| d.message.contains("parse")),
            "{:?}",
            doc.diagnostics()
        );
        let mi = doc.resolve_path("mi").unwrap();
        let h = doc.parse_math_latex_for(mi, latex).unwrap();
        let typed = doc.typed_text(latex);
        doc.act(mi, "updateImmediateValue", &[h, typed]);
        doc.act(mi, "updateValue", &[]);
        let a = doc.resolve_path("a").unwrap();
        doc.act(a, "submitAnswer", &[]);
        doc.rendered_text(doc.resolve_path("g").unwrap())
    };
    let award = r#"<answer name="a"><mathInput name="mi"/><award><number>50</number>%</award></answer><p name="g">$a.creditAchieved</p>"#;
    assert_eq!(graded(award, r"50\%"), "1");
    assert_eq!(graded(award, "0.5"), "1");
    assert_eq!(graded(award, "50"), "0");
    let when = r#"<mathInput name="mi"/><answer name="a"><award><when>$mi = 40% and $mi = 40%</when></award></answer><p name="g">$a.creditAchieved</p>"#;
    assert_eq!(graded(when, r"40\%"), "1");
    assert_eq!(graded(when, "40"), "0");
}

/// `mod(a, b)` written in math is evaluated where math is numeric, as the
/// current core does (CORE-REQUESTS row 190, the user's decision): in a
/// `<number>`, over references, and in a graph's anchor. A symbolic math
/// keeps it as written unless simplified. The value is the `<mod>`
/// operator's: `a` less the multiple of `b` at or below it, `a` for a `b`
/// of 0. A percent in a number is its share.
#[test]
fn mod_written_in_math_is_evaluated_where_math_is_numeric() {
    let src = r#"<number name="k">5</number><number name="c">3</number>
<p name="n"><number>mod(4,3)</number>|<number>mod(-4,3)</number>|<number>mod(4,-3)</number>|<number>mod(5.5,2)</number>|<number>mod(-5.5,2)</number>|<number>mod($k-1, $c)+1</number>|<number>mod(7,0)</number></p>
<p name="m"><math>mod(4,3)</math>|<math>mod($k, $c)</math>|<math>mod(x, 3)</math>|<math simplify>mod($k, $c)</math></p>
<graph decorative><text name="t" anchor="(mod(5,3), 1)">hi</text></graph><p name="ta">$t.anchor</p>
<math name="pm">50%</math><math name="dm">180 deg</math><p name="pct"><number>50%</number>|<number>$pm</number>|<number>180 deg</number>|<number>$dm</number>|<number>$5</number></p>"#;
    let doc = load(src).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let text = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(text("n"), "1|2|-2|1.5|0.5|2|7");
    assert_eq!(text("m"), "mod(4, 3)|mod(5, 3)|mod(x, 3)|2");
    assert_eq!(text("ta"), "(2, 1)");
    // Units are their values, as the current core's: a percent its share,
    // a degree its radians and a dollar its amount.
    assert_eq!(text("pct"), "0.5|0.5|3.14|3.14|5");
}

/// A reference in a number's or a math's text is still a reference beside
/// the units the text reads (`$5`, `50%`, `180 deg`): `$m`, `$(m)` and
/// `$P.x` are the values they name, and a math with one shows its units as
/// written, as the current core's (#4790's prime, `$m'`, aside).
#[test]
fn references_beside_units_are_references() {
    let src = r#"<number name="m">2</number><point name="P">(3,4)</point>
<p name="n"><number>$m+1</number>|<number>$(m)+1</number>|<number>$P.x+1</number>|<number>$m%</number>|<number>$5+$m</number></p>
<p name="a"><math>$m+1</math>|<math>$(m)+1</math>|<math>$P.x+1</math>|<math>$m%</math>|<math>$5+$m</math>|<math>180 deg+$m</math>|<math>50%+$m</math></p>"#;
    let doc = load(src).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let text = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(text("n"), "3|3|4|0.02|7");
    assert_eq!(
        text("a"),
        "2 + 1|2 + 1|3 + 1|2 %|$ 5 + 2|180 deg + 2|50 % + 2"
    );
}

/// A prime after a reference in a math's text is read as a prime of what
/// it names, shown as written, and a number of one is NaN, as the current
/// core reads them (#4790).
#[test]
fn a_prime_after_a_reference_is_its_prime() {
    let src = r#"<number name="m">2</number><math name="q">x+1</math><function name="f">x^2</function>
<p name="a"><math>$q'</math>|<math>$(q)'</math>|<math>$m'</math>|<math>x'+$m</math>|<math>$f'</math>|<number>$m'</number>|<number>$q'</number></p>"#;
    let doc = load(src).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let text = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(text("a"), "(x + 1)'|(x + 1)'|2'|x' + 2|x²'|NaN|NaN");
}

/// An `<m>` read where a value is is its math: in a `<math>`, with a blank
/// for an empty input in it, and in a `<mathInput>`; an `<m>`, an `<me>`
/// read as a text is the text of its math, and an extend of one is made
/// into what it shows and nothing further; in a `<boolean>` it is no
/// boolean, named as itself (#4267).
#[test]
fn notation_read_as_a_value_is_its_math() {
    let doc = load(
        r#"<m name="m">x^2+y</m><m name="n">\frac{1}{2}</m><me name="e">x^2</me><m name="a">x = <mathInput/> + 3</m>
        <p name="p"><text>$m</text>; <text>$n</text>; <text>$e</text>; <text>a $m b</text>|<math>$m+1</math>|<math>$a</math>|<mathInput>$m</mathInput>|<boolean>$m</boolean>|<text extend="$e"/>|<math extend="$m"/></p><p name="q"><number extend="$e"/></p>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&doc, "p"),
        "x² + y; 1/2; x²; a x² + y b|x² + y + 1|x = ＿ + 3|x² + y|false|x²|x² + y"
    );
    // An `<me>` is made only into a text, which a number is not.
    assert!(doc.diagnostics().iter().any(|d| {
        d.message
            .starts_with("cannot extend a <md> (extend=\"$e\") as a <number>")
    }));
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.message == "$m is a <m>, not true or false")
    );
}
