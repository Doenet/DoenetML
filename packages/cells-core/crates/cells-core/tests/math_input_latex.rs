//! LaTeX typed into a `<mathInput>` (#3359): MathQuill writes LaTeX, and
//! the core parses it with the input's options as the current core does
//! (`splitSymbols`, `functionSymbols`, `removeStrings`, `unionFromU`,
//! `parseScientificNotation`, `list`).
//!
//! Why it earns CI time: the prototype's math inputs send only LaTeX, so a
//! student's answer is what this reads; it runs in well under a second.

use cells_core::Document;
use cells_core::testing::test_utils::load;

/// `latex` typed into `name` and entered: the input's value as text.
fn entered(doc: &mut Document, name: &str, latex: &str) -> Result<String, String> {
    let c = doc.resolve_path(name).unwrap();
    let h = doc.parse_math_latex_for(c, latex)?;
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
    Ok(doc.rendered_text(doc.resolve_path("shown").unwrap()))
}

/// `text` typed into `name` as text and entered: the input's value as
/// shown, the reading the LaTeX is held to.
fn entered_text(doc: &mut Document, name: &str, text: &str) -> String {
    let c = doc.resolve_path(name).unwrap();
    let h = doc.parse_math_for(c, text).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
    doc.rendered_text(doc.resolve_path("shown").unwrap())
}

/// Each LaTeX reads as the text a student would type for it.
#[test]
fn what_mathquill_writes_is_read() {
    let mut doc = load(r#"<mathInput name="mi"/><p name="shown">$mi</p>"#).unwrap();
    for (latex, text) in [
        (r"\frac{1}{2}", "1/2"),
        ("x^{2}", "x^2"),
        (r"\sin\left(x\right)", "sin(x)"),
        (r"\alpha", "alpha"),
        ("xy", "xy"),
        ("x2", "x2"),
        ("\u{03C0}r^{2}", "pi r^2"),
        (r"2\cdot3", "2*3"),
        (r"\sqrt{x}", "sqrt(x)"),
    ] {
        let from_text = entered_text(&mut doc, "mi", text);
        assert_eq!(
            entered(&mut doc, "mi", latex).unwrap(),
            from_text,
            "{latex}"
        );
    }
}

#[test]
fn the_inputs_options_are_honored() {
    let mut doc = load(
        r#"<mathInput name="mi" splitSymbols="false" functionSymbols="h" removeStrings="$"/>
           <p name="shown">$mi</p>"#,
    )
    .unwrap();
    for (latex, text) in [("xy", "xy"), (r"\$5", "5")] {
        let from_text = entered_text(&mut doc, "mi", text);
        assert_eq!(
            entered(&mut doc, "mi", latex).unwrap(),
            from_text,
            "{latex}"
        );
    }
    // `h` is a function here, and `f` is not: what each applies to is its
    // argument, or a product.
    assert_eq!(entered(&mut doc, "mi", "h(x)").unwrap(), "h(x)");
    assert_eq!(entered(&mut doc, "mi", "f(x)").unwrap(), "f x");
}

#[test]
fn a_list_is_refused_where_the_input_holds_one_value() {
    let mut doc = load(r#"<mathInput name="mi"/><p name="shown">$mi</p>"#).unwrap();
    assert!(entered(&mut doc, "mi", "1,2").is_err());
    let mut doc = load(r#"<mathInput name="mi" list/><p name="shown">$mi</p>"#).unwrap();
    assert_eq!(entered(&mut doc, "mi", "1,2").unwrap(), "1, 2");
}

#[test]
fn empty_latex_is_the_blank() {
    let mut doc = load(r#"<mathInput name="mi" prefill="x"/><p name="shown">$mi</p>"#).unwrap();
    assert_eq!(entered(&mut doc, "mi", "").unwrap(), "＿");
}

/// CORE-REQUESTS row 132: `$mi.rawRendererValue` is the LaTeX the box
/// holds: empty at first, what was typed while it is typed and once
/// entered (LaTeX that doesn't parse too), after a reload too; the value's
/// own LaTeX once something else changes it, or for one never typed into.
#[test]
fn a_reference_to_raw_renderer_value_is_the_latex_the_box_holds() {
    let src = r#"<mathInput name="mi"/><mathInput name="mj" prefill="x^2"/><updateValue name="uv" target="$mi" newValue="y"/><p name="shown">$mi.rawRendererValue|$mj.rawRendererValue</p>"#;
    let mut doc = load(src).unwrap();
    let shown = |doc: &Document| doc.rendered_text(doc.resolve_path("shown").unwrap());
    assert_eq!(shown(&doc), "|x^{2}");
    let mi = doc.resolve_path("mi").unwrap();
    let typed = |doc: &mut Document, latex: &str, enter: bool| {
        let h = doc.parse_math_latex_for(mi, latex).unwrap_or(f64::NAN);
        let id = doc.typed_text(latex);
        doc.act(mi, "updateImmediateValue", &[h, id]);
        if enter {
            doc.act(mi, "updateValue", &[]);
        }
    };
    typed(&mut doc, "a^{bc+}", false);
    assert_eq!(shown(&doc), "a^{bc+}|x^{2}");
    typed(&mut doc, "a@", true);
    assert_eq!(shown(&doc), "a@|x^{2}");
    typed(&mut doc, r"\frac{x}{2}", true);
    assert_eq!(shown(&doc), r"\frac{x}{2}|x^{2}");
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(shown(&fresh), r"\frac{x}{2}|x^{2}");
    let uv = fresh.resolve_path("uv").unwrap();
    fresh.act(uv, "updateValue", &[]);
    assert_eq!(shown(&fresh), "y|x^{2}");
}

/// A `prefillLatex` is read at load as an entry is: `y_{_{3}}` is `y₃`, as
/// the current core reads it (CORE-REQUESTS row 137).
#[test]
fn a_prefill_latex_is_normalized_as_an_entry_is() {
    let doc =
        load(r#"<mathInput name="i" prefillLatex="y_{_{3}}"/><math name="m">$i</math>"#).unwrap();
    let m = doc.resolve_path("m").unwrap();
    assert_eq!(doc.rendered_text(m), "y₃");
}

/// A `$` written as text in a prefill or a math's text (`&#36;x`) is the
/// `$` symbol, as the current core reads it (CORE-REQUESTS row 150).
#[test]
fn a_dollar_written_as_text_is_a_symbol() {
    for src in [
        r#"<math name="m">&#36;x</math>"#,
        r#"<mathInput name="i" prefill="&#36;x"/><math name="m">$i</math>"#,
        r#"<text name="t">&#36;x</text><math name="m">$t</math>"#,
    ] {
        let doc = load(src).unwrap();
        let m = doc.resolve_path("m").unwrap();
        assert_eq!(doc.rendered_text(m), "$ x", "{src}");
    }
}

/// With `removeStrings`, a literal prefill whose LaTeX holds a string it
/// takes out starts as that LaTeX read as an entry, which its box and its
/// `rawRendererValue` show as written; one holding none keeps its math
/// (mathInput.remove-strings, #2996).
#[test]
fn a_prefill_with_a_removed_string_starts_as_its_latex_read_as_an_entry() {
    let doc = cells_core::testing::test_utils::load(
        r#"<mathInput name="mi" prefill="$10" removeStrings="$"/><mathInput name="mj" prefill="10%" removeStrings="%"/><mathInput name="mk" prefill="x" removeStrings="$"/><p name="p">$mi|$mj|$mk|$mi.rawRendererValue|$mj.rawRendererValue|$mk.rawRendererValue</p>"#,
    )
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    assert_eq!(doc.rendered_text(p), r"10|10|x|\$ 10|10 \%|x");
}

/// A blank in a math input is empty in its `latex`, as in its box; its text
/// writes it.
#[test]
fn a_blank_is_empty_in_an_inputs_latex() {
    let doc = load(
        r#"<mathInput name="a" prefill="()/x"/><mathInput name="b"/><p name="p">$a.latex|$a.text|$b.latex|$a</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        r"\frac{}{x}|＿/x||＿/x"
    );
}
