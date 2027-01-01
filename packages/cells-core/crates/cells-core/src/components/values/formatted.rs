//! Numbers shown a particular way: `<integer>`, a number rounded to the
//! nearest integer, and `<intComma>`, a number shown with its digits in
//! groups of three (`25,236,501.35`), as the current core's `Integer.js`
//! and `IntComma.js`.
//!
//! The current core's `<intComma>` is a text: it groups the decimal number
//! its text begins with and keeps the rest as written, so `1000.50` shows
//! `1,000.50` and `not a number` itself. Here it is the same: its
//! children's text, as a `<text>`'s, grouped (`SymKind::GroupedText`) as
//! the document's language groups digits, which the host shows by samples
//! among its words (`number-samples`, #3005), else as English does.

use crate::components::ComponentDef;

/// The definition of `<integer>`.
mod integer {
    use crate::components::define::*;

    component! {
        /// `<integer>`: its children, a value as a `<number>`'s, rounded
        /// half toward positive infinity, as `Math.round`. A request
        /// writes the asked value so rounded to them.
        tags: ["integer"],
        flags: [copyable],
        value: Number,
        props {
            valuePreRound: children,
            value: computed(OpSpec::Round, [valuePreRound]) { rendered },
            // Attributes read back as the current core shows them (ADR 0124).
            renderAsMath: echo("false"),
            positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
            // How its numbers show (ADR 0058), as the current core's (#2866).
            displayDigits: display,
            displayDecimals: display,
            displaySmallAsZero: display,
            padZeros: display,
            avoidScientificNotation: display,
            ..anchor
        }
        // Drawn as math rather than text: the renderer's, as a
        // `<number>`'s (#2866).
        presentation { renderAsMath }
        attributes {
            // A boolean in its children is 1 or 0 (VALUES-1.4), as in a
            // `<number>`'s.
            convertBoolean: On,
            // Its value when it would be `＿` (VALUES-2.5).
            valueOnBlank: Scalar,
            // Its value before rounding when it isn't a number, `＿` too,
            // as a `<number>`'s (#2987, #2866).
            valueOnNaN: Scalar,
            // Its first value, read once when it is made and then its own
            // (COPIES-1.7, #3244): parsed as its content would be.
            initialValue: Written,
        }
        children: Value,
        planner: Props,
    }
}

/// The definition of `<intComma>`.
mod int_comma {
    use crate::compile::api::*;
    use crate::components::ComponentType;
    use crate::components::define::*;
    use crate::error::Result;
    use crate::program::SymKind;
    use crate::program::text_ops::ENGLISH_NUMBERS;

    component! {
        /// `<intComma>`: its children's text, as a `<text>`'s, with the
        /// decimal number it begins with grouped as the document's language
        /// does and the rest as written (`SymKind::GroupedText`).
        tags: ["intComma"],
        flags: [copyable, groups_a_number],
        value: Text,
        props {
            value: by_planner { text, rendered },
            // Its text before it is grouped read as math, and that math's
            // number (intComma.value); made only where read (ADR 0127).
            math: by_planner { derived, expr_of: math },
            number: by_planner { derived },
            // Attributes read back as the current core shows them (ADR 0124).
            isLatex: echo("false"),
            positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
            ..anchor
        }
        alternate_names {
            // `$t.text` is its value, as a `<text>`'s.
            text: value,
        }
        attributes {
            // Whether its text is LaTeX, as its `math` reads it, as a
            // `<text>`'s.
            isLatex: Bool(false),
        }
        children: Value,
        planner: Plan(plan),
    }

    /// Its children's text, as a `<text>`'s, grouped.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let attrs = Attrs::of(ctx.record());
        let mut wiring = ElemWiring::of(ComponentType::IntComma);
        let text = crate::components::values::text::text_of_children(
            ctx,
            &mut wiring,
            &attrs.children,
            None,
        )?;
        let text = wiring.hidden_wire(text);
        // How the document's language writes a number, which the host says.
        let samples = ctx.host_word("number-samples");
        let samples = ctx.intern(samples.as_deref().unwrap_or(ENGLISH_NUMBERS));
        let samples = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(samples))));
        let value = Wire::computed(OpSpec::Sym(SymKind::GroupedText), vec![text, samples]);
        let (math, number) = crate::components::values::text::math_of_text(
            ctx,
            &mut wiring,
            text,
            attrs.isLatex,
        );
        wiring.set_planned(Planned {
            value,
            math,
            number,
        });
        Ok(wiring)
    }
}

/// `<integer>`.
pub(crate) const INTEGER: ComponentDef = integer::DEFINITION;
/// `<intComma>`.
pub(crate) const INT_COMMA: ComponentDef = int_comma::DEFINITION;

#[cfg(all(test, feature = "testing"))]
#[path = "formatted.spec.rs"]
mod spec;

#[cfg(all(test, feature = "testing"))]
mod tests {
    use crate::testing::test_utils::load;

    /// The text the component named `name` shows.
    fn text(source: &str, name: &str) -> String {
        let doc = load(source).unwrap();
        doc.rendered_text(doc.resolve_path(name).unwrap())
    }

    #[test]
    fn an_integer_shows_without_a_decimal_point() {
        assert_eq!(text(r#"<p name="p"><integer>2.6</integer></p>"#, "p"), "3");
    }

    #[test]
    fn an_int_comma_groups_its_integer_digits_by_three() {
        assert_eq!(
            text(r#"<p name="p"><intComma>25236501.35</intComma></p>"#, "p"),
            "25,236,501.35"
        );
        assert_eq!(
            text(r#"<p name="p"><intComma>999</intComma></p>"#, "p"),
            "999"
        );
        assert_eq!(
            text(r#"<p name="p"><intComma>-1234567</intComma></p>"#, "p"),
            "-1,234,567"
        );
        assert_eq!(
            text(
                r#"<number name="n">1000000</number><p name="p"><intComma>$n</intComma></p>"#,
                "p"
            ),
            "1,000,000"
        );
    }
}
