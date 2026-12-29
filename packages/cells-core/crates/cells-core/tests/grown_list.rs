//! A list a reader makes longer than its document was compiled to read
//! (#3847): the document is compiled again within the change, and is then
//! the document that loads with the list that long, with everything the
//! reader did in it.

mod common;

use std::collections::{BTreeMap, HashMap};

use cells_core::api::{Element, TreeChanges};
use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::view::{DisplayFlags, View};
use cells_core::{Document, TickOutcome};
use common::type_into;
use serde_json::Value;

const REPEAT: &str = r#"<setup><repeatForSequence name="r" length="$n" valueName="v"><number>$v</number></repeatForSequence></setup>"#;
const COLLECT: &str = r#"<setup><repeatForSequence name="s" length="$n" valueName="v"><group><number>$v</number></group></repeatForSequence><collect name="r" from="$s" componentType="number"/></setup>"#;

const MATHS: &str = r#"<setup><repeatForSequence name="r" length="$n" valueName="v"><math>x+$v</math></repeatForSequence></setup>"#;
const TEXTS: &str = r#"<setup><repeatForSequence name="r" length="$n" valueName="v"><text>t$v</text></repeatForSequence></setup>"#;

/// Each reader of a list, with the longest list it takes.
const READERS: [(&str, usize); 17] = [
    ("<sort>$r</sort>", 200),
    ("<sortIndices>$r</sortIndices>", 200),
    ("<cumulativeMin>$r</cumulativeMin>", 200),
    ("<cumulativeSum>$r</cumulativeSum>", 200),
    ("<text>$r</text>", 60),
    (r#"<list type="number">$r</list>"#, 200),
    ("<list>$r 7</list>", 200),
    (r#"<list type="math">7 $r</list>"#, 200),
    (r#"<tally categories="1 35 39 50">$r</tally>"#, 60),
    (r#"<tally name="t">$r</tally>|$t.numItems"#, 60),
    (r#"<indexOf target="35 2">$r</indexOf>"#, 60),
    (r#"<searchSorted target="35.5">$r</searchSorted>"#, 60),
    ("<and>$r</and>", 200),
    (
        "<text><sort><sort><sortIndices>$r</sortIndices></sort></sort></text>",
        60,
    ),
    ("<sum><sort>$r</sort></sum>", 200),
    (r#"<shuffle type="number">$r</shuffle>"#, 150),
    (
        r#"<sort name="s" hide>$r</sort><sort extend="$s" hide="false"/>"#,
        200,
    ),
];

/// What else the document holds: things a reader writes, in and out of
/// iterations, a draw, and an answer.
const REST: &str = r#"
<p><textInput name="ti" prefill="was"/> <text name="echo">$ti</text> <mathInput name="mi" prefill="x"/></p>
<p><selectFromSequence name="draw" from="1" to="1000"/></p>
<repeatForSequence name="it" length="3" valueName="w"><p><textInput name="own" prefill="p$w"/><mathInput name="ownm"/></p></repeatForSequence>
<p><answer name="ans"><mathInput name="ai"/><award><when>$ai = 10</when></award></answer></p>"#;

fn source(n: usize, collection: &str, body: &str) -> String {
    format!(r#"<mathInput name="n" prefill="{n}"/>{collection}<p name="q">{body}</p>{REST}"#)
}

fn shown(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("q").unwrap())
}

/// A document's reader: the viewer's copy, kept by the changes sent.
struct Page {
    doc: Document,
    view: View,
    has: BTreeMap<u32, Value>,
}

impl Page {
    fn open(doc: Document) -> Page {
        let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
        let root = view.tree(&doc);
        let has = (root.elements.iter())
            .map(|(&id, e)| (id, serde_json::to_value(e).unwrap()))
            .collect();
        Page { doc, view, has }
    }

    fn after(&mut self, tick: &TickOutcome) {
        let diff = self.view.after_tick(&self.doc, tick);
        self.apply(&diff);
        let whole = self.view.tree(&self.doc);
        for (id, e) in &whole.elements {
            assert_eq!(
                self.has.get(id),
                Some(&serde_json::to_value(e).unwrap()),
                "element {id} as the viewer has it, and as it is"
            );
        }
    }

    fn apply(&mut self, diff: &TreeChanges) {
        for (&id, update) in &diff.elements {
            if let Some(e) = &update.element() {
                self.has.insert(id, serde_json::to_value(e).unwrap());
                continue;
            }
            let was: Element = serde_json::from_value(self.has[&id].clone()).unwrap();
            let mut e = serde_json::to_value(was).unwrap();
            if let Some(children) = update.children() {
                e["children"] = serde_json::to_value(children).unwrap();
            }
            for (name, v) in update.properties().into_iter().flatten() {
                e["properties"][name] = v.clone();
            }
            if let Some(editable) = update.editable_properties() {
                e["editableProperties"] = serde_json::to_value(editable).unwrap();
            }
            self.has.insert(id, e);
        }
    }

    fn type_into(&mut self, name: &str, s: &str) -> TickOutcome {
        let tick = type_into(&mut self.doc, name, s);
        self.after(&tick);
        tick
    }
}

/// What a reader does, all of which a longer list keeps.
fn work(page: &mut Page) {
    let id = page.doc.typed_text("typed, not in any table");
    let tick = common::set(&mut page.doc, "ti", "value", id);
    page.after(&tick);
    page.type_into("mi", "y^2+1");
    page.type_into("it[2].ownm", "z/3");
    let id = page.doc.typed_text("in an iteration");
    let tick = common::set(&mut page.doc, "it[3].own", "value", id);
    page.after(&tick);
    page.type_into("ai", "10");
    let ans = page.doc.resolve_path("ans").unwrap();
    let tick = page.doc.act(ans, "submitAnswer", &[]);
    page.after(&tick);
}

/// The saved entries but for those of the count and of what differs
/// between two sources.
fn saved(doc: &Document) -> Vec<Value> {
    let v: Value = serde_json::from_str(&doc.save_state()).unwrap();
    let mut entries: Vec<Value> = (v["state"].as_array().unwrap().iter())
        .filter(|e| e[1] != "n")
        .cloned()
        .collect();
    entries.sort_by_key(|e| e.to_string());
    entries
}

/// What a reader sees: the elements the root holds, each in its place. An
/// element's id is its view's own, so it is left out.
fn drawn(doc: &Document) -> Vec<Value> {
    let root = View::new(doc, DisplayFlags::default(), HashMap::new()).tree(doc);
    let root = serde_json::to_value(root).unwrap();
    fn whole(of: &Value, root: &Value, out: &mut Vec<Value>) {
        for c in of["children"].as_array().unwrap() {
            let Some(id) = c.as_u64() else {
                out.push(c.clone());
                continue;
            };
            let mut e = root["elements"][id.to_string()].clone();
            let element = e.as_object_mut().unwrap();
            let children = element
                .remove("children")
                .unwrap_or_else(|| serde_json::json!([]));
            element.remove("id");
            // One with no name has an html id made of its id.
            element.retain(|k, v| k != "htmlId" || !v.to_string().contains("_id_"));
            out.push(e);
            whole(&serde_json::json!({ "children": children }), root, out);
            out.push("end".into());
        }
    }
    let mut out = Vec::new();
    whole(
        &serde_json::json!({ "children": [root["root"]] }),
        &root,
        &mut out,
    );
    out
}

fn credit(doc: &Document) -> f64 {
    common::v(doc, "ans", "creditAchieved")
}

fn grows(lengths: &[usize], collection: &str, body: &str, most: usize, open: fn(&str) -> Document) {
    let mut page = Page::open(open(&source(10, collection, body)));
    work(&mut page);
    let made = saved(&page.doc);
    let before = page.doc.save_state();
    let draw = common::v(&page.doc, "draw", "value");
    assert_eq!(credit(&page.doc), 1.0);
    for &n in lengths {
        if n > most {
            continue;
        }
        let tick = page.type_into("n", &n.to_string());
        let at = format!("{body}, at {n}");
        assert!(tick.rebuild_failure.is_none(), "{at}: {tick:?}");
        let mut afresh = open(&source(n, collection, body));
        assert_eq!(shown(&page.doc), shown(&afresh), "{at}");
        assert_eq!(draw, common::v(&page.doc, "draw", "value"), "{at}");
        assert_eq!(saved(&page.doc), made, "{at}");
        assert_eq!(credit(&page.doc), 1.0, "{at}");
        assert_eq!(common::text(&page.doc, "echo"), "typed, not in any table");
        let mut restored = open(&source(10, collection, body));
        restored.restore_state(&page.doc.save_state()).unwrap();
        assert_eq!(shown(&restored), shown(&page.doc), "{at}, restored");
        assert_eq!(saved(&restored), made, "{at}, restored");
        // The work done at another length, in the document that loads with
        // this one.
        afresh.restore_state(&before).unwrap();
        assert_eq!(saved(&afresh), made, "{at}, restored from 10");
        assert_eq!(shown(&afresh), shown(&page.doc), "{at}, restored from 10");
        assert_eq!(drawn(&restored), drawn(&page.doc), "{at}");
    }
}

fn pruned(src: &str) -> Document {
    load(src).unwrap()
}

fn unpruned(src: &str) -> Document {
    load_unpruned(src).unwrap()
}

#[test]
fn a_list_that_grows_is_the_list_loaded_as_long() {
    let runs: Vec<_> = READERS
        .iter()
        .flat_map(|&(body, most)| [REPEAT, COLLECT].map(|c| (c, body, most)))
        .collect();
    cells_core::testing::par_map(&runs, |&(collection, body, most)| {
        if collection == REPEAT {
            grows(
                &[41, 10, 60, 70, 150, 200, 1],
                collection,
                body,
                most,
                pruned,
            );
        } else {
            grows(&[50, 120, 10], collection, body, most, unpruned);
        }
    });
}

#[test]
fn a_list_of_maths_or_texts_grows_alike() {
    for body in [
        r#"<sort type="TYPE">$r</sort>"#,
        r#"<shuffle type="TYPE">$r</shuffle>"#,
        r#"<list type="TYPE">$r</list>"#,
    ] {
        for (collection, ty) in [(MATHS, "math"), (TEXTS, "text")] {
            grows(
                &[41, 60, 10],
                collection,
                &body.replace("TYPE", ty),
                60,
                pruned,
            );
        }
    }
}

/// An element can't be compiled to read a list of any length: past that a
/// change is refused, and everything is as it was.
#[test]
fn a_list_past_what_can_be_read_is_refused_and_nothing_changes() {
    let mut page = Page::open(pruned(&source(10, REPEAT, "<sort>$r</sort>")));
    work(&mut page);
    page.type_into("n", "50");
    let (before, state) = (shown(&page.doc), page.doc.save_state());
    let tick = page.type_into("n", "400");
    assert_eq!(tick.rebuild_failure.unwrap().code, "cells-too-large");
    assert_eq!(shown(&page.doc), before);
    assert_eq!(page.doc.save_state(), state);
    // And goes on from there.
    assert!(page.type_into("n", "120").rebuild_failure.is_none());
    assert!(shown(&page.doc).ends_with("119, 120"));
}

/// What a reader wrote in iterations a shorter count dropped waits through
/// a new compile, and comes back; and state saved before one, restored into
/// the document compiled again, is the state it was, an infinite value too.
#[test]
fn what_waits_and_what_was_saved_go_through_a_new_compile() {
    let source = format!(
        r#"<mathInput name="n" prefill="4"/><mathInput name="big"/>{REPEAT}<p name="q"><sort>$r</sort></p>
<repeatForSequence name="s" length="$n" valueName="w"><p><textInput name="own"/><mathInput name="m"/></p></repeatForSequence>"#
    );
    for open in [pruned, unpruned] {
        let mut page = Page::open(open(&source));
        page.type_into("big", "Infinity");
        page.type_into("s[4].m", "x^4");
        let id = page.doc.typed_text("fourth");
        let tick = common::set(&mut page.doc, "s[4].own", "value", id);
        page.after(&tick);
        page.type_into("n", "2");
        // The fourth iteration is gone, and what is in it waits.
        let (before, made) = (page.doc.save_state(), saved(&page.doc));
        assert!(before.contains("fourth"), "{before}");
        assert!(page.type_into("n", "3").rebuild_failure.is_none());
        assert!(page.type_into("n", "50").rebuild_failure.is_none());
        assert_eq!(saved(&page.doc), made);
        assert_eq!(common::text(&page.doc, "s[4].own"), "fourth");
        // Compiled again while they wait.
        let mut waits = Page::open(open(&source.replace("$r</sort>", "$r $k</sort>").replace(
            "<p name=\"q\">",
            r#"<mathInput name="j" prefill="1"/><setup><repeatForSequence name="k" length="$j" valueName="u"><number>$u</number></repeatForSequence></setup><p name="q">"#,
        )));
        waits.type_into("s[4].m", "x^4");
        waits.type_into("n", "2");
        let was = saved(&waits.doc);
        assert!(waits.type_into("j", "50").rebuild_failure.is_none());
        assert!(waits.type_into("j", "1").rebuild_failure.is_none());
        let now: Vec<Value> = (saved(&waits.doc).into_iter())
            .filter(|e| e[1] != "j")
            .collect();
        assert_eq!(now, was);
        waits.type_into("n", "4");
        assert_eq!(common::text(&waits.doc, "s[4].m"), "x⁴");
        // Saved before, restored after.
        page.doc.restore_state(&before).unwrap();
        assert_eq!(saved(&page.doc), made);
        assert_eq!(shown(&page.doc), "1, 2");
    }
}
