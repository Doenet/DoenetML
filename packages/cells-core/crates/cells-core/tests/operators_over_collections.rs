//! A list operator over a repeat or a collect beside other items: each
//! item of the collection is an operand (LISTS-2.5), as when it is alone.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::type_into;

const REPEAT: &str = r#"<setup><repeatForSequence name="r" length="$n" valueName="v"><number>$v</number></repeatForSequence></setup>"#;
const MATHS: &str = r#"<setup><repeatForSequence name="r" length="$n" valueName="v"><math>$v</math></repeatForSequence></setup>"#;
const COLLECT: &str = r#"<setup><repeatForSequence name="s" length="$n" valueName="v"><group><number>$v</number></group></repeatForSequence><collect name="r" from="$s" componentType="number"/></setup>"#;

fn shown(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("q").unwrap())
}

fn doc_of(collection: &str, body: &str) -> Document {
    load(&format!(
        r#"<mathInput name="n" prefill="2"/>{collection}<p name="q">{body}</p>"#
    ))
    .unwrap()
}

fn errors(doc: &Document) -> Vec<String> {
    doc.diagnostics()
        .iter()
        .filter(|d| d.code == "cells-unsupported")
        .map(|d| d.message.clone())
        .collect()
}

#[test]
fn each_item_of_the_collection_is_an_operand() {
    for collection in [REPEAT, MATHS, COLLECT] {
        for six in ["<number>6</number>", "6"] {
            let body: String = [
                "sum", "mean", "max", "min", "product", "median", "variance", "gcd", "lcm",
            ]
            .iter()
            .map(|tag| format!("<{tag}>$r {six}</{tag}>|"))
            .collect();
            let mut doc = doc_of(collection, &body);
            assert!(errors(&doc).is_empty(), "{:?}", errors(&doc));
            assert_eq!(shown(&doc), "9|3|6|1|12|2|7|1|6|", "{collection} {six}");
            // As many as there are, past what one instruction reads.
            type_into(&mut doc, "n", "0");
            assert_eq!(shown(&doc), "6|6|6|6|6|6|\u{ff3f}|6|6|");
            type_into(&mut doc, "n", "100");
            assert!(shown(&doc).starts_with("5056|"), "{}", shown(&doc));
        }
    }
}

#[test]
fn several_collections_and_an_expression() {
    let doc = doc_of(
        MATHS,
        "<sum>$r $r</sum>|<sum>$r <math>x</math></sum>|<sum simplify>x $r x</sum>|<max>$r <math>x</math></max>",
    );
    assert_eq!(shown(&doc), "6|1 + 2 + x|2 x + 3|max(1, 2, x)");
}

#[test]
fn statistics_of_a_collection_are_of_its_items() {
    let mut doc = load(&format!(
        r#"<mathInput name="n" prefill="2"/>{REPEAT}<summaryStatistics name="z">$r 6</summaryStatistics><p name="q">$z.mean $z.count $z.maximum</p>"#
    ))
    .unwrap();
    assert_eq!(shown(&doc), "3 3 6");
    type_into(&mut doc, "n", "40");
    assert!(shown(&doc).ends_with(" 41 40"), "{}", shown(&doc));
}

/// Bins count the items there are, whose number a value gives (#5705).
#[test]
fn bins_count_the_items_of_a_collection() {
    let mut doc = doc_of(REPEAT, r#"<binCounts bins="0 2 50">1 $r</binCounts>"#);
    assert!(errors(&doc).is_empty(), "{:?}", errors(&doc));
    assert_eq!(shown(&doc), "2, 1");
    type_into(&mut doc, "n", "4");
    assert_eq!(shown(&doc), "2, 3");
}

/// A chart's and a series' values are a capped list (ADR 0129).
#[test]
fn a_chart_follows_the_count_of_its_values() {
    for body in [
        r#"<chart name="c" type="bar">$r</chart>$c.values|$c.categories"#,
        r#"<chart name="c" type="bar"><series>$r</series></chart>$c.values|$c.categories"#,
    ] {
        let mut doc = doc_of(REPEAT, body);
        assert!(errors(&doc).is_empty(), "{body}: {:?}", errors(&doc));
        assert!(shown(&doc).ends_with("1, 2|1, 2"), "{}", shown(&doc));
        type_into(&mut doc, "n", "4");
        assert!(
            shown(&doc).ends_with("1, 2, 3, 4|1, 2, 3, 4"),
            "{}",
            shown(&doc)
        );
        type_into(&mut doc, "n", "0");
        assert!(shown(&doc).ends_with("|"), "{}", shown(&doc));
    }
}

#[test]
fn a_list_with_no_entries_for_now_has_no_operands() {
    let list = r#"<list name="r" type="number"><repeatForSequence from="1" to="$n" valueName="v"><number>$v</number></repeatForSequence></list>"#;
    let mut doc = doc_of(
        list,
        "<sum>$r</sum>|<mean>$r</mean>|<max>$r</max>|<median>$r</median>|<variance>$r</variance>",
    );
    assert_eq!(shown(&doc), "3|1.5|2|1.5|0.5");
    type_into(&mut doc, "n", "0");
    assert_eq!(shown(&doc), "0|\u{ff3f}|\u{ff3f}|\u{ff3f}|\u{ff3f}");
}

#[test]
fn a_position_is_among_every_item() {
    let mut doc = doc_of(
        REPEAT,
        r#"<argMax>$r 1</argMax>|<argMin>$r</argMin>|<argMax>6 $r</argMax>|<indexOf target="9">7 $r 9</indexOf>|<searchSorted target="1.5">0 $r</searchSorted>"#,
    );
    assert_eq!(shown(&doc), "2|1|1|4|3");
    type_into(&mut doc, "n", "40");
    assert_eq!(shown(&doc), "40|1|41|10|3");
    type_into(&mut doc, "n", "0");
    assert_eq!(shown(&doc), "1|0|1|2|2");
}

#[test]
fn a_list_reads_a_collection_before_other_items() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><section name="s"><repeatForSequence length="$n" valueName="v"><text>t$v</text><boolean>$v = 1</boolean></repeatForSequence></section><setup><collect name="ct" componentType="text" from="$s"/><collect name="cb" componentType="boolean" from="$s"/></setup><p name="q"><list name="l">a $ct kiwi fig</list>|$l[4]|$l[5]|$l.numItems|<list>$cb true</list>|<list name="m"><sequence length="$n"/> 7</list>|<sum>$m</sum>|<list><math>x</math><repeatForSequence length="$n" valueName="v"><math>y+$v</math></repeatForSequence><math>z</math></list></p>"#,
    )
    .unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", errors(&doc));
    assert_eq!(
        shown(&doc),
        "a, t1, t2, kiwi, fig|kiwi|fig|5|true, false, true|1, 2, 7|10|x, y + 1, y + 2, z"
    );
    type_into(&mut doc, "n", "0");
    assert_eq!(
        shown(&doc),
        "a, kiwi, fig|\u{ff3f}|\u{ff3f}|3|true|7|7|x, z"
    );
}

#[test]
fn an_untyped_list_types_what_a_collection_in_it_makes() {
    let doc = load(
        r#"<p name="q"><list><sequence length="2"/> 7</list>|<list>7 <sequence length="2"/></list>|<list><repeat for="1 2" valueName="v"><number>$v</number></repeat><number>7</number></list></p><list><group><number>1</number><number>2</number></group> 7</list>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc), "1, 2, 7|7, 1, 2|1, 2, 7");
    // A group is content, which text is no item beside.
    assert_eq!(
        doc.diagnostics()
            .iter()
            .filter(|d| d.code == "doenet-e0076")
            .count(),
        1
    );
}

/// A collection whose count is computed is read whole where the DoenetML
/// fixes the count, up to what a reader can be compiled for; past that it
/// is an error, as [`cells_core::diagnose`] says too.
#[test]
fn a_computed_count_the_doenetml_fixes_is_read_whole() {
    let of = |length: usize, body: &str| {
        load(&format!(
            r#"<setup><group name="g"><repeatForSequence name="r" length="{length}" valueName="v"><number>$v</number><text>t$v</text></repeatForSequence></group><number name="k">{length}</number><repeatForSequence name="s" length="$k" valueName="v"><number>$v</number></repeatForSequence><collect name="ct" componentType="text" from="$g"/></setup><p name="q">{body}</p>"#
        ))
        .unwrap()
    };
    let numbers = |n: usize| joined((1..=n).map(|k| k.to_string()));
    let texts = |n: usize| joined((1..=n).map(|k| format!("t{k}")));
    for n in [32, 33, 63] {
        assert_eq!(shown(&of(n, "<sort>$s</sort>")), numbers(n));
        assert_eq!(
            shown(&of(n, "<cumulativeMax>$s</cumulativeMax>")),
            numbers(n)
        );
        assert_eq!(shown(&of(n, "<text>$ct</text>")), texts(n));
        assert_eq!(shown(&of(n, "<list>$ct</list>")), texts(n));
    }
    for (n, body) in [
        (64, "<text>$ct</text>"),
        (255, "<cumulativeSum>$s</cumulativeSum>"),
        (1001, "<list>$ct</list>"),
    ] {
        let found = errors(&of(n, body));
        assert_eq!(found.len(), 1, "{body}: {found:?}");
        assert!(
            found[0].contains(&format!("{n} items")),
            "{body}: {found:?}"
        );
        assert!(errors(&of(n - 1, body)).is_empty(), "{body}");
    }
}

fn joined(texts: impl Iterator<Item = String>) -> String {
    texts.collect::<Vec<_>>().join(", ")
}

/// [`doc_of`], its input starting at `n`.
fn starting(n: usize, collection: &str, body: &str) -> Document {
    load(&format!(
        r#"<mathInput name="n" prefill="{n}"/>{collection}<p name="q">{body}</p>"#
    ))
    .unwrap()
}

/// A count an input gives as the document loads is read whole too, by every
/// reader and by what reads that, however far (#3847).
#[test]
fn a_count_past_the_first_items_at_load_is_read_whole() {
    let all = joined((1..=40).map(|k| k.to_string()));
    for (body, expected) in [
        ("<sort>$r</sort>", all.clone()),
        ("<sortIndices>$r</sortIndices>", all.clone()),
        (
            "<cumulativeMin>$r</cumulativeMin>",
            joined((1..=40).map(|_| "1".into())),
        ),
        ("<text>$r</text>", all.clone()),
        (r#"<list type="number">$r</list>"#, all.clone()),
        ("<list>$r 7</list>", format!("{all}, 7")),
        (r#"<list type="math">7 $r</list>"#, format!("7, {all}")),
        (
            r#"<tally categories="1 35 39 50">$r</tally>"#,
            "1, 1, 1, 0".into(),
        ),
        (
            r#"<tally name="t">$r</tally>|$t.numItems"#,
            format!("{}|40", joined((1..=40).map(|_| "1".into()))),
        ),
        (r#"<indexOf target="35 2">$r</indexOf>"#, "35, 2".into()),
        (
            r#"<searchSorted target="35.5">$r</searchSorted>"#,
            "36".into(),
        ),
        ("<and>$r</and>", "false".into()),
        // What reads a reader.
        (
            "<text><sort><sort><sortIndices>$r</sortIndices></sort></sort></text>",
            all.clone(),
        ),
        ("<sum><sort>$r</sort></sum>", "820".into()),
        // Hidden, and extended.
        (
            r#"<sort name="s" hide>$r</sort><sort extend="$s" hide="false"/>"#,
            all.clone(),
        ),
        (
            r#"<setup><list name="l" type="number">$r</list></setup>$l[38]|$l.numItems"#,
            "38|40".into(),
        ),
    ] {
        let doc = starting(40, REPEAT, body);
        assert!(errors(&doc).is_empty(), "{body}: {:?}", errors(&doc));
        assert_eq!(shown(&doc), expected, "{body}");
    }
}

/// Such a reader keeps reading as many: a count that goes down comes back,
/// and one past it is read too (`grown_list.rs`).
#[test]
fn a_count_read_whole_at_load_goes_down_and_back() {
    let mut doc = starting(40, REPEAT, "<sort>$r</sort>");
    let whole = shown(&doc);
    type_into(&mut doc, "n", "2");
    assert_eq!(shown(&doc), "1, 2");
    type_into(&mut doc, "n", "40");
    assert_eq!(shown(&doc), whole);
    let tick = common::set(&mut doc, "n", "value", 41.0);
    assert!(tick.rebuild_error.is_none());
    assert_eq!(shown(&doc), format!("{whole}, 41"));
}

/// More than a reader can be compiled for is an error at load, wherever
/// the reader is, never a blank alone.
#[test]
fn more_items_at_load_than_a_reader_takes_is_an_error() {
    for (n, body) in [
        (300, "<cumulativeSum>$r</cumulativeSum>"),
        (1300, r#"<list type="number">$r</list>"#),
        (300, "<text><sortIndices>$r</sortIndices></text>"),
        (64, "<text>$r</text>"),
        (100, "<tally>$r</tally>"),
        (100, r#"<indexOf target="35 2">$r</indexOf>"#),
    ] {
        let found = errors(&starting(n, REPEAT, body));
        assert_eq!(found.len(), 1, "{body}: {found:?}");
        assert!(
            found[0].contains("more than") || found[0].contains("at most"),
            "{found:?}"
        );
    }
}

/// An element in error inside one that reads it is reported.
#[test]
fn the_error_of_an_element_read_by_what_holds_it_is_reported() {
    let texts = r#"<setup><repeatForSequence name="r" length="$n" valueName="v"><text>t$v</text></repeatForSequence></setup>"#;
    // Two of them are more items than a sort of texts takes.
    for body in [
        "<sort>$r $r</sort>",
        "<text><sort>$r $r</sort></text>",
        "<sort><sort>$r $r</sort></sort>",
        "<text><sort><sort>$r $r</sort></sort></text>",
    ] {
        assert_eq!(errors(&doc_of(texts, body)).len(), 1, "{body}");
    }
}

/// A state restored that gives a collection more items than the document
/// loads with is read whole, with everything else it holds.
#[test]
fn a_restored_count_is_read_whole() {
    let source = |prefill: usize| {
        format!(
            r#"<mathInput name="n" prefill="{prefill}"/><mathInput name="m" prefill="1"/>{REPEAT}<p name="q"><sort>$r <number>$m</number></sort></p>"#
        )
    };
    let mut saved = load(&source(40)).unwrap();
    type_into(&mut saved, "m", "50");
    type_into(&mut saved, "n", "39");
    type_into(&mut saved, "n", "38");
    let state = saved.save_state();
    let whole = joined((1..=38).chain([50]).map(|k| k.to_string()));
    assert_eq!(shown(&saved), whole);
    for prefill in [2, 40] {
        let mut doc = load(&source(prefill)).unwrap();
        doc.restore_state(&state).unwrap();
        assert_eq!(shown(&doc), whole, "{prefill}");
        // The two documents differ, by their `doc`; what is saved doesn't.
        let cells = |s: &str| s[s.find("\"state\"").unwrap()..].to_string();
        assert_eq!(cells(&doc.save_state()), cells(&state), "{prefill}");
        type_into(&mut doc, "n", "1");
        assert_eq!(shown(&doc), "1, 50", "{prefill}");
        type_into(&mut doc, "n", "38");
        assert_eq!(shown(&doc), whole, "{prefill}");
    }
}

/// A repeat whose count the DoenetML writes gives a list or an operator
/// each of its items, however many an operator reads (#3847).
#[test]
fn a_written_count_is_read_whole() {
    let of = |n: usize, body: &str| {
        load(&format!(
            r#"<setup><repeatForSequence name="r" length="{n}" valueName="v"><number name="i">{n}+1-$v</number></repeatForSequence></setup><p name="q">{body}</p>"#
        ))
        .unwrap()
    };
    let joined = |values: Vec<usize>| {
        let texts: Vec<String> = values.iter().map(usize::to_string).collect();
        texts.join(", ")
    };
    for n in [0, 1, 32, 33, 64, 65, 200, 254] {
        let doc = of(n, "<sort>$r</sort>");
        assert!(errors(&doc).is_empty(), "{n}: {:?}", errors(&doc));
        assert_eq!(shown(&doc), joined((1..=n).collect()), "{n}");
        let doc = of(n, r#"<list type="number">$r</list>"#);
        assert_eq!(shown(&doc), joined((1..=n).rev().collect()), "{n}");
        let doc = of(n, "<cumulativeMin>$r</cumulativeMin>");
        assert_eq!(shown(&doc), joined((1..=n).rev().collect()), "{n}");
        let doc = of(n, r#"<sort name="s">$r</sort> $s.numItems"#);
        assert!(shown(&doc).ends_with(&format!(" {n}")), "{n}");
    }
    assert_eq!(errors(&of(255, "<sort>$r</sort>")).len(), 1);
}

/// An entry read past such a repeat, by a list it stands in (NAMES-2.6).
#[test]
fn an_entry_past_a_repeat_of_a_written_count_is_no_cycle() {
    for repeat in [
        r#"<repeat for="7 8" valueName="v"><math>$v</math></repeat>"#,
        r#"<repeat for="$k" valueName="v"><math>$v</math></repeat>"#,
        r#"<repeatForSequence from="7" to="8" valueName="v"><math>$v</math></repeatForSequence>"#,
    ] {
        let doc = load(&format!(
            r#"<setup><list name="k">7 8</list></setup><p name="q"><list name="l">1 {repeat} <math simplify>$l[3]+10</math></list></p>"#
        ))
        .unwrap();
        assert_eq!(shown(&doc), "1, 7, 8, 18", "{repeat}");
    }
}

/// A change to an entry of a long sort lands on the operand it shows.
#[test]
fn an_entry_past_the_64th_takes_a_change() {
    let written: Vec<String> = (1..=100).rev().map(|k: u32| k.to_string()).collect();
    let mut doc = load(&format!(
        r#"<setup><list name="l" type="number">{}</list><sort name="s">$l</sort></setup><mathInput name="m" bindValueTo="$s[90]"/><p name="q">$l[11] $s[90] $s[100]</p>"#,
        written.join(" ")
    ))
    .unwrap();
    assert_eq!(shown(&doc), "90 90 100");
    common::set(&mut doc, "m", "value", 89.5);
    assert_eq!(shown(&doc), "89.5 89.5 100");
}

/// A change that would take a collection past what an element can be made
/// to read of it is refused where it is made, and the document stays as it was: never a
/// blank.
#[test]
fn a_change_past_what_a_reader_takes_is_refused() {
    for (n, body) in [
        (400, "<sort>$r</sort>"),
        (400, "<cumulativeSum>$r</cumulativeSum>"),
        // A list holds as many as 1000 (#5983).
        (1400, r#"<list type="number">$r</list>"#),
    ] {
        let mut doc = doc_of(REPEAT, body);
        let before = shown(&doc);
        let tick = common::set(&mut doc, "n", "value", f64::from(n));
        let failure = tick
            .refused_rebuild()
            .unwrap_or_else(|| panic!("{body}: {}", shown(&doc)));
        assert_eq!(failure.code, "cells-too-large", "{body}");
        assert!(
            failure.message.contains(&format!("{n} items")),
            "{}",
            failure.message
        );
        assert_eq!(shown(&doc), before, "{body}");
        let tick = common::set(&mut doc, "n", "value", 32.0);
        assert!(tick.rebuild_error.is_none(), "{body}");
        assert_ne!(shown(&doc), before, "{body}");
    }
}

#[test]
fn a_repeat_of_a_component_and_text_is_an_error_in_a_typed_list() {
    let doc = load(
        r#"<list type="text">x <repeat for="u v" valueName="w"><text>$w</text> q</repeat> y</list>"#,
    )
    .unwrap();
    assert_eq!(errors(&doc).len(), 1, "{:?}", errors(&doc));
}

/// The text of a repeat or a sequence whose count is computed is its items'
/// joined, as a collect's is, a hidden one left out (LISTS-1.5).
#[test]
fn the_text_of_a_live_repeat_is_its_items() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><setup><sequence name="s" length="$n"/><sequence name="a" type="letters" from="a" length="$n"/><repeatForSequence name="r" length="$n" valueName="v"><number>$v^2</number></repeatForSequence><repeatForSequence name="t" length="$n" valueName="v"><text>t$v</text></repeatForSequence><repeatForSequence name="b" length="$n" valueName="v"><boolean>$v = 1</boolean></repeatForSequence><repeatForSequence name="m" length="$n" valueName="v"><math>$v x</math></repeatForSequence><repeatForSequence name="h" length="$n" valueName="v"><text hide="$v = 2">h$v</text></repeatForSequence></setup><p name="q"><text>$s</text>|<text>$a</text>|<text>$r</text>|<text>$t</text>|<text>$b</text>|<text>$m</text>|<text>$h</text>|<text>is $s!</text></p>"#,
    )
    .unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", errors(&doc));
    assert_eq!(
        shown(&doc),
        "1, 2|a, b|1, 4|t1, t2|true, false|1 x, 2 x|h1|is 1, 2!"
    );
    type_into(&mut doc, "n", "3");
    assert_eq!(
        shown(&doc),
        "1, 2, 3|a, b, c|1, 4, 9|t1, t2, t3|true, false, false|1 x, 2 x, 3 x|h1, h3|is 1, 2, 3!"
    );
    type_into(&mut doc, "n", "0");
    println!("{}", shown(&doc));
    let tick = common::set(&mut doc, "n", "value", 400.0);
    assert_eq!(tick.refused_rebuild().unwrap().code, "cells-too-large");
    type_into(&mut doc, "n", "2");
    assert!(
        shown(&doc).starts_with("1, 2|a, b|1, 4|"),
        "{}",
        shown(&doc)
    );
}

/// Of a written count, each of them, up to what a join reads.
#[test]
fn the_text_of_a_repeat_of_a_written_count_is_every_item() {
    for n in [0, 1, 32, 33, 63] {
        for r in [
            format!(
                r#"<repeatForSequence name="r" length="{n}" valueName="v"><number>$v</number></repeatForSequence>"#
            ),
            format!(r#"<sequence name="r" length="{n}"/>"#),
        ] {
            let doc = load(&format!(
                r#"<setup>{r}</setup><p name="q"><text>$r</text></p>"#
            ))
            .unwrap();
            assert!(errors(&doc).is_empty(), "{r}: {:?}", errors(&doc));
            let all: Vec<String> = (1..=n).map(|k: u32| k.to_string()).collect();
            assert_eq!(shown(&doc), all.join(", "), "{r}");
        }
    }
}

/// A list of more entries than one kinds mask tells of shows each as what
/// it holds, whatever it is beside: a text, a math or a number.
#[test]
fn a_long_list_of_texts_or_of_maths_shows_each_entry() {
    let joined = |f: &dyn Fn(u32) -> String| (1..=200).map(f).collect::<Vec<_>>();
    let texts = joined(&|k| format!("a{k}"));
    let maths = joined(&|k| {
        if k % 3 == 0 {
            format!("{k}")
        } else {
            format!("x{k}")
        }
    });
    for (ty, entries) in [("text", texts), ("math", maths)] {
        let doc = load(&format!(
            r#"<list type="{ty}" name="l">{}</list><p name="q"><text>$l</text>|$l[150]</p>"#,
            entries.join(" ")
        ))
        .unwrap();
        let of = |s: String| s.replace(['_', ' '], "");
        assert_eq!(
            of(shown(&doc)),
            of(format!("{}|{}", entries.join(", "), entries[149])),
            "{ty}"
        );
    }
}

/// A write to an entry past the 64th goes to what is written there.
#[test]
fn a_write_past_the_first_entries_of_a_long_list_is_sent_on() {
    let entries: Vec<_> = (1..=100)
        .map(|k| {
            if k == 90 {
                "$t".into()
            } else {
                format!("a{k}")
            }
        })
        .collect();
    let mut doc = load(&format!(
        r#"<text name="t">first</text><list type="text" name="l">{}</list>
        <updateValue name="u" target="$l[90]" newValue="second" type="text"/>
        <p name="q">$l[90]|$l[91]|$t</p>"#,
        entries.join(" ")
    ))
    .unwrap();
    assert_eq!(shown(&doc), "first|a91|first");
    let u = doc.resolve_path("u").unwrap();
    doc.act(u, "updateValue", &[]);
    assert_eq!(shown(&doc), "second|a91|second");
}

/// The running entries over a `<list>`'s entries, read each by its own
/// place: an entry that is a number beside one that is an expression keeps
/// its kind, and a long list's entries are each typed by the one they name,
/// not by every entry (which took a list of 240 half a minute to load).
#[test]
fn a_running_sum_over_a_list_reads_each_entry_at_its_place() {
    let text = |src: &str| {
        let doc = cells_core::testing::test_utils::load(src).unwrap();
        doc.rendered_text(doc.resolve_path("p").unwrap())
    };
    assert_eq!(
        text(
            r#"<list name="l">1 x 3</list><p name="p"><cumulativeSum>$l</cumulativeSum> | <differences>$l</differences> | $l[1] | $l[2] | $l[3]</p>"#
        ),
        "1, 1 + x, 1 + x + 3 | x - 1, 3 - x | 1 | x | 3"
    );
    let numbers: Vec<String> = (1..=100).map(|k| k.to_string()).collect();
    let sums: Vec<String> = (1..=100).map(|k| (k * (k + 1) / 2).to_string()).collect();
    assert_eq!(
        text(&format!(
            r#"<list name="l">{}</list><p name="p"><cumulativeSum>$l</cumulativeSum></p>"#,
            numbers.join(" ")
        )),
        sums.join(", ")
    );
}

/// A `<searchSorted>` whose items a reader empties finds no place, 0, for
/// one target and for several (searchSorted.nothing-to-search).
#[test]
fn a_search_among_no_items_for_now_finds_no_place() {
    let mut doc = load(
        r#"<mathInput name="mi" list prefill="1"/><numberInput name="n" value="1"/>
           <sequence name="s" length="$n"/>
           <p name="a"><searchSorted target="2">$mi</searchSorted></p>
           <p name="b"><searchSorted target="0 2">$s</searchSorted></p>
           <p name="c"><searchSorted target="2">$s</searchSorted></p>
           <p name="d"><searchSorted target="2" allowUnsorted>$mi</searchSorted></p><p name="e"><count>$mi</count></p>"#,
    )
    .unwrap();
    let shown = |doc: &Document| ["a", "b", "c", "d", "e"].map(|p| common::text(doc, p));
    assert_eq!(shown(&doc), ["2", "1, 2", "2", "2", "1"]);
    type_into(&mut doc, "mi", "");
    common::set(&mut doc, "n", "value", 0.0);
    assert_eq!(shown(&doc), ["0", "0, 0", "0", "0", "0"]);
}

/// An operator that finds a position among a list input's entries finds it
/// among them, however many are entered, not among one value that is their
/// list.
#[test]
fn a_position_is_found_among_what_a_list_input_holds() {
    let mut doc = load(
        r#"<mathInput name="ml" list prefill="1,3,5"/>
           <p name="p"><indexOf target="3">$ml</indexOf>|<searchSorted target="4">$ml</searchSorted>|<argMax>$ml</argMax>|<argMin>$ml</argMin>|<indexOf target="3 5">$ml</indexOf>|<indexOf target="7">9 $ml 7</indexOf></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "2|3|3|1|2, 3|5");
    type_into(&mut doc, "ml", "3,x,7");
    assert_eq!(common::text(&doc, "p"), "1|0|2|1|1, 0|4");
    type_into(&mut doc, "ml", "");
    assert_eq!(common::text(&doc, "p"), "0|0|0|0|0, 0|2");
}

/// What a list input holds is a list's items to every operator that takes
/// one, alone or beside others, however many are entered (LISTS-2.5).
#[test]
fn a_list_input_s_entries_are_an_operator_s_items() {
    for (op, shows) in [
        ("<sort>$ml</sort>", ["1, 3, 5", "3, x", "", "2, 4, 9, 9"]),
        (
            "<sort>$ml 4</sort>",
            ["1, 3, 4, 5", "3, 4, x", "4", "2, 4, 4, 9, 9"],
        ),
        ("<sum>$ml 4</sum>", ["13", "3 + x + 4", "4", "28"]),
        ("<max>$ml 4</max>", ["5", "max(3, x, 4)", "4", "9"]),
        ("<median>$ml 4</median>", ["3.5", "NaN", "4", "4"]),
        ("<count>$ml</count>", ["3", "2", "0", "4"]),
        ("<count>$ml 4</count>", ["4", "3", "1", "5"]),
        ("<tally>$ml</tally>", ["1, 1, 1", "1, 1", "", "1, 1, 2"]),
        (
            r#"<tally categories="3 9">$ml</tally>"#,
            ["1, 0", "1, 0", "0, 0", "0, 2"],
        ),
        (
            "<sortIndices>$ml</sortIndices>",
            ["3, 2, 1", "1, 2", "", "1, 4, 2, 3"],
        ),
        (
            "<cumulativeSum>$ml</cumulativeSum>",
            ["5, 8, 9", "3, 3 + x", "", "2, 11, 20, 24"],
        ),
        (
            r#"<indexOf target="$ml">5 3 1</indexOf>"#,
            ["1, 2, 3", "2, 0", "", "0, 0, 0, 0"],
        ),
        (
            r#"<searchSorted target="$ml">1 3 5</searchSorted>"#,
            ["3, 2, 1", "2, 0", "", "2, 4, 4, 3"],
        ),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="ml" list prefill="5,3,1"/><p name="p">{op}</p>"#
        ))
        .unwrap();
        let mut out = vec![common::text(&doc, "p")];
        for typed in ["3,x", "", "2,9,9,4"] {
            type_into(&mut doc, "ml", typed);
            out.push(common::text(&doc, "p"));
        }
        assert_eq!(out, shows, "{op}");
        assert_eq!(errors(&doc), Vec::<String>::new(), "{op}");
    }
}

/// What an operator makes of a list input's entries is a list of as many,
/// to what reads it whole in turn; past them a sum of maths is blank.
#[test]
fn a_list_of_a_list_input_s_entries_has_as_many() {
    for (op, shows) in [
        (
            r#"<sort name="s">$ml</sort>|<count>$s</count>"#,
            ["1, 3, 5|3", "3, x|2", "|0", "2, 4, 9, 9|4"],
        ),
        (
            r#"<list name="s">$ml 4</list>|<count>$s</count>|<sort>$s</sort>|$s[2]"#,
            [
                "5, 3, 1, 4|4|1, 3, 4, 5|3",
                "3, x, 4|3|3, 4, x|x",
                "4|1|4|＿",
                "2, 9, 9, 4, 4|5|2, 4, 4, 9, 9|9",
            ],
        ),
        (
            r#"<cumulativeSum name="s">$ml</cumulativeSum>|<count>$s</count>|$s[4]"#,
            [
                "5, 8, 9|3|＿",
                "3, 3 + x|2|＿",
                "|0|＿",
                "2, 11, 20, 24|4|24",
            ],
        ),
        (
            r#"<tally name="s">$ml</tally>|<count>$s</count>|$s.categories"#,
            [
                "1, 1, 1|3|1, 3, 5",
                "1, 1|2|3, x",
                "|0|",
                "1, 1, 2|3|2, 4, 9",
            ],
        ),
    ] {
        let mut doc = load(&format!(
            r#"<mathInput name="ml" list prefill="5,3,1"/><p name="p">{op}</p>"#
        ))
        .unwrap();
        let mut out = vec![common::text(&doc, "p")];
        for typed in ["3,x", "", "2,9,9,4"] {
            type_into(&mut doc, "ml", typed);
            out.push(common::text(&doc, "p"));
        }
        assert_eq!(out, shows, "{op}");
    }
}
