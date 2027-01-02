//! Attributes, as planned: each prop's source from the element's record,
//! and the `<math>`s a plan inlines.

use super::Planning;
use super::copies::{AttrSite, site_attr};
use crate::compile::*;
use crate::components::{ListPoints, PropType};

/// Planning, attributes: each prop's source from the element's record, and the
/// `<math>`s a plan inlines. Run by every planner; reads the record, never
/// another element's plan (ADR 0029).
impl<'a> Planning<'a> {
    /// The prop sources of a type described by [`PropFrom`]: attributes,
    /// bindings, computed chains, children. A `by_planner` prop is refused:
    /// a type with one is planned by a function.
    pub(super) fn plan_attrs(
        &mut self,
        t: TemplateId,
        e: ElemId,
        extend: Option<RefId>,
    ) -> Result<()> {
        self.plan_table(t, e, extend, false)
    }

    /// `plan_attrs` for machinery that plans the `by_planner` props itself
    /// after the table: they are left absent.
    pub(super) fn plan_table(
        &mut self,
        t: TemplateId,
        e: ElemId,
        extend: Option<RefId>,
        by_machinery: bool,
    ) -> Result<()> {
        let copy = self.rd.own_row(t, e).copy;
        // Where each attribute is read: the element, then, for a copy
        // (ADR 0056), the chain of referents it stands on, each planned
        // where it sits. An extend reads only its own, and takes the rest
        // as the referent's ports.
        // One whose referent a module's attribute gives, in a copy of the
        // module elsewhere, reads that too (`given_upstream`).
        let reads = self.given_here.is_some_and(|g| !g.pasted);
        let sites = match extend {
            Some(p) if copy.unlinked() && !reads => self.copy_sites(t, e, p),
            _ => None,
        }
        .unwrap_or_else(|| vec![self.own_site(t, e)]);
        self.plan_table_at(t, e, extend, by_machinery, sites)
    }

    /// [`Self::plan_table`], reading the attributes and children of
    /// `sites`, nearest first.
    pub(super) fn plan_table_at(
        &mut self,
        t: TemplateId,
        e: ElemId,
        extend: Option<RefId>,
        by_machinery: bool,
        sites: Vec<AttrSite>,
    ) -> Result<()> {
        let d = self.rd.dast;
        let Elem {
            component_type,
            copy,
            ..
        } = *self.rd.own_row(t, e);
        let unlinked = sites.len() > 1;
        // Without an attribute a prop is the type's default, or under
        // `extend` the referent's port of the same position (ADR 0032).
        let default = |v: f64, pi: usize| match extend {
            Some(p) if !unlinked => Source::port_of(p, pi),
            _ => Source::given(v),
        };
        let mut props = TableProps::of(component_type);
        // Hidden ports after the table (`read_as_number`).
        let mut hidden = Vec::new();
        // The element's own children, as its type reads them (ADR 0034):
        // what a `PropFrom::Children` prop is planned from; a copy's, its
        // nearest referent's that writes content.
        let (child_site, children) = if component_type.def().children.kind == ChildrenKind::Value {
            let mut found = (0, ValueChildren::blank());
            for (i, site) in sites.iter().enumerate() {
                let v = self.parsed.record(site.t, site.e)?.child_value();
                if !matches!(v.value, ChildValue::Blank) || i + 1 == sites.len() {
                    found = (i, v);
                    break;
                }
            }
            found
        } else {
            (0, ValueChildren::blank())
        };
        for (pi, def) in component_type.prop_defs().iter().enumerate() {
            let _p = crate::trace::tally(match def.from {
                PropFrom::Attribute => "attribute",
                PropFrom::Computed { .. } => "computed",
                PropFrom::Children => "children",
                PropFrom::ByPlanner => "by planner",
                PropFrom::Aggregate(_) => "aggregate",
                PropFrom::Anchor { .. } => "anchor",
                PropFrom::ListLen => "list length",
                PropFrom::Display => "display",
                PropFrom::Hold => "hold",
                PropFrom::Style => "style",
            });
            let bound = match def.bind.and_then(|b| site_attr(d, &sites, b)) {
                Some((si, a)) => {
                    // A bound prop ignores the attribute that would have
                    // given it a first value (`prefill`), as the current
                    // core does: read, so not refused (ADR 0021).
                    if let Some(first) = def.attr {
                        site_attr(d, &sites, first);
                    }
                    let bind = def.bind.unwrap();
                    let site = &sites[si];
                    let source = match self.rd.single_macro(a) {
                        Some(m) => {
                            let p = self.rd.plan_ref(&mut self.ar, site.t, site.scope, m)?;
                            // Past an end the DoenetML fixes
                            // (`bindValueTo="$l[5]"` of a list of three): an
                            // error where it is written (DIAGNOSTICS-2.7,
                            // #3075).
                            self.error_past_fixed_end(site.t, p);
                            Source::reference(p)
                        }
                        // An expression is a math recomputed from its
                        // references, which takes a write as a `<math>`
                        // does (ATTRIBUTES-1.3, INTERACTION-1.3, ADR 0113).
                        None if self.is_attr_expression(a) => {
                            let id = self.rd.plan_math(
                                &mut self.ar,
                                site.t,
                                site.scope,
                                d.attr_children(a),
                            )?;
                            self.rd.plan_from_expr(&self.ar, id)
                        }
                        None => {
                            return Err(Error::BadValue {
                                attr: bind.into(),
                                text: self.rd.attr_text(a).unwrap_or_default(),
                            });
                        }
                    };
                    Some(self.read_at_site(site, source))
                }
                None => None,
            };
            let source = match (bound, def.from) {
                (Some(p), _) => p,
                (None, PropFrom::Attribute) => match site_attr(d, &sites, def.attr_name()) {
                    // A boolean attribute written bare is true, as a flag
                    // is (`<stickyGroup relativeToGraphScales>`).
                    Some((_, a))
                        if self.rd.attr_text(a).is_some_and(|s| s.trim().is_empty())
                            && component_type
                                .prop_type(def.name)
                                .and_then(PropType::value_kind)
                                == Some(crate::compile::api::ValueKind::Boolean) =>
                    {
                        Source::given(1.0)
                    }
                    // A 0/1 prop written as an expression is a condition
                    // (ATTRIBUTES-1.3, ADR 0113).
                    Some((si, a))
                        if self.is_attr_expression(a)
                            && component_type
                                .prop_type(def.name)
                                .and_then(PropType::value_kind)
                                == Some(crate::compile::api::ValueKind::Boolean) =>
                    {
                        let site = sites[si].clone();
                        self.plan_attr_condition(
                            &site,
                            component_type,
                            d.attr_children(a),
                            &mut hidden,
                        )?
                    }
                    Some((si, a)) => {
                        let site = &sites[si];
                        let v = self.rd.plan_value(
                            &mut self.ar,
                            site.t,
                            site.scope,
                            def.attr_name(),
                            d.attr_children(a),
                            def.ref_prop,
                        );
                        let node = self.rd.own_row(site.t, site.e).node;
                        match v {
                            // A group of several is no one value: a type
                            // mismatch, and the prop as if not written.
                            Ok(v) if self.rd.several_in_one(&mut self.ar, site.t, a, &v) => {
                                default(def.default, pi)
                            }
                            Ok(v) => {
                                let v = if component_type
                                    .prop_type(def.name)
                                    .is_some_and(PropType::is_number)
                                {
                                    let v = self.rd.number_of_text_ref(&mut self.ar, site.t, v);
                                    self.number_of_math_ref(site.t, v)
                                } else {
                                    v
                                };
                                let unwritten = Arg::Const(def.default);
                                let v = self.rd.or_default(&mut self.ar, site.t, v, unwritten);
                                self.read_at_site(site, v)
                            }
                            // Literal text that is no number: an error at
                            // the attribute, and the prop is as if it were
                            // not written (DIAGNOSTICS-2.8, #3075).
                            Err(Error::BadValue { text, .. })
                                if !text.is_empty()
                                    && node != NodeId::NONE
                                    && !self.rd.reads_values(d.attr_children(a)) =>
                            {
                                let attr = d.attr_name(a).to_string();
                                self.ar.error_at(node, &Error::BadNumber { attr, text });
                                default(def.default, pi)
                            }
                            Err(e) => return Err(e),
                        }
                    }
                    None => default(def.default, pi),
                },
                (None, PropFrom::Computed { .. }) if crate::compile::unread_derived(def) => {
                    Source::absent()
                }
                (None, PropFrom::Computed { op, args }) => Source::from_def(op, &args),
                (None, PropFrom::Children) => match &children.value {
                    // A mathInput's `prefill` stands in for blank children.
                    ChildValue::Blank => match def.attr.and_then(|a| site_attr(d, &sites, a)) {
                        // Several values where one is read: an error at
                        // it, and it is as if not written (LISTS-1.7).
                        Some((si, a))
                            if let node = self.rd.own_row(sites[si].t, sites[si].e).node
                                && let Some(error) = self.rd.attr_commas(node, a) =>
                        {
                            self.ar.error_at(node, &error);
                            default(def.default, pi)
                        }
                        Some((si, a)) => {
                            let site = &sites[si];
                            let v = match self.rd.try_value(
                                &mut self.ar,
                                site.t,
                                site.scope,
                                d.attr_children(a),
                                None,
                            )? {
                                Some(p) => p,
                                None => Source::math(self.rd.plan_math(
                                    &mut self.ar,
                                    site.t,
                                    site.scope,
                                    d.attr_children(a),
                                )?),
                            };
                            if self.rd.several_in_one(&mut self.ar, site.t, a, &v) {
                                default(def.default, pi)
                            } else {
                                self.read_at_site(site, v)
                            }
                        }
                        None => default(def.default, pi),
                    },
                    _ => {
                        // A type that declares `parseScientificNotation`
                        // (`<number>`) reads `1E3` as one number where it
                        // is on (VALUES-2.8, ADR 0104), at the nearest site
                        // that writes it.
                        let scientific = component_type
                            .def()
                            .attributes
                            .iter()
                            .any(|a| a.name == "parseScientificNotation")
                            && site_attr(d, &sites, "parseScientificNotation").is_some_and(
                                |(si, _)| {
                                    self.rd.attr_on(sites[si].node, "parseScientificNotation")
                                },
                            );
                        // And one that declares `format` (a
                        // `<clampNumber>`) reads its text as LaTeX where it
                        // says `latex`, as a `<math>`'s (ADR 0083).
                        let latex = component_type
                            .def()
                            .attributes
                            .iter()
                            .any(|a| a.name == "format")
                            && site_attr(d, &sites, "format").is_some_and(|(_, a)| {
                                self.rd
                                    .attr_text(a)
                                    .is_some_and(|f| f.trim().eq_ignore_ascii_case("latex"))
                            });
                        // A module attribute that is its content is read
                        // where it is written, from the module's parent
                        // (ADR 0117, #5761): an expression's references too.
                        let mut site = sites[child_site].clone();
                        if let Some(&first) = children.nodes.first()
                            && let Some((_, a)) = self.rd.module_attr(&self.ar, site.t, site.e)
                            && d.attr_children(a).contains(&first)
                        {
                            site.scope = self.rd.module_attr_scope(&self.ar, site.t, site.e);
                        }
                        let site = &site;
                        let source = match self.plan_choice_value(
                            site.t,
                            site.e,
                            site.scope,
                            &children,
                            component_type,
                            pi,
                            &mut hidden,
                        )? {
                            Some(source) => source,
                            None => match self.plan_counting(
                                site,
                                &children,
                                component_type,
                                &mut hidden,
                            )? {
                                Some(source) => source,
                                None => self.plan_value_children(
                                    site.t,
                                    site.e,
                                    site.scope,
                                    &children,
                                    TextRead { scientific, latex },
                                )?,
                            },
                        };
                        let source = self.read_at_site(site, source);
                        self.read_as_number(t, component_type, pi, source, &mut hidden, true)
                    }
                },
                // Wired by the build from the tree (ADR 0032, decision 4).
                (None, PropFrom::Aggregate(a)) => Source::aggregate(a),
                // Planned after the table, for every type (`plan_anchor`,
                // `plan_display`, `plan_hold_flags`, `plan_style_number`).
                (
                    None,
                    PropFrom::Anchor { .. } | PropFrom::Display | PropFrom::Hold | PropFrom::Style,
                ) => Source::absent(),
                // A table's list is its own props' points.
                (None, PropFrom::ListLen) => match component_type.list().map(|l| &l.points) {
                    Some(ListPoints::Table(points)) => Source::constant(points.len() as f64),
                    _ => {
                        return Err(Error::Internal(format!(
                            "<{}>'s `{}` is the length of a list only a planner gives",
                            component_type.tag(),
                            def.name
                        )));
                    }
                },
                // A table says what every prop is; only a function
                // plans a `by_planner` prop, or machinery (`by_machinery`).
                (None, PropFrom::ByPlanner) if by_machinery => Source::absent(),
                (None, PropFrom::ByPlanner) => {
                    return Err(Error::Internal(format!(
                        "<{}>'s `{}` is by_planner, and its type is planned from its table",
                        component_type.tag(),
                        def.name
                    )));
                }
            };
            // A copy with state starts a given value where its referent's
            // is when it is made, unless it writes the value itself (ADR
            // 0056).
            let source = if copy == CopyKind::CopyWithState && sites.len() > 1 {
                let own = sites[0].node;
                let writes = |name: Option<&str>| {
                    own != NodeId::NONE && name.is_some_and(|n| d.attr_peek(own, n).is_some())
                };
                let written = writes(def.bind)
                    || writes(def.attr)
                    || (matches!(def.from, PropFrom::Attribute) && writes(Some(def.attr_name())))
                    || (matches!(def.from, PropFrom::Children) && child_site == 0);
                if !written && is_seeded_leaf(&source) {
                    Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(
                        self.referent_port_arg(&sites[1], Port::table(pi)),
                    )))
                } else {
                    source
                }
            } else {
                source
            };
            // `valueOnBlank` (VALUES-2.5): the value, unless it would be
            // `＿`; then `valueOnNaN` (#2987): the value, unless it isn't a
            // number. A request writes through as before (INTERACTION-1.1).
            let mut source = source;
            for (name, op) in [
                ("valueOnBlank", OpSpec::BlankTo),
                ("valueOnNaN", OpSpec::NanTo),
            ] {
                // Read only where the type declares it: elsewhere it is
                // refused.
                if def.from != PropFrom::Children
                    || !component_type
                        .def()
                        .attributes
                        .iter()
                        .any(|k| k.name == name)
                {
                    continue;
                }
                let Some((si, a)) = site_attr(d, &sites, name) else {
                    continue;
                };
                let site = &sites[si];
                let fallback = self.rd.plan_value(
                    &mut self.ar,
                    site.t,
                    site.scope,
                    name,
                    d.attr_children(a),
                    None,
                )?;
                let fallback = if component_type
                    .prop_type(def.name)
                    .is_some_and(PropType::is_number)
                {
                    self.rd.number_of_text_ref(&mut self.ar, site.t, fallback)
                } else {
                    fallback
                };
                let fallback = self.read_at_site(site, fallback);
                let n = component_type.prop_defs().len();
                let held = Port::table(n + hidden.len());
                // A given value held behind its fallback is still the
                // reader's to write: saved state names it by the prop
                // (#2987).
                if matches!(
                    source,
                    Source::Leaf(Leaf::Given(_, _) | Leaf::GivenText(_) | Leaf::GivenMath(_))
                ) {
                    self.planned
                        .given
                        .entry((t, e))
                        .or_default()
                        .insert(GivenId::Attr(Attr::declared(def.name, u8::MAX), 0), held);
                }
                hidden.push(source);
                let fallback_port = Port::table(n + hidden.len());
                hidden.push(fallback);
                source = Source::computed(op, vec![held, fallback_port]);
            }
            props[Port::table(pi)] = Some(source);
        }
        let mut props = props.finish();
        props.extend(hidden);
        self.tables[t.index()].plans[e.index()].props = props;
        Ok(())
    }

    /// `source`, planned for prop `pi` of an element of `component_type`,
    /// as that prop reads it: where the prop is the number the type shows
    /// (a `<number>`'s value) and `source` a reference to what may be a
    /// math cell (an entry inside a handle, `$mi[2]`, `$f.maxima[1][2]`; a
    /// math list's entry, `$ml[3]`), the number that cell holds, its
    /// expression evaluated ([`Flow::ValueOf`], picked by the type pass as
    /// an operator's value is, ADR 0043), through a hidden port pushed on
    /// `hidden` after the table; a reference to a text, the number its
    /// text is (`SymKind::TextAsNumber`); otherwise `source` itself. A
    /// reference the records show is a number, a boolean, a point or a
    /// list is read as it is. With `content`, the reference is what the
    /// element holds, which reads a text math reads as no number as NaN
    /// (VALUES-2.8, #4335); an extend reads it as missing (REFERENCES-1.1).
    /// Math text of the imaginary unit (`i^2`) is evaluated by the engine:
    /// its number where that is real, NaN where it is complex.
    pub(super) fn read_as_number(
        &mut self,
        t: TemplateId,
        component_type: ComponentType,
        pi: usize,
        source: Source,
        hidden: &mut Vec<Source>,
        content: bool,
    ) -> Source {
        use crate::components::TextKind;
        let shows_number = matches!(
            component_type.text_kind(),
            Some(TextKind::Number(v)) if v == pi
        );
        // A prop the type declares a number (an `<integer>`'s value before
        // it is rounded), though not the one it shows.
        let declared_number = component_type
            .prop_defs()
            .get(pi)
            .and_then(|def| component_type.prop_type(def.name))
            .is_some_and(PropType::is_number);
        // A number only the engine finds: of math no operators compute
        // (`i^2`, -1, with `i` the imaginary unit; `sum(3, 4)`), and of a
        // list in brackets or a function's parentheses, its items there
        // (`($l, 7)`, `max($l)`; LISTS-2.9, #4315).
        if let Source::Flow(Flow::Math(id) | Flow::Symbol(id)) = source
            && (shows_number || declared_number)
            && (!self.ar.arena.is_numeric(id) || self.reads_list_in_brackets(t, id))
            // Not math no cell holds (a relation, `$n > 1`): no number, as
            // the current core has it.
            && self.engine_reads(id)
        {
            let held = Port::table(component_type.prop_defs().len() + hidden.len());
            hidden.push(Source::sym_expr(id, crate::program::Post::None));
            return Source::computed(OpSpec::Sym(crate::program::SymKind::Evaluate), vec![held]);
        }
        let Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) = source else {
            return source;
        };
        // A latex in one branch and a text in another: the math each is,
        // or an error where they are read by a name (#5615).
        let (p, source) = match self.latex_case_as_math(t, p) {
            Some(q) if shows_number || declared_number => (q, Source::reference(q)),
            _ => (p, source),
        };
        let kind = self.rd.ref_value_kind(&self.ar, t, p);
        let held = Port::table(component_type.prop_defs().len() + hidden.len());
        match kind {
            // A text is the number it writes, as math reads it, else
            // missing (REFERENCES-2.2; ADR 0064 §3).
            // One read as LaTeX (a `.latex` property, a `<text isLatex>`, a
            // `<latex>`; VALUES-2.7, #4336, #4516): the number the math it
            // writes is.
            Some(ValueKind::Text) if shows_number || declared_number => {
                if !content {
                    self.info_text_from_input(t, component_type, p);
                }
                hidden.push(source);
                let op = crate::program::OpSpec::Sym(crate::program::SymKind::TextAsNumber {
                    nan: content,
                    latex: self.rd.reads_latex(&self.ar, t, p, false),
                });
                Source::computed(op, vec![held])
            }
            // A math is the number it is, its handle no number (an
            // `<integer>` of `$a.submittedResponse`, CORE-REQUESTS row 184).
            None | Some(ValueKind::Math) if shows_number || declared_number => {
                hidden.push(source);
                Source::value_of(held, held)
            }
            _ => source,
        }
    }

    /// An info at the element of type `component_type` that extends `p`, the
    /// `text` or the `latex` of a math or a coordinate, where what a reader enters decides
    /// it: missing while that is no number (`doenet-i0053`,
    /// DIAGNOSTICS-2.9, #2852).
    fn info_text_from_input(&mut self, t: TemplateId, component_type: ComponentType, p: RefId) {
        let RefPlan { prop, node: m, .. } = &self.ar.refs[p.index()];
        let m = *m;
        if prop.is_none() || m == NodeId::NONE || !self.input_written {
            return;
        }
        let Some((rt, x)) = self.rd.read_target(&self.ar, t, p) else {
            return;
        };
        // A number's is one, and a text input's own text is said where it
        // is extended by name.
        let of = self.rd.referent_row(rt, x).component_type;
        let other = matches!(
            PropType::Is(of).value_kind(),
            Some(ValueKind::Number | ValueKind::Text | ValueKind::Boolean)
        ) || crate::components::inputs::text_input::starts_as_prefill(of);
        if other || !self.rd.reads_an_input(t, ElemId::from_index(0), &[m]) {
            return;
        }
        let message = format!(
            "`${}` is read from what a reader enters: while that is no number, this `<{}>` is missing.",
            self.rd.dast.macro_written(m),
            component_type.tag()
        );
        let at = self.rd.extend_mark(m);
        self.ar.warn(at, "doenet-i0053", &message);
    }

    /// What reads, as a math, the one component reference `p` names in
    /// each branch, a latex in one and a text in another: the math made in
    /// each, or, by a name, nothing, with an error at it. None for any other.
    fn latex_case_as_math(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        if let Some(error) = self.rd.latex_beside_text(&self.ar, t, p) {
            self.ar.error_at(self.ar.refs[p.index()].node, &error);
            return Some(self.nothing_ref(p));
        }
        let types = self.rd.chosen_types(&self.ar, t, p);
        if !crate::components::types::latex_among_texts(&types) {
            return None;
        }
        let mut whole = self.ar.refs[p.index()].clone();
        whole.steps.pop();
        let whole = self.ar.push_ref(whole);
        self.rd.cases_in_math(&mut self.ar, t, whole)
    }

    /// `source`, a value read where a number is: one reference to a math
    /// (a math input's `immediateValue`, an answer's `submittedResponse`)
    /// the number it evaluates to, never its handle read as a number
    /// (CORE-REQUESTS row 184); where the cell holds a number, the build
    /// reads it as it is. Anything else is `source` itself.
    fn number_of_math_ref(&self, t: TemplateId, source: Source) -> Source {
        match source {
            Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole)))
                if self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Math) =>
            {
                Source::op(
                    OpSpec::Sym(crate::program::SymKind::Evaluate),
                    vec![Arg::Ref(p, Sel::Whole)],
                )
            }
            source => source,
        }
    }

    /// A 0/1 attribute of an element of `component_type` written as an
    /// expression (`hide="!$h"`, `hide="$a > 2"`, ATTRIBUTES-1.3, ADR 0113): a
    /// condition, as a `<boolean>`'s content is, through hidden ports
    /// pushed on `hidden` after the table, each read from `site`. Like a
    /// `<boolean>` of more than one reference, it takes no write.
    pub(super) fn plan_attr_condition(
        &mut self,
        site: &AttrSite,
        component_type: ComponentType,
        nodes: &[NodeId],
        hidden: &mut Vec<Source>,
    ) -> Result<Source> {
        let n_ports = component_type.prop_defs().len() + hidden.len();
        let (port, made) =
            self.plan_condition_after(site.t, site.scope, component_type, n_ports, nodes)?;
        for source in made {
            let source = self.read_at_site(site, source);
            hidden.push(source);
        }
        Ok(Source::own(port))
    }

    /// A condition over `nodes`, planned from `scope`, for an element of
    /// `component_type` whose plan has `n_ports` ports: the port holding
    /// it, and the hidden ports to push after those to make it.
    pub(super) fn plan_condition_after(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        component_type: ComponentType,
        n_ports: usize,
        nodes: &[NodeId],
    ) -> Result<(Port, Vec<Source>)> {
        let mut wiring = ElemWiring::of(component_type);
        let n_table = component_type.prop_defs().len();
        for _ in n_table..n_ports {
            wiring.hidden(Source::constant(0.0));
        }
        let port = self.plan_condition(t, scope, &mut wiring, nodes)?;
        Ok((port, wiring.hidden_after(n_ports - n_table)))
    }

    /// Whether attribute `a` is an expression: neither literal text nor
    /// one reference.
    pub(super) fn is_attr_expression(&self, a: AttrId) -> bool {
        self.rd.attr_text(a).is_none() && self.rd.single_macro(a).is_none()
    }

    /// Children or an attribute read as a value ([`ValueChildren`]), not
    /// blank: a reference, a literal, or math text. A literal is a value
    /// slot.
    /// The type of what reference `p`, planned from template `t`, names
    /// whole, when it is a component with no value of its own a value tag
    /// can read: an object or content with no default prop and no math it
    /// stands in as (`boolean::valueless`), not a response.
    fn valueless_referent(&self, t: TemplateId, p: RefId) -> Option<ComponentType> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.node == NodeId::NONE {
            return None;
        }
        let ty = self.rd.ref_target_type(&self.ar, t, p).ok().flatten()?;
        crate::components::values::boolean::valueless_but_in_math(ty).then_some(ty)
    }

    /// The type of what reference `p` names, when it is a label or other
    /// content that shows its text, or a group of one of those alone.
    fn names_label_alone(&mut self, t: TemplateId, p: RefId) -> Option<ComponentType> {
        let p = self.rd.stand_in_plan(&mut self.ar, t, p).unwrap_or(p);
        self.rd.names_what_shows_its_text(&self.ar, t, p)
    }

    /// The type of what reference `p` names whole, when it is a function.
    fn function_referent(&self, t: TemplateId, p: RefId) -> Option<ComponentType> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.node == NodeId::NONE {
            return None;
        }
        let ty = self.rd.ref_target_type(&self.ar, t, p).ok().flatten()?;
        ty.plays(crate::components::Role::Function).then_some(ty)
    }

    pub(super) fn plan_value_children(
        &mut self,
        t: TemplateId,
        e: ElemId,
        scope: ElemId,
        v: &ValueChildren,
        read: TextRead,
    ) -> Result<Source> {
        // A `<number>` reads a boolean only where the author asks for 1 or
        // 0 (`convertBoolean`, VALUES-1.4); elsewhere a boolean is a type mix.
        let el = self.rd.own_row(t, e);
        let shows_number = matches!(
            el.component_type.text_kind(),
            Some(crate::components::TextKind::Number(_))
        );
        let convert_boolean = shows_number && self.counts_booleans(t, e);
        Ok(match &v.value {
            // Nor is it a number a test of one (an `<isNumber>`) finds.
            ChildValue::Reference(p)
                if (shows_number
                    || matches!(
                        el.component_type.text_kind(),
                        Some(crate::components::TextKind::Boolean(_))
                    ))
                    && !convert_boolean
                    && self.rd.ref_value_kind(&self.ar, t, *p) == Some(ValueKind::Boolean) =>
            {
                let node = self.ar.refs[p.index()].node;
                let message = boolean_as_number(&self.rd.dast.macro_display(node));
                self.ar.type_mix(node, &message)
            }
            // A component with no value a value tag reads (a `<line>`, an
            // `<ion>`): the blank, with a warning at the reference
            // (VALUES-1.3, #4513), as a `<boolean>` reads it false.
            ChildValue::Reference(p)
                if let Some(ty) = self.valueless_referent(t, *p).or_else(|| {
                    // A function is no number either, its formula a math
                    // (#4513), nor is a label, its text a text's (#4976).
                    shows_number
                        .then(|| {
                            self.function_referent(t, *p)
                                .or_else(|| self.names_label_alone(t, *p))
                        })
                        .flatten()
                }) =>
            {
                let node = self.ar.refs[p.index()].node;
                let shown = format!("${}", self.rd.dast.macro_display(node));
                let message = if self.rd.dast.is_macro(node) {
                    format!(
                        "{shown} is a <{}>, which has no value a <{}> can read. To read one of its properties, name it, as {shown}.prop",
                        ty.tag(),
                        el.component_type.tag(),
                    )
                } else {
                    crate::compile::read::no_value_in_math(ty)
                };
                self.ar.type_mix(node, &message)
            }
            // A point is no number: a type mix (VALUES-1.4, #3311), where
            // the JS core's NaN is silent (#3372).
            ChildValue::Reference(p)
                if shows_number
                    && self.rd.ref_value_kind(&self.ar, t, *p) == Some(ValueKind::Point) =>
            {
                let node = self.ar.refs[p.index()].node;
                let shown = format!("${}", self.rd.dast.macro_display(node));
                let mut message = format!("{shown} is a point, not a number.");
                // A property (`$c.center`) has no `x` to name after it.
                if self.rd.dast.is_macro(node) && self.rd.dast.macro_path(node).len() == 1 {
                    message += &format!(" To read one of its coordinates, write {shown}.x");
                }
                self.ar.type_mix(node, &message)
            }
            // A list, a repeat, a select of several or a group holding a repeat
            // is several (a list whatever its count, #4458), and so is what a
            // collect gathers, not the one value a `<number>` reads: a type
            // mismatch, the blank (LISTS-1.7, #3015), as in a math.
            ChildValue::Reference(p)
                if shows_number
                    && (self.rd.names_several_whole(&self.ar, t, *p)
                        || self.rd.names_a_collect(&self.ar, t, *p)
                        || self.rd.names_a_list_prop(&self.ar, t, *p)
                        || self.rd.names_a_list_value(&self.ar, t, *p)) =>
            {
                let node = self.ar.refs[p.index()].node;
                let message = list_in_math(&self.rd.dast.macro_display(node));
                self.ar.type_mix(node, &message)
            }
            // A group of several is read as its content (PLACEMENT-1.1):
            // math text of it.
            ChildValue::Reference(p) if self.rd.group_of_several(&self.ar, t, *p).is_some() => {
                Source::math(self.rd.plan_math(&mut self.ar, t, scope, &v.nodes)?)
            }
            // A boolean counted as 1 or 0: a `hide` not given is 0.
            ChildValue::Reference(p)
                if shows_number && let Some(p) = self.ar.own_hide_as_number(*p) =>
            {
                Source::reference(p)
            }
            // Any other: it takes 1 or 0 alone, the only values that say
            // which it is (#3506).
            ChildValue::Reference(p)
                if convert_boolean
                    && self.rd.ref_value_kind(&self.ar, t, *p) == Some(ValueKind::Boolean) =>
            {
                Source::op(OpSpec::CountedBoolean, vec![Arg::Ref(*p, Sel::Whole)])
            }
            // A list of no entries is the missing value where one value is
            // read (ADR 0041, decision 5; ADR 0046); an entry past a list's
            // end reads it through the reference.
            ChildValue::Reference(p) => {
                if shows_number && let Some(text) = self.written_in_math(t, *p) {
                    self.warn_if_complex(self.ar.refs[p.index()].node, &text);
                }
                match self.splice(t, e, *p) {
                    super::lists::Splice::Entries(0) => Source::constant(crate::program::MISSING),
                    _ => Source::reference(*p),
                }
            }
            // `true` and `false` are words only a boolean, and a number
            // that counts booleans (`convertBoolean`), reads as 1 and 0
            // (VALUES-1.4); a number reads them as a math does, so it is
            // NaN (VALUES-2.8), as the current core's.
            ChildValue::Text { text, .. }
                if literal_value(text.trim()).is_some()
                    && !(shows_number
                        && !convert_boolean
                        && ["true", "false"]
                            .iter()
                            .any(|w| text.trim().eq_ignore_ascii_case(w))) =>
            {
                literal_value(text.trim()).expect("a literal")
            }
            // A number written as arithmetic on constants (`-4pi`, `2+3`)
            // depends on nothing: it is its own value, which a change sets
            // as it sets one written as a number (#4157).
            ChildValue::Text { text, .. }
                if shows_number
                    && !read.latex
                    && !read.scientific
                    && let Some(x) = super::display::constant_math(text) =>
            {
                // One with no real value takes a change too (#5997).
                if x.is_nan() {
                    self.warn_if_complex(el.node, text);
                }
                Source::given(if x.is_nan() { f64::NAN } else { x })
            }
            // Not a single literal or reference: math text.
            _ => {
                let was = std::mem::replace(&mut self.ar.booleans_in_math, convert_boolean);
                // A `<number>` is one value: a list in it outside brackets
                // is a type mismatch, as in a `<math>` (LISTS-1.7, #4458).
                let one_value = self.ar.one_value_math;
                self.ar.one_value_math |= shows_number;
                let r = if read.latex {
                    let opts = crate::sym::ParseOpts {
                        latex: true,
                        scientific: read.scientific,
                        ..Default::default()
                    };
                    self.rd
                        .own_math_text(&v.nodes, MathRead { opts: Some(opts) })
                        .and_then(|mt| self.rd.parse_math_text(&mut self.ar, t, scope, &mt))
                } else if read.scientific {
                    self.rd
                        .scientific_math_text(&v.nodes)
                        .and_then(|mt| self.rd.parse_math_text(&mut self.ar, t, scope, &mt))
                } else {
                    self.rd.plan_math(&mut self.ar, t, scope, &v.nodes)
                };
                self.ar.booleans_in_math = was;
                self.ar.one_value_math = one_value;
                if shows_number && let ChildValue::Text { text, .. } = &v.value {
                    self.warn_if_complex(el.node, text);
                }
                match r {
                    // What an action writes that no math is, it can never
                    // write: an error there (ACTIONS-1.3, #3190).
                    Err(error @ Error::BadMath { .. })
                        if el.component_type.def().triggers.is_some() =>
                    {
                        return Err(error);
                    }
                    // The author's math that doesn't parse is a warning,
                    // and the value the blank (VALUES-1.2, DIAGNOSTICS-2.2).
                    Err(error @ Error::BadMath { .. }) if el.node != NodeId::NONE => {
                        self.ar
                            .warn_with(el.node, error.code(), &error.to_string(), error.args());
                        Source::constant(crate::program::MISSING)
                    }
                    Ok(id)
                        if shows_number
                            && let ChildValue::Text { text, .. } = &v.value
                            && (self.ar.arena.names_a_variable(id)
                                || crate::sym::engine::is_complex_constant(text)) =>
                    {
                        // `x` is no number, which a change sets all the
                        // same (INTERACTION-1.2, #5997).
                        Source::given(f64::NAN)
                    }
                    r => Source::math(r?),
                }
            }
        })
    }

    /// The text the `<math>` reference `p` names whole is written with, where
    /// text is all it holds.
    fn written_in_math(&self, t: TemplateId, p: RefId) -> Option<String> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (rt, x) = self.rd.read_target(&self.ar, t, p)?;
        let el = self.rd.own_row(rt, x);
        let d = self.rd.dast;
        let math = matches!(
            el.component_type.text_kind(),
            Some(crate::components::TextKind::Math(..))
        ) && el.component_type.def().children.kind
            == crate::components::ChildrenKind::Math;
        if !math || el.node == NodeId::NONE {
            return None;
        }
        let kids = d.children(el.node);
        kids.iter()
            .all(|&n| d.kind(n) == NodeKind::Text)
            .then(|| kids.iter().map(|&n| d.str(n)).collect())
    }

    /// Warns at `node`, a number, where the constant `text` it holds is a
    /// complex number (`1+i`, `sqrt(-4)`): a number here holds a real one
    /// alone, so it is NaN, where the current core keeps it (#3501).
    fn warn_if_complex(&mut self, node: NodeId, text: &str) {
        if node == NodeId::NONE || !crate::sym::engine::is_complex_constant(text) {
            return;
        }
        let message = format!(
            "`{}` is a complex number, which a number in this core doesn't hold yet, so it is NaN. A <math> holds one",
            text.trim()
        );
        self.ar.warn(node, "cells-unsupported", &message);
    }

    /// Whether element `e` is written to count booleans as 1 or 0
    /// (`convertBoolean`, VALUES-1.4), itself or, in one that extends or
    /// copies another, by the nearest that writes it (#4543).
    fn counts_booleans(&mut self, t: TemplateId, e: ElemId) -> bool {
        let row = self.rd.own_row(t, e);
        let (node, extend) = (row.node, row.extend);
        if node == NodeId::NONE {
            return false;
        }
        if self.rd.dast.attr(node, "convertBoolean").is_some() {
            return self.rd.attr_on(node, "convertBoolean");
        }
        let named = |p: &RefId| self.ar.refs[p.index()].prop.is_none();
        let Some(sites) = extend.filter(named).and_then(|p| self.copy_sites(t, e, p)) else {
            return false;
        };
        site_attr(self.rd.dast, &sites, "convertBoolean")
            .is_some_and(|(i, _)| self.rd.attr_on(sites[i].node, "convertBoolean"))
    }

    /// The value of a number whose content, at `site`, writes booleans it
    /// counts as 1 or 0 (`plan_counted`); `None` for any other content.
    fn plan_counting(
        &mut self,
        site: &AttrSite,
        v: &ValueChildren,
        component_type: ComponentType,
        hidden: &mut Vec<Source>,
    ) -> Result<Option<Source>> {
        let node = self.rd.own_row(site.t, site.e).node;
        if matches!(v.value, ChildValue::Reference(_))
            || !matches!(
                component_type.text_kind(),
                Some(crate::components::TextKind::Number(_))
            )
            || !self.counts_booleans(site.t, site.e)
        {
            return Ok(None);
        }
        match self.plan_counted(site.t, site.scope, &v.nodes, component_type, hidden) {
            // As math that doesn't parse (VALUES-1.2, DIAGNOSTICS-2.2).
            Err(error @ Error::BadMath { .. }) => {
                self.ar
                    .warn_with(node, error.code(), &error.to_string(), error.args());
                Ok(Some(Source::constant(crate::program::MISSING)))
            }
            r => r,
        }
    }

    /// Whether the engine reads the text of expression `id` as math a cell
    /// holds: not a relation, logic or a log with a base.
    fn engine_reads(&self, id: ExprId) -> bool {
        self.ar.sym_text.get(&id).is_some_and(|text| {
            text.parse_tree::<RefId>(self.rd.dast, &mut crate::sym::Engine::new())
                .is_ok()
        })
    }

    /// Whether expression `id`, of math text read from template `t`, reads
    /// a list in brackets, where it is its items (LISTS-2.9).
    pub(super) fn reads_list_in_brackets(&self, t: TemplateId, id: ExprId) -> bool {
        // Most documents have none: no list of leaves is made for them.
        if self.ar.list_brackets.is_empty() {
            return false;
        }
        let mut leaves = Vec::new();
        self.ar.arena.cell_leaves(id, &mut leaves);
        (leaves.into_iter()).any(|p| self.is_list_in_brackets(t, p))
    }

    /// Whether reference `p` is a list, a repeat or a collect in brackets
    /// or a function's parentheses.
    pub(super) fn is_list_in_brackets(&self, t: TemplateId, p: RefId) -> bool {
        self.ar.list_brackets.contains_key(&p)
            && (self.rd.names_a_list_value(&self.ar, t, p)
                || self.rd.names_iterations(&self.ar, t, p, false)
                || self.rd.names_a_collect(&self.ar, t, p))
    }

    /// A value whose children are one reactive choice and nothing else,
    /// built as its component (`<integer><conditionalContent><case
    /// condition="…">$a</case><else>$b</else></conditionalContent></integer>`,
    /// [`is_value_choice`](crate::compile::read::SourceReader::is_value_choice)):
    /// the value of the case shown, each case's content read as the
    /// element's children are, picked by the choice's `choice`, and the
    /// missing value while none holds. None for any other children, and
    /// for a choice whose cases hold elements of their own: read from
    /// here, a reference couldn't reach what a case holds.
    #[allow(clippy::too_many_arguments)]
    fn plan_choice_value(
        &mut self,
        t: TemplateId,
        e: ElemId,
        scope: ElemId,
        v: &ValueChildren,
        component_type: ComponentType,
        pi: usize,
        hidden: &mut Vec<Source>,
    ) -> Result<Option<Source>> {
        let d = self.rd.dast;
        let mut content = v.nodes.iter().copied().filter(|&n| match d.kind(n) {
            NodeKind::Text => !d.str(n).trim().is_empty(),
            _ => true,
        });
        let (Some(n), None) = (content.next(), content.next()) else {
            return Ok(None);
        };
        let Some(k) = self.rd.value_elem(t, n) else {
            return Ok(None);
        };
        let row = self.rd.own_row(t, k);
        let Body::Choice(cid) = row.body else {
            return Ok(None);
        };
        let def = self.rd.choice(cid);
        if !def.reactive || def.branches.len() + 2 > crate::limits::MAX_VEC_IN {
            return Ok(None);
        }
        // Each case's content, as written: the cases' (`<case>`, `<else>`),
        // or the choice's own for one with a `condition` of its own.
        let branches: Vec<Vec<NodeId>> =
            if def.branches.len() == 1 && d.attr_peek(n, "condition").is_some() {
                vec![d.children(n).to_vec()]
            } else {
                d.children(n)
                    .iter()
                    .copied()
                    .filter(|&c| d.kind(c) == NodeKind::Element)
                    .map(|c| d.children(c).to_vec())
                    .collect()
            };
        if branches.len() != def.branches.len() {
            return Ok(None);
        }
        // A named element in a case is the case's own, which a reference
        // from here can't reach.
        fn names_any(d: &crate::dast::Dast, nodes: &[NodeId]) -> bool {
            nodes.iter().any(|&c| {
                d.kind(c) == NodeKind::Element
                    && (d.attr_peek(c, "name").is_some() || names_any(d, d.children(c)))
            })
        }
        if branches.iter().any(|b| names_any(d, b)) || self.rd.cases_hold_elements(cid) {
            return Ok(None);
        }
        let base = component_type.prop_defs().len();
        let port = |hidden: &mut Vec<Source>, source: Source| {
            hidden.push(source);
            Port::table(base + hidden.len() - 1)
        };
        let ty = row.component_type;
        let choice = self.ar.push_ref(RefPlan::made(
            0,
            vec![Step::Elem(k)],
            RefProp::named(ty, "choice"),
            RefDisplay::Spelled(format!("<{}>", ty.tag()).into()),
        ));
        let pick = port(
            hidden,
            Source::op(
                OpSpec::Add,
                vec![Arg::Ref(choice, Sel::Whole), Arg::Const(1.0)],
            ),
        );
        let mut args = vec![
            pick,
            port(hidden, Source::constant(crate::program::MISSING)),
        ];
        for nodes in &branches {
            let value = self
                .rd
                .value_children(&mut self.ar, t, scope, nodes.clone())?;
            let source = self.plan_value_children(t, e, scope, &value, TextRead::default())?;
            let source = self.read_as_number(t, component_type, pi, source, hidden, true);
            args.push(port(hidden, source));
        }
        let n = crate::limits::byte(args.len() - 1);
        Ok(Some(Source::vector(VecOp::Choose { n }, args)))
    }

    /// Replace cell leaves that name a `<math>` element of this template
    /// with that math's own expression, as parsed, when it has free
    /// symbols, for element `e`'s plan. The reference is then in no source
    /// of the plan, so each math inlined is a recorded read of `e`'s (ADR
    /// 0050, decision 2's third row): a math that is a box boxes `e`, the
    /// math its cause.
    pub(super) fn inline_symbolic_maths(
        &mut self,
        t: TemplateId,
        e: ElemId,
        id: ExprId,
    ) -> Result<ExprId> {
        self.inline_maths(t, e, id, &mut Vec::new())
    }

    /// `inline_symbolic_maths`, with the maths being inlined around `id`:
    /// one reached again (two maths naming each other) is left a cell.
    fn inline_maths(
        &mut self,
        t: TemplateId,
        e: ElemId,
        id: ExprId,
        inlining: &mut Vec<ElemId>,
    ) -> Result<ExprId> {
        let expr = self.ar.arena.get(id).clone();
        Ok(match expr {
            Expr::Cell(p) => {
                let plan = &self.ar.refs[p.index()];
                let is_value = plan.prop.is_none_or(|pr| pr.is("value"));
                let Some(target) = (is_value)
                    .then(|| self.rd.plan_elem_target(&self.ar, t, p))
                    .flatten()
                else {
                    return Ok(id);
                };
                // Every `<math>` is parsed before planning; one that did not parse is
                // left a cell, its error its own.
                let Some(Ok(ParsedMath::Expr(inner))) = self.parsed.math(t, target) else {
                    return Ok(id);
                };
                let inner = *inner;
                if inlining.contains(&target) {
                    return Ok(id);
                }
                let mut syms = Vec::new();
                self.ar.arena.symbols(inner, &mut syms);
                if syms.is_empty() {
                    return Ok(id);
                }
                // Its expression stands where the reference stood: the
                // read the plan no longer shows.
                self.rd.referent_type(
                    &self.ar,
                    self.boxes.visible(&self.tables),
                    &mut self.planned.reads,
                    t,
                    e,
                    p,
                )?;
                inlining.push(target);
                let inlined = self.inline_maths(t, e, inner, inlining);
                inlining.pop();
                inlined?
            }
            // An operator's text is its own: nothing inlines into it.
            Expr::Num(_) | Expr::Sym(_) | Expr::Operator(_) | Expr::Shape(_) | Expr::Written(_) => {
                id
            }
            Expr::Neg(a) => {
                let a = self.inline_maths(t, e, a, inlining)?;
                self.ar.arena.push(Expr::Neg(a))
            }
            Expr::Call(f, args) => {
                let args = args
                    .into_iter()
                    .map(|a| self.inline_maths(t, e, a, inlining))
                    .collect::<Result<_>>()?;
                self.ar.arena.push(Expr::Call(f, args))
            }
            Expr::Add(a, b)
            | Expr::Sub(a, b)
            | Expr::Mul(a, b)
            | Expr::Div(a, b)
            | Expr::Pow(a, b) => {
                let (na, nb) = (
                    self.inline_maths(t, e, a, inlining)?,
                    self.inline_maths(t, e, b, inlining)?,
                );
                self.ar.arena.push(expr.with_operands(na, nb))
            }
        })
    }
}

/// Whether `source` is a given value a copy with state seeds from its
/// referent's (ADR 0056): a given leaf, a coordinate written as a symbol, or a seed of its own.
pub(super) fn is_seeded_leaf(source: &Source) -> bool {
    matches!(source, Source::Flow(Flow::Symbol(_)))
        || matches!(
            source,
            Source::Leaf(
                Leaf::Given(_, _)
                    | Leaf::GivenText(_)
                    | Leaf::GivenMath(_)
                    | Leaf::Scope(
                        ScopeConst::SeedEntry(..) | ScopeConst::SeedOf(_) | ScopeConst::SeedOr(..)
                    )
            )
        )
}

/// How a value's own text is read where its type says more than a
/// value's default: `parseScientificNotation` (`1E3` one number) and
/// `format="latex"`, as a `<math>`'s (ADR 0083, 0104).
#[derive(Clone, Copy, Default)]
pub(super) struct TextRead {
    pub(super) scientific: bool,
    pub(super) latex: bool,
}

#[cfg(test)]
mod tests {
    use crate::testing::dast::{document, el, load, mac};
    use crate::testing::{prop_value as value, request_prop as request};

    #[test]
    fn a_bare_copy_is_its_referent() {
        let mut doc = load(document([
            el("testValue").name("v").attr("value", "3"),
            el("testValue").name("w").attr("extend", mac("v")),
        ]))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(
            (value(&doc, "w.value"), value(&doc, "w.double")),
            (3.0, 6.0)
        );
        assert!(request(&mut doc, "w.value", 4.0).dropped.is_empty());
        assert_eq!(value(&doc, "v.value"), 4.0);
        request(&mut doc, "v.value", 1.0);
        assert_eq!(
            (value(&doc, "w.value"), value(&doc, "w.double")),
            (1.0, 2.0)
        );
    }

    #[test]
    fn an_own_attribute_is_the_copys() {
        let mut doc = load(document([
            el("testValue").name("v").attr("value", "3"),
            el("testValue")
                .name("w")
                .attr("extend", mac("v"))
                .attr("value", "5"),
        ]))
        .unwrap();
        assert_eq!(
            (value(&doc, "w.value"), value(&doc, "w.double")),
            (5.0, 10.0)
        );
        request(&mut doc, "w.value", 6.0);
        assert_eq!((value(&doc, "w.value"), value(&doc, "v.value")), (6.0, 3.0));
        request(&mut doc, "v.value", 2.0);
        assert_eq!((value(&doc, "w.value"), value(&doc, "v.value")), (6.0, 2.0));
    }

    #[test]
    fn a_defaulted_referent_is_shared() {
        let mut doc = load(document([
            el("testValue").name("v"),
            el("testValue").name("w").attr("extend", mac("v")),
        ]))
        .unwrap();
        assert_eq!(value(&doc, "w.value"), 0.0);
        request(&mut doc, "w.value", 7.0);
        assert_eq!(value(&doc, "v.value"), 7.0);
    }
}
