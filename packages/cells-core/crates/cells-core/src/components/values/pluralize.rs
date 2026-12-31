//! `<pluralize>`: a word in its singular or its plural, as the current
//! core's `Pluralize.js` (English only), its definition and its planner.
//!
//! The current core runs an English part-of-speech model over the text to
//! find its nouns and the numbers before them. Here they are found by rule
//! ([`plural`](crate::program::plural)), as the document runs, so a
//! reference may stand for the number or for the text. Text whose noun the
//! rule can't tell is refused.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::program::SymKind;
use crate::program::plural::pluralized;

component! {
    /// `<pluralize>`: `value` is the string id of its text with its noun
    /// singular or plural; `basedOnNumber` the number that decides, NaN
    /// when the author gave none.
    tags: ["pluralize"],
    flags: [copyable],
    value: Text,
    props {
        value: by_planner { text, rendered },
        basedOnNumber: by_planner,
        // Its text read as math, and that math's number, as a `<text>`'s
        // (#2866); made only where read (ADR 0127).
        math: by_planner { derived, expr_of: math },
        number: by_planner { derived },
        // Attributes read back as the current core shows them (ADR 0124).
        isLatex: echo("false"),
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        pluralForm: echo(""),
        ..anchor
    }
    alternate_names {
        // `$t.text` is its value, as a `<text>`'s.
        text: value,
    }
    attributes {
        pluralForm: Text,
        basedOnNumber: Scalar,
        // Whether its text is LaTeX, as its `math` reads it, as a
        // `<text>`'s.
        isLatex: Bool(false),
    }
    children: Value,
    planner: Plan(plan),
}

/// Plans the text as a `<text>` of its content has, and its nouns made plural
/// from it. Which word is the noun must be told by what is written, a
/// reference read as a number; a reference alone is read as it runs.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    let given = attrs.basedOnNumber.is_some();
    if attrs.children.element.is_some() {
        return Err(Error::Unsupported("an element in a <pluralize>".into()));
    }
    // In a document in another language than English, only `pluralForm`
    // makes a plural: with none, its text is unchanged, with a warning
    // (pluralize.english-only, #4935).
    let locale = ctx.host_word("locale");
    let english = locale.as_deref().is_none_or(|l| {
        l.trim()
            .split(['-', '_'])
            .next()
            .is_some_and(|lang| lang.eq_ignore_ascii_case("en"))
    });
    let unchanged = !english && attrs.pluralForm.is_none();
    if unchanged {
        let locale = locale.unwrap_or_default();
        ctx.warn_with(
            "doenet-w0111",
            &format!(
                "`<pluralize>` can only pluralize English, so its text is left unchanged in a document written in {locale}. Write the plural form directly, or set it with the `pluralForm` attribute."
            ),
            &[("locale", locale.clone())],
        );
    }
    if !unchanged && !matches!(attrs.children.value, ChildValue::Reference(_)) {
        let text = ctx.text_with_references_as(&attrs.children, "2");
        if pluralized(&text, None, given.then_some(2.0)).is_none() {
            return Err(Error::Unsupported(format!(
                "<pluralize> of `{}`: which word is the noun can't be told",
                text.trim()
            )));
        }
    }
    let mut wiring = ElemWiring::of(ComponentType::Pluralize);
    let given_text = Some(GivenId::Children(0));
    let text = super::text::text_of_children(ctx, &mut wiring, &attrs.children, given_text)?;
    let text = wiring.hidden_wire(text);
    let form = match &attrs.pluralForm {
        Some(form) => ctx.intern(form).to_value(),
        None => NO_VALUE,
    };
    let (number, decides) = match attrs.basedOnNumber {
        Some(source) => (
            Wire::scalar(source, GivenId::Attr(attr::basedOnNumber, 0)),
            Arg::Own(at.basedOnNumber),
        ),
        None => (Wire::absent(), Arg::Const(NO_VALUE)),
    };
    let form = wiring.hidden(Source::constant(form));
    let value = match unchanged {
        true => Source::own(text),
        false => Source::op(
            OpSpec::Sym(SymKind::Pluralized { given }),
            vec![Arg::Own(text), Arg::Own(form), decides],
        ),
    };
    let (math, math_number) = super::text::math_of_text(ctx, &mut wiring, at.value, attrs.isLatex);
    wiring.set_planned(Planned {
        value: value.into(),
        basedOnNumber: number,
        math,
        number: math_number,
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "pluralize.spec.rs"]
mod spec;

#[cfg(all(test, feature = "testing"))]
mod shows {
    use crate::Request;
    use crate::testing::test_utils::load;

    /// The text each `<p>` of `source` shows, in order.
    fn texts(source: &str, names: &[&str]) -> Vec<String> {
        let doc = load(source).unwrap();
        names
            .iter()
            .map(|n| doc.rendered_text(doc.resolve_path(n).unwrap()))
            .collect()
    }

    #[test]
    fn a_number_before_the_noun_decides() {
        assert_eq!(
            texts(
                r#"<p name="p1"><pluralize>one dog</pluralize></p>
                   <p name="p2"><pluralize>two dog</pluralize></p>
                   <p name="p3"><pluralize>zero dog</pluralize></p>
                   <p name="p4"><pluralize>1 mouse</pluralize></p>
                   <p name="p5"><pluralize>2 mouse</pluralize></p>
                   <p name="p6"><pluralize>one thousand bus</pluralize></p>
                   <p name="p7"><pluralize>0.5 bus</pluralize></p>"#,
                &["p1", "p2", "p3", "p4", "p5", "p6", "p7"]
            ),
            [
                "one dog",
                "two dogs",
                "zero dogs",
                "1 mouse",
                "2 mice",
                "one thousand buses",
                "0.5 buses"
            ]
        );
    }

    #[test]
    fn one_word_is_plural() {
        assert_eq!(
            texts(
                r#"<p name="p1"><pluralize>dog</pluralize></p>
                   <p name="p2"><pluralize>goose</pluralize></p>
                   <p name="p3"><pluralize>pony</pluralize></p>"#,
                &["p1", "p2", "p3"]
            ),
            ["dogs", "geese", "ponies"]
        );
    }

    #[test]
    fn a_plural_form_replaces_the_noun() {
        assert_eq!(
            texts(
                r#"<p name="p1"><pluralize pluralForm="cheetahs">one dog</pluralize></p>
                   <p name="p2"><pluralize pluralForm="cheetahs">two dog</pluralize></p>
                   <p name="p3"><pluralize pluralForm="cheetahs">mouse</pluralize></p>"#,
                &["p1", "p2", "p3"]
            ),
            ["one dog", "two cheetahs", "cheetahs"]
        );
    }

    #[test]
    fn based_on_number_decides_over_the_text() {
        assert_eq!(
            texts(
                r#"<p name="p1"><pluralize basedOnNumber="3">one dog</pluralize></p>
                   <p name="p2"><pluralize basedOnNumber="1">two dog</pluralize></p>
                   <p name="p3"><pluralize basedOnNumber="1.6">mouse</pluralize></p>
                   <p name="p4"><pluralize basedOnNumber="1">mouse</pluralize></p>
                   <p name="p5"><pluralize basedOnNumber="-1">pony</pluralize></p>"#,
                &["p1", "p2", "p3", "p4", "p5"]
            ),
            ["one dogs", "two dog", "mice", "mouse", "ponies"]
        );
    }

    #[test]
    fn based_on_number_follows_what_it_refers_to() {
        let mut doc = load(
            r#"<numberInput name="k" value="1"><label>k</label></numberInput>
               <p name="p">I have <pluralize basedOnNumber="$k">goose</pluralize></p>"#,
        )
        .unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "I have goose");
        let k = crate::testing::spec::cells(&doc, "k.value").unwrap()[0];
        doc.request(&[Request {
            cell: k,
            value: 3.0,
        }]);
        assert_eq!(doc.rendered_text(p), "I have geese");
    }
}
