//! Every export of the binding takes what a caller passes, a renderer or a
//! script, unchecked by anything before it: an index past the tables, a
//! cell of another kind than the export reads. Each returns its empty
//! answer for one, never panics (a panic is a trap that ends the wasm
//! instance, #3039).
//!
//! Natively, a `JsError` cannot be made (wasm-bindgen's import panics off
//! wasm32), so the exports that refuse with one (`parse_math_for`,
//! `set_evaluator`) are called here only where they succeed.

use cells_core::testing::test_utils::dast_json;
use cells_wasm::Core;

/// A document with one of each kind of thing the exports read: math,
/// numbers, text, an answer and its inputs, a choice input, a graph and
/// its points, functions, a section, a list, a counter.
const SOURCE: &str = r#"<section name="s"><title>One</title>
<p name="p">Text <math name="m">x^2 + 1</math> and <number name="n">3</number>
  <text name="t">hi</text> <boolean name="b">true</boolean></p>
<mathInput name="mi" prefill="x"><label>m</label></mathInput>
<numberInput name="ni" value="2"><label>n</label></numberInput>
<textInput name="ti" prefill="a"><label>t</label></textInput>
<choiceInput name="ci"><label>c</label><choice>a</choice><choice>b</choice></choiceInput>
<answer name="a"><award><when>$mi = x</when></award></answer>
<answer name="a2"><choiceInput name="ci2"><label>c2</label><choice credit="1">yes</choice><choice>no</choice></choiceInput></answer>
<graph name="g" description="g"><point name="P">(1,2)</point><line through="(0,0) (1,1)"/>
  <function name="f">x^2</function><curve><function>sin(x)</function></curve></graph>
<function name="h" variables="u v">u + v</function>
<ol><li>one</li><li>two</li></ol>
<figure name="fig"><caption>c</caption><p>x</p></figure>
<repeatForSequence name="r" length="$ni"><math>$v</math></repeatForSequence>
<triggerSet name="ts"><label>go</label><updateValue target="$n" newValue="$n+1" type="number"/></triggerSet>
<mathList name="ml">1 x 3</mathList>
</section>"#;

fn core() -> Core {
    Core::new(
        dast_json(SOURCE).into_bytes(),
        None,
        Some(false),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    )
    .unwrap_or_else(|_| panic!("loads"))
}

#[test]
fn words_reach_the_load_and_a_refused_one_is_reported() {
    let words = r#"{"section-name.problem": "Problema", "section-name.section": "Sec\ue000ción"}"#;
    let loaded = Core::new(
        dast_json(SOURCE).into_bytes(),
        None,
        Some(false),
        None,
        None,
        None,
        None,
        Some(words.into()),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    )
    .unwrap_or_else(|_| panic!("loads"));
    assert_eq!(loaded.refused_words_json(), r#"["section-name.section"]"#);
    assert_eq!(core().refused_words_json(), "[]");
}

/// Component indices to try: every one, one past the end, and the largest.
fn comps(core: &Core) -> Vec<u32> {
    let n = core.n_components() as u32;
    (0..n).chain([n, u32::MAX - 1, u32::MAX]).collect()
}

/// Cell indices to try: every one, one past the end, and the largest.
fn cells(core: &Core) -> Vec<u32> {
    let n = core.cells_len() as u32;
    (0..n).chain([n, u32::MAX - 1, u32::MAX]).collect()
}

const DISPLAY: &[f64] = &[3.0, f64::NAN, 1e-14, 1.0, 0.0, 1.0];

#[test]
fn every_export_takes_any_component_index() {
    let mut core = core();
    for idx in comps(&core) {
        let _ = core.splits_symbols(idx);
        let _ = core.answer_inputs(idx);
        let _ = core.input_answer(idx);
        for other in [0, idx, u32::MAX] {
            let _ = core.answer_input_credit(idx, other);
            let _ = core.answer_input_credit(other, idx);
        }
        let _ = core.answer_response_names(idx);
        let _ = core.answer_submitted(idx);
        let _ = core.answer_submitted_list(idx);
        let _ = core.answer_recorded_inputs(idx);
        let _ = core.component_tag(idx);
        let _ = core.written_tag(idx);
        let _ = core.attr_through(idx, "switchable");
        let _ = core.prop_cells(idx, "value");
        let _ = core.prop_cells(idx, "points");
        let _ = core.prop_cells(idx, "nope");
        let _ = core.component_text(idx);
        let _ = core.counter_number(idx);
        let _ = core.counter_reads(idx);
        let _ = core.revealed(idx);
        let _ = core.reveal_reads(idx);
        let _ = core.section_number(idx);
        let _ = core.is_list_item(idx);
        let _ = core.function_value(idx, 0.5);
        for k in [0, 1, 2, u32::MAX] {
            let _ = core.curve_function_value(idx, k, 0.5);
        }
        let _ = core.click_target(idx);
        let _ = core.function_symbolic(idx, vec!["y".into()]);
        let _ = core.function_symbolic(idx, vec!["y".into(), "z".into(), "w".into()]);
        let _ = core.function_symbolic(idx, Vec::new());
        let _ = core.function_numeric(idx, &[1.0]);
        let _ = core.function_numeric(idx, &[1.0, 2.0, 3.0]);
        let _ = core.function_numeric(idx, &[]);
        let _ = core.display_settings(idx);
        let _ = core.entry_list(idx);
        let _ = core.settings_from(idx);
        let _ = core.style_number(idx);
        let _ = core.selected_style(idx);
        let _ = core.list_item_targets(idx);
        let _ = core.link_target(idx);
        let _ = core.renders_inline_for_list_item(idx);
        let _ = core.list_item_inline_alignment(idx);
        let _ = core.first_child_list_item_alignment(idx);
        let _ = core.first_visible_child(idx);
        let _ = core.heading_colors(idx);
    }
}

#[test]
fn every_export_takes_any_cell_index() {
    let core = core();
    for cell in cells(&core) {
        let _ = core.cell_class(cell);
        let _ = core.cell_holds(cell);
        // A number, text or boolean cell read as math holds no expression
        // handle the engine has, or a handle of another expression.
        let _ = core.expr_text(cell);
        let _ = core.expr_ast(cell);
        let _ = core.expr_latex(cell);
        let _ = core.display_latex(cell, DISPLAY);
        let _ = core.display_latex(cell, &[]);
        let _ = core.display_text(cell, DISPLAY);
        let _ = core.display_ast(cell, DISPLAY);
        let _ = core.coords_latex(&[cell], DISPLAY);
        let _ = core.coords_latex(&[cell, cell, cell], DISPLAY);
    }
    let _ = core.coords_latex(&[], DISPLAY);
}

#[test]
fn every_action_takes_any_index() {
    let mut core = core();
    for idx in comps(&core) {
        let _ = core.submit(idx);
        let _ = core.trigger(idx);
        let _ = core.act_by_name(idx, "submitAnswer");
        let _ = core.act_by_name(idx, "nope");
        let _ = core.act_with(idx, "updateSelectedIndices", vec![1.0]);
        let _ = core.act_with(idx, "updateSelectedIndices", vec![f64::NAN, 1e300, -1.0]);
        let _ = core.next_wake_at();
        let _ = core.animation_due(f64::NAN);
        let _ = core.act_with(idx, "animateTo", vec![]);
        let _ = core.act_with(idx, "animateTo", vec![f64::NAN, f64::INFINITY]);
    }
    for cell in cells(&core) {
        for value in [0.0, 1.0, -1.0, f64::NAN, f64::INFINITY, 1e300, 1e9] {
            let _ = core.request(&[cell], &[value]);
            let _ = core.request_points(&[cell, cell], &[value, value]);
        }
    }
    // Lists of unequal lengths, and an odd number of point coordinates.
    let _ = core.request(&[0, 1, 2], &[1.0]);
    let _ = core.request(&[0], &[1.0, 2.0, 3.0]);
    let _ = core.request_points(&[0, 1, 2], &[1.0, 2.0]);
    let _ = core.request_points(&[u32::MAX], &[1.0, 2.0, 3.0]);
}

#[test]
fn the_exports_without_an_index_answer() {
    let mut core = core();
    let _ = core.variant_json();
    let _ = core.generated_variant_json();
    let _ = (core.all_possible_variants_json(), core.refused_words_json());
    let _ = Core::release_id();
    let _ = core.n_samples();
    let _ = core.save_state();
    let _ = core.parse_math("x + 1");
    let _ = core.parse_math("");
    let typed = core.typed_text("new text");
    let _ = (
        core.is_typed(typed),
        core.typed_string(typed),
        core.typed_bytes(),
    );
    let _ = (core.cells_ptr(), core.cells_len(), core.n_essential());
    let _ = (core.load_trace_json(), core.load_timings_json());
    let _ = (core.root(), core.n_components(), core.comp_type_ptr());
    let _ = (core.type_tags(), core.type_props(), core.type_echoes());
    let _ = (core.comp_name_ptr(), core.comp_parent_ptr());
    let _ = (core.comp_prop_base_ptr(), core.prop_cells_ptr());
    let _ = core.prop_cells_len();
    let _ = (core.comp_child_start_ptr(), core.comp_child_count_ptr());
    let _ = (core.child_list_ptr(), core.child_list_len());
    let _ = (core.comp_node_ptr(), core.comp_scope_ptr());
    let _ = core.comp_referent_ptr();
    let _ = (core.string_offsets_ptr(), core.n_strings());
    let _ = (core.string_bytes_ptr(), core.string_bytes_len());
    let _ = core.resolve_path("nope.x[99999999999]");
    let _ = core.resolve_path("r[4294967295]");
    let _ = core.resolve_path("");
    for origin in [0, u32::MAX, core.n_components() as u32] {
        let _ = core.resolve_path_from("m", origin);
        let _ = core.resolve_path_from("r[2]", origin);
        let _ = core.resolve_path_from("", origin);
    }
    let _ = (core.interactive_cells(), core.output_cells());
    let _ = (core.last_rebuilt(), core.last_rebuild_error());
    let _ = core.last_failure_json();
    let _ = core.last_refusals_json();
    for v in [0.0, f64::NAN, f64::INFINITY, -1e300, 1e-300] {
        let _ = core.number_display_latex(v, DISPLAY);
        let _ = core.number_display_text(v, DISPLAY);
        let _ = core.number_display_value(v, DISPLAY);
        let _ = core.number_display_latex(v, &[f64::NAN; 6]);
        let _ = core.number_display_text(v, &[1e300, -1e300]);
    }
    let _ = (core.diagnostics_json(), core.error_boxes_json());
    let mi = core.resolve_path("mi");
    let _ = core.parse_math_for(mi, "y");
    let _ = core.set_evaluator("full");
}

// A change past the size budget is refused (#3042): one refusal at the
// input in `last_refusals_json`, for that call alone, and none after one
// that rebuilds. No diagnostic is kept (step D).
#[test]
fn a_rebuild_too_large_is_refused_at_the_input() {
    let src = r#"<numberInput name="n" value="2"><label>n</label></numberInput>
<repeatForSequence name="a" length="$n" maxNumber="1e9">
  <repeatForSequence name="b" length="$n" maxNumber="1e9"><number>1</number></repeatForSequence>
</repeatForSequence>"#;
    let mut core = Core::new(
        dast_json(src).into_bytes(),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    )
    .unwrap_or_else(|_| panic!("loads"));
    let n = core.resolve_path("n");
    let cell = core.prop_cells(n, "value")[0];
    assert_eq!(core.last_refusals_json(), "[]");
    core.request(&[cell], &[3000.0]);
    let json = core.last_refusals_json();
    let all: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(all.as_array().map(Vec::len), Some(1), "{json}");
    let d = &all[0];
    assert_eq!(d["reason"], "tooLarge", "{json}");
    assert_eq!(d["code"], "cells-too-large");
    assert!(
        d["message"]
            .as_str()
            .unwrap()
            .starts_with("A change was refused")
    );
    assert!(d["node"].is_number(), "located: {json}");
    assert!(core.last_rebuild_error().is_some());
    // At the input whose change was refused; no failure of the core.
    assert_eq!(d["component"], n, "{json}");
    assert_eq!(core.last_failure_json(), None);
    core.request(&[cell], &[3.0]);
    assert!(core.last_rebuilt());
    assert_eq!(core.last_refusals_json(), "[]");
}

/// An analysis takes any node, inside the source or past it.
#[test]
fn an_analysis_takes_any_node() {
    let a = cells_wasm::Analysis::new(dast_json(SOURCE).as_bytes())
        .unwrap_or_else(|_| panic!("analyzes"));
    let paths = [
        r#"[]"#,
        r#"[{"name":"s","index":[]},{"name":"g","index":["2"]},{"name":"P","index":[]}]"#,
        r#"[{"name":"r","index":["0"]}]"#,
        r#"[{"name":"","index":["1","x"]}]"#,
    ];
    let n = a.dast_len();
    for node in (0..n).chain([n, u32::MAX - 1, u32::MAX]) {
        a.names_under(node);
        for path in paths {
            for skip in [false, true] {
                assert!(a.resolve_path_json(path, node, skip).is_ok());
            }
        }
    }
}

/// A typed text read as a number as math reads it (CORE-REQUESTS row 173):
/// what `Number(text)` drops, a fraction or a constant, is a number; text
/// that is no real number is NaN.
#[test]
fn a_typed_text_is_read_as_a_number_as_math_reads_it() {
    let mut core = core();
    assert_eq!(core.number_of_text("3/4"), 0.75);
    assert_eq!(core.number_of_text(" 2 "), 2.0);
    assert_eq!(core.number_of_text("-1.5"), -1.5);
    assert_eq!(core.number_of_text("pi"), std::f64::consts::PI);
    assert_eq!(core.number_of_text("2*3+1"), 7.0);
    for text in ["", "x", "(1,2)"] {
        assert!(core.number_of_text(text).is_nan(), "{text}");
    }
}
