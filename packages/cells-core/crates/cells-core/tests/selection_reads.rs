//! What a selection reads from elsewhere: its excludes and its
//! combinations, from lists, texts and numbers (#3892).

mod common;
use common::*;

/// A combination or an exclude read from a list's entries or a text is
/// the numbers it holds (#3892): `($ec)` and `$ec` of `<list>1 2</list>`
/// leave `2, 1` alone, and `exclude="$ec"` of `<list>1 3</list>` leaves 2.
#[test]
fn combinations_and_excludes_read_from_a_list_are_its_numbers() {
    for seed in 0..8 {
        let doc = cells_core::testing::test_utils::load_with_seed(
            r#"<list name="ec">1 2</list><list name="ex">1 3</list><text name="t1">1</text>
               <p name="a"><selectFromSequence from="1" to="2" numToSelect="2" excludeCombinations="($ec)"/></p>
               <p name="b"><selectFromSequence from="1" to="2" numToSelect="2" excludeCombinations="$ec"/></p>
               <p name="c"><selectFromSequence from="1" to="2" numToSelect="2" excludeCombinations="($t1 2)"/></p>
               <p name="d"><selectFromSequence from="1" to="3" exclude="$ex"/></p>"#,
            seed,
        )
        .unwrap();
        let shows = |name| doc.rendered_text(doc.resolve_path(name).unwrap());
        assert_eq!(shows("a"), "2, 1", "seed {seed}");
        assert_eq!(shows("b"), "2, 1", "seed {seed}");
        assert_eq!(shows("c"), "2, 1", "seed {seed}");
        assert_eq!(shows("d"), "2", "seed {seed}");
    }
}

/// A value drawn with `fixed` written takes a write while `fixed` is
/// false, kept through a reload; one without holds it (INHERITANCE-2.3,
/// #3892).
#[test]
fn a_value_drawn_with_fixed_written_takes_a_write_while_it_is_false() {
    const SRC: &str = r#"<booleanInput name="f"/>
<p><selectFromSequence name="a" from="5" to="5"/> <selectFromSequence name="b" from="6" to="6" fixed="$f"/> <selectFromSequence name="c" from="1" to="1" numToSelect="2" withReplacement fixed="false"/></p>
<mathInput name="ma">$a</mathInput><mathInput name="mb">$b</mathInput><mathInput name="mc" bindValueTo="$c[2]"/>"#;
    let write = |doc: &mut cells_core::Document, name: &str, v: f64| {
        doc.request(&[req(doc, name, "value", v)]);
    };
    let mut doc = cells_core::testing::test_utils::load_unpruned(SRC).unwrap();
    write(&mut doc, "ma", 9.0);
    write(&mut doc, "mb", 8.0);
    write(&mut doc, "mc", 7.0);
    let shown = |doc: &cells_core::Document| [text(doc, "a"), text(doc, "b"), text(doc, "c")];
    assert_eq!(shown(&doc), ["5", "8", "1, 7"]);
    set(&mut doc, "f", "value", 1.0);
    write(&mut doc, "mb", 3.0);
    assert_eq!(text(&doc, "b"), "8");
    let saved = doc.save_state();
    let mut fresh = cells_core::testing::test_utils::load_unpruned(SRC).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(shown(&fresh), ["5", "8", "1, 7"]);
}

/// Each pick of a select of several with `fixed` written reads the one
/// draw, not the value written over the first: reading the first pick
/// once loaded as a cycle (CORE-REQUESTS row 183). A write to one pick
/// leaves the others as drawn.
#[test]
fn every_pick_of_a_select_with_fixed_written_reads_the_draw() {
    const SRC: &str = r#"<p name="t"><selectFromSequence name="s" from="1" to="1000" numToSelect="3" fixed="false"/></p>
<mathInput name="m1" bindValueTo="$s[1]"/><mathInput name="m3" bindValueTo="$s[3]"/>"#;
    for seed in 0..4 {
        let mut doc = cells_core::testing::test_utils::load_with_seed(SRC, seed).unwrap();
        let drawn: Vec<String> = text(&doc, "t").split(", ").map(str::to_string).collect();
        assert_eq!(drawn.len(), 3, "seed {seed}");
        assert!(
            drawn[0] != drawn[1] && drawn[1] != drawn[2] && drawn[0] != drawn[2],
            "{drawn:?}"
        );
        doc.request(&[req(&doc, "m1", "value", 1001.0)]);
        assert_eq!(
            text(&doc, "t"),
            format!("1001, {}, {}", drawn[1], drawn[2]),
            "seed {seed}"
        );
        doc.request(&[req(&doc, "m3", "value", 1003.0)]);
        assert_eq!(
            text(&doc, "t"),
            format!("1001, {}, 1003", drawn[1]),
            "seed {seed}"
        );
    }
}

/// A letter or a math drawn with `fixed` written takes a text or a math
/// written to it, kept through a reload, as a number drawn does
/// (INHERITANCE-2.3, #3861).
#[test]
fn a_letter_or_a_math_drawn_takes_a_write() {
    const SRC: &str = r#"<selectFromSequence name="a" type="letters" from="d" to="d" fixed="false"/><textInput name="i">$a</textInput>
<selectFromSequence name="b" type="math" from="x" step="1" length="1" fixed="false"/><mathInput name="j">$b</mathInput><p name="p">$a $b</p>"#;
    let load = cells_core::testing::test_utils::load;
    let mut doc = load(SRC).unwrap();
    assert_eq!(text(&doc, "p"), "d x");
    let typed = doc.typed_text("hi there");
    doc.request(&[req(&doc, "i", "value", typed)]);
    type_into(&mut doc, "j", "y+1");
    assert_eq!(text(&doc, "p"), "hi there y + 1");
    let mut fresh = load(SRC).unwrap();
    type_into(&mut fresh, "j", "q z^3");
    fresh.restore_state(&doc.save_state()).unwrap();
    assert_eq!(text(&fresh, "p"), "hi there y + 1");
}

/// Letters and maths drawn from values written elsewhere: the range, what
/// it excludes, and the combinations (CHOICES-2.6, #4637, #3004).
#[test]
fn letters_and_maths_read_their_parameters_from_values_written_elsewhere() {
    for seed in 0..6 {
        let doc = cells_core::testing::test_utils::load_with_seed(
            r#"<setup><math name="f">x</math><math name="st">y</math><number name="n">2</number><text name="a">m</text><text name="z">v</text><number name="k">9</number>
<list name="ml">x x+y</list><list name="tl" type="text">m <text>v</text></list><math name="e" extend="$f"/><text name="t">$a</text></setup>
<p name="p1"><selectFromSequence type="math" from="$f" step="$st" length="$n" exclude="x"/></p>
<p name="p2"><selectFromSequence type="math" from="x" step="y" length="3" exclude="$ml"/></p>
<p name="p3"><selectFromSequence type="letters" from="$a" to="$z" step="$k" exclude="$t"/></p>
<p name="p4"><selectFromSequence type="math" from="x" step="y" length="2" numToSelect="2" excludeCombinations="$ml"/></p>
<p name="p5"><selectFromSequence type="math" from="x" step="y" length="2" numToSelect="2" excludeCombinations="(x+y $e)"/></p>
<p name="p6"><selectFromSequence type="letters" from="m" step="9" length="2" numToSelect="2" excludeCombinations="$tl"/></p>
<p name="p7"><selectFromSequence type="letters" from="m" step="9" length="2" numToSelect="2" excludeCombinations="($tl[2] $t)"/></p>"#,
            seed,
        )
        .unwrap();
        for (name, shows) in [
            ("p1", "x + y"),
            ("p2", "x + 2 y"),
            ("p3", "v"),
            ("p4", "x + y, x"),
            ("p5", "x, x + y"),
            ("p6", "v, m"),
            ("p7", "m, v"),
        ] {
            assert_eq!(text(&doc, name), shows, "{name}, seed {seed}");
        }
    }
}

/// One of them that a reader can change is refused where it is read
/// (CHOICES-2.3).
#[test]
fn letters_and_maths_read_no_value_a_reader_can_change() {
    let setup = r#"<setup><math name="m">x</math><text name="t">m</text><number name="n">2</number></setup><mathInput bindValueTo="$m"/><textInput bindValueTo="$t"/><mathInput bindValueTo="$n"/>"#;
    for (attrs, at) in [
        (r#"type="math" from="$m" step="y" length="2""#, "from"),
        (r#"type="math" from="x" step="$m" length="2""#, "step"),
        (r#"type="math" from="x" step="y" length="$n""#, "length"),
        (
            r#"type="math" from="x" step="y" length="2" exclude="$m""#,
            "exclude",
        ),
        (
            r#"type="math" from="x" step="y" length="2" numToSelect="2" excludeCombinations="($m x+y)""#,
            "excludeCombinations",
        ),
        (r#"type="letters" from="$t" length="2""#, "from"),
        (
            r#"type="letters" from="m" length="2" exclude="$t""#,
            "exclude",
        ),
    ] {
        let doc =
            cells_core::testing::test_utils::load(&format!("{setup}<selectFromSequence {attrs}/>"))
                .unwrap();
        let found: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .map(|d| (d.code, d.attribute.as_deref()))
            .collect();
        assert_eq!(found, [("doenet-e0070", Some(at))], "{attrs}");
    }
}
