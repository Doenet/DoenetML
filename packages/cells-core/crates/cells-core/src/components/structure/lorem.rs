//! `<lorem>`: placeholder text, its definition, its planner and its item
//! (ADR 0119).

use crate::compile::api::*;
use crate::components::define::*;
use crate::components::{ComponentDef, TextKind, prop};
use crate::error::{Error, Result};
use crate::program::SymKind;
use crate::program::lorem::Unit;

component! {
    /// `<lorem generateParagraphs="3"/>`, `generateSentences`,
    /// `generateWords`: placeholder text, one `<text>` per paragraph,
    /// sentence or word, a repeat whose count is the one given (the first
    /// of paragraphs, sentences and words given), none unless it is a
    /// whole number from 1. Its count follows a value, so a change of it
    /// is a rebuild (ADR 0004). Each item's text is drawn from the
    /// element's draw and the item's place (`SymKind::Lorem`), so it is
    /// the same whenever the variant and the parameters are: a rebuild
    /// for another count keeps the items it had. `unit` says what an item
    /// is: 0 a word, 1 a sentence, 2 a paragraph, NaN none given; a
    /// renderer draws a paragraph as a `<p>`. Its items are wired from its
    /// table alone, so an `extend` of it, or a clone in a copied container,
    /// has the same text; a bare `$l` is refused, as a copy of any repeat
    /// is (a copy aliases a table and makes no items), and `$l[2]` is the
    /// second item.
    tags: ["lorem"],
    flags: [derived_items],
    structure: Repeat { count: count },
    item: Text(item),
    props {
        minSentencesPerParagraph: by_planner,
        maxSentencesPerParagraph: by_planner,
        minWordsPerSentence: by_planner,
        maxWordsPerSentence: by_planner,
        generateParagraphs: by_planner,
        generateSentences: by_planner,
        generateWords: by_planner,
        unit: by_planner { rendered },
        // The element's draw (ADR 0037), which every item's text is drawn
        // from.
        seed: by_planner,
        count: by_planner,
        // Its items' texts separated by a space, as it shows in text:
        // what a `<choice>` of it is (CORE-REQUESTS row 79).
        text: aggregate(Texts, Iterations),
    }
    attributes {
        minSentencesPerParagraph: Scalar,
        maxSentencesPerParagraph: Scalar,
        minWordsPerSentence: Scalar,
        maxWordsPerSentence: Scalar,
        generateParagraphs: Scalar,
        generateSentences: Scalar,
        generateWords: Scalar,
    }
    children: None,
    planner: Plan(plan),
}

/// `<lorem>`: shown in text as its items separated by spaces, as the
/// current core's replacements are (a space between two sentences or two
/// words).
pub(crate) const LOREM: ComponentDef = DEFINITION.text(TextKind::Separated(" "));

/// Its count from the first of `generateParagraphs`, `generateSentences`
/// and `generateWords` given, and its draw.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    // Text written for a count that is no number is an error at the
    // attribute, and nothing is written (lorem.count, ATTRIBUTES-1.1,
    // #5549).
    for name in ["generateParagraphs", "generateSentences", "generateWords"] {
        if let Some(text) = ctx.written_attr_text(name)
            && crate::compile::ir::expr::number_as_math(text.trim()).is_none()
            // An expression (`2+1`) is read as the number it comes to.
            && !text.chars().any(|c| c.is_ascii_digit())
        {
            return Err(Error::AtAttr {
                attr: name.into(),
                error: Box::new(Error::BadValue {
                    attr: name.into(),
                    text,
                }),
            });
        }
    }
    // Told no count, it writes nothing: an attribute it can't work
    // without, an error at it, boxing it (DIAGNOSTICS-2.1, #5557).
    let counts = ["generateParagraphs", "generateSentences", "generateWords"];
    if !ctx.extends() && counts.iter().all(|&n| ctx.written_attr_nodes(n).is_none()) {
        return Err(Error::MissingAttribute {
            tag: "lorem".into(),
            attr: "generateParagraphs, generateSentences or generateWords".into(),
            why: "told how many of none, it writes nothing".into(),
        });
    }
    let at = Props::PORTS;
    let mut wiring = ElemWiring::of(ctx.component_type());
    // The text depends on the parameters the table gives, and on nothing
    // the attributes below give but the count, which no item reads: a
    // copy (an `extend`) shares the draw (ADR 0059).
    let draw = wiring.draw(DrawOn {
        attrs: &[],
        children: false,
        resample: None,
    });
    // A reference is read as a number, as a `<number>`'s content is: a
    // text the number it writes (`SymKind::TextAsNumber`, a section's
    // `sectionNumber`), a math the number its expression evaluates to (a
    // `<mathInput>`'s value).
    let mut number = |source: Option<Source>| match source {
        Some(s @ Source::Flow(Flow::Alias(Arg::Ref(p, _)))) => match ctx.ref_kind(p) {
            Some(ValueKind::Text) => {
                let held = wiring.hidden(s);
                Some(Source::computed(
                    OpSpec::Sym(SymKind::TextAsNumber {
                        nan: false,
                        latex: false,
                    }),
                    vec![held],
                ))
            }
            None | Some(ValueKind::Math) => {
                let held = wiring.hidden(s);
                Some(Source::value_of(held, held))
            }
            Some(_) => Some(s),
        },
        other => other,
    };
    let attrs = Attrs {
        generateParagraphs: number(attrs.generateParagraphs),
        generateSentences: number(attrs.generateSentences),
        generateWords: number(attrs.generateWords),
        minSentencesPerParagraph: number(attrs.minSentencesPerParagraph),
        maxSentencesPerParagraph: number(attrs.maxSentencesPerParagraph),
        minWordsPerSentence: number(attrs.minWordsPerSentence),
        maxWordsPerSentence: number(attrs.maxWordsPerSentence),
        ..attrs
    };
    let given = |name: Attr, source: &Option<Source>| {
        Wire::attr(name, source.clone()).unwrap_or_else(Wire::absent)
    };
    // A bound the author gives, else the current core's default.
    let bound = |name: Attr, source: &Option<Source>, default: f64| {
        Wire::attr(name, source.clone()).unwrap_or_else(|| Wire::constant(default))
    };
    let chosen = [
        (
            Unit::Paragraph,
            attrs.generateParagraphs.is_some(),
            at.generateParagraphs,
        ),
        (
            Unit::Sentence,
            attrs.generateSentences.is_some(),
            at.generateSentences,
        ),
        (Unit::Word, attrs.generateWords.is_some(), at.generateWords),
    ]
    .into_iter()
    .find(|&(_, given, _)| given);
    let (unit, count) = match chosen {
        // As many as the number says when it is a whole number from 1,
        // else none, as the current core's `Number.isInteger(n) && n > 0`:
        // `n * isInteger(n)`, NaN (no number, or an infinite one times 0)
        // none, and held at least 0.
        Some((unit, _, port)) => {
            let whole = wiring.hidden(Source::computed(OpSpec::IsInteger, vec![port]));
            let times = wiring.hidden(Source::computed(OpSpec::Mul, vec![port, whole]));
            let number = wiring.hidden(Source::computed_k(OpSpec::NanTo, times, 0.0));
            (
                Wire::constant(unit.code()),
                Source::computed_k(OpSpec::Max, number, 0.0).into(),
            )
        }
        None => (Wire::absent(), Wire::constant(0.0)),
    };
    wiring.set_planned(Planned {
        generateParagraphs: given(attr::generateParagraphs, &attrs.generateParagraphs),
        generateSentences: given(attr::generateSentences, &attrs.generateSentences),
        generateWords: given(attr::generateWords, &attrs.generateWords),
        minSentencesPerParagraph: bound(
            attr::minSentencesPerParagraph,
            &attrs.minSentencesPerParagraph,
            4.0,
        ),
        maxSentencesPerParagraph: bound(
            attr::maxSentencesPerParagraph,
            &attrs.maxSentencesPerParagraph,
            8.0,
        ),
        minWordsPerSentence: bound(attr::minWordsPerSentence, &attrs.minWordsPerSentence, 4.0),
        maxWordsPerSentence: bound(attr::maxWordsPerSentence, &attrs.maxWordsPerSentence, 8.0),
        unit,
        seed: Wire::own(draw),
        count,
    });
    Ok(wiring)
}

/// Item `k`: a `<text>` holding the `k`-th paragraph, sentence or word,
/// drawn from the element's draw.
fn item(ctx: &mut ItemCtx<'_>) -> prop::text::Planned {
    let at = Props::PORTS;
    let mut args = vec![ctx.owner(at.seed), ctx.index(), ctx.owner(at.unit)];
    for port in [
        at.minSentencesPerParagraph,
        at.maxSentencesPerParagraph,
        at.minWordsPerSentence,
        at.maxWordsPerSentence,
    ] {
        args.push(ctx.owner(port));
    }
    let value = ctx.computed(OpSpec::Sym(SymKind::Lorem), args);
    crate::components::values::text::planned(Wire::own(value), false)
}

#[cfg(all(test, feature = "testing"))]
#[path = "lorem.spec.rs"]
mod spec;
