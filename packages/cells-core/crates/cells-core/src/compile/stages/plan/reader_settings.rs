//! Settings read from what a reader enters: an info at each, at load,
//! there for good, wherever a reader could make it a value the attribute
//! can't use (DIAGNOSTICS-2.9, #5180). [`SETTINGS`] says which attributes,
//! which values each takes, and what is used meanwhile.

use super::Planning;
use super::ctx::READER_SET;
use crate::compile::*;
use crate::dast::{AttrId, same_attr};
use crate::diagnostics::Meanwhile;

/// An attribute whose value a reader's entry may leave unusable.
struct Setting {
    tags: &'static [&'static str],
    attr: &'static str,
    /// Whether the attribute can use this text, as a slider's or a
    /// choice's: one whose every value it can use gives no info.
    takes: fn(&str) -> bool,
    meanwhile: Meanwhile<'static>,
}

const LISTS: &[&str] = &["list", "asList"];

const SETTINGS: &[Setting] = &[
    // list.max-number: no limit while it is no number.
    Setting {
        tags: LISTS,
        attr: "maxNumber",
        takes: is_number,
        meanwhile: Meanwhile::Unwritten,
    },
    Setting {
        tags: &["atom", "ion"],
        attr: "symbol",
        takes: |t| !crate::sym::chemistry::number_of_symbol(t).is_nan(),
        meanwhile: Meanwhile::Blank,
    },
    Setting {
        tags: &["atom", "ion"],
        attr: "atomicNumber",
        takes: |t| number(t).is_some_and(|n| (1.0..=118.0).contains(&crate::program::js_round(n))),
        meanwhile: Meanwhile::Blank,
    },
    Setting {
        tags: &["ion"],
        attr: "charge",
        takes: is_number,
        meanwhile: Meanwhile::Blank,
    },
    Setting {
        tags: &["odeSystem"],
        attr: "independentVariable",
        takes: |_| false,
        meanwhile: Meanwhile::Blank,
    },
    Setting {
        tags: &["odeSystem"],
        attr: "variables",
        takes: |_| false,
        meanwhile: Meanwhile::Blank,
    },
    Setting {
        tags: &["odeSystem"],
        attr: "initialIndependentVariableValue",
        takes: is_number,
        meanwhile: Meanwhile::Blank,
    },
    Setting {
        tags: &["odeSystem"],
        attr: "chunkSize",
        takes: is_positive,
        meanwhile: Meanwhile::Blank,
    },
    Setting {
        tags: &["odeSystem"],
        attr: "tolerance",
        takes: is_positive,
        meanwhile: Meanwhile::Blank,
    },
    Setting {
        tags: &["odeSystem"],
        attr: "maxIterations",
        takes: is_positive,
        meanwhile: Meanwhile::Blank,
    },
    Setting {
        tags: &["pluralize"],
        attr: "basedOnNumber",
        takes: is_number,
        meanwhile: Meanwhile::Blank,
    },
    Setting {
        tags: &["isBetween"],
        attr: "limits",
        takes: is_number,
        meanwhile: Meanwhile::Default("false"),
    },
    Setting {
        tags: &["answer"],
        attr: "maxNumAttempts",
        takes: is_number,
        meanwhile: Meanwhile::Unwritten,
    },
    Setting {
        tags: &["answer"],
        attr: "numAwardsCredited",
        takes: is_positive,
        meanwhile: Meanwhile::Default("1"),
    },
    Setting {
        tags: &["award", "choice"],
        attr: "credit",
        takes: is_number,
        meanwhile: Meanwhile::Default("0"),
    },
    Setting {
        tags: &["chart"],
        attr: "bins",
        takes: |t| number(t).is_some_and(|n| n.fract() == 0.0 && (1.0..=1000.0).contains(&n)),
        meanwhile: Meanwhile::Unwritten,
    },
    Setting {
        tags: &["annotation"],
        attr: "text",
        takes: |t| !t.trim().is_empty(),
        meanwhile: Meanwhile::Blank,
    },
    Setting {
        tags: &["textInput"],
        attr: "width",
        takes: |_| false,
        meanwhile: Meanwhile::Unwritten,
    },
    Setting {
        tags: &["textInput"],
        attr: "height",
        takes: |_| false,
        meanwhile: Meanwhile::Unwritten,
    },
    Setting {
        tags: &["animateFromSequence"],
        attr: "animationInterval",
        takes: is_positive,
        meanwhile: Meanwhile::Default("1000"),
    },
];

/// Attributes whose points are written in brackets, a coordinate of which
/// may be read from what a reader enters.
const COORDINATES: &[(&[&str], &str)] = &[
    (&["angle"], "through"),
    (&["polygon", "polyline"], "vertices"),
];

fn number(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

fn is_number(text: &str) -> bool {
    number(text).is_some()
}

fn is_positive(text: &str) -> bool {
    number(text).is_some_and(|v| v > 0.0)
}

impl Planning<'_> {
    /// An info at each of [`SETTINGS`] element `e` writes that a reader
    /// could make a value it can't use.
    pub(super) fn info_settings_from_input(&mut self, t: TemplateId, e: ElemId) {
        if !self.input_written {
            return;
        }
        let row = self.rd.own_row(t, e);
        let (d, node, scope) = (self.rd.dast, row.node, row.name_scope);
        if node == NodeId::NONE || d.kind(node) != NodeKind::Element {
            return;
        }
        let tag = d.str(node);
        // `startOpen` does nothing while its division isn't collapsible
        // (section.collapsible).
        if let (Some(collapsible), Some(start)) = (
            d.attr_peek(node, "collapsible"),
            d.attrs(node)
                .find(|&a| same_attr("startOpen", d.attr_name(a))),
        ) && self
            .rd
            .reads_an_input(t, scope, d.attr_children(collapsible))
        {
            let mut info = crate::Diagnostic::info(
                "cells-start-open-may-be-ignored",
                Some(node),
                "`collapsible` is read from what a reader enters. While it is false, `startOpen` is ignored and the content is shown.".into(),
            );
            info.attribute = Some(d.attr_name(start).to_string());
            self.ar.report(info);
        }
        for setting in SETTINGS.iter().filter(|s| s.tags.contains(&tag)) {
            let Some(a) = d
                .attrs(node)
                .find(|&a| same_attr(setting.attr, d.attr_name(a)))
            else {
                continue;
            };
            if self.reader_may_unmake(t, scope, a, setting.takes) {
                self.info_setting(node, a, setting.meanwhile);
            }
        }
        for (_, attr) in COORDINATES.iter().filter(|(tags, _)| tags.contains(&tag)) {
            if let Some(a) = d.attrs(node).find(|&a| same_attr(attr, d.attr_name(a)))
                && self.reader_may_unmake_a_coordinate(t, scope, a)
            {
                self.info_setting(node, a, Meanwhile::Blank);
            }
        }
    }

    /// Whether a reference written in brackets in attribute `a`, a
    /// coordinate of a point there, reads what a reader could make no
    /// number (DIAGNOSTICS-2.9, #5180).
    fn reader_may_unmake_a_coordinate(&self, t: TemplateId, scope: ElemId, a: AttrId) -> bool {
        let d = self.rd.dast;
        let mut depth = 0i32;
        d.attr_children(a).iter().any(|&k| {
            if d.kind(k) == NodeKind::Text {
                for c in d.str(k).chars() {
                    depth += match c {
                        '(' | '[' | '{' => 1,
                        ')' | ']' | '}' => -1,
                        _ => 0,
                    };
                }
                return false;
            }
            depth > 0
                && self.rd.reads_an_input(t, scope, &[k])
                && (d.kind(k) != NodeKind::Macro
                    || self.reference_may_unmake(t, scope, k, is_number))
        })
    }

    fn info_setting(&mut self, node: NodeId, a: AttrId, meanwhile: Meanwhile<'_>) {
        let attr = self.rd.dast.attr_name(a).to_string();
        let used = match meanwhile {
            Meanwhile::Default(value) => format!("`{value}` is used"),
            Meanwhile::Blank => "the result is a blank".to_string(),
            _ => "it is read as not written".to_string(),
        };
        let mut info = crate::Diagnostic::info(
            "cells-setting-default",
            Some(node),
            format!(
                "`{attr}` is read from what a reader enters: while that is no value it takes, {used}"
            ),
        );
        info.args = crate::diagnostics::texts(crate::diagnostics::meanwhile_args(&attr, meanwhile));
        info.attribute = Some(attr);
        self.ar.report(info);
    }

    /// Whether attribute `a`, in the scope of element `scope` of template
    /// `t`, reads what a reader could make a value `takes` refuses. No
    /// where the DoenetML shows none can: a comparison, or references that
    /// each name a true or a false, a slider or a choice input whose every
    /// value it takes, or what an answer or an input has besides what is
    /// entered in it (`$a.creditAchieved`, `$t.width`).
    fn reader_may_unmake(
        &self,
        t: TemplateId,
        scope: ElemId,
        a: AttrId,
        takes: fn(&str) -> bool,
    ) -> bool {
        let d = self.rd.dast;
        let compares = |k: NodeId| {
            d.kind(k) == NodeKind::Text && d.str(k).contains(['=', '<', '>', '\u{2260}'])
        };
        let nodes = d.attr_children(a);
        if nodes.iter().any(|&k| compares(k)) {
            return false;
        }
        nodes.iter().any(|&k| {
            self.rd.reads_an_input(t, scope, &[k])
                && (d.kind(k) != NodeKind::Macro || self.reference_may_unmake(t, scope, k, takes))
        })
    }

    /// [`Self::reader_may_unmake`] of reference `m`, which reads an input.
    fn reference_may_unmake(
        &self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        takes: fn(&str) -> bool,
    ) -> bool {
        let d = self.rd.dast;
        let path = d.macro_path(m);
        let Some((ty, node)) = path
            .first()
            .and_then(|&name| self.named_element(t, scope, name, m))
        else {
            return true;
        };
        if let [_, .., last] = path {
            // What something works out for itself (a fraction of vertices
            // that are right, an answer's credit) is a value it chose to
            // give; what a reader enters is passed on by its value alone.
            let last = d.strings.get(*last).trim();
            return ty.tag() != "answer"
                && (READER_SET.contains(&last) || ty.prop_at(last).is_none());
        }
        if ty.plays(crate::components::Role::BooleanValue) || ty.tag() == "booleanInput" {
            return false;
        }
        if node == NodeId::NONE || d.kind(node) != NodeKind::Element {
            return true;
        }
        if self.choice_input_always_gives(node, takes) {
            return false;
        }
        let written = |name: &str| {
            d.attr_peek(node, name)
                .map(|a| self.rd.attr_text(a).unwrap_or_else(|| "$".into()))
        };
        !crate::components::inputs::slider::values_taken(ty, written)
            .is_some_and(|values| values.iter().all(|v| takes(&v.to_string())))
    }

    /// The type and node of the element reference `m`, one name alone,
    /// names.
    pub(super) fn plain_reference(
        &self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<(ComponentType, NodeId)> {
        let d = self.rd.dast;
        let &[name] = d.macro_path(m) else {
            return None;
        };
        (self.named_element(t, scope, name, m))
            .filter(|&(_, n)| n != NodeId::NONE && !d.macro_has_index(m))
    }

    /// The type and node of what `name`, the start of reference `m`, names.
    fn named_element(
        &self,
        t: TemplateId,
        scope: ElemId,
        name: crate::dast::StrId,
        m: NodeId,
    ) -> Option<(ComponentType, NodeId)> {
        let (hops, e) = self.rd.lookup_in_doc(t, scope, name, 0, m).ok().flatten()?;
        let row = self.rd.own_row(self.rd.template_up(t, hops), e);
        Some((row.component_type, row.node))
    }
}
