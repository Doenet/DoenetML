//! The count-independent cycle check: a loop that closes at a count the
//! document can reach is rejected at load, whatever the count at load; a
//! loop that only marches through the iterations is not.

mod common;
use common::v;

use cells_core::testing::test_utils::{cycle_of, dast_json, load};
use cells_core::{Document, LoadOptions};

fn load_unchecked(src: &str) -> cells_core::Result<Document> {
    Document::load(
        dast_json(src).as_bytes(),
        LoadOptions {
            check_cycles: false,
            ..Default::default()
        },
    )
    .map(|(d, _)| d)
}

/// The document loads with the check off, and with it on reports a cycle
/// on the component it names, which is boxed (DIAGNOSTICS-2.5).
fn rejected(src: &str, naming: &str) {
    load_unchecked(src).unwrap_or_else(|e| panic!("loads without the check: {e}"));
    let doc = load(src).unwrap_or_else(|e| panic!("a cycle boxes, not fails: {e}"));
    let at = cycle_of(&doc).expect("a cycle");
    assert!(at.contains(naming), "cycle names '{at}', not '{naming}'");
}

#[test]
fn a_literal_index_past_the_count_at_load_closes_a_loop() {
    rejected(
        r#"<numberInput name="n" value="1"/>
           <repeatForSequence name="r" length="$n"><number name="x">$y</number></repeatForSequence>
           <number name="y">$r[2].x</number>"#,
        "",
    );
}

#[test]
fn a_two_sided_neighbor_recurrence_is_a_cycle_at_every_count() {
    rejected(
        r#"<numberInput name="n" value="1"/>
           <repeatForSequence name="r" length="$n" indexName="i">
             <number name="x">$r[$i-1].x + $r[$i+1].x</number>
           </repeatForSequence>"#,
        "x",
    );
}

#[test]
fn a_count_reading_its_own_iterations_is_a_cycle() {
    rejected(
        r#"<graph><repeatForSequence name="r" length="$k"><point name="p">(0,0)</point></repeatForSequence></graph>
           <boolean name="b">$r[2].p.x > 0</boolean><number name="k" convertBoolean>2 - $b</number>"#,
        "r",
    );
}

#[test]
fn recurrences_through_a_sibling_repeat_follow_the_same_rule() {
    // s[j] reads r[j-1], r[i] reads s[i-1]: a march, never a loop.
    load(
        r#"<repeatForSequence name="r" length="3" indexName="i"><number name="x">$s[$i-1].x</number></repeatForSequence>
           <repeatForSequence name="s" length="3" indexName="j"><number name="x">$r[$j-1].x</number></repeatForSequence>"#,
    )
    .unwrap();
    // r[i] reads s[i+1], s[j] reads r[j-1]: closes at every count above one.
    rejected(
        r#"<repeatForSequence name="r" length="1" indexName="i"><number name="x">$s[$i+1].x</number></repeatForSequence>
           <repeatForSequence name="s" length="1" indexName="j"><number name="x">$r[$j-1].x</number></repeatForSequence>"#,
        "x",
    );
}

#[test]
fn a_recurrence_inside_a_nested_repeat_is_legal() {
    let doc = load(
        r#"<repeatForSequence name="o" length="2" indexName="i">
             <repeatForSequence name="r" length="$i" indexName="j">
               <number name="x">$r[$j-1].x + $i</number>
             </repeatForSequence>
           </repeatForSequence>"#,
    )
    .unwrap();
    assert!(doc.structure_settled());
}

#[test]
fn an_inner_count_reading_its_outer_iteration_is_legal() {
    let doc = load(
        r#"<repeatForSequence name="o" length="2" indexName="i">
             <number name="m">$i</number>
             <repeatForSequence name="r" length="$m"><number name="x">1</number></repeatForSequence>
           </repeatForSequence>"#,
    )
    .unwrap();
    assert!(doc.structure_settled());
}

// The abstract build clamps an index into a collect only when the collect
// gathers from a repeat; an index past a fixed gathered set is missing at
// every count and closes no loop.
#[test]
fn a_collect_over_fixed_items_is_not_clamped() {
    let doc = load(
        r#"<repeatForSequence name="r" length="2"><number name="x">1</number></repeatForSequence>
           <graph name="g"><point name="p1">($y,0)</point><point name="p2">(1,1)</point></graph>
           <collect name="c" from="$g" componentType="point"/>
           <number name="y">$c[5].x</number>"#,
    )
    .unwrap();
    assert!(doc.structure_settled());
}

// Every document goes through the abstract build, with or without repeats:
// the one load sequence (ADR 0012, ADR 0015).
#[test]
fn every_document_goes_through_the_abstract_build() {
    for src in [
        r#"<point name="p"/><number>$p.x</number>"#,
        r#"<repeatForSequence name="r" length="2"><point/></repeatForSequence>"#,
    ] {
        let (_, t) = Document::load(dast_json(src).as_bytes(), Default::default()).unwrap();
        assert!(t.cycle_check.as_nanos() > 0, "{src}");
    }
}

// A cycle through operators is the compile's finding, named by its
// element, never the schedule's.
#[test]
fn a_cycle_without_repeats_is_found_by_the_compile() {
    for src in [
        r#"<number name="a">$b + 1</number><number name="b">$a + 1</number>"#,
        r#"<number name="a">$b</number><number name="b">$a</number>"#,
        r#"<point name="p" x="$q.y + 1"/><point name="q" y="2 $p.x"/>"#,
    ] {
        let at = cells_core::testing::test_utils::load_cycle(src);
        assert!(
            ["'a", "'b", "'p", "'q"].iter().any(|n| at.contains(n)),
            "{src}: cycle names '{at}'"
        );
    }
}

/// A list whose item is a reference to its own item (`$l[1]` in `l`) names
/// itself: a cycle at load, an error the document reports, not a walk that
/// never ends (#4579), whatever else the list holds.
#[test]
fn a_list_whose_item_names_its_own_item_is_a_cycle() {
    for src in [
        r#"<repeatForSequence name="r" length="2" valueName="v"><repeatForSequence name="inner" length="1"><atom name="a" atomicNumber="$v"/></repeatForSequence></repeatForSequence>
        <p><list name="l">$l[1] $r[1].inner[1].a</list></p>"#,
        r#"<atom name="a" atomicNumber="1"/><p><list name="l">$l[1] $a</list></p>"#,
    ] {
        let doc = cells_core::testing::test_utils::load_unpruned(src).unwrap();
        assert!(
            doc.diagnostics().iter().any(|d| d.code == "doenet-e0005"),
            "{:?}",
            doc.diagnostics()
        );
    }
}

/// A `<group>` or a `<p>` extending an `<atom>`, of another type, is refused
/// at it (doenet-e0065) and aliases none of the atom's ports, whose types are
/// the atom's (#4579): a debug build loads it too.
#[test]
fn an_extend_of_another_type_aliases_none_of_its_ports() {
    for src in [
        r#"<atom name="a" atomicNumber="1"/><p name="w" extend="$a"/>"#,
        r#"<repeatForSequence name="r" length="2" valueName="v"><repeatForSequence name="inner" length="1"><atom name="a" atomicNumber="$v"/></repeatForSequence></repeatForSequence>
        <group name="w" extend="$r[1].inner[1].a"/>"#,
    ] {
        let doc = cells_core::testing::test_utils::load_unpruned(src).unwrap();
        assert!(
            doc.diagnostics().iter().any(|d| d.code == "doenet-e0065"),
            "{:?}",
            doc.diagnostics()
        );
    }
}

/// An option or a case that copies the branch it sits in, through a choice
/// inside it, is a cycle: an error at load, and the rest of the document
/// loads (DIAGNOSTICS-2.4, NAMES-1.7, #4595), not an outline that unfolds
/// the copy forever.
#[test]
fn a_branch_that_copies_the_branch_it_is_in_is_a_cycle() {
    // An extend of an option is no option, an error at it, rather than a
    // cycle (REFERENCES-1.9, #5087).
    for (src, code) in [
        (
            r#"<select name="outer"><option name="k"><select><option><math>1</math></option><option copy="$k"/></select></option></select><p name="p">a</p>"#,
            "doenet-e0005",
        ),
        (
            r#"<select name="outer"><option name="k"><select><option><math>1</math></option><option extend="$k"/></select></option></select><p name="p">a</p>"#,
            "doenet-e0061",
        ),
    ] {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics().iter().any(|d| d.code == code),
            "{:?}",
            doc.diagnostics()
        );
        assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "a");
    }
}

/// A container that copies itself, holding a hand-graded answer, is a
/// cycle: an error at load (DIAGNOSTICS-2.4), not a panic over the input
/// made for the answer's clone in the copy, which is boxed with it
/// (CORE-REQUESTS row 200).
#[test]
fn a_container_holding_an_answer_that_copies_itself_is_a_cycle() {
    for src in [
        r#"<module name="m"><answer handGraded/><module copy="$m"/></module><p name="p">a</p>"#,
        r#"<group name="m"><answer handGraded/><group copy="$m"/></group><p name="p">a</p>"#,
        r#"<module name="m"><answer type="text" expanded handGraded><label>L</label></answer><module copy="$m" name="c"/></module><p name="p">a</p>"#,
        r#"<group name="m"><answer>x</answer><group extend="$m"/></group><p name="p">a</p>"#,
    ] {
        let doc = load(src).unwrap();
        assert!(
            doc.diagnostics().iter().any(|d| d.code == "doenet-e0005"),
            "{src}: {:?}",
            doc.diagnostics()
        );
        assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "a");
    }
}

/// A `<collect>` that gathers from itself, or sits in what it gathers from,
/// is a cycle, marked at its `from` alone: read by a list or a repeat it
/// overflowed the stack, and in a repeat its items multiplied at each
/// iteration, in silence.
#[test]
fn a_collect_that_gathers_from_itself_is_an_error() {
    for body in [
        r#"<collect name="c" componentType="number" from="$c"/><list>$c</list>"#,
        r#"<collect name="c" componentType="number" from="$c"/><repeat for="$c" valueName="v">$v</repeat>"#,
        r#"<group name="g"><collect name="c" componentType="number" from="$g"/></group><list>$c</list>"#,
        r#"<repeatForSequence name="g" length="20"><collect componentType="number" from="$g"/></repeatForSequence>"#,
        r#"<group name="g"><collect name="a" componentType="number" from="$b"/></group><collect name="b" componentType="number" from="$g"/>"#,
    ] {
        let doc = load(&format!(r#"<number name="after">2</number>{body}"#)).unwrap();
        let cycles = doc
            .diagnostics()
            .iter()
            .filter(|d| d.message.contains("Circular dependency"))
            .count();
        let written = body.matches("from=").count();
        assert_eq!(cycles, written, "{body}: {:?}", doc.diagnostics());
        assert_eq!(v(&doc, "after", "value"), 2.0, "{body}");
    }
}

/// A repeat over what a cycle boxed is boxed with it, and the rest of the
/// document loads: all of it was refused.
#[test]
fn a_repeat_over_a_cycle_leaves_the_rest() {
    let doc = load(
        r#"<number name="after">2</number><sequence name="a" length="$a.numItems"/>
           <repeat for="$a" valueName="v">$v</repeat>"#,
    )
    .unwrap();
    assert_eq!(doc.diagnostics().len(), 1, "{:?}", doc.diagnostics());
    assert_eq!(v(&doc, "after", "value"), 2.0);
}

/// A ring of extends, each of a component another extend makes or holds
/// (a math extending a group that holds the next math, a text holding the
/// next text's extend), is an error at each extend's reference, not at
/// the tag it makes and not one for the ring (DIAGNOSTICS-2.5, #5013,
/// #5233).
#[test]
fn a_ring_of_extends_is_an_error_at_each_extend() {
    for (src, n) in [
        (
            r#"<p name="p"><group name="k"><math extend="$l"/></group><group name="l"><math extend="$k"/></group></p><p name="q">after</p>"#,
            2,
        ),
        (
            r#"<p><group name="k1"><math extend="$k2"/></group><group name="k2"><math extend="$k3"/></group><group name="k3"><math extend="$k1"/></group></p>"#,
            3,
        ),
        (
            r#"<text name="w1"><text extend="$w2"/></text><text name="w2"><text extend="$w1"/></text><p name="q">after</p>"#,
            2,
        ),
        (r#"<text name="v1"><text extend="$v1"/></text>"#, 1),
        // Through the cases of two conditionals, each case's math
        // extending the other conditional (#5013).
        (
            r#"<booleanInput name="b"/><p name="p2"><conditionalContent name="c1"><case condition="$b"><math extend="$c2"/></case><else><math>1</math></else></conditionalContent>|<conditionalContent name="c2"><case condition="$b"><math extend="$c1"/></case><else><math>2</math></else></conditionalContent></p>"#,
            2,
        ),
    ] {
        let doc = load(src).unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.code == "doenet-e0005")
            .collect();
        let mut nodes: Vec<_> = errors.iter().map(|d| d.node).collect();
        nodes.dedup();
        assert_eq!(nodes.len(), n, "{src}: {errors:?}");
        // At the reference, which the message names.
        assert!(
            errors.iter().all(|d| d.message.contains("(at `$")),
            "{src}: {errors:?}"
        );
    }
}
