//! A style's text props (ADR 0126, decision 2): `textColor`,
//! `backgroundColor`, `textStyleDescription` and the `styleDescription`
//! family, the words of the style a component's `styleNumber` names, as
//! the current core composes them (`@doenet/utils`' `styleDescriptions`).
//!
//! The words of every style a scope's table can give are made when a
//! reference to one is built ([`StyleTexts::of`]); which of them a
//! component shows is picked as the document runs, by its `styleNumber`
//! cell (`SymKind::StyleText`), so a `styleNumber` that changes changes
//! them. They are in the light theme, and in English, as the core holds no
//! translated text; in another language the host renders each one picked,
//! from the words it is made of ([`crate::words`], #2983).

use super::{Key, Style};
use crate::components::ComponentType;

/// Which of a style's text props.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum StyleProp {
    TextColor,
    BackgroundColor,
    TextStyleDescription,
    StyleDescription,
    StyleDescriptionWithNoun,
    BorderStyleDescription,
    FillStyleDescription,
}

/// How a type's description is composed (`StyleDescriptionKind`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A line, curve or vector: width, dash and color.
    Stroke,
    /// A point: its color, named by its marker shape.
    Marker,
    /// A circle or a polygon, which may be filled and has a border.
    ClosedShape,
    /// An area, by its fill color.
    Region,
}

/// Stands for a regular polygon's side count in a description, which the
/// running document fills in.
pub(crate) const SIDES: char = crate::words::NUMBER;

/// The noun of a regular polygon, which names its side count.
pub(crate) const REGULAR_POLYGON: &str = "regular polygon";

use crate::components::derived::style_kind as kind_of;

/// The words of `prop` for each style a scope can give, as one
/// `SymKind::StyleText` picks among them: the page's text (style 0),
/// then the table's styles 1 to `max`, then the default style, which a
/// number the table does not reach gives. With `filled`, two per style,
/// unfilled then filled.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct StyleTexts {
    /// What they are made from, to make them again from a reader's
    /// styles: the scope's node, the attributes written over the style,
    /// the prop and the type.
    scope: crate::dast::NodeId,
    over: Style,
    prop: StyleProp,
    ty: ComponentType,
    max: u32,
    /// The size of the scope's palette, which numbers past `max` cycle
    /// through; 0 with none selected.
    cycle: u32,
    filled: bool,
    texts: Vec<String>,
    /// What each of `texts` describes, for the host to render in the
    /// document's language ([`request`]); None in English.
    requests: Option<Vec<String>>,
    /// Which of the host's words they are rendered in.
    language: u16,
    /// Whether it is one text, no style's ([`StyleTexts::fixed`]).
    fixed: bool,
}

impl StyleTexts {
    /// The words of `prop` of a component of type `ty` in the scope at
    /// node `at` of `tables`, with the style attributes `over` it writes
    /// over its style; `localized` when the host renders them, in which
    /// of its languages ([`crate::Words::at`]).
    pub(crate) fn of(
        tables: &super::StyleTables,
        at: crate::dast::NodeId,
        over: Style,
        prop: StyleProp,
        ty: ComponentType,
        localized: Option<u16>,
    ) -> Self {
        let fallback;
        let scope = match tables.scope(at) {
            Some(s) => s,
            None => {
                fallback = super::StyleTables::fallback();
                &fallback
            }
        };
        let (max, cycle) = (scope.max(), scope.cycle());
        let (kind, noun) = kind_of(ty).unwrap_or((Kind::Stroke, ""));
        let (filled, _) = reads(ty, prop);
        let mut texts = Vec::new();
        let mut requests = localized.map(|_| Vec::new());
        let numbers = (0..=max).map(f64::from).chain([f64::NAN]);
        for n in numbers {
            let mut style = scope.style(n);
            style.assign(&over);
            for f in if filled {
                &[false, true][..]
            } else {
                &[false][..]
            } {
                texts.push(describe(&style, prop, kind, noun, *f));
                if let Some(requests) = &mut requests {
                    requests.push(request(&style, prop, kind, noun, *f));
                }
            }
        }
        StyleTexts {
            scope: at,
            over,
            prop,
            ty,
            max,
            cycle,
            filled,
            texts,
            requests,
            language: localized.unwrap_or(0),
            fixed: false,
        }
    }

    /// One text whatever the style: a component's `doenetML`.
    pub(crate) fn fixed(ty: ComponentType, text: String) -> Self {
        StyleTexts {
            scope: crate::dast::Dast::ROOT,
            over: Style::default(),
            prop: StyleProp::TextColor,
            ty,
            max: 0,
            cycle: 0,
            filled: false,
            texts: vec![text],
            requests: None,
            language: 0,
            fixed: true,
        }
    }

    /// The same words made from `tables`, a reader's styles over the
    /// author's (`Document::set_style_overrides`).
    pub(crate) fn remade(&self, tables: &super::StyleTables) -> Self {
        if self.fixed {
            return self.clone();
        }
        let localized = self.requests.as_ref().map(|_| self.language);
        StyleTexts::of(
            tables,
            self.scope,
            self.over.clone(),
            self.prop,
            self.ty,
            localized,
        )
    }

    /// The words for style number `n`, `filled` where they tell it, a
    /// regular polygon's `sides` in their place; in the document's language
    /// where the host gives its `words`.
    pub(crate) fn pick(
        &self,
        n: f64,
        filled: bool,
        sides: f64,
        words: Option<&crate::Words>,
    ) -> String {
        if self.fixed {
            return self.texts[0].clone();
        }
        let default = self.max as usize + 1;
        let at = if n == 0.0 {
            0
        } else if n.fract() == 0.0 && n >= 1.0 && n <= f64::from(self.max) {
            n as usize
        } else if n.fract() == 0.0 && n > f64::from(self.max) && self.cycle > 0 {
            // The scope's palette cycles a number past its table onto it
            // (`Scope::style`).
            let k = (n - 1.0) % f64::from(self.cycle) + 1.0;
            if k <= f64::from(self.max) {
                k as usize
            } else {
                default
            }
        } else {
            default
        };
        let at = if self.filled {
            2 * at + usize::from(filled)
        } else {
            at
        };
        let at = at.min(self.texts.len() - 1);
        if let (Some(requests), Some(words)) = (&self.requests, words)
            && let Some(text) = words.at(self.language).describe(&requests[at], sides)
        {
            return text;
        }
        let text = &self.texts[at];
        if text.contains(SIDES) {
            let count = if sides.is_finite() && sides.fract() == 0.0 {
                format!("{sides}")
            } else {
                String::new()
            };
            text.replace(SIDES, &count)
        } else {
            text.clone()
        }
    }
}

/// What `prop` of type `ty` reads besides its `styleNumber`: whether the
/// shape is `filled`, and a regular polygon's `numSides`, in that order
/// after it, as the `StyleText` that makes it takes them.
pub(crate) fn reads(ty: ComponentType, prop: StyleProp) -> (bool, bool) {
    let closed = matches!(kind_of(ty), Some((Kind::ClosedShape, _)));
    let filled = closed && prop_reads_filled(prop);
    // A regular polygon's noun names its sides.
    let sides = filled
        && matches!(kind_of(ty), Some((_, REGULAR_POLYGON)))
        && prop == StyleProp::StyleDescriptionWithNoun;
    (filled, sides)
}

/// Whether `prop` reads whether the shape is filled.
fn prop_reads_filled(prop: StyleProp) -> bool {
    matches!(
        prop,
        StyleProp::StyleDescription
            | StyleProp::StyleDescriptionWithNoun
            | StyleProp::FillStyleDescription
    )
}

/// What the host renders `prop` from, of a type described as `kind` whose
/// noun is `noun`, as JSON ([`crate::words::Describe`]): the names of the
/// prop, the kind and the noun are `@doenet/utils`' (`styleDescriptions`).
fn request(style: &Style, prop: StyleProp, kind: Kind, noun: &str, filled: bool) -> String {
    let prop = match prop {
        StyleProp::TextColor => "textColor",
        StyleProp::BackgroundColor => "backgroundColor",
        StyleProp::TextStyleDescription => "textStyleDescription",
        StyleProp::StyleDescription => "styleDescription",
        StyleProp::StyleDescriptionWithNoun => "styleDescriptionWithNoun",
        StyleProp::BorderStyleDescription => "borderStyleDescription",
        StyleProp::FillStyleDescription => "fillStyleDescription",
    };
    let kind = match kind {
        Kind::Stroke => "stroke",
        Kind::Marker => "marker",
        Kind::ClosedShape => "closedShape",
        Kind::Region => "region",
    };
    let word = |k: Key| style.text(k).unwrap_or("");
    serde_json::json!({
        "prop": prop,
        "kind": kind,
        "noun": noun.replace(' ', "-"),
        "filled": filled,
        "words": {
            "lineWidthWord": word(Key::LineWidthWord),
            "lineStyleWord": word(Key::LineStyleWord),
            "lineColorWord": word(Key::LineColorWord),
            "markerStyleWord": word(Key::MarkerStyleWord),
            "markerColorWord": word(Key::MarkerColorWord),
            "fillStyleWord": word(Key::FillStyleWord),
            "fillColorWord": word(Key::FillColorWord),
            "textColorWord": word(Key::TextColorWord),
            "backgroundColorWord": word(Key::BackgroundColorWord),
        },
    })
    .to_string()
}

/// The words `style` gives for `prop` of a type described as `kind`,
/// naming `noun`, `filled` where it is a closed shape.
pub(crate) fn describe(
    style: &Style,
    prop: StyleProp,
    kind: Kind,
    noun: &str,
    filled: bool,
) -> String {
    let word = |k: Key| style.text(k).unwrap_or("").to_string();
    let stroke = || {
        join(&[
            &word(Key::LineWidthWord),
            &word(Key::LineStyleWord),
            &word(Key::LineColorWord),
        ])
    };
    let (noun, tail) = if noun == REGULAR_POLYGON {
        (format!("{SIDES}-sided regular polygon"), String::new())
    } else {
        (noun.to_string(), String::new())
    };
    let with_noun = |description: &str, noun: &str| join(&[description, noun, &tail]);
    match prop {
        StyleProp::TextColor => word(Key::TextColorWord),
        StyleProp::BackgroundColor => match word(Key::BackgroundColorWord) {
            w if w.is_empty() => "none".into(),
            w => w,
        },
        StyleProp::TextStyleDescription => {
            let color = word(Key::TextColorWord);
            match word(Key::BackgroundColorWord) {
                b if b.is_empty() => color,
                b => format!("{color} with a {b} background"),
            }
        }
        StyleProp::BorderStyleDescription => stroke(),
        StyleProp::FillStyleDescription => {
            if filled {
                join(&[&word(Key::FillColorWord), &word(Key::FillStyleWord)])
            } else {
                "unfilled".into()
            }
        }
        StyleProp::StyleDescription | StyleProp::StyleDescriptionWithNoun => {
            let named = prop == StyleProp::StyleDescriptionWithNoun;
            match kind {
                Kind::Stroke => {
                    let s = stroke();
                    if named { with_noun(&s, &noun) } else { s }
                }
                Kind::Marker => {
                    let shape = word(Key::MarkerStyleWord);
                    let color = word(Key::MarkerColorWord);
                    if named {
                        with_noun(&color, &shape)
                    } else {
                        color
                    }
                }
                Kind::Region => {
                    let color = word(Key::FillColorWord);
                    if named {
                        with_noun(&color, &noun)
                    } else {
                        color
                    }
                }
                Kind::ClosedShape if !filled => {
                    let s = stroke();
                    if named { with_noun(&s, &noun) } else { s }
                }
                Kind::ClosedShape => {
                    let fill_color = word(Key::FillColorWord);
                    let pattern = word(Key::FillStyleWord);
                    let pattern_clause = if pattern.is_empty() {
                        String::new()
                    } else {
                        format!(" with {pattern}")
                    };
                    let filled_text = if named {
                        join(&["filled", &fill_color, &noun, &tail]) + &pattern_clause
                    } else {
                        join(&["filled", &fill_color]) + &pattern_clause
                    };
                    // A border the fill's color repeats is named without it.
                    let line_color = word(Key::LineColorWord);
                    let border_color = if fill_color == line_color {
                        ""
                    } else {
                        &line_color
                    };
                    let border = join(&[
                        &word(Key::LineWidthWord),
                        &word(Key::LineStyleWord),
                        border_color,
                    ]);
                    if border.is_empty() {
                        return filled_text;
                    }
                    let connective = if pattern.is_empty() { "with" } else { "and" };
                    if named {
                        format!("{filled_text} {connective} a {border} border")
                    } else {
                        format!("{filled_text} {connective} {border} border")
                    }
                }
            }
        }
    }
}

/// The words that are not empty, a space between each.
fn join(words: &[&str]) -> String {
    words
        .iter()
        .filter(|w| !w.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The style attributes a component writes over its style (`lineWidth`,
/// `markerStyle`, ...), `written(name)` the text the component or the
/// nearest of its referents writes for an attribute, as
/// `Document::selected_style` reads them: one it can't take, or written
/// empty, is read as not written.
pub(crate) fn overrides(written: impl Fn(&str) -> Option<String>) -> Style {
    let mut over = Style::default();
    for key in super::OVERRIDES {
        if let Some(text) = written(key.name())
            && !text.trim().is_empty()
            && let Ok(val) = super::checked_value(key, &text, false)
        {
            over.set(key, val, None);
        }
    }
    over.derive_missing_words();
    over
}
