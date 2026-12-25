//! What a `<collect>` gathers from a list among what it collects: each of
//! the list's entries, one by one (`collect.list-entries`, #3849), a list of
//! maths' among them.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).expect(name))
}

/// `src` loads with no error.
fn clean(src: &str) -> Document {
    let doc = load(src).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{src}: {errors:?}");
    doc
}

/// A list operator's results, a list of maths' literals and a sort's
/// components, each an item: shown, counted, by index and for `maxNumber`.
#[test]
fn a_collect_of_maths_gathers_the_entries_of_a_list_of_maths() {
    let doc = clean(
        r#"<group name="g"><cumulativeSum>1 2 3</cumulativeSum><math>x</math></group>
        <p name="p"><collect name="c" componentType="math" from="$g"/>|$c[2]|$c[4]|$c.numItems|<collect componentType="math" from="$g" maxNumber="2"/></p>
        <group name="h"><list>1 y</list><sort><math>30</math><math>10</math></sort><shuffle><math>5</math></shuffle></group>
        <p name="q"><collect name="d" componentType="math" from="$h"/>|$d.numItems</p>"#,
    );
    assert_eq!(shown(&doc, "p"), "1, 3, 6, x|3|x|4|1, 3");
    assert_eq!(shown(&doc, "q"), "1, y, 10, 30, 5|5");
}

/// A gathered entry is a `<math>`: read as a number, in a math, by its props
/// and by an input bound to it, beside a math lowered to a number too.
#[test]
fn a_gathered_entry_reads_as_a_math() {
    let doc = clean(
        r#"<number name="n">2</number><group name="g"><math>$n+1</math><list>x y</list><cumulativeSum displayDigits="3">1.23456 1</cumulativeSum></group>
        <collect name="c" componentType="math" from="$g" styleNumber="2"/>
        <mathInput name="b" bindValueTo="$c[2]"/><mathInput name="b1" bindValueTo="$c[1]"/>
        <p name="p">$b $b1</p>
        <p name="q"><number>$c[1]</number>|<math>$c[1]+z</math>|<math>$c[2]+z</math>|<number>$c[5]</number></p>
        <p name="r">$c[2].text|$c[2].isNumber|$c[2].numDimensions|$c[2].styleNumber|$c[1].styleNumber|$c[4]</p>"#,
    );
    assert_eq!(shown(&doc, "p"), "x 3");
    assert_eq!(shown(&doc, "q"), "3|3 + z|x + z|2.23");
    assert_eq!(shown(&doc, "r"), "x|false|1|2|2|1.23");
}

/// The entries follow the values they are made from, and the count the
/// iterations and the cases that hold a list.
#[test]
fn gathered_entries_follow_their_list() {
    let mut doc = clean(
        r#"<mathInput name="n" prefill="3"/><group name="g"><repeat for="1 2" valueName="v"><cumulativeSum>$v $n</cumulativeSum></repeat><conditionalContent condition="$n > 2"><list>a b</list></conditionalContent></group>
        <p name="p"><collect name="c" componentType="math" from="$g"/>|$c.numItems</p>"#,
    );
    assert_eq!(shown(&doc, "p"), "1, 4, 2, 5, a, b|6");
    common::type_into(&mut doc, "n", "1");
    assert_eq!(shown(&doc, "p"), "1, 2, 2, 3|4");
}

/// An entry hidden in its list is hidden in the collect, and counted.
#[test]
fn a_hidden_entry_is_gathered_hidden() {
    let doc = clean(
        r#"<group name="g"><list><math hide>a</math><math>b</math></list><list>x y</list></group>
        <p name="p"><collect name="c" componentType="math" from="$g"/>|$c.numItems</p>"#,
    );
    assert_eq!(shown(&doc, "p"), "b, x, y|4");
}

/// The operator's own `hide` is not its entries': collected on their own,
/// they are shown (INHERITANCE-2.4), in the collect's style.
#[test]
fn the_entries_of_a_hidden_operator_are_shown() {
    let doc = clean(
        r#"<booleanInput name="b"/><group name="g"><cumulativeSum hide="not $b">1 2</cumulativeSum><sort hide>y 2</sort></group>
        <p name="p"><collect name="c" componentType="math" from="$g"/>|$c.numItems</p>"#,
    );
    assert_eq!(shown(&doc, "p"), "1, 3, 2, y|4");
}

/// A list whose length a value gives holds a place for each entry it might
/// have: a collect gathers and counts those it has, and follows the length
/// (it counted all 32 places, with no error).
#[test]
fn a_collect_follows_the_length_of_a_list() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><group name="g"><list name="l" type="number"><sequence length="$n"/></list><cumulativeSum>$l</cumulativeSum><math>x</math></group>
        <group name="h"><sort><sequence length="$n"/></sort><number>9</number></group>
        <p name="p"><collect name="c" componentType="math" from="$g"/>|$c.numItems|$c[3]|<sum>$c</sum></p>
        <p name="q"><collect name="d" componentType="number" from="$h"/>|$d.numItems|$d[3]|<sum>$d</sum></p>
        <p name="r"><collect componentType="number" from="$h" maxNumber="2"/></p>"#,
    )
    .unwrap();
    let errors = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .count();
    assert_eq!(errors, 0);
    let all = |doc: &Document| ["p", "q", "r"].map(|n| shown(doc, n));
    assert_eq!(
        all(&doc),
        ["1, 3, x|3|x|1 + 3 + x", "1, 2, 9|3|9|12", "1, 2"]
    );
    common::set(&mut doc, "n", "value", 4.0);
    assert_eq!(
        all(&doc),
        [
            "1, 3, 6, 10, x|5|6|1 + 3 + 6 + 10 + x",
            "1, 2, 3, 4, 9|5|3|19",
            "1, 2"
        ]
    );
    common::set(&mut doc, "n", "value", 0.0);
    assert_eq!(all(&doc), ["x|1|\u{ff3f}|x", "9|1|\u{ff3f}|9", "9"]);
}

/// The length decides what is gathered where nothing else shows the list.
#[test]
fn a_collect_follows_the_length_of_a_list_in_a_setup() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><setup><section name="g"><list type="number"><sequence length="$n"/></list></section></setup>
        <p name="p"><collect componentType="number" from="$g"/></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "1, 2");
    common::set(&mut doc, "n", "value", 3.0);
    assert_eq!(shown(&doc, "p"), "1, 2, 3");
}

/// What a collect gathers of a list operator's type is a list with rows of
/// its own, which draw it (it was drawn empty), as its hide changes too.
#[test]
fn a_gathered_list_has_rows() {
    let mut doc = load(
        r#"<booleanInput name="b"/><section name="g"><cumulativeSum hide="not $b">1 2</cumulativeSum><sort>3 1 2</sort></section>
        <p name="p"><collect name="c" componentType="cumulativeSum" from="$g"/>|<collect name="d" componentType="sort" from="$g"/>|<collect componentType="number" from="$g"/></p>
        <p name="q">$c|$d</p>"#,
    )
    .unwrap();
    let rows = |doc: &Document, collect: &str| -> Vec<usize> {
        let kids = |c| {
            doc.children(c).filter_map(|k| match k {
                cells_core::Child::Component(k) => Some(k),
                _ => None,
            })
        };
        kids(doc.resolve_path(collect).unwrap())
            .map(|k| kids(k).count())
            .collect()
    };
    assert_eq!((rows(&doc, "c"), rows(&doc, "d")), (vec![2], vec![3]));
    assert_eq!(shown(&doc, "p"), "|1, 2, 3|1, 2, 3");
    common::set(&mut doc, "b", "value", 1.0);
    assert_eq!(shown(&doc, "p"), "1, 3|1, 2, 3|1, 2, 3");
    assert_eq!(shown(&doc, "q"), "1, 3|1, 2, 3");
}

/// So does whether a case is shown (#3848), where nothing else shows it.
#[test]
fn a_collect_gathers_from_a_case_shown_in_a_setup() {
    let mut doc = load(
        r#"<booleanInput name="b"/><setup><section name="g"><conditionalContent><case condition="$b"><math>1</math></case></conditionalContent></section></setup>
        <p name="p"><collect componentType="math" from="$g"/></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "");
    common::set(&mut doc, "b", "value", 1.0);
    assert_eq!(shown(&doc, "p"), "1");
}

/// A running sum over a list whose number of maths a value gives loads at
/// once: the type pass read each entry's port again for every place that
/// names it, a cost of the fourth power of the places (16 s).
#[test]
fn a_running_sum_over_a_list_of_live_length_loads_at_once() {
    let now = std::time::Instant::now();
    let doc = load(
        r#"<list name="l"><repeat for="1 2" valueName="v"><math>$v</math></repeat> 7</list>
        <p name="p"><cumulativeSum>$l</cumulativeSum></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "1, 3, 10");
    assert!(now.elapsed() < std::time::Duration::from_secs(8));
}

/// The document is built again when the length changes: what was typed
/// elsewhere stays.
#[test]
fn what_is_typed_elsewhere_stays_as_a_collected_list_s_length_changes() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><mathInput name="other"/>
        <section name="s"><list><repeatForSequence length="$n" valueName="v"><math>x+$v</math></repeatForSequence></list></section>
        <p name="p"><collect componentType="math" from="$s"/></p><p name="q">$other.value</p>"#,
    )
    .unwrap();
    common::type_into(&mut doc, "other", "y^2");
    let typed = shown(&doc, "q");
    assert_eq!(typed, "y²");
    for (n, want) in [("3", "x + 1, x + 2, x + 3"), ("1", "x + 1")] {
        common::type_into(&mut doc, "n", n);
        assert_eq!(shown(&doc, "p"), want);
        assert_eq!(shown(&doc, "q"), typed);
    }
}

/// A collect of lists would be a list of lists: an error at its
/// `componentType`, not an empty collect. One of their entries is not.
#[test]
fn a_collect_of_lists_is_an_error() {
    for (ty, errors) in [("list", 1), ("math", 0)] {
        let doc = load(&format!(
            r#"<section name="s"><list>4 5</list><list type="number">6 7</list></section><p name="p"><collect componentType="{ty}" from="$s"/></p>"#
        ))
        .unwrap();
        let found = doc
            .diagnostics()
            .iter()
            .filter(|d| d.code == "cells-unsupported");
        assert_eq!(found.count(), errors, "{ty}: {:?}", doc.diagnostics());
    }
}

/// A collect by a typed list's tag gathers each `<list>` of that type whole
/// (`collect.component-type`, #4804): one item each, by index, an entry of
/// one, and at most `maxNumber` of them.
#[test]
fn a_collect_by_a_typed_list_s_tag_gathers_each_list_whole() {
    let doc = clean(
        r#"<section name="s"><list name="l">4 x</list><list type="number">6 7</list><list extend="$l"/><list type="number">8 9 10</list><list type="text">a b</list><sort>3 1</sort></section>
        <p name="p"><collect name="c" componentType="mathList" from="$s"/>|$c.numItems|$c[1]|$c[2][2]|$c</p>
        <p name="q"><collect name="d" componentType="numberList" from="$s"/>|$d.numItems|$d[2]|<number>$d[2][3]+1</number>|$d[2].numItems</p>
        <p name="r"><collect componentType="textList" from="$s"/>|<collect componentType="numberList" from="$s" maxNumber="1"/></p>"#,
    );
    assert_eq!(shown(&doc, "p"), "4, x, 4, x|2|4, x|x|4, x, 4, x");
    assert_eq!(shown(&doc, "q"), "6, 7, 8, 9, 10|2|8, 9, 10|11|3");
    assert_eq!(shown(&doc, "r"), "a, b|6, 7");
}

/// The lists gathered whole follow what they read, and the count the
/// iterations that hold one.
#[test]
fn lists_gathered_whole_follow_their_values() {
    let mut doc = clean(
        r#"<mathInput name="m" prefill="3"/><mathInput name="n" prefill="2"/><section name="s"><list>$m 5</list><repeatForSequence length="$n" valueName="i"><list>$i $m</list></repeatForSequence></section>
        <p name="p"><collect name="c" componentType="mathList" from="$s"/>|$c.numItems|$c[2][2]</p>"#,
    );
    assert_eq!(shown(&doc, "p"), "3, 5, 1, 3, 2, 3|3|3");
    common::type_into(&mut doc, "m", "y");
    assert_eq!(shown(&doc, "p"), "y, 5, 1, y, 2, y|3|y");
    common::type_into(&mut doc, "n", "1");
    assert_eq!(shown(&doc, "p"), "y, 5, 1, y|2|y");
}

/// One among them whose length a value gives is gathered as long as it is,
/// and followed.
#[test]
fn a_list_of_a_live_length_is_gathered_whole() {
    let mut doc = clean(
        r#"<mathInput name="n" prefill="2"/><section name="s"><list type="number"><sequence length="$n"/></list><list type="number">3 4</list></section>
        <p name="p"><collect name="c" componentType="numberList" from="$s"/>|$c.numItems|$c[1]|$c[2]</p>"#,
    );
    assert_eq!(shown(&doc, "p"), "1, 2, 3, 4|2|1, 2|3, 4");
    common::type_into(&mut doc, "n", "3");
    assert_eq!(shown(&doc, "p"), "1, 2, 3, 3, 4|2|1, 2, 3|3, 4");
}

/// The tag in another case is applied, with a warning (NAMES-1.1).
#[test]
fn a_typed_list_s_tag_in_another_case_is_applied() {
    let doc = clean(
        r#"<section name="s"><list>4 x</list></section><p name="p"><collect componentType="MathList" from="$s"/></p>"#,
    );
    assert_eq!(shown(&doc, "p"), "4, x");
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-w0197"));
}

/// What a collect gathers from a property's copy is one item, which a
/// literal index names (`$g[1]`), in content and on a tag.
#[test]
fn an_index_names_what_is_gathered_from_a_property() {
    for (tag, value) in [
        ("number", "3"),
        ("math", "x"),
        ("text", "a"),
        ("boolean", "true"),
    ] {
        let doc = load(&format!(
            r#"<{tag} name="n">{value}</{tag}><p name="q">$n.value</p>
            <collect name="g" componentType="{tag}" from="$q"/>
            <p name="p">$g[1]|<{tag} extend="$g[1]"/>|<{tag}>$g[1]</{tag}></p>"#
        ))
        .unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), format!("{value}|{value}|{value}"));
        assert!(
            doc.diagnostics().iter().all(|d| d.code != "cells-no-entry"),
            "{tag}"
        );
    }
    // Past what a whole reference gives is still an error.
    let doc = load(
        r#"<number name="n">3</number><p name="q">$n</p><collect name="g" componentType="number" from="$q"/><p>$g[2]</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "cells-no-entry"));
}

/// A math gathered straight from a repeat, a conditional or a collect is
/// read as one by a math of it alone.
#[test]
fn a_math_gathered_from_a_collection_is_a_math() {
    for (from, first) in [
        (
            r#"<repeat name="q" for="1 2" valueName="v"><math>$v x</math></repeat>"#,
            "1 x",
        ),
        (
            r#"<booleanInput name="b" prefill="true"/><conditionalContent name="q"><case condition="$b"><math>y</math></case><else><math>z</math></else></conditionalContent>"#,
            "y",
        ),
        (
            r#"<p name="r"><math>x</math></p><collect name="q" componentType="math" from="$r"/>"#,
            "x",
        ),
    ] {
        let doc = clean(&format!(
            r#"{from}<collect name="g" componentType="math" from="$q"/><p name="p">$g[1]|<math>$g[1]</math></p>"#
        ));
        assert_eq!(shown(&doc, "p"), format!("{first}|{first}"), "{from}");
    }
}
