//! One list of several of different lengths, by an index only the run
//! knows (`$c[$i]`, `$r[$i]`): that list, as long as it is, wherever a list
//! is read (LISTS-2.4, LISTS-2.5). The lists get live lengths in a second
//! compile (ADR 0143).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

const INPUT: &str = r#"<mathInput name="i" prefill="1"/>"#;
const NUMBERS: &str = r#"<setup><list name="e" type="number">1 2 3 4 5</list><repeat name="c" for="2 3" valueName="k"><list type="number"><repeatForSequence from="2*$k-3" length="$k" valueName="v"><number>$e[$v]</number></repeatForSequence></list></repeat></setup>"#;
const MATHS: &str = r#"<setup><list name="e" type="math">x 2 3 y 5</list><repeat name="c" for="2 3" valueName="k"><list type="math"><repeatForSequence from="2*$k-3" length="$k" valueName="v"><math>$e[$v]</math></repeatForSequence></list></repeat></setup>"#;
const TEXTS: &str = r#"<setup><list name="e" type="text">b a e d c</list><repeat name="c" for="2 3" valueName="k"><list type="text"><repeatForSequence from="2*$k-3" length="$k" valueName="v"><text>$e[$v]</text></repeatForSequence></list></repeat></setup>"#;
/// One of them as long as a value the reader enters makes it.
const LIVE: &str = r#"<setup><mathInput name="n" prefill="3"/><repeat name="c" for="1 2" valueName="k"><list type="number"><repeatForSequence length="2*(2-$k)+$n*($k-1)" valueName="v"><number>$v+2*($k-1)</number></repeatForSequence></list></repeat></setup>"#;
/// The lists of a repeat, each as long as its own repeat makes it.
const REPEAT: &str = r#"<setup><repeat name="c" for="2 3" valueName="k"><list type="number"><repeatForSequence length="$k" valueName="v"><number>$v+2*($k-2)</number></repeatForSequence></list></repeat></setup>"#;

fn shown(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

/// `<p name="p">` of `body` after `before`, with no error.
fn clean(before: &str, body: &str) -> Document {
    let doc = load(&format!("{before}{INPUT}<p name=\"p\">{body}</p>")).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{body}: {errors:?}");
    doc
}

/// What `body` shows at each index in turn, and back at the first.
fn at_each(before: &str, body: &str) -> [String; 4] {
    let mut doc = clean(before, body);
    let first = shown(&doc);
    let mut at = |i: &str| {
        common::type_into(&mut doc, "i", i);
        shown(&doc)
    };
    [first, at("2"), at("3"), at("1")]
}

#[test]
fn an_operator_takes_the_entries_the_list_has() {
    let body = "<sum>$c[$i]</sum>|<max>$c[$i] 4</max>|<mean>$c[$i]</mean>|<count>$c[$i]</count>|<count>$c[$i] 7</count>";
    for lists in [NUMBERS, LIVE] {
        let [first, second, past, back] = at_each(lists, body);
        assert_eq!(first, "3|4|1.5|2|3");
        assert_eq!(second, "12|5|4|3|4");
        assert!(past.ends_with("|1|2"), "{past}");
        assert_eq!(back, first);
    }
    let [first, second, ..] = at_each(MATHS, "<sum>$c[$i]</sum>|<count>$c[$i]</count>");
    assert_eq!((&first[..], &second[..]), ("x + 2|2", "3 + y + 5|3"));
}

#[test]
fn a_list_and_a_sort_take_the_entries_the_list_has() {
    let body = "$c[$i]|<list>$c[$i] 7</list>|<list>7 $c[$i]</list>|<sort>$c[$i] 1</sort>";
    for lists in [NUMBERS, LIVE] {
        let [first, second, _, back] = at_each(lists, body);
        assert_eq!(first, "1, 2|1, 2, 7|7, 1, 2|1, 1, 2");
        assert_eq!(second, "3, 4, 5|3, 4, 5, 7|7, 3, 4, 5|1, 3, 4, 5");
        assert_eq!(back, first);
    }
    let [first, second, ..] = at_each(TEXTS, "$c[$i]|<list>$c[$i] z</list>|<sort>$c[$i]</sort>");
    assert_eq!(first, "b, a|b, a, z|a, b");
    assert_eq!(second, "e, d, c|e, d, c, z|c, d, e");
}

/// The lists of a repeat by an index, one with a literal too.
#[test]
fn the_lists_of_a_repeat_are_as_long_as_each_is() {
    let body = "<sum>$c[$i]</sum>|<count>$c[$i]</count>|<list>$c[$i] 7</list>|<sum>$c[2]</sum>|<list>$c[2] 9</list>";
    let [first, second, ..] = at_each(REPEAT, body);
    assert_eq!(first, "3|2|1, 2, 7|12|3, 4, 5, 9");
    assert_eq!(second, "12|3|3, 4, 5, 7|12|3, 4, 5, 9");
}

/// An entry of one of them: missing past the end of the one named.
#[test]
fn an_entry_of_the_list_named() {
    let [first, second, past, _] = at_each(NUMBERS, "$c[$i][1]|$c[$i][3]|$c[$i].numItems");
    assert_eq!(first, "1|\u{ff3f}|2");
    assert_eq!(second, "3|5|3");
    assert!(past.starts_with("\u{ff3f}|\u{ff3f}|"), "{past}");
}

/// A list that grows after the load is followed.
#[test]
fn a_list_that_grows_is_followed() {
    let mut doc = clean(LIVE, "<sum>$c[$i]</sum>|<list>$c[$i] 7</list>");
    common::type_into(&mut doc, "i", "2");
    assert_eq!(shown(&doc), "12|3, 4, 5, 7");
    common::type_into(&mut doc, "n", "4");
    assert_eq!(shown(&doc), "18|3, 4, 5, 6, 7");
    common::type_into(&mut doc, "n", "1");
    assert_eq!(shown(&doc), "3|3, 7");
}

/// Lists of one length are read so too.
#[test]
fn lists_of_one_length_in_a_list() {
    let lists = r#"<setup><repeat name="c" for="1 2" valueName="k"><list type="number">$k 5</list></repeat></setup>"#;
    let body = "<list>$c[$i] 7</list>|<sort>$c[$i] 3</sort>|<count>$c[$i]</count>";
    let [first, second, ..] = at_each(lists, body);
    assert_eq!(first, "1, 5, 7|1, 3, 5|2");
    assert_eq!(second, "2, 5, 7|2, 3, 5|2");
    // And the only one there is.
    let alike = NUMBERS.replace("length=\"$k\"", "length=\"2\"");
    let one = NUMBERS.replace("for=\"2 3\"", "for=\"2\"");
    let body = "<sum>$c[$i]</sum>|<count>$c[$i]</count>|<list>$c[$i] 7</list>";
    let [first, second, ..] = at_each(&alike, body);
    assert_eq!((&first[..], &second[..]), ("3|2|1, 2, 7", "7|2|3, 4, 7"));
    let [first, past, ..] = at_each(&one, body);
    assert_eq!(first, "3|2|1, 2, 7");
    assert!(past.contains("|1|"), "{past}");
}

/// Two of them in one list or operator, each of its own length.
#[test]
fn two_of_the_lists_together() {
    let body = "<list>$c[$i] $c[2]</list>|<sum>$c[$i] $c[$i]</sum>|<count>$c[$i] $c[2]</count>|<sort>$c[$i] $c[2]</sort>";
    let [first, second, ..] = at_each(NUMBERS, body);
    assert_eq!(first, "1, 2, 3, 4, 5|6|5|1, 2, 3, 4, 5");
    assert_eq!(second, "3, 4, 5, 3, 4, 5|24|6|3, 3, 4, 4, 5, 5");
}

/// A repeat over the list an index names: an iteration for each entry it
/// has now, its item that entry.
#[test]
fn a_repeat_over_it_has_an_iteration_for_each_entry() {
    let body =
        r#"<repeat for="$c[$i]" valueName="v" indexName="k"><number>$v+1</number>;$k</repeat>"#;
    for lists in [NUMBERS, LIVE] {
        let [first, second, past, back] = at_each(lists, body);
        assert_eq!(first, "2;1, 3;2");
        assert_eq!(second, "4;1, 5;2, 6;3");
        assert_eq!(past, "＿;1");
        assert_eq!(back, first);
    }
    let body = r#"<repeat for="$c[$i]" valueName="v">$v;</repeat>"#;
    let [first, second, ..] = at_each(MATHS, body);
    assert_eq!((&first[..], &second[..]), ("x;, 2;", "3;, y;, 5;"));
    let [first, second, ..] = at_each(TEXTS, body);
    assert_eq!((&first[..], &second[..]), ("b;, a;", "e;, d;, c;"));
}

/// In a repeat by its index, so one repeat's lists are of different
/// lengths; the outer index is read from where it is.
#[test]
fn a_repeat_over_each_in_turn() {
    let doc = clean(
        NUMBERS,
        r#"<repeat for="1 2" valueName="k"><repeat for="$c[$k]" valueName="v">$v+$k;</repeat>/</repeat>"#,
    );
    assert_eq!(shown(&doc), "1+1;, 2+1;/, 3+2;, 4+2;, 5+2;/");
}

/// A list written as an extend of it, and a text of it.
#[test]
fn an_extend_and_a_text_of_it() {
    let body = r#"<list name="z" extend="$c[$i]"/>|$z[2]|$z.numItems|<text>$c[$i]</text>|<text>a $c[$i] b</text>"#;
    for lists in [NUMBERS, LIVE] {
        let [first, second, past, back] = at_each(lists, body);
        assert!(past.ends_with("＿ b"), "{past}");
        assert_eq!(first, "1, 2|2|2|1, 2|a 1, 2 b");
        assert_eq!(second, "3, 4, 5|4|3|3, 4, 5|a 3, 4, 5 b");
        assert_eq!(back, first);
    }
    let [first, second, ..] = at_each(REPEAT, r#"<list extend="$c[$i]"/>|<text>$c[$i]</text>"#);
    assert_eq!((&first[..], &second[..]), ("1, 2|1, 2", "3, 4, 5|3, 4, 5"));
}

/// An entry by position of a list that holds the one named among others.
#[test]
fn an_entry_past_it_is_the_next_item() {
    let body = r#"<list name="z">$c[$i] 9</list>|$z[3]"#;
    let [first, second, ..] = at_each(NUMBERS, body);
    assert_eq!((&first[..], &second[..]), ("1, 2, 9|9", "3, 4, 5, 9|5"));
}

/// While the index names no list it is one blank item, wherever a list is
/// read, and what is written after it stays.
#[test]
fn past_the_last_list_it_is_one_blank() {
    let body = r#"<list>$c[$i] 7</list>|<list>$c[$i] $c[$i] 8</list>|<sort>$c[$i] 7</sort>|<list extend="$c[$i]"/>|<text>a$c[$i]b</text>|<repeat for="$c[$i]" valueName="v">$v;</repeat>"#;
    let [_, _, past, _] = at_each(NUMBERS, body);
    assert_eq!(past, "＿, 7|＿, ＿, 8|7, ＿|＿|a＿b|＿;");
}

/// A repeat over it among other items, and over a list of a live length
/// among them: each entry an item, not the list one item.
#[test]
fn a_repeat_over_a_live_list_among_other_items() {
    let body = r#"<repeat for="8 $c[$i] 9" valueName="v" indexName="k">$v:$k;</repeat>"#;
    let [first, second, past, back] = at_each(NUMBERS, body);
    assert_eq!(first, "8:1;, 1:2;, 2:3;, 9:4;");
    assert_eq!(second, "8:1;, 3:2;, 4:3;, 5:4;, 9:5;");
    assert_eq!(past, "8:1;, ＿:2;, 9:3;");
    assert_eq!(back, first);

    let mut doc = clean(
        LIVE,
        r#"<list name="m" type="number"><repeatForSequence length="$n" valueName="v">$v</repeatForSequence></list>|<repeat for="7 $m 9 $m" valueName="v">$v;</repeat>"#,
    );
    let of = |doc: &Document| shown(doc).split_once('|').unwrap().1.to_string();
    assert_eq!(of(&doc), "7;, 1;, 2;, 3;, 9;, 1;, 2;, 3;");
    common::type_into(&mut doc, "n", "1");
    assert_eq!(of(&doc), "7;, 1;, 9;, 1;");
}
