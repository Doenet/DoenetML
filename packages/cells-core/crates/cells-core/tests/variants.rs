//! A document's variants (ADR 0085): a load names a variant index, which
//! picks the variant's name and seed, and, with unique variants, the
//! combination of picks of every load-time choice.

use std::collections::HashSet;

use cells_core::testing::test_utils::dast_json;
use cells_core::{Document, LoadOptions};
mod common;
use common::text;

fn load_variant(source: &str, index: f64) -> Document {
    let json = dast_json(source);
    Document::load(
        json.as_bytes(),
        LoadOptions {
            variant: Some(index),
            prune: false,
            ..Default::default()
        },
    )
    .unwrap_or_else(|e| panic!("{source}: {e}"))
    .0
}

fn value(doc: &Document, name: &str) -> f64 {
    doc.value(name, "value").unwrap()
}

#[test]
fn a_document_without_a_control_has_a_variant_per_combination() {
    let doc = load_variant("hello", 1.0);
    let v = doc.session.variant.as_ref().unwrap();
    assert_eq!(v.all_possible, vec!["a"]);
    assert_eq!((v.index, v.name.as_str(), v.seed.as_str()), (1, "a", "1"));

    let src = r#"<select name="x">u v w x y z</select>"#;
    let picks: Vec<String> = (1..=12)
        .map(|i| text(&load_variant(src, i as f64), "x"))
        .collect();
    let mut first: Vec<String> = picks[..6].to_vec();
    first.sort();
    assert_eq!(first, ["u", "v", "w", "x", "y", "z"]);
    assert_eq!(picks[6..], picks[..6]);
    let doc = load_variant(src, 3.0);
    assert_eq!(doc.session.variant.as_ref().unwrap().all_possible.len(), 6);
}

#[test]
fn every_variant_is_a_combination_of_its_choices() {
    let src = r#"<selectFromSequence type="letters" name="w" from="m" to="n" />
        <select name="x">x y z</select>
        <selectFromSequence name="y" from="2" to="4" />
        <select name="z">3 7</select>"#;
    let mut seen = HashSet::new();
    for i in 1..=36 {
        let doc = load_variant(src, i as f64);
        let combo = format!(
            "{} {} {} {}",
            text(&doc, "w"),
            text(&doc, "x"),
            value(&doc, "y"),
            text(&doc, "z")
        );
        assert!(seen.insert(combo.clone()), "variant {i} repeats {combo}");
    }
}

#[test]
fn selections_without_replacement_and_with_excludes_are_unique() {
    let src =
        r#"<selectFromSequence name="x" type="letters" from="c" to="m" step="2" exclude="g k" />"#;
    let mut picks: Vec<String> = (1..=4)
        .map(|i| text(&load_variant(src, i as f64), "x"))
        .collect();
    picks.sort();
    assert_eq!(picks, ["c", "e", "i", "m"]);

    let src = r#"<select name="xs" numToSelect="3">w x y z</select>"#;
    let mut seen = HashSet::new();
    for i in 1..=24 {
        let t = text(&load_variant(src, i as f64), "xs");
        assert!(seen.insert(t.clone()), "variant {i} repeats {t}");
    }
}

#[test]
fn a_control_names_seeds_and_limits_variants() {
    let src = r#"<variantControl numVariants="5" seeds="50283 25018 52018 2917392 603962" />
        <selectFromSequence name="n" length="10000000000" />"#;
    let one = load_variant(src, 1.0);
    let v = one.session.variant.as_ref().unwrap();
    assert_eq!(v.all_possible, ["a", "b", "c", "d", "e"]);
    assert_eq!(v.seed, "50283");
    // Indices wrap, round, and a NaN is the first.
    let again = load_variant(src, 1.0 + 5.0 * 7.0);
    assert_eq!(value(&again, "n"), value(&one, "n"));
    assert_eq!(value(&load_variant(src, f64::NAN), "n"), value(&one, "n"));
    let two = load_variant(src, 2.48 - 5.0);
    assert_eq!(two.session.variant.as_ref().unwrap().index, 2);
    assert_ne!(value(&two, "n"), value(&one, "n"));
}

#[test]
fn an_option_is_picked_for_its_variant() {
    let src = r#"<variantControl numVariants="5" variantNames="avocado broccoli cArrot dill Eggplant"/>
        <select name="s">
          <option selectForVariants="Dill"><math name="x">d</math></option>
          <option selectForVariants="carrot"><math name="x">c</math></option>
          <option selectForVariants="eggplant"><math name="x">e</math></option>
          <option selectForVariants="avocado"><math name="x">a</math></option>
          <option selectForVariants="broccoli"><math name="x">b</math></option>
        </select>"#;
    for (i, want) in [(1, "a"), (3, "c"), (5, "e"), (2, "b")] {
        let doc = load_variant(src, i as f64);
        assert_eq!(text(&doc, "s"), want, "variant {i}");
    }
}

#[test]
fn a_document_takes_the_variants_of_its_one_problem() {
    let src = r#"<problem>
          <variantControl numVariants="2" variantNames="apple orange" />
          <select name="fruit">
            <option selectForVariants="apple"><text>apple</text></option>
            <option selectForVariants="orange"><text>orange</text></option>
          </select>
        </problem>"#;
    for i in 1..=3 {
        let doc = load_variant(src, i as f64);
        let want = ["apple", "orange"][(i - 1) % 2];
        assert_eq!(doc.session.variant.as_ref().unwrap().name, want);
        assert_eq!(text(&doc, "fruit"), want);
    }
}

#[test]
fn problems_with_unique_variants_combine() {
    let src = r#"<problem><selectFromSequence from="1" to="2" name="m" /></problem>
        <problem><selectFromSequence from="3" to="5" name="n" /></problem>"#;
    let mut seen = HashSet::new();
    for i in 1..=6 {
        let doc = load_variant(src, i as f64);
        assert!(seen.insert((value(&doc, "m") as i64, value(&doc, "n") as i64)));
    }
}

#[test]
fn a_shuffle_takes_each_order_once() {
    let src = r#"<shuffle name="sh"><text>a</text><text>b</text><text>c</text></shuffle>"#;
    let mut seen = HashSet::new();
    for i in 1..=6 {
        let t = text(&load_variant(src, i as f64), "sh");
        assert!(seen.insert(t.clone()), "variant {i} repeats {t}");
    }
}

#[test]
fn what_the_compile_makes_is_no_variant_component() {
    // An answer's input, which the compile makes, has no source node.
    let src = r#"<problem>
      <p>Enter <selectFromSequence from="1" to="2" name="m" />:
        <answer name="ans1">$m</answer>
      </p>
    </problem>"#;
    let mut seen = HashSet::new();
    for i in 1..=2 {
        let doc = load_variant(src, i as f64);
        assert_eq!(doc.session.variant.as_ref().unwrap().all_possible.len(), 2);
        seen.insert(value(&doc, "m") as i64);
    }
    assert_eq!(seen.len(), 2);
}

#[test]
fn an_answers_shuffled_choices_take_each_order_once() {
    // The choice input an answer makes of its choices shuffles as the
    // answer says (ADR 0088): one variant per order.
    let src = r#"<answer name="a" shuffleOrder><choice>a</choice><choice>b</choice><choice>c</choice></answer>"#;
    let mut seen = HashSet::new();
    for i in 1..=6 {
        let doc = load_variant(src, i as f64);
        assert_eq!(doc.session.variant.as_ref().unwrap().all_possible.len(), 6);
        let a = doc.resolve_path("a").unwrap();
        let ci = doc.answer_inputs(a)[0];
        let order: Vec<u64> = doc
            .prop_cells(ci, "choiceOrder")
            .unwrap()
            .iter()
            .map(|c| doc.cells[c.index()] as u64)
            .collect();
        assert!(seen.insert(order.clone()), "variant {i} repeats {order:?}");
    }
}

/// A host lists a document's variants before it picks one: the same at a
/// seed as when loaded as a variant.
#[test]
fn a_host_reads_every_variant_without_picking_one() {
    let source = r#"<variantControl numVariants="3" variantNames="x y z"/>
        <selectFromSequence from="1" to="10"/>"#;
    let json = dast_json(source);
    let (at_seed, _) = Document::load(json.as_bytes(), LoadOptions::default()).unwrap();
    let (all, names) = at_seed.all_possible_variants();
    assert_eq!(all, ["x", "y", "z"]);
    assert!(names.starts_with(&["x".to_string(), "y".into(), "z".into()]));
    let picked = load_variant(source, 2.0);
    assert_eq!(picked.all_possible_variants().0, all);
    assert_eq!(picked.session.variant.as_ref().unwrap().name, "y");
}

/// What the document's variant components picked, as the current core's
/// `generatedVariantInfo`: its subvariants, one per variant component.
fn subvariants(doc: &Document) -> Vec<serde_json::Value> {
    let info = doc.generated_variant().expect("a generated variant");
    info["subvariants"].as_array().unwrap().clone()
}

/// Its numbers, from a JSON array.
fn numbers(v: &serde_json::Value) -> Vec<f64> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_f64().unwrap())
        .collect()
}

/// A select reports the options it picked, from 1, in pick order, and
/// what the variant components inside them picked; each pick is the
/// option the document shows.
#[test]
fn a_select_reports_the_options_it_picked() {
    let source = r#"<select name="s" numToSelect="2">
            <option><text>apple</text></option>
            <option><text>banana</text><selectFromSequence name="n" from="1" to="5"/></option>
            <option><text>cherry</text></option>
        </select>"#;
    for k in 1..=6 {
        let doc = load_variant(source, k as f64);
        let [select] = &subvariants(&doc)[..] else {
            panic!("one variant component under the document")
        };
        let indices = numbers(&select["indices"]);
        assert_eq!(indices.len(), 2, "variant {k}");
        assert_ne!(indices[0], indices[1], "without replacement, variant {k}");
        let shown = text(&doc, "s");
        let fruit = ["apple", "banana", "cherry"];
        let at = |i: f64| shown.find(fruit[i as usize - 1]).unwrap();
        assert!(at(indices[0]) < at(indices[1]), "in pick order: {shown}");
        // The sequence in the second option reports its pick when picked.
        let inner = select["subvariants"].as_array().unwrap();
        assert_eq!(inner.len(), indices.iter().filter(|&&i| i == 2.0).count());
        for v in inner {
            let [n] = numbers(&v["indices"])[..] else {
                panic!("one value")
            };
            assert!((1.0..=5.0).contains(&n));
        }
    }
}

/// With replacement a select may pick one option twice: each pick is
/// reported.
#[test]
fn a_select_with_replacement_reports_each_pick() {
    let source = r#"<select numToSelect="3" withReplacement>
            <option><text>x</text></option>
            <option><text>y</text></option>
        </select>"#;
    let doc = load_variant(source, 1.0);
    let indices = numbers(&subvariants(&doc)[0]["indices"]);
    assert_eq!(indices.len(), 3);
    assert!(indices.iter().all(|&i| i == 1.0 || i == 2.0));
}

/// A shuffle reports the order it put its components in.
#[test]
fn a_shuffle_reports_its_order() {
    let source = r#"<shuffle name="sh"><text>a</text><text>b</text><text>c</text></shuffle>"#;
    for k in 1..=6 {
        let doc = load_variant(source, k as f64);
        let mut order = numbers(&subvariants(&doc)[0]["indices"]);
        order.sort_by(f64::total_cmp);
        assert_eq!(order, [1.0, 2.0, 3.0], "a permutation, variant {k}");
    }
}

/// A selection from a sequence still reports its pick.
#[test]
fn a_selection_from_a_sequence_reports_its_pick() {
    let doc = load_variant(r#"<selectFromSequence name="n" from="10" to="15"/>"#, 3.0);
    let [n] = numbers(&subvariants(&doc)[0]["indices"])[..] else {
        panic!("one value")
    };
    assert_eq!(n, value(&doc, "n") - 9.0);
}

/// A select whose options name the variants they are picked for, one each:
/// each variant shows its option, with no error.
#[test]
fn options_picked_for_variants_fit_the_variants() {
    let source = r#"<variantControl numVariants="2" variantNames="a b"/>
        <select name="s">
            <option selectForVariants="a"><text>first</text></option>
            <option selectForVariants="B"><text>second</text></option>
        </select>"#;
    assert_eq!(text(&load_variant(source, 1.0), "s"), "first");
    assert_eq!(text(&load_variant(source, 2.0), "s"), "second");
    assert!(
        load_variant(source, 1.0)
            .diagnostics()
            .iter()
            .all(|d| d.kind != cells_core::DiagnosticKind::Error)
    );
}

/// A select's `selectForVariants` that does not fit the document's
/// variants is refused at the select, as the current core refuses it.
#[test]
fn options_picked_for_variants_that_do_not_fit_are_refused() {
    let cases = [
        // Two options for one variant, one picked.
        (
            r#"<variantControl numVariants="2" variantNames="a b"/>
            <select><option selectForVariants="a"><text>x</text></option>
            <option selectForVariants="a"><text>y</text></option>
            <option selectForVariants="b"><text>z</text></option></select>"#,
            "doenet-e0032",
            "Variant name a appears in 2 options but number to select is 1",
        ),
        // A variant no option names.
        (
            r#"<variantControl numVariants="3" variantNames="a b c"/>
            <select><option selectForVariants="a"><text>x</text></option>
            <option selectForVariants="b"><text>y</text></option></select>"#,
            "doenet-e0033",
            "possible variant name: c.",
        ),
        // A name the document has no variant for.
        (
            r#"<variantControl numVariants="2" variantNames="a b"/>
            <select><option selectForVariants="a"><text>x</text></option>
            <option selectForVariants="b"><text>y</text></option>
            <option selectForVariants="d"><text>z</text></option></select>"#,
            "doenet-e0034",
            "Variant name d that is specified",
        ),
    ];
    for (source, code, says) in cases {
        let (got, message) = cells_core::testing::test_utils::load_error(source);
        assert_eq!(got, code, "{source}");
        assert!(message.contains(says), "{message}");
    }
}

/// A sampler the variant does not determine draws from the variant
/// requested, which the host saves only as the index the core chose: the
/// saved state carries the seed, so a reload in any variant brings back
/// its draws (CHOICES-1.1, #3908).
#[test]
fn a_reload_brings_back_a_free_samplers_draws_in_any_variant() {
    let source = r#"<p name="p"><samplePrimeNumbers from="50" to="1000" numSamples="3"/></p>"#;
    for index in [1.0, 2.0, 7.0] {
        let doc = load_variant(source, index);
        let drawn = text(&doc, "p");
        let saved = doc.save_state();
        // The host reloads with the index the core chose.
        let mut reloaded = load_variant(source, 1.0);
        reloaded.restore_state(&saved).unwrap();
        assert_eq!(text(&reloaded, "p"), drawn, "variant {index}");
    }
}

/// A load's own seed, apart from the variant's, is what a sampler the
/// variant does not determine draws from: a new load in the same variant
/// with another load seed draws again, the same one draws the same, and a
/// reload's state brings back the draws (#3011). With
/// `variantDeterminesSeed` the variant alone decides.
#[test]
fn a_load_seed_redraws_a_free_sampler_in_the_same_variant() {
    let load = |source: &str, load_seed: u64| {
        let json = dast_json(source);
        Document::load(
            json.as_bytes(),
            LoadOptions {
                variant: Some(1.0),
                load_seed: Some(load_seed),
                prune: false,
                ..Default::default()
            },
        )
        .unwrap_or_else(|e| panic!("{source}: {e}"))
        .0
    };
    let free = r#"<p name="p"><samplePrimeNumbers numSamples="5" to="10000"/></p>"#;
    let a = text(&load(free, 1), "p");
    assert_ne!(
        text(&load(free, 2), "p"),
        a,
        "another load seed draws again"
    );
    assert_eq!(
        text(&load(free, 1), "p"),
        a,
        "the same load seed draws the same"
    );
    let saved = load(free, 1).save_state();
    let mut reloaded = load(free, 9);
    reloaded.restore_state(&saved).unwrap();
    assert_eq!(text(&reloaded, "p"), a, "a reload brings back the draws");
    let seeded =
        r#"<p name="p"><samplePrimeNumbers numSamples="5" to="10000" variantDeterminesSeed/></p>"#;
    assert_eq!(
        text(&load(seeded, 1), "p"),
        text(&load(seeded, 2), "p"),
        "with variantDeterminesSeed the variant decides"
    );
}

/// An option whose `selectForVariants` names a variant twice is picked
/// twice in it (#3902).
#[test]
fn an_option_that_names_a_variant_twice_is_picked_twice() {
    let src = r#"<variantControl numVariants="2" variantNames="avocado broccoli"/>
        <p name="p"><select name="s" numToSelect="2"><option selectForVariants="avocado avocado broccoli"><math>a</math></option><option selectForVariants="broccoli"><math>b</math></option></select></p><p name="q"><math simplify>$s[1] + $s[2]</math></p>"#;
    assert_eq!(text(&load_variant(src, 1.0), "q"), "2 a");
    let other = text(&load_variant(src, 2.0), "q");
    assert!(["a + b", "b + a"].contains(&other.as_str()), "{other}");
}

/// A shuffle of items written as text, or by references, has an order in
/// each of 100 variants (CHOICES-1.6, #4183).
#[test]
fn a_shuffle_of_values_has_an_order_in_each_variant() {
    for src in [
        r#"<p name="p"><shuffle>1 2 3 4 5 6 7 8 9</shuffle></p>"#,
        r#"<setup><math name="a">1</math><math name="b">2</math><math name="c">3</math><math name="d">4</math><math name="e">5</math></setup><p name="p"><shuffle>$a $b $c $d $e</shuffle></p>"#,
    ] {
        let orders: HashSet<String> = (1..=5)
            .map(|v| text(&load_variant(src, v as f64), "p"))
            .collect();
        assert!(orders.len() > 3, "{orders:?}");
        let variant = load_variant(src, 1.0).session.variant.clone().unwrap();
        assert_eq!(variant.all_possible.len(), 100);
    }
}

/// CHOICES-2.11 (#5056): what each of a problem's own variants selects
/// doesn't depend on what is outside it, also where the variants around it
/// aren't unique.
#[test]
fn a_problem_selects_what_it_selects_alone_where_the_variants_around_it_are_not_unique() {
    let problem = |include: &str| {
        format!(
            r#"<problem><variantControl numVariants="3" variantsToInclude="{include}"/><p><selectFromSequence name="n" to="1000"/></p></problem>"#
        )
    };
    for include in ["a", "b", "c"] {
        let alone = value(&load_variant(&problem(include), 1.0), "n");
        for outside in [
            r#"<variantControl numVariants="30" uniqueVariants="false"/><p><selectFromSequence to="2"/></p>"#,
            r#"<number name="k">5</number><p><selectFromSequence to="$k"/></p>"#,
        ] {
            let src = format!("{outside}{}", problem(include));
            for i in [1.0, 2.0, 4.0] {
                assert_eq!(
                    value(&load_variant(&src, i), "n"),
                    alone,
                    "{src} variant {i}"
                );
            }
        }
    }
}

/// `cardSort.order`, `parsons.order` (#4907, #5064): the orders of a card
/// sort's cards and of a problem's blocks are counted among the variants,
/// each variant one order.
#[test]
fn the_orders_of_cards_and_blocks_are_counted() {
    let count = |src: &str| {
        load_variant(src, 1.0)
            .session
            .variant
            .as_ref()
            .unwrap()
            .all_possible
            .len()
    };
    let cards = r#"<cardSort name="c"><label>M</label><pile><card>a</card><card>b</card></pile><card>c</card></cardSort><p name="p">$c.premiseOrder[1] $c.premiseOrder[2] $c.premiseOrder[3]</p>"#;
    assert_eq!(count(cards), 6);
    let orders: HashSet<String> = (1..=6)
        .map(|i| text(&load_variant(cards, i as f64), "p"))
        .collect();
    assert_eq!(orders.len(), 6, "{orders:?}");
    assert_eq!(
        count(
            r#"<parsons><shortDescription>S</shortDescription><block>a</block><block>b</block><block>c</block><block distractor>d</block></parsons>"#
        ),
        24
    );
    assert_eq!(
        count(
            r#"<parsons shuffle="false"><block>a</block><block>b</block><block>c</block></parsons>"#
        ),
        1
    );
    // A matching's premises and responses are each shuffled; a pretzel's
    // problems, but the first in a circuit (#5068).
    let matching = r#"<matching name="m"><label>M</label><match><premise>a</premise><response>1</response></match><match><premise>b</premise><response>2</response></match><match><premise>c</premise><response>3</response></match></matching><p name="p">$m.premiseOrder[1] $m.premiseOrder[2] $m.premiseOrder[3] $m.responseOrder[1] $m.responseOrder[2] $m.responseOrder[3]</p>"#;
    assert_eq!(count(matching), 36);
    let orders: HashSet<String> = (1..=36)
        .map(|i| text(&load_variant(matching, i as f64), "p"))
        .collect();
    assert_eq!(orders.len(), 36, "{orders:?}");
    let problems = r#"<problem><statement>a</statement><givenAnswer>1</givenAnswer></problem><problem><statement>b</statement><givenAnswer>2</givenAnswer></problem><problem><statement>c</statement><givenAnswer>3</givenAnswer></problem>"#;
    assert_eq!(count(&format!("<pretzel>{problems}</pretzel>")), 6);
    assert_eq!(
        count(&format!(r#"<pretzel mode="circuit">{problems}</pretzel>"#)),
        2
    );
}

#[test]
fn a_selection_of_nothing_adds_no_variants() {
    // CHOICES-2.10, #5049: a numToSelect of 0, or below, selects nothing,
    // whatever the options hold or the parameters read.
    let count = |src: &str| {
        load_variant(src, 1.0)
            .session
            .variant
            .as_ref()
            .unwrap()
            .all_possible
            .len()
    };
    for none in [
        r#"<select numToSelect="0">a b</select>"#,
        r#"<select numToSelect="0"><option selectWeight="2">a</option><option>b</option></select>"#,
        r#"<setup><number name="n">2</number></setup><selectFromSequence numToSelect="0" from="$n" to="5"/>"#,
        r#"<selectPrimeNumbers numToSelect="0" to="20"/>"#,
        r#"<select numToSelect="-1"><option><select>c d</select></option><option>e</option></select>"#,
        r#"<select name="z" numToSelect="0">a b</select><select extend="$z"/>"#,
    ] {
        assert_eq!(
            count(&format!("{none}<p><select>u v w</select></p>")),
            3,
            "{none}"
        );
    }
}

#[test]
fn a_selection_of_primes_is_counted() {
    // #2942: as a selection from the sequence of the primes in its range,
    // less its excludes.
    let count = |src: &str| {
        load_variant(src, 1.0)
            .session
            .variant
            .as_ref()
            .unwrap()
            .all_possible
            .len()
    };
    let two = r#"<p name="p"><selectPrimeNumbers name="s" from="2" to="5" numToSelect="2"/></p>"#;
    assert_eq!(count(two), 6);
    let pairs: HashSet<String> = (1..=6)
        .map(|i| text(&load_variant(two, i as f64), "p"))
        .collect();
    assert_eq!(pairs.len(), 6, "{pairs:?}");
    assert_eq!(
        count(r#"<selectPrimeNumbers from="2" to="20" exclude="3 4 5"/>"#),
        6
    );
    assert_eq!(
        count(r#"<selectPrimeNumbers to="10" numToSelect="2" withReplacement/>"#),
        16
    );
}

#[test]
fn a_selection_in_error_adds_no_variants() {
    // #5060, #5061: also one found in error as it is planned.
    let count = |src: &str| {
        load_variant(src, 1.0)
            .session
            .variant
            .as_ref()
            .unwrap()
            .all_possible
            .len()
    };
    for bad in [
        r#"<selectFromSequence from="2" to="400" step="2" numToSelect="2" coprime/>"#,
        r#"<selectRandomNumbers numToSelect="0"/>"#,
        // Parameters it can't draw from: an error at the attribute that
        // boxes nothing.
        r#"<selectRandomNumbers type="gaussian" standardDeviation="-1"/>"#,
    ] {
        assert_eq!(
            count(&format!("{bad}<p><select>u v w</select></p>")),
            3,
            "{bad}"
        );
    }
}

#[test]
fn a_shuffle_of_items_written_as_text_is_counted() {
    // #5068: as many items as its text's pieces, as a list's text splits.
    let count = |src: &str| {
        load_variant(src, 1.0)
            .session
            .variant
            .as_ref()
            .unwrap()
            .all_possible
            .len()
    };
    assert_eq!(count(r#"<shuffle type="math">a b c</shuffle>"#), 6);
    assert_eq!(count(r#"<shuffle type="text">a, b c, d</shuffle>"#), 6);
    assert_eq!(count(r#"<shuffle type="math">(1,2) (3,4)</shuffle>"#), 2);
    // Each order of a variant is one of them, and they are all drawn.
    let orders: HashSet<String> = (1..=6)
        .map(|v| {
            let src = r#"<p name="p"><shuffle type="number">1 2 3</shuffle></p>"#;
            text(&load_variant(src, v as f64), "p")
        })
        .collect();
    assert_eq!(orders.len(), 6, "{orders:?}");
}

#[test]
fn a_selection_finds_its_one_valid_combination() {
    // #4636: though most of the combinations are left out, the one left
    // is drawn in every variant, from a sequence, of primes and of letters.
    for (src, shows) in [
        (
            r#"<selectFromSequence from="1" to="3" numToSelect="2" excludeCombinations="(1 2) (1 3) (2 1) (3 1) (3 2)"/>"#,
            "2, 3",
        ),
        (
            r#"<selectPrimeNumbers numToSelect="2" to="5" excludeCombinations="(2 3) (2 5) (3 2) (5 2) (3 5)"/>"#,
            "5, 3",
        ),
        (
            r#"<selectFromSequence type="letters" from="a" to="c" numToSelect="2" excludeCombinations="(a b) (a c) (b a) (c a) (c b)"/>"#,
            "b, c",
        ),
    ] {
        let doc_src = format!(r#"<variantControl uniqueVariants="false"/><p name="p">{src}</p>"#);
        for v in 1..=4 {
            let doc = load_variant(&doc_src, v as f64);
            assert!(
                doc.diagnostics()
                    .iter()
                    .all(|d| !d.code.starts_with("doenet-e")),
                "{src}"
            );
            assert_eq!(text(&doc, "p"), shows, "{src}, variant {v}");
        }
    }
}

/// A selection whose `numToSelect` reads one whose count has stopped has
/// no info of its own: that one's says so. One reading a selection that
/// is counted has its own (CHOICES-2.10).
#[test]
fn a_count_read_from_a_selection_whose_count_stopped_has_no_info_of_its_own() {
    let codes = |source: &str| -> Vec<String> {
        load_variant(source, 1.0)
            .diagnostics()
            .iter()
            .filter(|d| d.code.starts_with("doenet-i002"))
            .map(|d| d.code.to_string())
            .collect()
    };
    let stopped = r#"<variantControl numVariants="2"/>
        <select name="n"><option selectForVariants="a"><number>1</number></option><option selectForVariants="b"><number>3</number></option></select>
        <selectFromSequence name="s" from="5" to="5" withReplacement numToSelect="$n"/>"#;
    assert_eq!(codes(stopped), ["doenet-i0025"]);
    let counted = r#"<selectFromSequence name="n" from="1" to="3"/>
        <selectFromSequence name="s" from="5" to="9" numToSelect="$n"/>"#;
    assert_eq!(codes(counted), ["doenet-i0023"]);
}
