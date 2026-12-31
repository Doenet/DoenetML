//! An extend or a copy, in a module, of what the module's attribute gives
//! keeps what it writes itself in each copy of the module (PLACEMENT-1.3,
//! COPIES-1.5, #2978).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::text;

fn module(attributes: &str, content: &str, copy: &str) -> Document {
    load(&format!(
        r#"<setup><module name="m"><moduleAttributes>{attributes}</moduleAttributes>{content}</module></setup><module copy="$m" {copy} name="c"/>"#
    ))
    .unwrap()
}

#[test]
fn a_number_keeps_its_display_digits() {
    let doc = module(
        r#"<number name="k">1.2345</number>"#,
        r#"<p name="p"><number displayDigits="2" extend="$k"/> <number displayDigits="2" copy="$k"/> <number name="z" displayDigits="1" extend="$k"/> $z.displayDigits <number extend="$z"/> $k</p>"#,
        r#"k="9.8765""#,
    );
    assert_eq!(text(&doc, "c.p"), "9.9 9.9 10 1 10 9.88");
}

#[test]
fn a_math_keeps_its_simplify() {
    let doc = module(
        r#"<math name="k">x+x</math>"#,
        r#"<p name="p">$k|<math name="z" simplify extend="$k"/>|<math simplify copy="$k"/>|<math extend="$z"/>|<math extend="$z" displayDigits="4"/></p>"#,
        r#"k="y+y""#,
    );
    assert_eq!(text(&doc, "c.p"), "y + y|2 y|2 y|2 y|2 y");
}

#[test]
fn lists_texts_and_functions_keep_theirs() {
    let doc = module(
        r#"<list name="l">1.234 2.345</list><text name="t">a</text><function name="f">x^2</function>"#,
        r#"<p name="p"><list extend="$l" displayDigits="2"/></p><p name="q">[<text name="z" extend="$t" hide/>] $z.hidden</p><p name="r"><function name="g" extend="$f" domain="[0,1]"/>$g.domain $$g(2) $$g(0.5)</p>"#,
        r#"l="8.888 9.999" t="hello" f="x^3""#,
    );
    assert_eq!(text(&doc, "c.p"), "8.9, 10");
    assert_eq!(text(&doc, "c.q"), "[] true");
}

/// An extend is what it extends, so a drag of either moves both, and what
/// the module's copy was given; a copy is a point of its own.
#[test]
fn an_extend_stays_linked_and_a_copy_does_not() {
    let mut doc = load(
        r#"<setup><module name="m"><moduleAttributes><point name="P">(1,2)</point></moduleAttributes><graph><point name="a" extend="$P"/><point name="b" extend="$P" styleNumber="3"/><point name="d" copy="$P" styleNumber="4"/></graph><p name="p">$P $a $b $d $b.styleNumber $d.styleNumber</p></module></setup><module copy="$m" P="(3,4)" name="c"/><point name="Q">(5,6)</point><module copy="$m" P="$Q" name="e"/><p name="q">$Q</p>"#,
    )
    .unwrap();
    let at = |doc: &Document, p: &str| text(doc, p);
    assert_eq!(at(&doc, "c.p"), "(3, 4) (3, 4) (3, 4) (3, 4) 3 4");
    common::move_point(&mut doc, "c.a", 0.0, 1.0);
    assert_eq!(at(&doc, "c.p"), "(0, 1) (0, 1) (0, 1) (3, 4) 3 4");
    common::move_point(&mut doc, "c.b", 2.0, 1.0);
    assert_eq!(at(&doc, "c.p"), "(2, 1) (2, 1) (2, 1) (3, 4) 3 4");
    common::move_point(&mut doc, "c.d", 7.0, 7.0);
    assert_eq!(at(&doc, "c.p"), "(2, 1) (2, 1) (2, 1) (7, 7) 3 4");
    common::move_point(&mut doc, "e.b", 8.0, 1.0);
    // A copy of what holds `$Q` holds `$Q` (COPIES-1.5).
    assert_eq!(at(&doc, "e.p"), "(8, 1) (8, 1) (8, 1) (8, 1) 3 4");
    assert_eq!(at(&doc, "q"), "(8, 1)");
}

/// As they are outside a module.
#[test]
fn a_copy_of_a_point_that_holds_a_reference_follows_it() {
    let mut doc = load(
        r#"<graph><point name="Q">(5,6)</point><point name="P">$Q</point><point name="d" copy="$P" styleNumber="4"/></graph><p name="p">$d</p>"#,
    )
    .unwrap();
    common::move_point(&mut doc, "Q", 8.0, 1.0);
    assert_eq!(text(&doc, "p"), "(8, 1)");
}

/// In a repeat or a conditional in the module, in a module copied in a
/// repeat, and in a `copyWithState`.
#[test]
fn in_other_templates_and_a_copy_with_state() {
    let what = r#"<number displayDigits="2" extend="$k"/> <math simplify extend="$e"/> <math simplify copy="$e"/>"#;
    let head = r#"<setup><module name="m"><moduleAttributes><number name="k">1.2345</number><math name="e">x+x</math></moduleAttributes>"#;
    for (content, copy, shows) in [
        (
            format!(r#"<repeatForSequence length="1">{what}</repeatForSequence>"#),
            r#"<module copy="$m" k="9.8765" e="y+y"/>"#,
            "9.9 2 y 2 y",
        ),
        (
            format!(
                r#"<conditionalContent><case condition="$k>5">{what}</case><else>less {what}</else></conditionalContent>"#
            ),
            r#"<module copy="$m" k="9.8765" e="y+y"/> <module copy="$m" k="3.8765" e="z+z"/>"#,
            "9.9 2 y 2 y less 3.9 2 z 2 z",
        ),
        (
            what.to_string(),
            r#"<repeatForSequence length="2" valueName="v"><module copy="$m" k="9.8765$v" e="y+$v y"/> </repeatForSequence>"#,
            "9.9 2 y 2 y, 20 3 y 3 y",
        ),
        (
            what.to_string(),
            r#"<module copyWithState="$m" k="9.8765" e="y+y"/>"#,
            "9.9 2 y 2 y",
        ),
    ] {
        let doc = load(&format!(
            r#"{head}{content}</module></setup><div name="p">{copy}</div>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p").trim(), shows, "{content}{copy}");
    }
}

/// A copy or an extend of what a module's copy was given has that, not the
/// module's default; so has one of what extends or copies it there.
#[test]
fn a_copy_of_what_a_module_copy_was_given() {
    let doc = load(
        r#"<setup><module name="m"><moduleAttributes><math name="e">x+x</math><number name="k">1.2345</number><point name="P">(1,2)</point><function name="f">x^2</function><text name="t">a</text></moduleAttributes><math name="z" extend="$e"/><math name="w" extend="$e" simplify/><number name="n" copy="$k"/><point name="A" extend="$P"/></module></setup>
        <module copy="$m" e="y+y" k="9.8765" P="(3,4)" f="x^3" t="hi" name="c"/>
        <p name="p"><math copy="$c.e"/>|<math simplify copy="$c.e"/>|<number copy="$c.k"/>|<number copy="$c.k" displayDigits="2"/>|<text copy="$c.t"/>|<point copy="$c.P"/>|<function copy="$c.f" name="g" domain="[0,1]"/>$g.domain $$g(0.5)</p>
        <p name="q"><math copy="$c.z"/>|<math copy="$c.w"/>|<math copy="$c.w" simplify="none"/>|<number copy="$c.n"/>|<point copy="$c.A"/></p>"#,
    )
    .unwrap();
    let p = text(&doc, "p");
    assert!(p.starts_with("y + y|2 y|9.88|9.9|hi|(3, 4)|"), "{p}");
    assert!(p.ends_with("[0, 1] 0.125"), "{p}");
    assert_eq!(text(&doc, "q"), "y + y|2 y|y + y|9.88|(3, 4)");
}

/// A `styleNumber` written on an extend or a copy is kept in a copy of
/// what holds it (COPIES-1.9).
#[test]
fn a_style_number_written_on_an_extend_is_copied() {
    let doc = load(
        r#"<section name="s"><point name="P">(1,2)</point><graph><point name="b" extend="$P" styleNumber="3"/><point name="d" copy="$P" styleNumber="4"/></graph><p name="p">$b.styleNumber $d.styleNumber</p></section><section copy="$s" name="s2"/>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "s2.p"), "3 4");
}

/// A number or a math that is one reference shows by that one's settings
/// where it writes none, given by a module's attribute too (VALUES-2.1).
#[test]
fn what_one_reference_gives_shows_by_its_settings() {
    let doc = load(
        r#"<number name="N" displayDigits="2">9.8765</number><math name="M" displayDecimals="1">3.14159x</math><list name="l" displayDigits="2">7.777 8.888</list>
        <setup><module name="m"><moduleAttributes><number name="k">1.2345</number><math name="e">x+x</math><number name="j" displayDigits="4">1.23456</number></moduleAttributes><p name="p">$k $e <number extend="$k"/> <math>$e</math> <number copy="$k"/> $k.displayDigits $j</p></module></setup>
        <module copy="$m" k="$N" e="$M" j="$N" name="a"/><module copy="$m" k="$l[1]" name="b"/><module copy="$m" k="$N+0" j="$N.value" name="d"/>
        <repeatForSequence name="r" length="1"><module copy="$m" k="$N" name="a"/></repeatForSequence>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "a.p"), "9.9 3.1 x 9.9 3.1 x 9.9 2 9.877");
    assert!(text(&doc, "b.p").starts_with("7.8 x + x 7.8"));
    assert_eq!(text(&doc, "d.p"), "9.88 x + x 9.88 x + x 9.88 3 9.877");
    assert_eq!(text(&doc, "r[1].a.p"), "9.9 x + x 9.9 x + x 9.9 2 1.235");
}

/// A line has no value a reference reads, so one given as a reference is
/// that line, as an extend of it is; the document failed to load.
#[test]
fn a_line_given_as_a_reference_is_that_line() {
    let mut doc = load(
        r#"<graph><line name="k" through="(0,1) (1,4)"/></graph>
        <setup><module name="m"><moduleAttributes><line name="L" styleNumber="3">y=x</line></moduleAttributes><graph>$L<line name="E" extend="$L" styleNumber="4"/><line name="F" copy="$L"/></graph><p name="p">$L.slope $L.styleNumber $E.slope $E.styleNumber $F.slope</p></module></setup>
        <module copy="$m" L="$k" name="c"/><module copy="$c" name="d"/><p name="q">$c.L.slope $k.slope</p>"#,
    )
    .unwrap();
    let errors = (doc.diagnostics().iter()).filter(|d| !d.code.starts_with("doenet-a"));
    assert_eq!(errors.count(), 0, "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "c.p"), "3 3 3 4 3");
    assert_eq!(text(&doc, "d.p"), "3 3 3 4 3");
    // A drag of it is one of `k`.
    let ends = [("x1", "y1"), ("x2", "y2")];
    common::move_points(&mut doc, "c.L", &ends, &[(0.0, 0.0), (1.0, 2.0)]);
    assert_eq!(text(&doc, "q"), "2 2");
    assert_eq!(text(&doc, "c.p"), "2 3 2 4 3");
}

/// Refused where the extend is in another template than what gives it, at
/// the module's copy: the rest of the document loads.
#[test]
fn one_extended_in_a_repeat_is_refused_alone() {
    let doc = load(
        r#"<graph><line name="k">y=3x+1</line></graph><setup><module name="m"><moduleAttributes><line name="L">y=x</line></moduleAttributes><graph><line extend="$L" styleNumber="4"/></graph></module></setup><repeatForSequence length="1"><module copy="$m" L="$k"/></repeatForSequence><p name="p">after</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "after");
    assert!(!doc.diagnostics().is_empty());
}

/// One given on through a module in the module, or through two, is that
/// component too: the inner module showed its default.
#[test]
fn a_shape_given_on_to_a_module_inside_is_that_shape() {
    let mut doc = load(
        r#"<graph><line name="k" through="(0,1) (1,4)"/><polygon name="g" vertices="(0,0) (3,0) (0,3)"/></graph>
        <setup><module name="m"><moduleAttributes><line name="L">y=x</line><polygon name="G" vertices="(0,0) (1,0) (0,1)"/></moduleAttributes><graph>$L$G</graph><p name="p">$L.slope $G.area</p></module>
        <module name="o"><moduleAttributes><line name="L">y=x</line><polygon name="G" vertices="(0,0) (1,0) (0,1)"/></moduleAttributes><module copy="$m" name="i" L="$L" G="$G"/></module>
        <module name="u"><moduleAttributes><line name="L">y=x</line><polygon name="G" vertices="(0,0) (1,0) (0,1)"/></moduleAttributes><module copy="$o" name="j" L="$L" G="$G"/></module></setup>
        <module copy="$o" L="$k" G="$g" name="c"/><module copy="$u" L="$k" G="$g" name="d"/><module copy="$o" name="e"/><p name="q">$k.slope</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "c.i.p"), "3 4.5");
    assert_eq!(text(&doc, "d.j.i.p"), "3 4.5");
    assert_eq!(text(&doc, "e.i.p"), "1 0.5");
    let ends = [("x1", "y1"), ("x2", "y2")];
    common::move_points(&mut doc, "c.i.L", &ends, &[(0.0, 0.0), (1.0, 2.0)]);
    assert_eq!(text(&doc, "q"), "2");
    assert_eq!(text(&doc, "d.j.i.p"), "2 4.5");
}
