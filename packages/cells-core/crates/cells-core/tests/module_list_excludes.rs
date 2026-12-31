//! What a select excludes, read from a module's attribute, is the one the
//! module instance gives, its default where it gives none (PLACEMENT-1.3,
//! #4944): a list of letters, of numbers or of maths, a copy's own, in a
//! repeat too. An entry of letters that is none (`a b`) excludes nothing.

mod common;

use cells_core::testing::test_utils::load_with_seed;

/// The text of `q` at each of three seeds, and the diagnostics' codes but
/// the variants' info.
fn read(src: &str) -> Vec<(String, Vec<String>)> {
    (1..4)
        .map(|seed| {
            let doc = load_with_seed(src, seed).unwrap();
            let codes = (doc.diagnostics().iter())
                .filter(|d| d.code != "doenet-i0034")
                .map(|d| d.code.to_string())
                .collect();
            (common::text(&doc, "q"), codes)
        })
        .collect()
}

/// The picks of each seed's `q` split at `sep`, sorted, the diagnostics none.
fn picks(src: &str, sep: &str) -> Vec<Vec<Vec<String>>> {
    read(src)
        .into_iter()
        .map(|(text, codes)| {
            assert_eq!(codes, Vec::<String>::new(), "{text}");
            text.split(sep)
                .map(|part| {
                    let mut v: Vec<String> = part
                        .split(',')
                        .map(|x| x.trim().to_string())
                        .filter(|x| !x.is_empty())
                        .collect();
                    v.sort();
                    v
                })
                .collect()
        })
        .collect()
}

#[test]
fn a_copy_excludes_the_letters_it_gives() {
    let src = r#"<setup><module name="c"><moduleAttributes><list name="ex" type="text">b c</list></moduleAttributes><p name="p"><selectFromSequence type="letters" from="a" to="d" numToSelect="2" exclude="$ex"/></p></module></setup>
    <module name="c1" copy="$c"/><module name="c2" copy="$c" ex="a d"/><p name="q">$c1.p | $c2.p</p>"#;
    for seed in picks(src, "|") {
        assert_eq!(seed, [vec!["a", "d"], vec!["b", "c"]]);
    }
    // One text given: the copy's, not the default's.
    let src = r#"<setup><module name="c"><moduleAttributes><text name="ex">b</text></moduleAttributes><p name="p"><selectFromSequence type="letters" from="a" to="b" numToSelect="1" exclude="$ex"/></p></module></setup>
    <module name="c2" copy="$c" ex="a"/><p name="q">$c2.p</p>"#;
    for seed in picks(src, "|") {
        assert_eq!(seed, [vec!["b"]]);
    }
}

#[test]
fn a_copy_excludes_the_numbers_or_maths_it_gives() {
    let src = r#"<setup><module name="a"><moduleAttributes><list name="ex" type="number">2 3</list></moduleAttributes><p name="p"><selectPrimeNumbers to="7" numToSelect="2" exclude="$ex"/></p></module></setup>
    <module name="a1" copy="$a"/><module name="a2" copy="$a" ex="5 7"/><p name="q">$a1.p | $a2.p</p>"#;
    for seed in picks(src, "|") {
        assert_eq!(seed, [vec!["5", "7"], vec!["2", "3"]]);
    }
    let src = r#"<setup><module name="b"><moduleAttributes><list name="ex" type="math">2 3</list></moduleAttributes><p name="p"><selectFromSequence to="4" numToSelect="2" exclude="$ex"/></p></module></setup>
    <module name="b1" copy="$b"/><module name="b2" copy="$b" ex="1 4"/><p name="q">$b1.p | $b2.p</p>"#;
    for seed in picks(src, "|") {
        assert_eq!(seed, [vec!["1", "4"], vec!["2", "3"]]);
    }
    let src = r#"<setup><module name="d"><moduleAttributes><list name="ex" type="math">2x</list></moduleAttributes><p name="p"><selectFromSequence type="math" from="x" step="x" length="3" numToSelect="2" exclude="$ex"/></p></module></setup>
    <module name="d1" copy="$d"/><module name="d2" copy="$d" ex="x"/><p name="q">$d1.p | $d2.p</p>"#;
    for seed in picks(src, "|") {
        assert_eq!(seed, [vec!["3 x", "x"], vec!["2 x", "3 x"]]);
    }
}

#[test]
fn an_entry_that_is_no_letters_excludes_nothing_in_a_copys_repeat_too() {
    let src = r#"<setup><module name="e"><moduleAttributes><list name="ex" type="text"><text>a b</text></list></moduleAttributes><p name="p"><repeatForSequence length="2"><selectFromSequence type="letters" from="a" to="e" numToSelect="5" exclude="$ex"/>;</repeatForSequence></p></module></setup>
    <module name="e1" copy="$e"/><p name="q">$e1.p</p>"#;
    for seed in picks(src, ";") {
        let all = vec!["a", "b", "c", "d", "e"];
        assert_eq!(seed, [all.clone(), all, vec![]]);
    }
}

#[test]
fn a_copy_with_state_keeps_the_picks_of_its_repeat_with_a_warning() {
    let src = r#"<setup><module name="e"><moduleAttributes><list name="ex" type="text"><text>a b</text></list></moduleAttributes><p name="p"><repeatForSequence length="2"><selectFromSequence type="letters" from="a" to="e" numToSelect="5" exclude="$ex"/>;</repeatForSequence></p></module></setup>
    <module name="e1" copy="$e"/><module name="ew" copyWithState="$e1" ex="c"/><p name="q">$e1.p | $ew.p</p>"#;
    for (text, codes) in read(src) {
        let (mine, kept) = text.split_once('|').unwrap();
        assert_eq!(mine.trim(), kept.trim());
        assert_eq!(codes, ["doenet-w0186"]);
    }
}

/// A copy of a module that gives other content to what a circle's
/// attributes read (`radius`) keeps the circle's style the copy gives
/// (`styleNumber="$color"`): only a list attribute's reference plans a
/// clone from its own record (the balloons of moduleAttributes.mdx).
#[test]
fn a_copy_giving_a_radius_keeps_the_style_it_gives() {
    let src = r#"<setup><module name="b"><moduleAttributes><number name="color">2</number><number name="radius">4</number></moduleAttributes><circle name="c" radius="$radius" styleNumber="$color" filled/></module></setup>
    <graph><module name="b1" copy="$b" color="3" radius="3"/></graph>"#;
    let doc = cells_core::testing::test_utils::load(src).unwrap();
    assert_eq!(common::v(&doc, "b1.c", "radius"), 3.0);
    assert_eq!(common::v(&doc, "b1.c", "styleNumber"), 3.0);
}
