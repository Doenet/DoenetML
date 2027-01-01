//! `<choiceInput>`: the order its choices are shown in, drawn from the
//! seed when shuffled. Where a request lands is in its spec.

mod common;

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_with_seed};
use common::{set, v};

const ANIMALS: &str =
    r#"<choice>cat</choice><choice>dog</choice><choice>monkey</choice><choice>mouse</choice>"#;

/// `choiceOrder`, the choices' positions as shown (ADR 0053).
fn choice_order(doc: &cells_core::Document, name: &str) -> Vec<f64> {
    let c = doc.resolve_path(name).unwrap();
    doc.prop_cells(c, "choiceOrder")
        .unwrap()
        .iter()
        .map(|cell| doc.cells[cell.index()])
        .collect()
}

/// Its order is in its spec; what it shows as text is its choices.
#[test]
fn a_choice_inputs_text_is_its_choices() {
    let doc = load(&format!(
        r#"<choiceInput name="ci">{ANIMALS}</choiceInput>"#
    ))
    .unwrap();
    // A second sequence over its own ports: no rows, and no text.
    let ci = doc.resolve_path("ci").unwrap();
    assert_eq!(doc.rendered_text(ci), "catdogmonkeymouse");
}

#[test]
fn a_shuffled_order_is_drawn_from_the_seed_and_keeps_the_last_when_asked() {
    let mut orders = std::collections::BTreeSet::new();
    for seed in 0..12 {
        let src = format!(
            r#"<choiceInput name="ci" shuffleOrder>{ANIMALS}</choiceInput>
               <choiceInput name="cl" shuffleOrder preserveLastChoice>{ANIMALS}</choiceInput>"#
        );
        let doc = load_with_seed(&src, seed).unwrap();
        let order = choice_order(&doc, "ci");
        let mut sorted = order.clone();
        sorted.sort_by(f64::total_cmp);
        assert_eq!(sorted, [1.0, 2.0, 3.0, 4.0], "seed {seed}");
        orders.insert(order.iter().map(|&x| x as u8).collect::<Vec<_>>());
        assert_eq!(choice_order(&doc, "cl")[3], 4.0, "seed {seed}");
        // The same seed draws the same order.
        let again = load_with_seed(&src, seed).unwrap();
        assert_eq!(choice_order(&again, "ci"), order);
    }
    assert!(orders.len() > 1, "the order follows the seed: {orders:?}");
}

#[test]
fn a_shuffled_choice_earns_the_credit_of_the_choice_shown_there() {
    for seed in 0..6 {
        let mut doc = load_with_seed(
            r#"<answer name="a"><choiceInput name="ci" shuffleOrder>
                 <choice>cat</choice><choice credit="1">dog</choice><choice credit="0.5">monkey</choice>
               </choiceInput></answer>"#,
            seed,
        )
        .unwrap();
        let order = choice_order(&doc, "ci");
        let a = doc.resolve_path("a").unwrap();
        for (shown, &child) in order.iter().enumerate() {
            set(&mut doc, "ci", "selectedIndex", (shown + 1) as f64);
            doc.submit(a);
            let want = [0.0, 1.0, 0.5][child as usize - 1];
            assert_eq!(v(&doc, "a", "credit"), want, "seed {seed}, shown {shown}");
        }
        assert_eq!(reference::check(&doc), None);
    }
}

/// Bound to a text (choiceInput.bind): the choice whose text it is, case
/// and the spaces around ignored, is chosen, and choosing writes the text
/// of the choice chosen; a text naming none chooses none (#3695).
#[test]
fn a_bound_choice_input_chooses_the_choice_its_value_names() {
    let mut doc = load(
        r#"<choiceInput name="ci" bindValueTo="$ti">
             <choice>caT</choice><choice>  dog </choice><choice><text>Monkey</text></choice>
           </choiceInput>
           <textInput name="ti" prefill="monkey"/>"#,
    )
    .unwrap();
    let index = |doc: &cells_core::Document| v(doc, "ci", "selectedIndex");
    let text = |doc: &cells_core::Document| doc.text_value(doc.cell("ti", "value").unwrap());
    assert_eq!(index(&doc), 3.0);
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[1.0]);
    assert_eq!(text(&doc), "caT");
    assert_eq!(index(&doc), 1.0);
    let ti = doc.resolve_path("ti").unwrap();
    for (typed, place) in [
        ("Dog", Some(2.0)),
        ("no cat", None),
        ("  monKey  ", Some(3.0)),
    ] {
        let id = doc.typed_text(typed);
        doc.act(ti, "updateImmediateValue", &[id]);
        doc.act(ti, "updateValue", &[]);
        assert_eq!(text(&doc), typed);
        match place {
            Some(p) => assert_eq!(index(&doc), p, "{typed}"),
            None => assert!(index(&doc).is_nan(), "{typed}"),
        }
    }
}

/// Bound to a math (choiceInput.bind): the choice whose text, read as
/// math, is the math as written is chosen, and choosing writes it.
#[test]
fn a_choice_input_bound_to_a_math_writes_the_choice_read_as_math() {
    let mut doc = load(
        r#"<choiceInput name="ci" bindValueTo="$mi">
             <choice><math>x^2/2</math></choice><choice><m>y</m></choice>
             <choice>3</choice><choice><text>1/e^x</text></choice>
           </choiceInput>
           <mathInput name="mi" prefill="y"/>"#,
    )
    .unwrap();
    let index = |doc: &cells_core::Document| v(doc, "ci", "selectedIndex");
    let ci = doc.resolve_path("ci").unwrap();
    for place in [1.0, 4.0, 3.0] {
        doc.act(ci, "updateSelectedIndices", &[place]);
        assert_eq!(index(&doc), place);
    }
}

/// Bound to a number (a slider's value, choiceInput.bind): the choice
/// whose text is that number is chosen, and choosing writes it.
#[test]
fn a_choice_input_bound_to_a_number_writes_the_number() {
    let mut doc = load(
        r#"<slider name="m" from="1" to="4"/>
           <choiceInput name="ci" bindValueTo="$m">
             <choice>1</choice><choice>2</choice><choice>3</choice><choice>4</choice>
           </choiceInput>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "ci", "selectedIndex"), 1.0);
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[3.0]);
    assert_eq!(v(&doc, "m", "value"), 3.0);
    assert_eq!(v(&doc, "ci", "selectedIndex"), 3.0);
}

/// With `selectMultiple`, bound to a text (choiceInput.bind, CORE-REQUESTS
/// row 144): the choices its items, split at commas, name are chosen in
/// the order shown, an item naming none passed over and a choice named
/// twice chosen once; choosing writes the chosen choices' texts, in the
/// order shown, joined by `, `.
#[test]
fn a_multiple_choice_input_bound_to_a_text_chooses_what_its_items_name() {
    let src = r#"<choiceInput name="ci" bindValueTo="$ti" selectMultiple><choice>caT</choice><choice>dog</choice><choice>Monkey</choice></choiceInput><textInput name="ti" prefill="monkey"/><p name="p">$ci.selectedIndices|$ti|$ci.numSelectedIndices</p>"#;
    let mut doc = load(src).unwrap();
    let ci = doc.resolve_path("ci").unwrap();
    let ti = doc.resolve_path("ti").unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "3|monkey|1");
    let out = doc.act(ci, "updateSelectedIndices", &[3.0, 1.0]);
    assert!(out.dropped.is_empty(), "{:?}", out.dropped);
    assert_eq!(doc.rendered_text(p), "1, 3|caT, Monkey|2");
    for (typed, shows) in [
        ("cat   ,DOG", "1, 2|cat   ,DOG|2"),
        ("dog, no monkey,   CAT", "1, 2|dog, no monkey,   CAT|2"),
        ("dog,  DOG", "2|dog,  DOG|1"),
        ("no cat", "|no cat|0"),
    ] {
        let text = doc.typed_text(typed);
        doc.act(ti, "updateImmediateValue", &[text]);
        doc.act(ti, "updateValue", &[]);
        assert_eq!(doc.rendered_text(p), shows, "{typed}");
    }
}

/// A `<choice disabled>` can't be chosen (choiceInput.choice-disabled,
/// #3693): choosing it changes nothing, and the choice chosen before stays
/// chosen. Its `disabled` reads true, and the attribute is no error.
#[test]
fn a_disabled_choice_cant_be_chosen() {
    let mut doc = load(
        r#"<choiceInput name="ci" inline><shortDescription>animal</shortDescription>
             <choice name="c1">cat</choice><choice name="c2">dog</choice>
             <choice name="c3" disabled>monkey</choice>
           </choiceInput>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(v(&doc, "c1", "disabled"), 0.0);
    assert_eq!(v(&doc, "c3", "disabled"), 1.0);
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[2.0]);
    assert_eq!(v(&doc, "ci", "selectedIndex"), 2.0);
    doc.act(ci, "updateSelectedIndices", &[3.0]);
    assert_eq!(v(&doc, "ci", "selectedIndex"), 2.0);
    doc.act(ci, "updateSelectedIndices", &[1.0]);
    assert_eq!(v(&doc, "ci", "selectedIndex"), 1.0);
}

/// An extend of a choice input with no choices of its own draws its
/// source's and shares its choice (#3692): a bare one, and one that
/// writes only how it is drawn (`inline="false"`), which is its own. A
/// choice in either is the source's.
#[test]
fn an_extend_of_a_choice_input_draws_and_shares_its_choices() {
    let mut doc = load(
        r#"<choiceInput name="ci" inline><shortDescription>d</shortDescription><choice>cat</choice><choice>dog</choice></choiceInput>
           <choiceInput name="cb" extend="$ci" inline="false"/>
           <choiceInput name="cc" extend="$ci"/>
           <boolean name="bi">$cb.inline</boolean>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "bi", "value"), 0.0);
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[2.0]);
    for n in ["ci", "cb", "cc"] {
        assert_eq!(v(&doc, n, "selectedIndex"), 2.0, "{n}");
    }
    let cb = doc.resolve_path("cb").unwrap();
    doc.act(cb, "updateSelectedIndices", &[1.0]);
    for n in ["ci", "cb", "cc"] {
        assert_eq!(v(&doc, n, "selectedIndex"), 1.0, "{n}");
    }
    let mut view = cells_core::view::View::new(
        &doc,
        cells_core::view::DisplayFlags::default(),
        std::collections::HashMap::new(),
    );
    let root = view.tree(&doc);
    let json = serde_json::to_value(&root).unwrap();
    let texts: Vec<_> = json["elements"]
        .as_object()
        .unwrap()
        .values()
        .filter(|e| e["type"] == "choiceInput")
        .map(|e| e["properties"]["choiceTexts"].clone())
        .collect();
    assert_eq!(texts.len(), 3);
    for t in texts {
        assert_eq!(t, serde_json::json!(["cat", "dog"]));
    }
}

/// An `<updateValue>` whose target is a choice input chooses the choice
/// shown whose text is its new value (#3770); one naming no choice
/// changes nothing, and says so with an info, and chooses it once a
/// choice's text is it.
#[test]
fn an_update_value_chooses_the_choice_with_its_text() {
    let mut doc = load(
        r#"<textInput name="t" prefill="x"/>
           <choiceInput name="ci"><shortDescription>d</shortDescription><choice>a</choice><choice>$t</choice></choiceInput>
           <updateValue name="uv" target="$ci" newValue="c"/>
           <updateValue name="ub" target="$ci" newValue=" A "/>"#,
    )
    .unwrap();
    let uv = doc.resolve_path("uv").unwrap();
    let out = doc.act(uv, "updateValue", &[]);
    assert!(v(&doc, "ci", "selectedIndex").is_nan());
    assert!(
        out.refusals.iter().any(|d| d.code == "doenet-w0223"),
        "{:?}",
        out.refusals
    );
    let c = doc.typed_text("c");
    set(&mut doc, "t", "value", c);
    let out = doc.act(uv, "updateValue", &[]);
    assert_eq!(v(&doc, "ci", "selectedIndex"), 2.0);
    assert!(out.refusals.is_empty(), "{:?}", out.refusals);
    let ub = doc.resolve_path("ub").unwrap();
    doc.act(ub, "updateValue", &[]);
    assert_eq!(v(&doc, "ci", "selectedIndex"), 1.0);
}

/// A select in a container cloned by an extend or a copyWithState takes
/// its original's draw; in a copy it chooses for itself (CHOICES-1.1).
#[test]
fn a_select_in_a_cloned_container_follows_its_original_unless_copied() {
    let doc = cells_core::testing::test_utils::load(
        r#"<p name="p1"><selectFromSequence from="1" to="1000"/></p><p name="e" extend="$p1"/><p name="c" copy="$p1"/><p name="w" copyWithState="$p1"/>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let text = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    assert_eq!(text("e"), text("p1"));
    assert_eq!(text("w"), text("p1"));
    assert_ne!(text("c"), text("p1"));
}

/// A bare reference to a select whose options are text alone shows its
/// pick's text, there and in a `<text>` (CHOICES-1.8).
#[test]
fn a_bare_reference_to_a_select_of_text_options_shows_its_pick() {
    let doc = cells_core::testing::test_utils::load(
        r#"<p name="a"><select name="s"><option>horse</option><option>monkey</option></select></p><p name="b">$s</p><text name="t">$s</text>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let text = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    let pick = text("a");
    assert!(pick == "horse" || pick == "monkey", "{pick}");
    assert_eq!(text("b"), pick);
    assert_eq!(text("t"), pick);
}

/// A bare extend sits elsewhere than its source: an `inline` its source
/// takes from its answer is not the extend's, and one written on the
/// source is (#2995).
#[test]
fn a_bare_extend_takes_the_inline_written_on_its_source_not_its_answers() {
    let doc = load(
        r#"<answer inline><choiceInput name="ci"><choice credit="1">cat</choice><choice>dog</choice></choiceInput></answer>
        <choiceInput name="cx" extend="$ci"/><choiceInput name="cy" extend="$cx"/>
        <choiceInput name="d" inline><choice>x</choice></choiceInput><choiceInput name="dx" extend="$d"/>
        <p name="p">$ci.inline $cx.inline $cy.inline $d.inline $dx.inline</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "true false false true true");
}

/// A choice input's `valueToRecordOnSubmit` is its `selectedIndices`, as
/// the current core's alias is.
#[test]
fn value_to_record_on_submit_is_the_selected_indices() {
    let mut doc = load(
        r#"<choiceInput name="ci" selectMultiple><label>c</label><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput>
        <p name="p">[$ci.valueToRecordOnSubmit] [$ci.selectedIndices]</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), "[] []");
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[1.0, 3.0]);
    assert_eq!(doc.rendered_text(p), "[1, 3] [1, 3]");
}

/// The places chosen, bound to a list input (#3695): an entry of as many as
/// are chosen, or of one where none is, chooses them; one of another count,
/// or holding a place that names no choice, changes nothing
/// (INTERACTION-1.7, choiceInput.write).
#[test]
fn a_list_input_bound_to_the_places_chosen_chooses() {
    for (several, entries) in [
        (
            "",
            &[("3", "3"), ("2, 3", "3"), ("4", "3"), ("1", "1"), ("", "1")][..],
        ),
        (
            "selectMultiple",
            &[
                ("2, 3", ""),
                ("3", "3"),
                ("1, 3", "3"),
                ("0", "3"),
                ("1", "1"),
            ][..],
        ),
    ] {
        for bound in [
            r#"<mathInput name="d" list>$ci.selectedIndices</mathInput>"#,
            r#"<mathInput name="d" list bindValueTo="$ci.selectedIndices"/>"#,
        ] {
            let mut doc = load(&format!(
                r#"<choiceInput name="ci" {several}><choice>yes</choice><choice>no</choice><choice>maybe</choice></choiceInput>
{bound}<p name="p">$ci.selectedIndices</p>"#
            ))
            .unwrap();
            let (d, p) = (
                doc.resolve_path("d").unwrap(),
                doc.resolve_path("p").unwrap(),
            );
            for (typed, shows) in entries {
                let h = doc.parse_math_latex_for(d, typed).unwrap();
                doc.act(d, "updateImmediateValue", &[h]);
                doc.act(d, "updateValue", &[]);
                assert_eq!(doc.rendered_text(p), *shows, "{several} {bound} {typed}");
            }
        }
    }
}

/// Two chosen: an entry of two replaces them, whole or not at all.
#[test]
fn a_list_of_two_places_replaces_two() {
    let mut doc = load(
        r#"<choiceInput name="ci" selectMultiple><choice>yes</choice><choice>no</choice><choice>maybe</choice></choiceInput>
<mathInput name="d" list>$ci.selectedIndices</mathInput><p name="p">$ci.selectedIndices</p>"#,
    )
    .unwrap();
    let id = |doc: &cells_core::Document, n| doc.resolve_path(n).unwrap();
    let (ci, d, p) = (id(&doc, "ci"), id(&doc, "d"), id(&doc, "p"));
    doc.act(ci, "updateSelectedIndices", &[1.0, 2.0]);
    for (typed, shows) in [("1, 4", "1, 2"), ("3", "1, 2"), ("2, 3", "2, 3")] {
        let h = doc.parse_math_latex_for(d, typed).unwrap();
        doc.act(d, "updateImmediateValue", &[h]);
        doc.act(d, "updateValue", &[]);
        assert_eq!(doc.rendered_text(p), shows, "{typed}");
    }
}

/// Shuffled, a place is of the choices as shown, and a text written names
/// the choice wherever it is shown (#3695).
#[test]
fn places_and_texts_written_to_a_shuffled_input_of_several_choose() {
    for seed in 0..6 {
        let mut doc = load_with_seed(
            r#"<choiceInput name="ci" selectMultiple shuffleOrder><choice>yes</choice><choice>no</choice><choice>maybe</choice></choiceInput>
<mathInput name="d" list>$ci.selectedIndices</mathInput><textInput name="t">$ci.selectedValues[1]</textInput>
<p name="p">$ci.selectedIndices</p><p name="q">$ci.selectedValues</p><p name="r">$ci.choiceTexts</p>"#,
            seed,
        )
        .unwrap();
        let id = |doc: &cells_core::Document, n| doc.resolve_path(n).unwrap();
        let (ci, d, t) = (id(&doc, "ci"), id(&doc, "d"), id(&doc, "t"));
        let (p, q, r) = (id(&doc, "p"), id(&doc, "q"), id(&doc, "r"));
        let shown: Vec<String> = doc
            .rendered_text(r)
            .split(", ")
            .map(str::to_string)
            .collect();
        let enter = |doc: &mut cells_core::Document, typed: &str| {
            let h = doc.parse_math_latex_for(d, typed).unwrap();
            doc.act(d, "updateImmediateValue", &[h]);
            doc.act(d, "updateValue", &[]);
        };
        enter(&mut doc, "3");
        assert_eq!(doc.rendered_text(p), "3", "seed {seed}");
        assert_eq!(doc.rendered_text(q), shown[2], "seed {seed}");
        doc.act(ci, "updateSelectedIndices", &[1.0, 3.0]);
        enter(&mut doc, "2, 3");
        assert_eq!(doc.rendered_text(p), "2, 3", "seed {seed}");
        assert_eq!(doc.rendered_text(q), shown[1..].join(", "), "seed {seed}");
        doc.act(ci, "updateSelectedIndices", &[2.0]);
        let typed = doc.typed_text(&shown[0]);
        doc.act(t, "updateImmediateValue", &[typed]);
        doc.act(t, "updateValue", &[]);
        assert_eq!(doc.rendered_text(p), "1", "seed {seed}");
    }
}

/// Each choice input's `inline` and `placeHolder`, as the view sends them.
fn forms(source: &str) -> Vec<(bool, String)> {
    let doc = cells_core::testing::test_utils::load(source).unwrap();
    let flat = cells_core::view::View::new(
        &doc,
        cells_core::view::DisplayFlags::default(),
        Default::default(),
    )
    .tree(&doc);
    let mut found = Vec::new();
    fn walk(v: &serde_json::Value, out: &mut Vec<(bool, String)>) {
        match v {
            serde_json::Value::Object(m) => {
                if let (Some(i), Some(p)) = (m.get("inline"), m.get("placeHolder")) {
                    out.push((i.as_bool().unwrap(), p.as_str().unwrap().to_string()));
                }
                m.values().for_each(|v| walk(v, out));
            }
            serde_json::Value::Array(a) => a.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    walk(&serde_json::to_value(&flat).unwrap(), &mut found);
    found
}

/// An extend or a copy of a choice input, alone or in what holds it, is
/// drawn in its source's form, unless it writes its own
/// (choiceInput.inline).
#[test]
fn a_copied_choice_input_keeps_its_form() {
    let c = r#"<choiceInput name="c" inline placeHolder="Pick"><choice>a</choice></choiceInput>"#;
    let pick = (true, "Pick".to_string());
    for copy in [
        r#"<choiceInput extend="$c"/>"#,
        r#"<choiceInput copy="$c"/>"#,
        r#"<group extend="$g"/>"#,
        r#"<group copy="$g"/>"#,
    ] {
        let source = format!(r#"<group name="g">{c}</group>{copy}"#);
        assert_eq!(forms(&source), [pick.clone(), pick.clone()], "{copy}");
    }
    let source = format!(r#"{c}<choiceInput extend="$c" inline="false" placeHolder="Q"/>"#);
    assert_eq!(forms(&source), [pick, (false, "Q".to_string())]);
}

/// The input in an inline answer is inline, and in a copy of the answer,
/// which may write its own `inline`; an extend of the input alone sits
/// elsewhere, and isn't.
#[test]
fn a_copied_answers_choice_input_takes_the_copys_form() {
    let inline = |source: &str| -> Vec<bool> { forms(source).iter().map(|f| f.0).collect() };
    for held in [
        r#"<choiceInput name="k"><choice credit="1">a</choice></choiceInput>"#,
        r#"<choice credit="1">a</choice>"#,
    ] {
        for (first, copy, want) in [
            ("inline", r#"extend="$a""#, [true, true]),
            ("inline", r#"copy="$a""#, [true, true]),
            ("inline", r#"extend="$a" inline="false""#, [true, false]),
            ("", r#"extend="$a" inline"#, [false, true]),
        ] {
            let source = format!(r#"<answer name="a" {first}>{held}</answer><answer {copy}/>"#);
            assert_eq!(inline(&source), want, "{source}");
        }
    }
    assert_eq!(
        inline(
            r#"<answer inline><choiceInput name="k"><choice>a</choice></choiceInput></answer><choiceInput extend="$k"/>"#
        ),
        [true, false]
    );
}

/// The texts of choice input `c`'s choices, with `kids` its children.
fn choice_texts(kids: &str) -> String {
    let doc = load(&format!(
        r#"<setup><list name="l">4 5 6</list></setup><choiceInput name="c">{kids}</choiceInput><p name="p">$c.choiceTexts</p>"#
    ))
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-unsupported"),
        "{kids}"
    );
    common::text(&doc, "p")
}

/// A repeat over values written in it gives a choice for each, as if each
/// were written (choiceInput.order, #3694).
#[test]
fn a_repeat_over_written_values_gives_its_choices() {
    for (kids, want) in [
        (
            r#"<choice>z</choice><repeat for="b a" type="text" valueName="v"><choice>$v</choice></repeat><choice>c</choice>"#,
            "z, b, a, c",
        ),
        (
            r#"<repeat for="5 7" valueName="v" indexName="k"><choice>$v/$k</choice><choice>n$k</choice></repeat>"#,
            "5/1, n1, 7/2, n2",
        ),
        (
            r#"<repeatForSequence from="2" to="8" step="3" valueName="v"><choice>n$v</choice></repeatForSequence>"#,
            "n2, n5, n8",
        ),
        (
            r#"<repeatForSequence from="0" to="1" length="3" valueName="v"><choice>$v</choice></repeatForSequence>"#,
            "0, 0.5, 1",
        ),
        (
            r#"<sort sortByProp="text"><repeat for="b a" type="text" valueName="v"><choice>$v</choice></repeat></sort>"#,
            "a, b",
        ),
        (
            r#"<repeat for="1 3" valueName="v"><choice>$l[$v]</choice></repeat>"#,
            "4, 6",
        ),
    ] {
        assert_eq!(choice_texts(kids), want, "{kids}");
    }
}

/// So does one over a list whose length is written, each choice reading its
/// entry (#3694).
#[test]
fn a_repeat_over_a_list_of_written_length_gives_its_choices() {
    let texts = |list: &str, choice: &str| {
        let doc = load(&format!(
            r#"<setup>{list}</setup><choiceInput name="c"><repeat for="$l" valueName="v" indexName="k"><choice credit="$k-1">{choice}</choice></repeat></choiceInput><p name="p">$c.choiceTexts</p>"#
        ))
        .unwrap();
        common::text(&doc, "p")
    };
    for (list, choice, want) in [
        (
            r#"<list name="l" type="text">cat dog</list>"#,
            "$v",
            "cat, dog",
        ),
        (
            r#"<list name="l" type="text">a cat, a dog</list>"#,
            "$v",
            "a cat, a dog",
        ),
        (
            r#"<list name="l" type="math">x^2 y</list>"#,
            "<m>$v+1</m>",
            "x² + 1, y + 1",
        ),
        (
            r#"<list name="l"><number>3</number> <number>4</number></list>"#,
            "n$v",
            "n3, n4",
        ),
        (
            r#"<sequence name="l" from="2" to="6" step="2"/>"#,
            "$k: $v",
            "1: 2, 2: 4, 3: 6",
        ),
        (
            r#"<selectFromSequence name="l" from="5" to="5"/>"#,
            "$v",
            "5",
        ),
        (
            r#"<select name="l" type="text" numToSelect="2" withReplacement>cat</select>"#,
            "$v",
            "cat, cat",
        ),
    ] {
        assert_eq!(texts(list, choice), want, "{list}");
    }
}

/// A value stands for its name in an attribute too: the credit is each
/// choice's own, and what is wrong with a choice is told once, where it is
/// written.
#[test]
fn a_repeated_choice_has_its_own_attributes_and_one_diagnostic() {
    let mut doc = load(
        r#"<answer name="a"><choiceInput name="c"><repeat for="0 0.5 1" valueName="v"><choice credit="$v" foo="1">$v</choice></repeat></choiceInput></answer>"#,
    )
    .unwrap();
    let told = doc.diagnostics();
    let foo = told.iter().filter(|d| d.message.contains("'foo'"));
    assert_eq!(foo.count(), 1);
    set(&mut doc, "c", "selectedIndex", 2.0);
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(v(&doc, "a", "creditAchieved"), 0.5);
}

/// A repeat whose values a reference gives, whose choices are read by
/// name, or whose value is read into is refused, never read as another.
#[test]
fn a_repeat_that_cannot_be_written_out_is_refused() {
    for repeat in [
        r#"<number name="n">2</number><choiceInput><repeat for="$n" valueName="v"><choice>$v</choice></repeat></choiceInput>"#,
        r#"<number name="n">2</number><sequence name="l" to="$n"/><choiceInput><repeat for="$l" valueName="v"><choice>$v</choice></repeat></choiceInput>"#,
        r#"<select name="l"><option><math>x</math><math>y</math></option></select><choiceInput><repeat for="$l" valueName="v"><choice>$v</choice></repeat></choiceInput>"#,
        r#"<repeat for="1 2" valueName="l"><choiceInput><repeat for="$l" valueName="v"><choice>$v</choice></repeat></choiceInput></repeat>"#,
        r#"<repeat for="1 2"><list name="l">3 4</list></repeat><choiceInput><repeat for="$l" valueName="v"><choice>$v</choice></repeat></choiceInput>"#,
        r#"<choiceInput><repeat name="r" for="1 2" valueName="v"><choice>$v</choice></repeat></choiceInput>$r[1]"#,
        r#"<choiceInput><repeat name="r" for="1 2" valueName="v"><choice>$v</choice><choice>k</choice></repeat></choiceInput>$r[1]"#,
        r#"<choiceInput><repeat for="1 2" valueName="v"><choice name="k">$v</choice></repeat></choiceInput>$k"#,
        r#"<choiceInput><repeat for="(1,2)" valueName="v"><choice>$v.x</choice></repeat></choiceInput>"#,
        r#"<choiceInput><repeat for="1 2" valueName="v"><choice credit="0$v">$v</choice></repeat></choiceInput>"#,
    ] {
        let doc = load(repeat).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code == "cells-unsupported"),
            "{repeat}"
        );
    }
}

/// A choice's text is its content's, whatever holds it (choiceInput.
/// choice-content): maths notation holds, a block, a group, a list, a
/// repeat of values. One only a build knows is a warning, not a blank.
#[test]
fn a_choices_text_is_all_its_contents() {
    let load_choice = |content: &str| {
        load(&format!(
            r#"<setup><math name="z">x+1</math><text name="t">cat</text></setup><choiceInput name="c"><choice>{content}</choice></choiceInput><p name="p">$c.choiceTexts</p>"#
        ))
        .unwrap()
    };
    for (content, want) in [
        ("<m>2$z</m>", "2 x + 1"),
        ("f is <me>$z</me>", "f is x + 1"),
        ("<p>a <m>$z</m></p>", "a x + 1"),
        ("<group>hi $t</group>", "hi cat"),
        ("x <list>4 5</list>", "x 4, 5"),
        (
            r#"<repeat for="1 2" valueName="v"><number>$v+1</number></repeat>"#,
            "2, 3",
        ),
        (r#"<repeat for="1 2" valueName="v">q$v </repeat>"#, "q1, q2"),
    ] {
        assert_eq!(common::text(&load_choice(content), "p"), want, "{content}");
    }
    let doc = load_choice(
        r#"<repeat for="1 2" valueName="v"><repeat for="1 2" valueName="w">$v$w </repeat></repeat>"#,
    );
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.message.contains("this <choice>'s text is not known"))
    );
}

const WITH_A_CASE: &str = r#"<booleanInput name="b"/><choiceInput name="c"><choice>one</choice><conditionalContent condition="$b"><choice>two</choice></conditionalContent><choice>three</choice></choiceInput>"#;

/// A `<conditionalContent>`'s choices are there while its case is shown:
/// a place counts the choices shown, so the place chosen stays and its
/// choice changes, a blank past the last one (choiceInput.order, #4447).
#[test]
fn a_cases_choices_are_there_while_it_is_shown() {
    let mut doc = load(&format!(
        r#"{WITH_A_CASE}<p name="p">$c.selectedValue|$c.numChoices|$c.choiceTexts|$c.choiceOrder</p>"#
    ))
    .unwrap();
    let p = |doc: &cells_core::Document| common::text(doc, "p");
    assert_eq!(p(&doc), "＿|2|one, three|1, 3");
    set(&mut doc, "c", "selectedIndex", 2.0);
    assert_eq!(p(&doc), "three|2|one, three|1, 3");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(p(&doc), "two|3|one, two, three|1, 2, 3");
    set(&mut doc, "c", "selectedIndex", 3.0);
    assert_eq!(p(&doc), "three|3|one, two, three|1, 2, 3");
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(p(&doc), "＿|2|one, three|1, 3");
    assert_eq!(v(&doc, "c", "selectedIndex"), 3.0);
}

/// The first case that holds is shown, else the `<else>`'s, and an input
/// may have no choice at all.
#[test]
fn an_else_gives_its_choices_when_no_case_holds() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="0"/><choiceInput name="c"><conditionalContent><case condition="$n > 1"><choice>a</choice><choice>b</choice></case><case condition="$n > 0"><choice>c</choice></case><else><choice>d</choice></else></conditionalContent><conditionalContent condition="$n > 1"><choice>e</choice></conditionalContent></choiceInput><p name="p">$c.choiceTexts|$c.numChoices</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "d|1");
    common::type_into(&mut doc, "n", "1");
    assert_eq!(common::text(&doc, "p"), "c|1");
    common::type_into(&mut doc, "n", "2");
    assert_eq!(common::text(&doc, "p"), "a, b, e|3");

    let mut doc = load(
        r#"<booleanInput name="b"/><choiceInput name="c"><conditionalContent condition="$b"><choice>a</choice></conditionalContent></choiceInput><p name="p">$c.choiceTexts|$c.numChoices</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "|0");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(common::text(&doc, "p"), "a|1");
}

/// A list, a count, a sort and a repeat over the choices' texts hold those
/// shown now, of an extend of the input too.
#[test]
fn what_reads_a_cases_choices_holds_those_shown() {
    let mut doc = load(&format!(
        r#"{WITH_A_CASE}<choiceInput name="e" extend="$c"/><p name="p"><list extend="$c.choiceTexts"/>|$c.choiceTexts[3]|<count>$c.choiceTexts</count>|<list>$c.choiceTexts x</list>|<sort type="text">$c.choiceTexts</sort>|<repeat for="$c.choiceTexts" valueName="v">($v)</repeat>|<count>$e.choiceTexts</count></p>"#
    ))
    .unwrap();
    let hidden = "one, three|＿|2|one, three, x|one, three|(one), (three)|2";
    assert_eq!(common::text(&doc, "p"), hidden);
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(
        common::text(&doc, "p"),
        "one, two, three|three|3|one, two, three, x|one, three, two|(one), (two), (three)|3"
    );
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(common::text(&doc, "p"), hidden);
}

/// What a case's choices can't do yet is refused, never read as another.
///
/// A name nothing reads is no reason to.
#[test]
fn a_cases_choices_the_core_cannot_place_are_refused() {
    let mut doc = load(
        r#"<booleanInput name="b"/><choiceInput name="c"><choice>one</choice><conditionalContent condition="$b"><choice name="k">two</choice></conditionalContent></choiceInput><p name="p">$c.choiceTexts</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "one");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(common::text(&doc, "p"), "one, two");
    let case = r#"<conditionalContent condition="$b"><choice>two</choice></conditionalContent>"#;
    for source in [
        format!("<choiceInput><choice preSelect>one</choice>{case}</choiceInput>"),
        format!(r#"<repeat name="r" for="1 2"><choiceInput name="c"><choice>one</choice>{case}</choiceInput></repeat><choiceInput copy="$r[1].c"/>"#),
        format!(r#"<answer><choice credit="1">one</choice>{case}</answer>"#),
        r#"<choiceInput><conditionalContent condition="$b"><choice name="k">two</choice></conditionalContent></choiceInput><p>$k</p>"#.into(),
        r#"<choiceInput><conditionalContent name="cc" condition="$b"><choice>two</choice></conditionalContent></choiceInput>"#.into(),
        r#"<choiceInput><conditionalContent condition="$b">two</conditionalContent></choiceInput>"#.into(),
    ] {
        let doc = load(&format!(r#"<booleanInput name="b"/>{source}"#)).unwrap();
        assert!(
            doc.diagnostics()
                .iter()
                .any(|d| d.code.starts_with("cells-unsupported")),
            "{source}: {:?}",
            doc.diagnostics()
        );
    }
}

/// What an answer records of a choice input whose choices come and go is
/// the choice submitted: it, and what it earned, stay when others come or
/// go, though the place chosen then shows another (#4447, ANSWERS-1.1).
#[test]
fn a_submitted_choice_stays_while_a_cases_choices_come_and_go() {
    for award in ["", "<award><when>$c = one</when></award>"] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b" prefill="true"/><answer name="a"><choiceInput name="c"><conditionalContent condition="$b"><choice>x</choice></conditionalContent><choice credit="1">one</choice><choice>two</choice></choiceInput>{award}</answer>
            <p name="p">$a.creditAchieved|$a.submittedResponse|$a.currentResponse|$c.selectedIndex|$a.justSubmitted</p>"#
        ))
        .unwrap();
        let [a, c] = ["a", "c"].map(|n| doc.resolve_path(n).unwrap());
        doc.act(c, "updateSelectedIndices", &[2.0]);
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(common::text(&doc, "p"), "1|one|one|2|true", "{award}");
        set(&mut doc, "b", "value", 0.0);
        assert_eq!(common::text(&doc, "p"), "1|one|two|2|false", "{award}");
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(common::text(&doc, "p"), "0|two|two|2|true", "{award}");
        assert_eq!(doc.submission(a)[0].text, "two", "{award}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(common::text(&doc, "p"), "0|two|one|2|false", "{award}");
    }
}

/// Bound to a text, a choice input whose choices come and go chooses the
/// one of those there that is that text, and none while it isn't there;
/// choosing writes the text of the choice shown at the place (#4447).
#[test]
fn a_bound_choice_input_finds_its_choice_among_those_there() {
    let mut doc = load(
        r#"<textInput name="t" prefill="x"/><booleanInput name="b" prefill="true"/><choiceInput name="c" bindValueTo="$t"><conditionalContent condition="$b"><choice>x</choice></conditionalContent><choice>one</choice><choice>two</choice></choiceInput>
        <p name="p">$t|$c.selectedIndex</p>"#,
    )
    .unwrap();
    let c = doc.resolve_path("c").unwrap();
    assert_eq!(common::text(&doc, "p"), "x|1");
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(common::text(&doc, "p"), "x|＿");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(common::text(&doc, "p"), "x|1");
    doc.act(c, "updateSelectedIndices", &[2.0]);
    assert_eq!(common::text(&doc, "p"), "one|2");
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(common::text(&doc, "p"), "one|1");
    doc.act(c, "updateSelectedIndices", &[2.0]);
    assert_eq!(common::text(&doc, "p"), "two|2");
}

/// With `selectMultiple`, the places chosen stay as choices come and go,
/// each showing the choice there now, while what was submitted stays the
/// choices it was; a right choice not shown when the answer is submitted
/// is not asked for (#4447, ANSWERS-1.1).
#[test]
fn several_places_chosen_stay_while_a_cases_choices_come_and_go() {
    for (partial, half) in [("", "0"), (" matchPartial", "0.5")] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b" prefill="true"/><answer name="a"><choiceInput name="c" selectMultiple{partial}><conditionalContent condition="$b"><choice credit="1">x</choice></conditionalContent><choice name="o">one</choice><choice name="t" credit="1">two</choice></choiceInput></answer>
            <p name="p">$c.selectedIndices|$c.selectedValues|$o.selected $t.selected|$a.submittedResponses|$a.creditAchieved</p>"#
        ))
        .unwrap();
        let [a, c] = ["a", "c"].map(|n| doc.resolve_path(n).unwrap());
        let recorded = |doc: &cells_core::Document| doc.submission(a)[0].text.clone();
        doc.act(c, "updateSelectedIndices", &[3.0, 1.0]);
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(common::text(&doc, "p"), "3, 1|two, x|false true|two, x|1");
        assert_eq!(recorded(&doc), "two, x");
        set(&mut doc, "b", "value", 0.0);
        assert_eq!(common::text(&doc, "p"), "3, 1|＿, one|true false|two, x|1");
        doc.act(c, "updateSelectedIndices", &[2.0]);
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(common::text(&doc, "p"), "2|two|false true|two|1");
        assert_eq!(recorded(&doc), "two");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(common::text(&doc, "p"), "2|one|true false|two|1");
        // Now that `x` is there, `two` alone is not all that is right.
        doc.act(c, "updateSelectedIndices", &[3.0]);
        doc.act(a, "submitAnswer", &[]);
        assert_eq!(
            common::text(&doc, "p"),
            format!("3|two|false true|two|{half}")
        );
    }
}

/// Shuffled choices keep the order drawn as one of a case comes and goes.
#[test]
fn shuffled_choices_keep_their_order_while_a_cases_choices_come_and_go() {
    let case = r#"<conditionalContent condition="$b"><choice>x</choice></conditionalContent>"#;
    for (choices, last) in [
        (
            format!(
                "<choiceInput name=\"c\" shuffleOrder><choice>a</choice>{case}<choice>c</choice><choice>d</choice></choiceInput>"
            ),
            None,
        ),
        (
            format!(
                "<choiceInput name=\"c\" shuffleOrder preserveLastChoice><choice>a</choice>{case}<choice>c</choice><choice>d</choice></choiceInput>"
            ),
            Some("d"),
        ),
        (
            format!(
                "<choiceInput name=\"c\"><shuffle><choice>a</choice><choice>c</choice><choice>d</choice></shuffle>{case}</choiceInput>"
            ),
            Some("x"),
        ),
        (
            format!(
                "<choiceInput name=\"c\">{case}<sort><choice>d</choice><choice>a</choice><choice>c</choice></sort></choiceInput>"
            ),
            Some("d"),
        ),
    ] {
        let mut doc = load(&format!(
            r#"<booleanInput name="b" prefill="true"/>{choices}<p name="p">$c.choiceTexts</p><p name="q">$c.selectedValue</p>"#
        ))
        .unwrap();
        let all = common::text(&doc, "p");
        let mut sorted: Vec<&str> = all.split(", ").collect();
        assert!(last.is_none_or(|l| sorted.last() == Some(&l)), "{all}");
        let without: Vec<&str> = sorted.iter().copied().filter(|&t| t != "x").collect();
        let without = without.join(", ");
        sorted.sort_unstable();
        assert_eq!(sorted, ["a", "c", "d", "x"], "{choices}");
        set(&mut doc, "b", "value", 0.0);
        assert_eq!(common::text(&doc, "p"), without, "{choices}");
        set(&mut doc, "c", "selectedIndex", 3.0);
        assert_eq!(
            Some(common::text(&doc, "q").as_str()),
            without.split(", ").last()
        );
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(common::text(&doc, "p"), all, "{choices}");
    }
}

/// A copy of a choice input holds its source's choices, its own to choose
/// among, and then those written in it (COPIES-1.10, #4426).
#[test]
fn a_copy_holds_its_sources_choices_and_then_its_own() {
    for setting in ["", " selectMultiple"] {
        for how in ["copy", "copyWithState"] {
            for (added, texts) in [("", "cat, bee"), ("<choice>dog</choice>", "cat, bee, dog")] {
                let mut doc = load(&format!(
                    r#"<text name="t">bee</text><choiceInput name="a"{setting}><choice name="x">cat</choice><choice preSelect>$t</choice></choiceInput><choiceInput name="b" {how}="$a">{added}</choiceInput><p name="p">$a.selectedValues|$b.choiceTexts|$b.selectedIndices|$b.selectedValues|$b.x.selected</p>"#
                ))
                .unwrap();
                let at = format!("{setting} {how} {added}");
                assert_eq!(
                    common::text(&doc, "p"),
                    format!("bee|{texts}|2|bee|false"),
                    "{at}"
                );
                let b = doc.resolve_path("b").unwrap();
                doc.act(b, "updateSelectedIndices", &[1.0]);
                assert_eq!(
                    common::text(&doc, "p"),
                    format!("bee|{texts}|1|cat|true"),
                    "{at}"
                );
                if !added.is_empty() {
                    doc.act(b, "updateSelectedIndices", &[3.0]);
                    assert_eq!(
                        common::text(&doc, "p"),
                        format!("bee|{texts}|3|dog|false"),
                        "{at}"
                    );
                }
            }
        }
    }
}

/// An answer reads the settings a copy in it takes from its source: how
/// many it selects, its order and each choice's credit (#4426).
#[test]
fn an_answer_grades_a_copied_choice_input_as_its_source_says() {
    for setting in [
        "",
        " shuffleOrder",
        " selectMultiple",
        " selectMultiple shuffleOrder",
        " selectMultiple matchPartial",
    ] {
        for choices in [
            r#"<choice>cat</choice><choice credit="1">bee</choice><choice>cow</choice>"#,
            r#"<sort><choice>cow</choice><choice credit="1">bee</choice><choice>cat</choice></sort>"#,
        ] {
            for added in ["", r#"<choice credit="1">dog</choice>"#] {
                let mut doc = load(&format!(
                    r#"<choiceInput name="a"{setting}>{choices}</choiceInput><answer name="q"><choiceInput name="b" copy="$a">{added}</choiceInput></answer><p name="t">$b.choiceTexts</p><p name="p">$b.selectedValues|$q.submittedResponses|$q.creditAchieved</p>"#
                ))
                .unwrap();
                let at = format!("{setting} {choices} {added}");
                let place = common::text(&doc, "t")
                    .split(", ")
                    .position(|t| t == "bee")
                    .unwrap_or_else(|| panic!("{at}"));
                let [b, q] = ["b", "q"].map(|n| doc.resolve_path(n).unwrap());
                doc.act(b, "updateSelectedIndices", &[place as f64 + 1.0]);
                doc.act(q, "submitAnswer", &[]);
                let credit = match (setting.contains("Multiple"), added.is_empty()) {
                    (true, false) if setting.contains("Partial") => "0.5",
                    (true, false) => "0",
                    _ => "1",
                };
                assert_eq!(common::text(&doc, "p"), format!("bee|bee|{credit}"), "{at}");
                assert_eq!(doc.submission(q)[0].text, "bee", "{at}");
            }
        }
    }
}

/// With nothing chosen, a choice input's value is a blank, not the empty
/// text, wherever it is read (choiceInput.choose, #3722).
#[test]
fn with_nothing_chosen_the_value_is_a_blank() {
    for attrs in ["", "shuffleOrder", "selectMultiple"] {
        for (read, want) in [
            ("$c|$c.selectedValue", "＿|＿"),
            (
                r#"<text extend="$c"/>|<text>[$c.selectedValue]</text>"#,
                "＿|[＿]",
            ),
            (
                r#"<boolean>$c = dog</boolean>|<boolean>$c != dog</boolean>|<boolean>$c = "" </boolean>"#,
                "false|true|false",
            ),
            ("<m>x = $c</m>", "x = ＿"),
            (
                r#"<list type="text">a $c.selectedValue b</list>"#,
                "a, ＿, b",
            ),
            (
                r#"<text name="t" extend="$c" hide/>$t.numCharacters|$t.numWords"#,
                "0|0",
            ),
        ] {
            let doc = load(&format!(
                r#"<choiceInput name="c" {attrs}><choice>dog</choice><choice>cat</choice></choiceInput><p name="p">{read}</p>"#
            ))
            .unwrap();
            assert_eq!(common::text(&doc, "p"), want, "{attrs}: {read}");
        }
    }
}

/// Its values are maths when every choice holds one math, a reference to one
/// too, in a `<shuffle>` or made by a repeat (TYPES-2.1, #3731): read as
/// maths, not as the text shown, which may not parse (`x²`).
#[test]
fn choices_that_reference_maths_have_math_values() {
    let pre = r#"<math name="m">x^2</math><mathInput name="mi" prefill="x^2"/><setup><list name="l" type="math">x^2 b</list><point name="P">(x^2,2)</point><choiceInput name="cj" preselectChoice="1"><choice>$m</choice></choiceInput><section name="s"><math name="k">x^2</math></section><select name="sel" type="math">x^2</select></setup>"#;
    for choices in [
        "<choice>$m</choice><choice><number>1</number></choice>",
        "<choice>$mi</choice>",
        "<choice>$mi.value</choice>",
        "<choice>$P.x</choice>",
        "<choice>$l[1]</choice>",
        "<choice>$s.k</choice>",
        "<choice>$cj</choice>",
        "<choice>$sel</choice>",
        "<shuffle><choice>$m</choice><choice><math>x^2</math></choice></shuffle>",
        r#"<repeat for="$l" valueName="v"><choice>$v</choice></repeat>"#,
    ] {
        let mut doc = load(&format!(
            r#"{pre}<choiceInput name="ci">{choices}</choiceInput><p name="p">$ci|<math simplify>2$ci+1</math>|<boolean>$ci=$m</boolean></p>"#
        ))
        .unwrap();
        common::set(&mut doc, "ci", "selectedIndex", 1.0);
        assert_eq!(common::text(&doc, "p"), "x²|2 x² + 1|true", "{choices}");
    }
    // In each iteration of a repeat, by what the repeat calls its value.
    let mut doc = load(
        r#"<math name="m">x^2</math><repeat name="r" for="x^2 y" type="math" valueName="v"><choiceInput name="ci"><choice>$v</choice></choiceInput></repeat><p name="p"><math>$r[1].ci</math>|<boolean>$r[1].ci=$m</boolean></p>"#,
    )
    .unwrap();
    common::set(&mut doc, "r[1].ci", "selectedIndex", 1.0);
    assert_eq!(common::text(&doc, "p"), "x²|true");
    // One that holds a text makes them texts.
    let mut doc = load(
        r#"<text name="t">x^2</text><choiceInput name="ci"><choice><math>x^2</math></choice><choice>$t</choice></choiceInput><p name="p">$ci</p>"#,
    )
    .unwrap();
    common::set(&mut doc, "ci", "selectedIndex", 2.0);
    assert_eq!(common::text(&doc, "p"), "x^2");
}

/// `preselectChoice` starts a choice chosen where several may be too, the
/// one shown at that place in a shuffled input; one that is a reference is
/// followed until the reader chooses (choiceInput.preselect,
/// INTERACTION-1.1), after which the reader's choice stays.
#[test]
fn a_preselected_choice_is_chosen_and_followed_until_the_reader_chooses() {
    let load_with = |attrs: &str| {
        load(&format!(
            r#"<mathInput name="n" prefill="2"/><choiceInput name="ci" {attrs}><choice>a</choice><choice>b</choice><choice>c</choice></choiceInput><p name="p">$ci.selectedIndices|$ci.selectedValues|$ci.valueChanged</p>"#
        ))
        .unwrap()
    };
    let doc = load_with(r#"selectMultiple preselectChoice="3""#);
    assert_eq!(common::text(&doc, "p"), "3|c|false");
    let doc = load_with(r#"selectMultiple preselectChoice="7""#);
    assert_eq!(common::text(&doc, "p"), "||false");
    let doc = load_with(r#"selectMultiple shuffleOrder preselectChoice="3""#);
    assert!(common::text(&doc, "p").starts_with("3|"));
    for multiple in [
        r#"preselectChoice="$n""#,
        r#"preselectChoice="$n+0""#,
        r#"selectMultiple preselectChoice="$n""#,
        r#"selectMultiple preselectChoice="$n+0""#,
    ] {
        let mut doc = load_with(multiple);
        assert_eq!(common::text(&doc, "p"), "2|b|false", "{multiple}");
        common::set(&mut doc, "n", "value", 3.0);
        assert_eq!(common::text(&doc, "p"), "3|c|false", "{multiple}");
        let ci = doc.resolve_path("ci").unwrap();
        doc.act(ci, "updateSelectedIndices", &[3.0]);
        common::set(&mut doc, "n", "value", 1.0);
        assert!(
            common::text(&doc, "p").starts_with("3|c|"),
            "{multiple}: the reader chose it"
        );
        doc.act(ci, "updateSelectedIndices", &[2.0]);
        assert_eq!(common::text(&doc, "p"), "2|b|true", "{multiple}");
        doc.act(ci, "updateSelectedIndices", &[]);
        common::set(&mut doc, "n", "value", 2.0);
        assert_eq!(common::text(&doc, "p"), "||true", "{multiple}");
    }
}

/// A copy of a choice input has its choices, whether what it copies is
/// written with them or is an extend of what is, chosen as the copy says:
/// one or several; and with choices of maths and of texts together, its
/// values are texts (COPIES-1.10, #4426).
#[test]
fn a_copy_of_a_choice_input_chooses_among_its_own_choices() {
    let texts = "<choice>cat</choice><choice preSelect>dog</choice>";
    let maths = "<choice><math>x</math></choice><choice preSelect><math>y</math></choice>";
    for (source, rest, before, after) in [
        (
            texts,
            r#"<choiceInput name="b" copy="$ci"/>"#,
            "dog|cat, dog",
            "cat|cat, dog",
        ),
        (
            texts,
            r#"<choiceInput name="c" extend="$ci"/><choiceInput name="b" copy="$c"/>"#,
            "dog|cat, dog",
            "cat|cat, dog",
        ),
        (
            texts,
            r#"<choiceInput name="b" copy="$ci" selectMultiple/>"#,
            "dog|cat, dog",
            "cat|cat, dog",
        ),
        (
            texts,
            r#"<choiceInput name="b" copyWithState="$ci" selectMultiple/>"#,
            "dog|cat, dog",
            "cat|cat, dog",
        ),
        (
            maths,
            r#"<choiceInput name="b" copy="$ci"><choice>cow</choice></choiceInput>"#,
            "y|x, y, cow",
            "x|x, y, cow",
        ),
        (
            texts,
            r#"<choiceInput name="b" copy="$ci"><choice><math>x</math></choice></choiceInput>"#,
            "dog|cat, dog, x",
            "cat|cat, dog, x",
        ),
    ] {
        let mut doc = load(&format!(
            r#"<choiceInput name="ci">{source}</choiceInput>{rest}<p name="p">$b.selectedValue|$b.choiceTexts</p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), before, "{rest}");
        let b = doc.resolve_path("b").unwrap();
        doc.act(b, "updateSelectedIndices", &[1.0]);
        assert_eq!(common::text(&doc, "p"), after, "{rest}");
    }
}
