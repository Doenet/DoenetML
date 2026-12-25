//! What a repeat reads by the position of its iteration among things
//! written one by one (a collect's items, `$c[$i]` with `indexName`): each
//! iteration its own, though the check stamps one iteration for all
//! (ADR 0032, ADR 0123). And what a repeat holds again: a group copied in
//! its own repeat, a repeat with lists in a copied group (REPEATS-2.1,
//! COPIES-1.10).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

/// `<p name="p">` of `body` after `before`, with no error.
fn clean(before: &str, body: &str) -> Document {
    let doc = load(&format!(
        r#"<mathInput name="n" prefill="3"/>{before}<section name="p">{body}</section>"#
    ))
    .unwrap_or_else(|e| panic!("{body}: {e:?}"));
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{body}: {errors:?}");
    doc
}

/// `items` in a setup, gathered there as `c`, components of type `ty`.
fn gathered(ty: &str, items: &str) -> String {
    format!(
        r#"<setup><group name="g">{items}</group><collect name="c" componentType="{ty}" from="$g"/></setup>"#
    )
}

/// What `body` shows in a repeat over `c`, item `$v`.
fn over(ty: &str, items: &str, body: &str) -> Document {
    clean(
        &gathered(ty, items),
        &format!(r#"<p><repeat for="$c" valueName="v">{body}; </repeat></p>"#),
    )
}

/// What `body` shows in a repeat by position, item `$c[$i]`.
fn by_index(ty: &str, items: &str, body: &str) -> Document {
    clean(
        &gathered(ty, items),
        &format!(
            r#"<p><repeatForSequence length="2" indexName="i">{body}; </repeatForSequence></p>"#
        ),
    )
}

const POINTS: &str = "<point>(1,2)</point><point>($n,4)</point>";

#[test]
fn a_repeat_shows_each_point_a_collect_in_a_setup_gathers() {
    for body in [
        "$v",
        "<math>$v</math>",
        "<text>$v</text>",
        r#"<point extend="$v"/>"#,
        r#"<point copy="$v"/>"#,
        "<list>$v</list>",
    ] {
        let mut doc = over("point", POINTS, body);
        assert_eq!(shown(&doc), "(1, 2);, (3, 4);", "{body}");
        common::type_into(&mut doc, "n", "7");
        if !body.contains("copy=") {
            assert_eq!(shown(&doc), "(1, 2);, (7, 4);", "{body}");
        }
    }
    for body in [
        "$c[$i]",
        "<math>$c[$i]</math>",
        r#"<point extend="$c[$i]"/>"#,
    ] {
        let mut doc = by_index("point", POINTS, body);
        assert_eq!(shown(&doc), "(1, 2);, (3, 4);", "{body}");
        common::type_into(&mut doc, "n", "7");
        assert_eq!(shown(&doc), "(1, 2);, (7, 4);", "{body}");
    }
}

#[test]
fn a_repeat_shows_each_item_of_any_type_a_collect_gathers() {
    for (ty, items, body, want) in [
        (
            "text",
            "<text>a</text><text>b$n</text>",
            r#"$v <text extend="$v"/>"#,
            "a a;, b3 b3;",
        ),
        (
            "number",
            "<number>1</number><number>$n+1</number>",
            "$v <sum>$v 1</sum>",
            "1 2;, 4 5;",
        ),
        (
            "boolean",
            "<boolean>true</boolean><boolean>$n = 4</boolean>",
            "$v <boolean>not $v</boolean>",
            "true false;, false true;",
        ),
        (
            "circle",
            r#"<circle center="(1,2)" radius="3"/><circle center="($n,2)" radius="4"/>"#,
            "$v.center $v.diameter $v.area",
            "(1, 2) 6 28.27;, (3, 2) 8 50.27;",
        ),
        (
            "vector",
            "<vector>(1,2)</vector><vector>(3,$n)</vector>",
            "$v",
            "(1, 2);, (3, 3);",
        ),
    ] {
        assert_eq!(shown(&over(ty, items, body)), want, "{ty}");
    }
    let lists = "<numberList>1 2</numberList><numberList>3 $n 5</numberList>";
    let doc = by_index(
        "numberList",
        lists,
        r#"<numberList extend="$c[$i]"/>|$c[$i]"#,
    );
    assert_eq!(shown(&doc), "1, 2|1, 2;, 3, 3, 5|3, 3, 5;");
}

/// One item may read another without a loop: each is its own.
#[test]
fn items_that_read_each_other_are_no_loop() {
    let items = r#"<point name="a">(1,2)</point><point>($a.x+$n,4)</point>"#;
    assert_eq!(shown(&over("point", items, "$v")), "(1, 2);, (4, 4);");
}

/// A math that is a number among ones that are not: its number, as an
/// expression.
#[test]
fn a_number_among_maths_is_read_as_one() {
    for (items, want) in [
        ("<math>1</math><math>x</math>", "1² 1 + 1;, x² x + 1;"),
        ("<math>x</math><math>1</math>", "x² x + 1;, 1² 1 + 1;"),
        ("<math>2</math><math>1</math>", "2² 2 + 1;, 1² 1 + 1;"),
    ] {
        let doc = over("math", items, "<math>$v^2</math> <math>$v+1</math>");
        assert_eq!(shown(&doc), want);
    }
    let mut doc = clean(
        &gathered("math", "<math>1</math><math>x</math>"),
        r#"<p><math extend="$c[1]" name="q"/> <math>$q^2</math> <math>$c[1]+1</math></p><mathInput name="b" bindValueTo="$q"/>"#,
    );
    assert!(shown(&doc).starts_with("1 1² 1 + 1"), "{}", shown(&doc));
    common::type_into(&mut doc, "b", "5");
    assert!(shown(&doc).starts_with("5 5² 5 + 1"), "{}", shown(&doc));
    // The math takes a letter through its copy too, and a number refuses one.
    common::type_into(&mut doc, "b", "z+1");
    assert!(shown(&doc).starts_with("z + 1 (z + 1)²"), "{}", shown(&doc));
    common::type_into(&mut doc, "b", "2");
    assert!(shown(&doc).starts_with("2 2² 2 + 1"), "{}", shown(&doc));
}

#[test]
fn a_group_is_shown_again_in_its_own_repeat() {
    let before =
        r#"<setup><list name="l" type="number">1 2</list><sequence name="q" to="2"/></setup>"#;
    for over in ["$l", "$q", "1 2"] {
        for again in ["$h", r#"<group extend="$h"/>"#, r#"<group copy="$h"/>"#] {
            for (number, want) in [("$v+1", "22, 33"), ("$v", "11, 22")] {
                let body = format!(
                    r#"<p><repeat for="{over}" valueName="v"><group name="h"><number>{number}</number></group>{again} </repeat></p>"#
                );
                assert_eq!(shown(&clean(before, &body)), want, "{body}");
            }
        }
    }
}

#[test]
fn a_copied_group_holds_a_repeat_of_lists() {
    for again in ["$h", r#"<group extend="$h"/>"#, r#"<group copy="$h"/>"#] {
        for list in [
            r#"<list type="number">1 $v</list>"#,
            "<list>1 $v</list>",
            "<numberList>1 $v</numberList>",
        ] {
            let body = format!(
                r#"<group name="h"><repeat for="1 2" valueName="v"><p>{list}</p></repeat></group>{again}"#
            );
            assert_eq!(shown(&clean("", &body)), "1, 11, 21, 11, 2", "{body}");
        }
        // A list whose length follows a value, in the copy too.
        let body = format!(
            r#"<group name="h"><repeat for="1 2" valueName="v"><p><list maxNumber="$n-1">1 $v 3</list></p></repeat></group>{again}"#
        );
        let mut doc = clean("", &body);
        assert_eq!(shown(&doc), "1, 11, 21, 11, 2");
        if !again.contains("copy=") {
            common::type_into(&mut doc, "n", "4");
            assert_eq!(shown(&doc), "1, 1, 31, 2, 31, 1, 31, 2, 3");
        }
    }
}
