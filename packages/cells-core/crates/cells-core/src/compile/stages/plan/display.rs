//! Number display settings, as planned: `displayDigits` and the others
//! ([`PropFrom::Display`]), for every type that has them, whatever its
//! planner (ADR 0058).

use super::Planning;
use crate::compile::*;

/// Planning, display settings: each setting the element writes itself onto
/// the type's prop for it, after the type's own planner. Reads the
/// element's own attributes, never another element's plan (ADR 0029).
impl Planning<'_> {
    /// Plan the display-setting props of element `e`, which its planner
    /// left absent: a literal as the number it means (a flag written bare
    /// or `true` on, `false` off; a bare `displaySmallAsZero` its default
    /// threshold), a reference or an expression as the value it names,
    /// which a tick may change. A setting the element does not write stays
    /// not given (NaN): a reader takes it from the nearest referent that
    /// writes it, else its default, as the current core's
    /// `utils/numberDisplay.js` does. A copy that aliases its referent's
    /// props (a bare copy, a clone) keeps them.
    pub(super) fn plan_display(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let Elem {
            node,
            component_type,
            name_scope: scope,
            ..
        } = *self.rd.own_row(t, e);
        let d = self.rd.dast;
        // A presentation setting written as a text (ADR 0089); one no
        // element writes (an input an answer makes) its default.
        for (pi, def) in component_type.prop_defs().iter().enumerate() {
            let Some(choices) = def.choices else {
                continue;
            };
            let plan = &self.tables[t.index()].plans[e.index()];
            if !plan.props.get(pi).is_some_and(is_absent) {
                continue;
            }
            let written = if node == NodeId::NONE {
                None
            } else {
                d.attr(node, def.name)
            };
            let source = match written {
                Some(a) => self.plan_setting(t, e, a, def.name, choices)?,
                None => self.choice_text(choice_value(choices[0])),
            };
            self.tables[t.index()].plans[e.index()].props[pi] = source;
        }
        if node == NodeId::NONE {
            return Ok(());
        }
        for (pi, def) in component_type.prop_defs().iter().enumerate() {
            if def.from != PropFrom::Display {
                continue;
            }
            let plan = &self.tables[t.index()].plans[e.index()];
            if !plan.props.get(pi).is_some_and(is_absent) {
                continue;
            }
            if def.choices.is_some() {
                continue;
            }
            let Some(a) = d.attr(node, def.name) else {
                // Not written: the setting of a sole child that is one
                // reference, unless the element writes the setting this
                // one is coupled with (ADR 0071).
                // `hide` is no number display setting: a child's is its own.
                let coupled = match def.name {
                    "displayDigits" => d.attr(node, "displayDecimals").is_some(),
                    "displayDecimals" => d.attr(node, "displayDigits").is_some(),
                    "hide" => true,
                    _ => false,
                };
                if !coupled
                    && let Some(source) = self.sole_child_setting(t, scope, node, def.name)?
                {
                    self.tables[t.index()].plans[e.index()].props[pi] = source;
                } else if !coupled
                    && let Some(source) = self.function_setting(t, scope, node, def.name)?
                {
                    // A value of a function (an `<evaluate>`) shows as
                    // its function says, as the current core's
                    // `<evaluate>` takes its function's settings (ADR
                    // 0095).
                    self.tables[t.index()].plans[e.index()].props[pi] = source;
                }
                continue;
            };
            let source = match self.rd.attr_text(a) {
                Some(text) => Source::constant(literal_setting(def.name, &text)),
                // `hide` written as an expression is a condition (VAL-8,
                // ADR 0113), through hidden ports after the element's.
                None if def.name == "hide" && self.is_attr_expression(a) => {
                    let n_ports = self.tables[t.index()].plans[e.index()].props.len();
                    let (port, made) = self.plan_condition_after(
                        t,
                        scope,
                        component_type,
                        n_ports,
                        d.attr_children(a),
                    )?;
                    self.tables[t.index()].plans[e.index()].props.extend(made);
                    Source::own(port)
                }
                None => self.rd.plan_value(
                    &mut self.ar,
                    t,
                    scope,
                    def.name,
                    d.attr_children(a),
                    None,
                )?,
            };
            let source = if def.name == "hide" {
                self.fit_boolean(t, source)
            } else {
                source
            };
            self.tables[t.index()].plans[e.index()].props[pi] = source;
        }
        Ok(())
    }

    /// `source`, a setting that is true or false (`hide`), where it is one
    /// reference to a value of another type: the missing value, with a
    /// type-mix warning where it is written (D47 decision 4, D68), as a
    /// declared boolean attribute's is (`hide="$n"`, `hide="$t"`). The
    /// missing value hides nothing (D70).
    fn fit_boolean(&mut self, t: TemplateId, source: Source) -> Source {
        let Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) = source else {
            return source;
        };
        let kind = match self.rd.ref_value_kind(&self.ar, t, p) {
            Some(
                kind @ (ValueKind::Number | ValueKind::Math | ValueKind::Text | ValueKind::Point),
            ) => kind,
            _ => return source,
        };
        let node = self.ar.refs[p.index()].node;
        let message = crate::compile::read::not_a_boolean(&self.rd.dast.macro_display(node), kind);
        self.ar.type_mix(node, &message)
    }

    /// Setting `name` of the referent of `node`'s sole child, when its
    /// children are one bare reference (`<number>$n</number>`, no text
    /// beside it, no index, no prop) to a component whose type has the
    /// setting: a reference to it, as the current core's
    /// `childGroupsIfSingleMatch` takes a sole child's setting. A
    /// referent that writes none holds it not given, so the reader
    /// goes on to the default.
    fn sole_child_setting(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        node: NodeId,
        name: &'static str,
    ) -> Result<Option<Source>> {
        let d = self.rd.dast;
        let mut sole = None;
        for &n in d.children(node) {
            match d.kind(n) {
                NodeKind::Text if d.str(n).trim().is_empty() => {}
                NodeKind::Macro if sole.is_none() => sole = Some(n),
                NodeKind::Other => {}
                _ => return Ok(None),
            }
        }
        let Some(m) = sole else {
            return Ok(None);
        };
        self.ref_setting(t, scope, m, name)
    }

    /// Setting `name` of the function the element at `node` names (an
    /// `<evaluate>`'s), when its `function` is one bare reference, as
    /// [`Self::sole_child_setting`] reads a sole child's.
    fn function_setting(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        node: NodeId,
        name: &'static str,
    ) -> Result<Option<Source>> {
        let Some(m) = self
            .rd
            .dast
            .attr(node, "function")
            .and_then(|a| self.rd.single_macro(a))
        else {
            return Ok(None);
        };
        self.ref_setting(t, scope, m, name)
    }

    /// Setting `name` of what macro `m` names, when it is one bare name
    /// (no index, no prop) of a component whose type has the setting: a
    /// reference to it. A referent that writes none holds it not given,
    /// so the reader goes on to the default.
    fn ref_setting(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        name: &'static str,
    ) -> Result<Option<Source>> {
        let d = self.rd.dast;
        if d.macro_path(m).len() != 1 || d.macro_has_index(m) {
            return Ok(None);
        }
        let p = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
        if self.ar.refs[p.index()].prop.is_some() {
            return Ok(None);
        }
        let has_setting = self
            .rd
            .ref_target_type(&self.ar, t, p)?
            .is_some_and(|ty| ty.prop_index(name).is_some());
        if !has_setting {
            return Ok(None);
        }
        let named = self.rd.prop_named(&self.ar, t, p, name)?;
        self.ar.ref_mut(p).prop = named;
        Ok(Some(Source::reference(p)))
    }
}

/// A display setting `name` written as the literal `text`: a number as
/// written; a flag bare or `true` on (`displaySmallAsZero` its default
/// threshold, 1e-14), `false` off; anything else not given (NaN).
fn literal_setting(name: &str, text: &str) -> f64 {
    let text = text.trim().to_ascii_lowercase();
    match text.as_str() {
        "" | "true" if name == "displaySmallAsZero" => 1e-14,
        "" | "true" => 1.0,
        "false" => 0.0,
        _ => text.parse().unwrap_or(f64::NAN),
    }
}

/// Whether `source` is a value not given (`Source::absent`), as a planner
/// leaves a prop for planning after it.
fn is_absent(source: &Source) -> bool {
    matches!(source, Source::Leaf(Leaf::Const(v)) if v.is_nan())
}

/// Planning, presentation settings written as a text (ADR 0089).
impl Planning<'_> {
    /// `source` as a hidden port of element `e`'s plan, after its own.
    fn hide(&mut self, t: TemplateId, e: ElemId, source: Source) -> Port {
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        props.push(source);
        Port::table(props.len() - 1)
    }

    /// A given text cell holding `text`.
    fn choice_text(&mut self, text: &str) -> Source {
        let id = self.ar.intern_literal(self.rd.dast, text);
        Source::Leaf(Leaf::GivenText(Some(id)))
    }

    /// A presentation setting written as a text among `choices` (ADR
    /// 0089), as the current core reads an attribute with valid values:
    /// trimmed and lower-cased, a value it does not take its default (the
    /// first), with a warning when written literally. A reference to a
    /// text is read in the tick (`SymKind::TextChoice`), its inputs
    /// hidden ports after the plan's; a reference to anything else is
    /// refused.
    fn plan_setting(
        &mut self,
        t: TemplateId,
        e: ElemId,
        a: AttrId,
        name: &str,
        choices: &'static [&'static str],
    ) -> Result<Source> {
        let Elem {
            node,
            component_type,
            name_scope: scope,
            ..
        } = *self.rd.own_row(t, e);
        let default = choice_value(choices[0]);
        if let Some(text) = self.rd.attr_text(a) {
            let written = text.trim().to_ascii_lowercase();
            let picked = choices
                .iter()
                .filter(|&&c| c != NUMBERS_REFUSED)
                .find_map(|&c| match c.split_once('=') {
                    Some((k, v)) => (k == written).then_some(v),
                    None => (c == written).then_some(c),
                });
            let value = match picked {
                Some(v) => v,
                // A grid of two spacings (ADR 0100): not modelled.
                None if choices.contains(&NUMBERS_REFUSED)
                    && written.chars().any(|c| c.is_ascii_digit()) =>
                {
                    return Err(Error::Unsupported(format!(
                        "{name}=\"{}\": a value of numbers is not modelled",
                        text.trim()
                    )));
                }
                None => {
                    let tag = component_type.tag();
                    self.ar.warn(
                        node,
                        INVALID_VALUE,
                        &format!(
                            "Invalid {name} {} for <{tag}>: using {default}",
                            text.trim()
                        ),
                    );
                    default
                }
            };
            return Ok(self.choice_text(value));
        }
        let Some(m) = self.rd.single_macro(a) else {
            // Values of references (`grid="$a $b"`): a grid of two
            // spacings, which is not modelled (ADR 0100).
            if choices.contains(&NUMBERS_REFUSED) {
                return Err(Error::Unsupported(format!(
                    "{name} written with references: a value of numbers is not modelled"
                )));
            }
            return Err(Error::BadValue {
                attr: name.into(),
                text: String::new(),
            });
        };
        let p = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
        let written = match self.rd.ref_value_kind(&self.ar, t, p) {
            Some(ValueKind::Text) => Source::reference(p),
            // A boolean is the text `true` or `false`.
            Some(ValueKind::Boolean) => {
                let at = self.hide(t, e, Source::reference(p));
                let pick = self.hide(t, e, Source::computed_k(OpSpec::Add, at, 1.0));
                let no = self.choice_text("false");
                let no = self.hide(t, e, no);
                let yes = self.choice_text("true");
                let yes = self.hide(t, e, yes);
                Source::computed(OpSpec::Vec(VecOp::Choose { n: 2 }), vec![pick, no, yes])
            }
            _ => {
                return Err(Error::Unsupported(format!(
                    "{name}=\"{}\": only a literal or a reference to a text or a boolean is modelled",
                    self.rd.dast.macro_display(m)
                )));
            }
        };
        let mut inputs = vec![written, self.choice_text(default)];
        let mut n = 0;
        for &c in choices {
            let (k, v) = c.split_once('=').unwrap_or((c, c));
            // What the attribute is written bare is no text a reference
            // holds; the marker is no value.
            if k.is_empty() || c == NUMBERS_REFUSED {
                continue;
            }
            inputs.push(self.choice_text(k));
            inputs.push(self.choice_text(v));
            n += 1;
        }
        let ports = inputs.into_iter().map(|s| self.hide(t, e, s)).collect();
        Ok(Source::computed(
            crate::program::OpSpec::Sym(crate::program::SymKind::TextChoice { n: byte(n) }),
            ports,
        ))
    }
}

/// A choice entry saying a value of numbers is refused, not read as an
/// invalid one (`grid="1 2"`, ADR 0100).
pub(crate) const NUMBERS_REFUSED: &str = "#numbers";

/// An attribute's value outside the ones it takes.
const INVALID_VALUE: &str = "cells-invalid-attribute-value";

/// The value a choice entry gives (`true=medium` gives `medium`).
fn choice_value(entry: &'static str) -> &'static str {
    entry.split_once('=').map_or(entry, |(_, v)| v)
}
