//! Number display settings, as planned: `displayDigits` and the others
//! ([`PropFrom::Display`]), for every type that has them, whatever its
//! planner (ADR 0058).

use super::Planning;
use super::copies::AttrSite;
use crate::compile::ir::record::is_list_whole;
use crate::compile::*;
use crate::components::Collection;
use crate::fmath;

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
            let Some(choices) = def.choices.filter(|_| def.echo.is_none()) else {
                continue;
            };
            let plan = &self.tables[t.index()].plans[e.index()];
            if !plan.props.get(pi).is_some_and(is_absent) {
                continue;
            }
            // Read from what a reader enters: an info at it, at load
            // (DIAGNOSTICS-2.9, #4210).
            self.info_setting_from_input(t, e, def.name, choices, choice_value(choices[0]));
            let written = if node == NodeId::NONE {
                None
            } else {
                d.attr(node, def.name)
            };
            // A copy's is its source's written again, reading what was
            // copied with it (COPIES-1.4, COPIES-1.9).
            let site = match self.tables[t.index()].plans[e.index()]
                .extend
                .or(self.rd.own_row(t, e).extend)
            {
                Some(p) if written.is_none() && self.rd.own_row(t, e).copy.unlinked() => {
                    self.copy_sites(t, e, p).and_then(|sites| {
                        super::copies::site_attr(d, &sites, def.name)
                            .map(|(i, a)| (sites[i].clone(), a))
                    })
                }
                _ => None,
            };
            if let Some((site, a)) = site {
                let warnings = self.ar.warnings.len();
                let source = self.plan_setting(t, e, a, def.name, choices, Some(&site))?;
                // Reported where it is written.
                self.ar.warnings.truncate(warnings);
                self.tables[t.index()].plans[e.index()].props[pi] = source;
                continue;
            }
            let source = match (written, self.setting_referent(t, e, pi)) {
                (Some(a), _) => self.plan_setting(t, e, a, def.name, choices, None)?,
                // What it doesn't write is its referent's (REFERENCES-1.5),
                // with the spacings a grid may be.
                (None, Some(p)) => {
                    if let Some((xs, ys)) = spacing_props(choices) {
                        for name in [xs, ys] {
                            if let Some(k) = component_type.prop_index(name) {
                                self.tables[t.index()].plans[e.index()].props[k] =
                                    Source::port_of(p, k);
                            }
                        }
                    }
                    Source::port_of(p, pi)
                }
                (None, None) => self.choice_text(choice_value(choices[0])),
            };
            self.tables[t.index()].plans[e.index()].props[pi] = source;
        }
        if component_type.is_input() {
            self.plan_value_defaults(component_type);
        }
        // An attribute echoed as a prop (ADR 0124): what the element
        // writes, else what its extend's referent gave, else the default.
        // Peeked, not read: an echo is no reading of the attribute, so one
        // the type's planner does not act on is still refused (ADR 0021).
        let mut told = crate::fx::HashSet::default();
        for (pi, def) in component_type.prop_defs().iter().enumerate() {
            let Some(default) = def.echo else {
                continue;
            };
            if let Some(choices) = def.choices
                && told.insert(def.name)
            {
                self.info_setting_from_input(t, e, def.name, choices, default);
            }
            // A size that can't be read is an error at it, read as not
            // written (DIAGNOSTICS-2.8, #4020).
            let bad_size = (matches!(def.name, "width" | "height") && node != NodeId::NONE)
                .then(|| d.attr_peek(node, def.name))
                .flatten()
                .and_then(|a| self.rd.attr_text(a))
                .filter(|text| crate::program::text_ops::read_size(text).is_none());
            if let Some(text) = &bad_size {
                self.ar.error_at(
                    node,
                    &Error::BadSize {
                        attr: def.name.into(),
                        text: text.trim().into(),
                    },
                );
            }
            // One the document never reads is the missing value (ADR 0127).
            if crate::compile::unread_derived(def) {
                continue;
            }
            // What the one shown says, of those a case or an option holds
            // (#5918).
            let of_cases = self.rd.attrs_of_cases(t, e);
            if let Some(&(_, q)) = of_cases.iter().find(|(name, _)| name == def.name) {
                self.tables[t.index()].plans[e.index()].props[pi] = self.rd.shown_attr(t, e, q);
                continue;
            }
            // As below, one refused for a reference is not written.
            let written = if node == NodeId::NONE || bad_size.is_some() {
                None
            } else {
                d.attr_peek(node, def.name).filter(|&a| {
                    self.rd.attr_text(a).is_some()
                        || !crate::dast::written_literally(d.attr_name(a))
                })
            };
            let plan = &self.tables[t.index()].plans[e.index()];
            if written.is_none() && !plan.props.get(pi).is_some_and(is_absent) {
                continue;
            }
            // One written as a reference that the type's planner follows
            // (a math's `simplify`, #3010) is read back as it planned it.
            if written.is_some_and(|a| self.rd.attr_text(a).is_none())
                && !plan.props.get(pi).is_none_or(is_absent)
            {
                continue;
            }
            // One the planner holds as state, for a write to set (#4554).
            if matches!(plan.props.get(pi), Some(Source::Leaf(Leaf::Given(..)))) {
                continue;
            }
            let kind = component_type
                .prop_type(def.name)
                .and_then(|ty| ty.value_kind());
            let source = match written {
                Some(a) => match self.rd.attr_text(a) {
                    Some(text) if def.choices.is_some() => {
                        let picked =
                            pick_choice(def.choices.unwrap_or(&[]), &text).unwrap_or(default);
                        self.choice_text(picked)
                    }
                    Some(text) => self.echo_literal(kind, &text),
                    // A reference in one of words: the word it stands for
                    // (ATTRIBUTES-1.4, #5714).
                    None => match def.choices {
                        Some(choices) => self.plan_echo_setting(t, e, a, def.name, choices)?,
                        // A layout's (`colNum`, a tabular's `width`): the
                        // text of what is written together (#4032).
                        None if kind == Some(ValueKind::Text)
                            && crate::components::containers::layout::lays_out(component_type) =>
                        {
                            self.echo_joined(t, e, a)?
                        }
                        None => self.echo_reference(t, e, a, def.name, kind)?,
                    },
                },
                None => self.echo_literal(kind, default),
            };
            self.tables[t.index()].plans[e.index()].props[pi] = source;
        }
        // An attribute echoed where a reference reads it, no port of the
        // type's (ADR 0127): what the element writes, in a hidden port, in
        // a document that reads a prop of its name; what it does not
        // write is its referent's or the default, read by the reference.
        // The defaults of the rows a list makes, which no element plans
        // (`$l[2].draggable`, #4378).
        if let Some(made) = component_type.entry_row() {
            let made = if component_type.row_as_math(made) {
                Role::MathValue.ty()
            } else {
                made
            };
            for (op, row) in crate::components::derived::echoes_of(made) {
                if let Some(echo) = row.echo
                    && crate::compile::name_read(row.name)
                {
                    self.plan_echo_default(op, echo);
                }
            }
        }
        for (op, row) in crate::components::derived::echoes_of(component_type) {
            let Some(echo) = row.echo else {
                continue;
            };
            // A container's display setting that no value gives is read from
            // what is written ([`Self::container_settings`]).
            let of_container = echo.drawn
                && (crate::document::DISPLAY_SETTINGS
                    .iter()
                    .zip(self.settings_said))
                .any(|(name, said)| {
                    *name == row.name
                        && !(said
                            && node != NodeId::NONE
                            && d.attr_peek(node, name)
                                .is_some_and(|a| self.rd.attr_text(a).is_none()))
                });
            if of_container {
                continue;
            }
            if let Some(choices) = echo.choices
                && echo.specified.is_none()
                && told.insert(row.name)
            {
                self.info_setting_from_input(t, e, row.name, choices, echo.default);
            }
            // A number display setting given by a value is read by whatever
            // shows the component or a value of it (#4419).
            let shown_by = node != NodeId::NONE
                && crate::document::DISPLAY_SETTINGS.contains(&row.name)
                && d.attr_peek(node, row.name)
                    .is_some_and(|a| self.rd.attr_text(a).is_none());
            if shown_by && told.insert(row.name) {
                self.info_rounding_from_input(t, scope, node, row.name);
            }
            // One written is read by the text of a value of it too, where a
            // reference names one (`$P.x.text`, INHERITANCE-1.8).
            let shows_text = node != NodeId::NONE
                && crate::document::DISPLAY_SETTINGS.contains(&row.name)
                && ["text", "latex"].into_iter().any(crate::compile::name_read)
                && (crate::document::DISPLAY_SETTINGS.iter())
                    .any(|name| d.attr_peek(node, name).is_some());
            if !shown_by && !shows_text && !crate::compile::name_read(row.name) {
                continue;
            }
            self.plan_echo_default(op, echo);
            if node == NodeId::NONE {
                continue;
            }
            // One a reference may not give, given by one, is an error, and
            // is read back as not written (DIAGNOSTICS-2.8, #5408).
            let Some(a) = (d.attr_peek(node, echo.specified.unwrap_or(row.name))).filter(|&a| {
                self.rd.attr_text(a).is_some() || !crate::dast::written_literally(d.attr_name(a))
            }) else {
                // What the one shown says, of those a case or an option
                // holds (#5918).
                let of_cases = self.rd.attrs_of_cases(t, e);
                if let Some(&(_, q)) = of_cases.iter().find(|(name, _)| name == row.name) {
                    let port = self.hide(t, e, self.rd.shown_attr(t, e, q));
                    self.planned.echoes.insert((node, op), port);
                    continue;
                }
                // Whether a drag moves a value a graph draws at its anchor,
                // and where it is from its anchor, not written: a value of
                // its own, the default to start, which a request may set
                // (`bindValueTo="$t.draggable"`), unless an extend's
                // referent decides it. With no graph above it nothing drags
                // or draws it there: the default (ADR 0019).
                let own = match row.name {
                    "draggable" => Some(Source::given(1.0)),
                    "positionFromAnchor" => Some(self.choice_text(echo.default)),
                    _ => None,
                };
                if let Some(own) = own
                    && self.tables[t.index()].plans[e.index()].extend.is_none()
                    && self.rd.under_graph(t, e)
                {
                    let props = &mut self.tables[t.index()].plans[e.index()].props;
                    let port = Port::saturating(props.len());
                    props.push(own);
                    self.planned.echoes.insert((node, op), port);
                    // Saved by its name, as state a request set
                    // (`_draggable`).
                    let name = row.name;
                    self.planned.given.entry((t, e)).or_default().insert(
                        GivenId::Param(crate::compile::api::Param::declared(name)),
                        port,
                    );
                    continue;
                }
                // Not written, what its graph says of it, unless an
                // extend's referent does.
                if let Some(text) = self.of_its_graph(t, e, row.name)
                    && self.tables[t.index()].plans[e.index()].extend.is_none()
                {
                    let source = self.echo_literal(Some(ValueKind::Boolean), &text);
                    let props = &mut self.tables[t.index()].plans[e.index()].props;
                    let port = Port::saturating(props.len());
                    props.push(source);
                    self.planned.echoes.insert((node, op), port);
                    continue;
                }
                // Not written where the element writes the setting this
                // one is coupled with: `displayDigits` is 0 and
                // `displayDecimals` -Infinity, ahead of an extend's, as
                // the current core ignores the other (`numberDisplay.js`).
                let ignored = match row.name {
                    "displayDigits" => Some(("displayDecimals", 0.0)),
                    "displayDecimals" => Some(("displayDigits", f64::NEG_INFINITY)),
                    _ => None,
                };
                if let Some((other, value)) = ignored
                    && d.attr_peek(node, other).is_some()
                {
                    let props = &mut self.tables[t.index()].plans[e.index()].props;
                    let port = Port::saturating(props.len());
                    props.push(Source::constant(value));
                    self.planned.echoes.insert((node, op), port);
                }
                continue;
            };
            let kind = component_type
                .prop_type(row.name)
                // One of its own is no echo's.
                .filter(|_| !echo.drawn)
                .and_then(|ty| ty.value_kind())
                .or(echo_kind(echo));
            let source = match self.rd.attr_text(a) {
                // Whether the attribute is written: it is.
                _ if echo.specified.is_some() => self.echo_literal(kind, "true"),
                Some(text) if echo.choices.is_some() => {
                    let picked =
                        pick_choice(echo.choices.unwrap_or(&[]), &text).unwrap_or(echo.default);
                    self.choice_text(picked)
                }
                // A list of words, as the current core shows it.
                Some(text) if echo.words => {
                    self.choice_text(&crate::components::derived::words_shown(&text))
                }
                Some(text) => self.echo_literal(kind, &text),
                // What the renderer alone draws by, a text: what is written
                // together, a number as it shows.
                None if echo.drawn && echo.text() => self.echo_joined(t, e, a)?,
                // A reference in one of words: the word it stands for
                // (ATTRIBUTES-1.4, #5714).
                None if echo.choices.is_some() && echo.specified.is_none() => {
                    let choices = echo.choices.unwrap_or(&[]);
                    self.plan_echo_setting(t, e, a, row.name, choices)?
                }
                None => {
                    let source = self.echo_reference(t, e, a, row.name, kind)?;
                    match row.name {
                        "displaySmallAsZero" => self.no_threshold(t, e, &source).unwrap_or(source),
                        // A function's scale is 1 while it is no number
                        // (function.interpolated-shape, #5837).
                        "xScale" | "yScale" => {
                            let given = self.hide(t, e, source);
                            Source::computed_k(OpSpec::NanTo, given, 1.0)
                        }
                        _ => source,
                    }
                }
            };
            let source = if echo.integer {
                // Decimals that are no number round nothing, as digits that
                // are none (0) do, not to a whole number.
                let none = match row.name {
                    // What is in a container then shows as if it weren't
                    // written there (VALUES-1.7).
                    "displayDigits" | "displayDecimals"
                        if crate::components::derived::passes_settings(component_type) =>
                    {
                        f64::NAN
                    }
                    "displayDecimals" => f64::NEG_INFINITY,
                    _ => 0.0,
                };
                self.integer(t, e, source, none)
            } else {
                source
            };
            // A literal a write may change (`$ti.prefill`) is given: saved
            // state names its hidden port by the attribute (#3611).
            let given = matches!(source, Source::Leaf(Leaf::Given(_, _) | Leaf::GivenText(_)));
            let props = &mut self.tables[t.index()].plans[e.index()].props;
            let port = Port::saturating(props.len());
            props.push(source);
            self.planned.echoes.insert((node, op), port);
            if given {
                self.planned
                    .given
                    .entry((t, e))
                    .or_default()
                    .insert(GivenId::Attr(Attr::declared(row.name, u8::MAX), 0), port);
            }
        }
        // A collect made again in a copied container reads its source's
        // attributes, as its `hide` does (#3868).
        let node = if node == NodeId::NONE && component_type.gathers_components() {
            self.rd.own_row(t, e).source()
        } else {
            node
        };
        // What it holds, and where that is read: what a module's attribute
        // gives in place of what is written in it (ADR 0117).
        let content = match self.rd.module_attr(&self.ar, t, e) {
            Some((_, a)) => (
                d.attr_children(a),
                self.rd.module_attr_scope(&self.ar, t, e),
            ),
            None if node == NodeId::NONE => {
                // The hidden component of an entry whose property is read
                // (`$l[1].displayDigits`): as the entry shows. That of a
                // repeat's item, which a text of it (`$v.text`) shows by
                // (#2987): as the item.
                let of_item =
                    (self.rd.own_row(t, e).extend).is_some_and(|p| self.names_an_items_value(t, p));
                for (pi, def) in component_type.prop_defs().iter().enumerate() {
                    if crate::document::DISPLAY_SETTINGS.contains(&def.name)
                        && (of_item || crate::compile::name_read(def.name))
                        && let Some(source) = self.extended_setting(t, e, def.name)?
                    {
                        self.tables[t.index()].plans[e.index()].props[pi] = source;
                    }
                }
                return Ok(());
            }
            None => (d.children(node), scope),
        };
        if node == NodeId::NONE {
            return self.plan_given_display(t, e, content);
        }
        if let Some(whole) = self.extends_by_index(t, e) {
            let holds = crate::components::HOLD_PROPS;
            // What another type's build makes of the one named has the rest.
            let lists = holds_values(component_type) || component_type.lists_points();
            let rest = (holds.into_iter()).chain(["hide", "unordered"]);
            for name in rest.filter(|_| lists).chain(["styleNumber"]) {
                let pi = component_type.prop_index(name);
                if d.attr_peek(node, name).is_none()
                    && let Some(pi) = pi
                    && (self.tables[t.index()].plans[e.index()].props.get(pi))
                        .is_some_and(is_absent)
                    && let Some(source) = self.list_flag(t, whole.clone(), name)
                {
                    self.tables[t.index()].plans[e.index()].props[pi] = source;
                }
            }
        }
        // A section extended by an index that writes no title of its own is
        // titled by the one it picks where that writes one (`section.title`,
        // #5788).
        if component_type.takes_child("title")
            && let Some(pi) = component_type.prop_index("title")
            && d.copy_kind(node) == Some(CopyKind::Extend)
            && !has_title_child(d, node)
            && let Some(of) = self.whole_of(t, scope, node)
            && of.steps.iter().any(|s| matches!(s, Step::Iter(_)))
            && let Some(source) = self.picked_title(t, of)
        {
            self.tables[t.index()].plans[e.index()].props[pi] = source;
        }
        // An entry its one reference child names shows by the entry's
        // owner's settings where it writes none (ADR 0107).
        // A list over a value that is another such list again (`<list
        // extend="$l"/>`), read through the value: by that list's settings
        // where it writes none (INHERITANCE-1.8). One over a component's
        // property (`<list extend="$f.extrema"/>`): by that component's
        // (PROPERTIES-1.1, #4658).
        if is_list_whole(component_type)
            && let Some(from) = self.list_again(t, scope, node)?
        {
            let plan = &mut self.tables[t.index()].plans[e.index()];
            plan.set_settings(Some(SettingsOf { from, entry: None }));
        }
        let has_settings = component_type
            .prop_defs()
            .iter()
            .any(|def| def.from == PropFrom::Display && def.name != "hide");
        // A list's settings are for its entries, which find what they show
        // by themselves (LISTS-1.5): only what is written on it is its own.
        let for_entries = component_type
            .prop_index("displayDigits")
            .is_some_and(|pi| component_type.prop_defs()[pi].unnamed);
        if has_settings
            && !for_entries
            && self.tables[t.index()].plans[e.index()].settings().is_none()
            && let Some((owner, entry)) =
                self.sole_entry_owner(t, content.1, content.0, shows_one_value(component_type))?
        {
            let plan = &mut self.tables[t.index()].plans[e.index()];
            plan.set_settings(Some(SettingsOf { from: owner, entry }));
        }
        for (pi, def) in component_type.prop_defs().iter().enumerate() {
            // An object's label is planned on its own (`plan_label`); an
            // echo by its planner or as its attribute (ADR 0124).
            if def.from != PropFrom::Display || def.name == "label" || def.echo.is_some() {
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
                if for_entries && def.unnamed {
                    if def.name != "hide"
                        && let Some(source) = self.case_list_setting(t, e, def.name)?
                    {
                        self.tables[t.index()].plans[e.index()].props[pi] = source;
                    }
                    continue;
                }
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
                // `hide` the source names in a reference (`$p.hide`) is a
                // value a request may set, not given to start (NaN).
                if def.name == "hide" && self.hide_named {
                    self.tables[t.index()].plans[e.index()].props[pi] = Source::given(f64::NAN);
                    continue;
                }
                // A type that shows what it computes (a `<round>`) never
                // takes its child's settings, as the current core's.
                if !coupled
                    && def.name != "hide"
                    && let Some(source) = self.held_copy_setting(t, e, def.name)?
                {
                    // A copy that holds a value keeps how it was shown.
                    self.tables[t.index()].plans[e.index()].props[pi] = source;
                } else if !coupled
                    && def.name != "hide"
                    && let Some(source) = self.extended_setting(t, e, def.name)?
                {
                    // An extend's is its source's (INHERITANCE-1.8).
                    self.tables[t.index()].plans[e.index()].props[pi] = source;
                } else if !coupled
                    && def.name != "hide"
                    && let Some(source) = self.owner_setting(t, e, def.name)?
                {
                    // A value's is its owner's (PROPERTIES-1.1).
                    self.tables[t.index()].plans[e.index()].props[pi] = source;
                } else if !coupled
                    && !component_type.def().flags.shows_rounded_digits
                    && !component_type.def().flags.own_display_settings
                    && let Some(source) =
                        self.sole_child_setting(t, e, content.1, content.0, def.name)?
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
                // A literal `hide` the source names in a reference: where
                // it starts, which a request may change (ATTRIBUTES-2.3).
                // An extend made whole from its referent has no value of its
                // own for it to start: a constant, as its flags are (#4557).
                Some(text)
                    if def.name == "hide"
                        && self.hide_named
                        && let Some(on) = literal_hide(&text) =>
                {
                    match self.tables[t.index()].plans[e.index()].list {
                        ListLen::AsReferent => Source::constant(on),
                        _ => Source::given(on),
                    }
                }
                // A number setting written as math text (`displayDigits=
                // "2+2"`) is read as math: plain text is read as the
                // attribute's type, a number (ATTRIBUTES-1.1).
                // A number written as text that is no number: an error at
                // the attribute, and the tag is made as if it were not
                // written (DIAGNOSTICS-2.8, #3163).
                Some(text)
                    if matches!(
                        def.name,
                        "displayDigits" | "displayDecimals" | "displaySmallAsZero"
                    ) && literal_setting(def.name, &text).is_nan()
                        && !text.trim().is_empty()
                        && constant_math(text.trim()).is_none_or(f64::is_nan) =>
                {
                    self.ar.error_at(
                        node,
                        &Error::BadNumber {
                            attr: d.attr_name(a).to_string(),
                            text: text.trim().to_string(),
                        },
                    );
                    Source::constant(f64::NAN)
                }
                Some(text)
                    if def.name != "hide"
                        && literal_setting(def.name, &text).is_nan()
                        && !text.trim().is_empty() =>
                {
                    // Text that is no math leaves the setting not given,
                    // as before.
                    let n = self.ar.refs.len();
                    match self.rd.plan_value(
                        &mut self.ar,
                        t,
                        scope,
                        def.name,
                        d.attr_children(a),
                        None,
                    ) {
                        Ok(source) => source,
                        Err(_) => {
                            self.ar.truncate_refs(n);
                            Source::constant(f64::NAN)
                        }
                    }
                }
                Some(text) if def.name != "hide" || literal_hide(&text).is_some() => {
                    Source::constant(literal_setting(def.name, &text))
                }
                // `hide` as a condition (`hide="not $s"`, VALUES-1.3): its
                // ports after the plan's. So is text that is not `true` or
                // `false` (`hide="1"`, `hide="not 1"`): a type mix, with a
                // warning at it (VALUES-1.4, #4485).
                // So is a setting that is true or false (`padZeros="$n=4"`).
                _ if self.rd.single_macro(a).is_none()
                    && (def.name == "hide"
                        || component_type
                            .prop_type(def.name)
                            .is_some_and(crate::components::PropType::is_boolean)) =>
                {
                    let ports = std::mem::take(&mut self.tables[t.index()].plans[e.index()].props);
                    let mut wiring = ElemWiring::resume(component_type, ports);
                    let before = self.ar.warnings.len();
                    let held = self.plan_condition(t, scope, &mut wiring, d.attr_children(a));
                    self.tables[t.index()].plans[e.index()].props = wiring.into_ports();
                    let held = held?;
                    // A type mix in it is an error at it, which is read as
                    // not written (DIAGNOSTICS-2.8, #5234).
                    let node = self.rd.own_row(t, e).node;
                    let mixed = self.ar.warnings[before..].iter().any(|w| {
                        w.code == "doenet-w0203"
                            && w.kind == crate::diagnostics::Kind::Error
                            && w.node == Some(node)
                            && w.attribute.as_deref() == Some(def.name)
                    });
                    if mixed {
                        Source::absent()
                    } else {
                        Source::own(held)
                    }
                }
                _ => {
                    let v = self.rd.plan_value(
                        &mut self.ar,
                        t,
                        scope,
                        def.name,
                        d.attr_children(a),
                        None,
                    )?;
                    self.info_rounding_from_input(t, scope, node, def.name);
                    // A group of several is no one value: a type mismatch,
                    // and the setting not given.
                    if self.rd.several_in_one(&mut self.ar, t, a, &v) {
                        Source::constant(f64::NAN)
                    } else if def.name == "displaySmallAsZero"
                        && let Some(source) = self.no_threshold(t, e, &v)
                    {
                        source
                    } else if matches!(
                        def.name,
                        "displayDigits" | "displayDecimals" | "displaySmallAsZero"
                    ) {
                        self.rd.number_of_text_ref(&mut self.ar, t, v)
                    } else {
                        v
                    }
                }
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

    /// `source`, what a `displaySmallAsZero` is written as, where that is no
    /// number: a boolean stands for the thresholds `true` and `false` are,
    /// `1e-14` and `0` (ATTRIBUTES-1.4, #5715); and an expression leaves
    /// small numbers as they are while it is none. None for any other.
    fn no_threshold(&mut self, t: TemplateId, e: ElemId, source: &Source) -> Option<Source> {
        match *source {
            Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) => {
                if self.rd.ref_value_kind(&self.ar, t, p) != Some(ValueKind::Boolean) {
                    return None;
                }
                let on = self.hide(t, e, source.clone());
                Some(Source::computed_k(OpSpec::Mul, on, 1e-14))
            }
            Source::Flow(_) => {
                let held = self.hide(t, e, source.clone());
                Some(Source::computed_k(OpSpec::NanTo, held, 0.0))
            }
            _ => None,
        }
    }

    /// `source`, a setting that is true or false (`hide`), where it is one
    /// reference to a value of another type: the missing value, with a
    /// type-mix warning where it is written (VALUES-1.4), as a
    /// declared boolean attribute's is (`hide="$n"`, `hide="$t"`). The
    /// missing value hides nothing (VALUES-1.3).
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
        // Said where the attribute was read: one mistake is one error
        // (DIAGNOSTICS-1.2).
        if (self.ar.warnings.iter()).any(|d| d.node == Some(node) && d.code == "doenet-w0203") {
            return Source::constant(crate::program::MISSING);
        }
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
    /// The owner of the entry `node`'s sole child names, when its children
    /// are one reference to an entry (`<number>$s[1]</number>`), or to a
    /// list of values with no display props (`<number>$d</number>` of a
    /// `<selectFromSequence>`): the
    /// element shows by the owner's display settings where it writes
    /// none, as a copy of a prop does (ADR 0107), so a sequence's
    /// `displayDigits` reaches it.
    fn sole_entry_owner(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
        shows_one: bool,
    ) -> Result<Option<(RefId, Option<RefId>)>> {
        // One planned through a choice's names to find no owner would have
        // them built, though nothing reads it.
        let n = self.ar.refs.len();
        let owner = self.entry_owner(t, scope, nodes, shows_one)?;
        let named = |plan: &RefPlan| plan.steps.iter().any(|s| matches!(s, Step::Iface(..)));
        if owner.is_none() && self.ar.refs[n..].iter().any(named) {
            self.ar.truncate_refs(n);
        }
        Ok(owner)
    }

    /// [`Self::sole_entry_owner`], leaving the references it planned.
    fn entry_owner(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
        shows_one: bool,
    ) -> Result<Option<(RefId, Option<RefId>)>> {
        let d = self.rd.dast;
        let mut sole = None;
        for &n in nodes {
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
        if !self.digits_said && d.macro_path(m).len() > 1 {
            return Ok(None);
        }
        // A select picking several names no one entry (#3668).
        if self.rd.select_picks(&mut self.ar, t, scope, m).is_some() {
            return Ok(None);
        }
        // One that can't be planned is refused where the content reads it.
        let Ok(p) = self.rd.plan_ref(&mut self.ar, t, scope, m) else {
            return Ok(None);
        };
        // An index into what every case of a conditional declares is each
        // case's, copied case by case when outlining (ADR 0143): no entry
        // of one owner.
        if !self.ar.refs[p.index()].entries.is_empty()
            && matches!(self.ar.refs[p.index()].steps.last(), Some(Step::Iface(..)))
        {
            return Ok(None);
        }
        // A property (`<number>$P.x</number>`), an entry of one, or a
        // component named through others (`$g.n`, `$r[1].n`): as the
        // component it is of shows (PROPERTIES-1.1, VALUES-2.1, #4450).
        // An entry of a list shows by what is written on it too, below.
        let of_list = !self.ar.refs[p.index()].entries.is_empty()
            && self
                .rd
                .ref_target_type(&self.ar, t, p)?
                .is_some_and(|ty| ty.list().is_some());
        if let Some(rp) = self.ar.refs[p.index()].prop.filter(|_| !of_list) {
            let ty = self.rd.ref_target_type(&self.ar, t, p)?;
            // A count is a whole number, shown whole.
            let counts = ty.is_some_and(|ty| ty.is_whole_number_prop(&rp.name()));
            // A credit has a setting of its own ([`Self::ref_setting`]).
            let shows = !counts
                && rp.of.credit_digits(rp.sel).is_none()
                && !crate::document::DISPLAY_SETTINGS.contains(&&*rp.name())
                && matches!(
                    self.rd.ref_value_kind(&self.ar, t, p),
                    Some(ValueKind::Number | ValueKind::Math | ValueKind::Point)
                );
            if !shows {
                return Ok(None);
            }
            let mut owner = self.ar.refs[p.index()].clone();
            owner.entries.clear();
            owner.prop = None;
            return Ok(Some((self.ar.push_ref(owner), None)));
        }
        // Of what a case shows, only one value: a group or a repeat there is
        // copied case by case.
        let one_value = !matches!(self.ar.refs[p.index()].steps.last(), Some(Step::Iface(..)))
            || matches!(
                self.rd.ref_value_kind(&self.ar, t, p),
                Some(ValueKind::Number | ValueKind::Math | ValueKind::Point)
            );
        if one_value
            && self.ar.refs[p.index()].entries.is_empty()
            && matches!(
                self.ar.refs[p.index()].steps.last(),
                Some(Step::Elem(_) | Step::Item(..) | Step::Iface(..) | Step::Named(_))
            )
            && self.rd.ref_target_type(&self.ar, t, p)?.is_some_and(|ty| {
                let own = ty.prop_index("displayDigits").is_some();
                (own && (d.macro_path(m).len() > 1 || d.macro_has_index(m)))
                    || (!own && ty.echoed_settings().next().is_some())
            })
        {
            return Ok(Some((p, None)));
        }
        if !d.macro_has_index(m) {
            // A bare reference to what holds its values in a list and
            // shows them by settings it writes but has no prop of (a
            // `<selectFromSequence>`'s, a `<sequence>`'s): its values, by
            // its settings (#3892).
            let ty = self.rd.ref_target_type(&self.ar, t, p)?;
            // The item of a repeat over a list (`$x`): by the entry it is
            // (#3810).
            if self.names_an_item(t, p) {
                return Ok(Some((p, None)));
            }
            let owns = self.ar.refs[p.index()].prop.is_none()
                && ty.is_some_and(|ty| {
                    ty.list().is_some()
                        && ty
                            .prop_index("displayDigits")
                            .is_none_or(|pi| ty.prop_defs()[pi].unnamed)
                });
            // A number or a math made of a list's entries (a `<sum>`) is no
            // one of them, and shows by its own (INHERITANCE-1.8).
            if !owns || (shows_one && ty.is_some_and(is_several)) {
                return Ok(None);
            }
        } else if self.ar.refs[p.index()].entries.is_empty() {
            // An item of a list over a value or of a sequence whose count
            // is a cell (`$l[2]`): as the item shows where it stands, by
            // its list's settings too (LISTS-1.5). So is what a collect
            // gathers (`$c[2]`).
            let plan = &self.ar.refs[p.index()];
            if !matches!(
                plan.steps.last(),
                Some(Step::Iter(_) | Step::Item(Collection::Gathered, _))
            ) {
                return Ok(None);
            }
            let mut item = plan.clone();
            item.prop = None;
            return Ok(Some((self.ar.push_ref(item), None)));
        }
        let entry = (!self.ar.refs[p.index()].entries.is_empty()).then_some(p);
        let mut owner = self.ar.refs[p.index()].clone();
        owner.entries.clear();
        owner.prop = None;
        Ok(Some((self.ar.push_ref(owner), entry)))
    }

    /// The one reference element `node` is made from: its `extend`, else
    /// its one child, when that is one. None of an element made where none
    /// is written (one rebuilt in an extended container).
    fn all_it_holds(&self, node: NodeId) -> Option<NodeId> {
        if node == NodeId::NONE {
            return None;
        }
        let d = self.rd.dast;
        let extend = d
            .attrs(node)
            .find(|&a| crate::dast::is_extend_attr(d.attr_name(a)));
        if let Some(a) = extend {
            return self.rd.single_macro(a);
        }
        // Beside other items it is some of the entries, not the list.
        let mut items = (d.children(node).iter().copied())
            .filter(|&n| d.kind(n) != NodeKind::Text || !d.str(n).trim().is_empty());
        let first = items.next().filter(|&n| d.kind(n) == NodeKind::Macro)?;
        items.next().is_none().then_some(first)
    }

    /// The list over a value that the one of element `node` names whole,
    /// by its `extend` or its one child, when it names one; or the
    /// component whose property of values it names.
    fn list_again(&mut self, t: TemplateId, scope: ElemId, node: NodeId) -> Result<Option<RefId>> {
        let Some(m) = self.all_it_holds(node) else {
            return Ok(None);
        };
        let n = self.ar.refs.len();
        let p = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_none() && plan.entries.is_empty() {
            let ty = self.rd.ref_target_type(&self.ar, t, p)?;
            if ty.is_some_and(is_list_whole) {
                return Ok(Some(p));
            }
        } else if let Some(rp) = plan.prop
            && plan.entries.is_empty()
            && plan.then.is_none()
            && !plan.names_nothing()
            && plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            && !crate::document::DISPLAY_SETTINGS.contains(&&*rp.name())
        {
            let mut owner = plan.clone();
            owner.prop = None;
            let shows = self.rd.ref_target_type(&self.ar, t, p)?.is_some_and(|ty| {
                !ty.is_whole_number_prop(&rp.name())
                    && (ty.prop_index("displayDigits").is_some()
                        || ty.echoed_settings().next().is_some())
            });
            if shows {
                return Ok(Some(self.ar.push_ref(owner)));
            }
        }
        self.ar.truncate_refs(n);
        Ok(None)
    }

    /// Whether reference `p` of template `t` names whole the item of a
    /// repeat over a list, by the name the repeat gives it.
    fn names_an_item(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        let [Step::Elem(x)] = plan.steps[..] else {
            return false;
        };
        let rt = self.rd.template_up(t, plan.hops);
        plan.entries.is_empty()
            && x.index() == 0
            && self.rd.referent_row(rt, x).node == NodeId::NONE
            && self
                .rd
                .outlined_parent(rt)
                .is_some_and(|(up, e)| {
                    matches!(self.rd.referent_row(up, e).body, Body::Repeat { template } if template == rt)
                })
    }

    /// Setting `name` of the list that list `e`, standing in a case or an
    /// option, shows again by its value (one as long as a value says): its
    /// own there, as what reads the case shown chooses among the settings
    /// its lists have, not those they show by. Or of the list an index
    /// names that it is all of (`<list>$r[$i]</list>`).
    fn case_list_setting(
        &mut self,
        t: TemplateId,
        e: ElemId,
        name: &'static str,
    ) -> Result<Option<Source>> {
        let row = self.rd.own_row(t, e);
        let (node, scope) = (row.node, row.name_scope);
        // Of digits and decimals, one it writes puts off the other.
        let coupled = match name {
            "displayDigits" => "displayDecimals",
            "displayDecimals" => "displayDigits",
            _ => name,
        };
        let in_branch = (self.rd.outlined_parent(t))
            .is_some_and(|(up, x)| matches!(self.rd.own_row(up, x).body, Body::Choice(_)));
        let values = holds_values(row.component_type);
        if row.copy.unlinked()
            || node == NodeId::NONE
            || !in_branch && !values
            || self.rd.dast.attr_peek(node, coupled).is_some()
        {
            return Ok(None);
        }
        let Some(mut whole) = self.whole_of(t, scope, node) else {
            return Ok(None);
        };
        let by_index = crate::compile::read::goes_by_index(&whole.steps);
        if !in_branch && !by_index {
            return Ok(None);
        }
        // A sort or a shuffle shows by the settings of the list it orders,
        // where it writes none.
        while let Some(of) = self.ordered_list(t, &whole, [name, coupled]) {
            whole = of;
        }
        // What a sort writes, which is no prop of its.
        if let Some((_, node)) = self.names_a_sort(t, &whole)
            && let Some(a) = self.rd.dast.attr_peek(node, name)
            && let Some(text) = self.rd.attr_text(a)
        {
            return Ok(Some(Source::constant(literal_setting(name, &text))));
        }
        let q = self.ar.push_ref(whole);
        let found = self.setting_of(t, q, name, false, false)?;
        if found.is_none() {
            self.ar.truncate_refs(q.index());
        }
        Ok(found)
    }

    /// Flag `name` of the list `whole`, planned from template `t`, names by
    /// an index, where one it may name writes it.
    fn list_flag(
        &mut self,
        t: TemplateId,
        mut whole: RefPlan,
        name: &'static str,
    ) -> Option<Source> {
        let p = self.ar.push_ref(whole.clone());
        let target = self.rd.ref_target(&self.ar, t, p);
        let prop = self.rd.prop_named(&self.ar, t, p, name);
        self.ar.truncate_refs(p.index());
        let writes = |t: TemplateId, x: ElemId| {
            let node = self.rd.referent_row(t, x).node;
            node != NodeId::NONE && self.rd.dast.attr_peek(node, name).is_some()
        };
        // Which a collect gathers, only the run says.
        if !matches!(whole.steps.last(), Some(Step::Item(..))) {
            let mut at = target.ok()?.1?;
            if matches!(whole.steps.last(), Some(Step::Iter(_))) {
                at = self.rd.iterations_child(at)?;
            }
            let (rt, x) = at;
            if !writes(rt, x) {
                return None;
            }
        }
        whole.prop = Some(prop.ok()??);
        whole.node = NodeId::NONE;
        Some(Source::reference(self.ar.push_ref(whole)))
    }

    /// The `title` of the section `whole` names by an index, where that
    /// writes a `<title>`: read through the index, as a reference to it.
    /// None where it writes none, or which it is only the run says.
    fn picked_title(&mut self, t: TemplateId, mut whole: RefPlan) -> Option<Source> {
        let p = self.ar.push_ref(whole.clone());
        let target = self.rd.ref_target(&self.ar, t, p);
        let prop = self.rd.prop_named(&self.ar, t, p, "title");
        self.ar.truncate_refs(p.index());
        if matches!(whole.steps.last(), Some(Step::Item(..))) {
            return None;
        }
        let mut at = target.ok()?.1?;
        if matches!(whole.steps.last(), Some(Step::Iter(_))) {
            at = self.rd.iterations_child(at)?;
        }
        let (rt, x) = at;
        let node = self.rd.referent_row(rt, x).node;
        if node == NodeId::NONE || !has_title_child(self.rd.dast, node) {
            return None;
        }
        whole.prop = Some(prop.ok()??);
        whole.node = NodeId::NONE;
        Some(Source::reference(self.ar.push_ref(whole)))
    }

    /// What element `e` extends by an index only the run knows (`<list
    /// extend="$r[$i].l"/>`), whose attributes it takes where it
    /// writes none (REFERENCES-1.5).
    fn extends_by_index(&mut self, t: TemplateId, e: ElemId) -> Option<RefPlan> {
        let row = self.rd.own_row(t, e);
        let (node, scope) = (row.node, row.name_scope);
        if node == NodeId::NONE || self.rd.dast.copy_kind(node) != Some(CopyKind::Extend) {
            return None;
        }
        let lists = holds_values(row.component_type) || row.component_type.lists_points();
        let whole = if lists {
            self.whole_of(t, scope, node)?
        } else {
            row.component_type.style_prop()?;
            let of = &self.ar.refs[row.extend?.index()];
            let indexed = |s: &Step| matches!(s, Step::Iter(_) | Step::Item(..));
            if of.prop.is_some() || !of.entries.is_empty() || !of.steps.iter().any(indexed) {
                return None;
            }
            of.clone()
        };
        // The one list, not the iteration that holds it. What stands for
        // those the cases of a conditional declare holds theirs.
        let last = whole.steps.last();
        let whole_iteration = matches!(last, Some(Step::Iter(_)));
        // One of another type by a number, too, where that is no one element
        // here, whose settings are read as written.
        let by_index = |s: &Step| {
            matches!(s, Step::Iter(ix) | Step::Item(_, ix)
                if ix.constant_value().is_none()
                    || !lists)
        };
        (whole.steps.iter().any(by_index)
            && !(lists && whole_iteration)
            && !matches!(last, Some(Step::Iface(..))))
        .then_some(whole)
    }

    /// What element `node` of template `t` is all of, named whole: the plan
    /// of its one reference, which is not kept but where its path goes by an
    /// index.
    fn whole_of(&mut self, t: TemplateId, scope: ElemId, node: NodeId) -> Option<RefPlan> {
        let m = self.all_it_holds(node)?;
        let n = self.ar.refs.len();
        let p = self.rd.plan_ref(&mut self.ar, t, scope, m).ok();
        let plan = p.map(|p| self.ar.refs[p.index()].clone());
        // The path of one by an index names the index's own.
        let by_cell = |s: &Step| matches!(s, Step::Item(_, ix) if ix.is_dynamic());
        if !plan.as_ref().is_some_and(|p| {
            crate::compile::read::goes_by_index(&p.steps) || p.steps.iter().any(by_cell)
        }) {
            self.ar.truncate_refs(n);
        }
        plan.filter(|of| of.prop.is_none() && of.entries.is_empty() && !of.names_nothing())
    }

    /// The sort or shuffle that `plan` of template `t` names, by names
    /// alone, with its node.
    fn names_a_sort(&self, t: TemplateId, plan: &RefPlan) -> Option<(ElemId, NodeId)> {
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return None;
        };
        if !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        let row = self.rd.own_row(self.rd.template_up(t, plan.hops), x);
        (row.node != NodeId::NONE && row.component_type.reads_literals_as_math())
            .then_some((x, row.node))
    }

    /// The list that the sort or shuffle `plan` of template `t` names is all
    /// of (`<sort>$l</sort>`), where it writes none of `settings`.
    fn ordered_list(
        &mut self,
        t: TemplateId,
        plan: &RefPlan,
        settings: [&str; 2],
    ) -> Option<RefPlan> {
        let (x, node) = self.names_a_sort(t, plan)?;
        let writes = |s: &&str| self.rd.dast.attr_peek(node, s).is_some();
        if settings.iter().any(writes) {
            return None;
        }
        let rt = self.rd.template_up(t, plan.hops);
        let mut of = self.whole_of(rt, x, node)?;
        of.hops += plan.hops;
        Some(of)
    }

    /// Whether `p` names the value of a repeat's item that is a math value:
    /// what the component a property of the item is read of extends.
    fn names_an_items_value(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        let &[Step::Elem(item)] = &plan.steps[..] else {
            return false;
        };
        let item = (item.index() == 0)
            .then(|| self.rd.own_row(self.rd.template_up(t, plan.hops), item))
            .filter(|row| row.node == NodeId::NONE && row.component_type.plays(Role::MathValue));
        plan.entries.is_empty()
            && item.is_some_and(|row| {
                let value = row.component_type.def().default_prop;
                value.and_then(|n| RefProp::named(row.component_type, n)) == plan.prop
            })
    }

    /// Setting `name` of the component element `e` extends whole, a
    /// reference to it: what `$y.displayDigits` of the extend reads, or of
    /// a copy, which shows by its source's too (COPIES-1.9, #5030).
    fn extended_setting(
        &mut self,
        t: TemplateId,
        e: ElemId,
        name: &'static str,
    ) -> Result<Option<Source>> {
        // One of an entry of a list is made of its value, and is no copy.
        let row = self.rd.own_row(t, e);
        let entry = (row.extend).filter(|_| !row.copy.unlinked()).filter(|&p| {
            !self.ar.refs[p.index()].entries.is_empty() || self.names_an_items_value(t, p)
        });
        let Some(p) = self.tables[t.index()].plans[e.index()].extend.or(entry) else {
            return Ok(None);
        };
        let plan = &self.ar.refs[p.index()];
        let of_entry = !plan.entries.is_empty();
        let of_item = row.node == NodeId::NONE && self.names_an_items_value(t, p);
        if plan.prop.is_some() && !of_entry && !of_item || plan.names_nothing() {
            return Ok(None);
        }
        // In a list, what the list writes comes before what the source
        // does (LISTS-1.5, INHERITANCE-1.8), so the setting is not the
        // extend's own: the view finds the source's where neither writes
        // one. A repeat writes none.
        let (mut at, mut ae) = (t, e);
        while let Some((up, ue, row)) = self.rd.enclosing_row(at, ae) {
            let ty = row.component_type;
            if !of_item && (ty.lists_items() || ty.lists_entries()) && ty.prop_index(name).is_some()
            {
                return Ok(None);
            }
            (at, ae) = (up, ue);
        }
        if of_entry {
            let at = (crate::document::DISPLAY_SETTINGS.iter())
                .position(|&n| n == name)
                .filter(|&at| self.settings_said[at] || self.digits_said);
            return at.map_or(Ok(None), |at| self.entry_setting(t, p, name, at));
        }
        let mut whole = self.ar.refs[p.index()].clone();
        if of_item {
            whole.prop = None;
        }
        let q = self.ar.push_ref(whole);
        self.setting_of(t, q, name, false, false)
    }

    /// Setting `name` of a copy that holds the value it was made with (a
    /// copy of a property, of a list's entry, of a math made from one):
    /// the one its source showed when the copy was made, which it keeps
    /// as the source changes (COPIES-1.5, #4418). One the source does not
    /// set is still found where the view finds it.
    fn held_copy_setting(
        &mut self,
        t: TemplateId,
        e: ElemId,
        name: &'static str,
    ) -> Result<Option<Source>> {
        let row = self.rd.own_row(t, e);
        if !row.copy.unlinked() {
            return Ok(None);
        }
        let ty = row.component_type;
        let plan = &self.tables[t.index()].plans[e.index()];
        let Some(p) = plan.extend.or(row.extend) else {
            return Ok(None);
        };
        let held = ["expr", "value"].iter().any(|n| {
            ty.prop_index(n)
                .and_then(|k| plan.props.get(k))
                .is_some_and(|s| matches!(s, Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(_)))))
        });
        // One that follows what its source names follows its settings too.
        let live = !held && self.live_in_a_copy(t, e, p).is_some();
        if !held && !live {
            return Ok(None);
        }
        // A list's entry that is a component written in it: that
        // component's own setting, before the list's.
        let p = if self.ar.refs[p.index()].entries.is_empty() {
            p
        } else {
            match self.entry_component_writing(t, p, name) {
                Some(Ok(r)) => r,
                _ => return Ok(None),
            }
        };
        // One its source fixes at load (written, its default, or not
        // given) the view finds as it is.
        // Of a property, its component's.
        let whole = if self.ar.refs[p.index()].prop.is_some() {
            let mut plan = self.ar.refs[p.index()].clone();
            plan.prop = None;
            self.ar.push_ref(plan)
        } else {
            p
        };
        if let Some((rt, re)) = self.rd.read_target(&self.ar, t, whole) {
            let row = self.rd.referent_row(rt, re);
            let fixed = match row.component_type.prop_index(name) {
                Some(k) => (self.tables[rt.index()].plans[re.index()].props.get(k))
                    .is_some_and(|s| matches!(s, Source::Leaf(Leaf::Const(_) | Leaf::Given(..)))),
                // A type that holds none (a point) has what it writes.
                None => {
                    row.node == NodeId::NONE || self.rd.dast.attr_peek(row.node, name).is_none()
                }
            };
            if fixed {
                return Ok(None);
            }
        }
        let Ok(q) = self.rd.plan_with_prop(&mut self.ar, t, p, name) else {
            return Ok(None);
        };
        // Spelled by the compile, so not given stays not given: decimals its
        // source has none of are not the 2 an author's `$m.displayDecimals`
        // reads, which would show more digits than it does (#2978).
        let spelled = format!("{}.{name}", self.ar.ref_display(self.rd.dast, p));
        self.ar.ref_mut(q).display = RefDisplay::Spelled(spelled.into());
        let setting = Arg::Ref(q, Sel::Whole);
        Ok(Some(match live {
            true => Source::Flow(Flow::Alias(setting)),
            false => Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(setting))),
        }))
    }

    /// Setting `name`, the `at`-th, the entry of a list reference `p` names
    /// shows by (LISTS-1.5); none where nothing says.
    fn entry_setting(
        &mut self,
        t: TemplateId,
        p: RefId,
        name: &'static str,
        at: usize,
    ) -> Result<Option<Source>> {
        use super::lists::{Setting, ShownBy};
        match self.shown_by(t, p) {
            Some(ShownBy::Settings(by)) => Ok(by[at].map(|by| match by {
                Setting::Written(v) => Source::constant(v),
                Setting::Of(q) => Source::reference(q),
            })),
            Some(ShownBy::Itself(item)) => {
                let item = self.ar.refs[item.index()].clone();
                let item = self.ar.push_ref(item);
                self.setting_of(t, item, name, true, false)
            }
            _ => Ok(None),
        }
    }

    /// Setting `name` of the component whose settings fill in element
    /// `e`'s ([`SettingsOf`]), or of the entry of a list it shows: what
    /// that holds, or what a type that holds none (a point) writes. The
    /// view finds it by itself; what reads the element's
    /// `text` or setting in the tick reads this.
    pub(super) fn owner_setting(
        &mut self,
        t: TemplateId,
        e: ElemId,
        name: &'static str,
    ) -> Result<Option<Source>> {
        if self.rd.own_row(t, e).copy.unlinked() {
            return Ok(None);
        }
        let Some((from, entry)) = self.tables[t.index()].plans[e.index()]
            .settings()
            .map(|s| (s.from, s.entry))
        else {
            return Ok(None);
        };
        let Some(at) = crate::document::DISPLAY_SETTINGS
            .iter()
            .position(|&n| n == name)
        else {
            return Ok(None);
        };
        // A response's digits are its answer's to say (#2991).
        if name == "displayDigits"
            && entry.is_none()
            && let Some(digits) = self.response_digits(t, from)
        {
            return Ok(Some(match digits {
                super::lists::Setting::Written(v) => Source::constant(v),
                super::lists::Setting::Of(q) => Source::reference(q),
            }));
        }
        // One nothing in the source writes is given only by a type with
        // defaults of its own.
        let said = self.settings_said[at];
        if !said && !self.digits_said {
            return Ok(None);
        }
        if let Some(p) = entry {
            return self.entry_setting(t, p, name, at);
        }
        let mut owner = self.ar.refs[from.index()].clone();
        if owner
            .prop
            .is_some_and(|rp| rp.of.prop_is_integer(&rp.name()))
            || !owner.entries.is_empty()
            || owner.then.is_some()
            || owner.names_nothing()
        {
            return Ok(None);
        }
        owner.prop = None;
        // The one component of a repeat's iteration (`$r[$i]`).
        if matches!(owner.steps.last(), Some(Step::Iter(_))) {
            let mut whole = owner.clone();
            whole.steps.pop();
            if !matches!(whole.steps.last(), Some(Step::Elem(_))) {
                return Ok(None);
            }
            let whole = self.ar.push_ref(whole);
            let Some((_, refs)) = self.first_repeat_objects(t, whole, 1) else {
                return Ok(None);
            };
            let Some(Step::Elem(x)) = self.ar.refs[refs[0].index()].steps.last().cloned() else {
                return Ok(None);
            };
            owner.steps.push(Step::Elem(x));
        }
        let owner = self.ar.push_ref(owner);
        let Some(ty) = self.rd.ref_target_type(&self.ar, t, owner)? else {
            return Ok(None);
        };
        if !said && !crate::components::has_own_display_defaults(ty) {
            return Ok(None);
        }
        if let Some(pi) = ty.prop_index(name) {
            if ty.prop_defs()[pi].unnamed {
                return Ok(None);
            }
            return self.setting_of(t, owner, name, true, false);
        }
        let Some((rt, x)) = self.rd.read_target(&self.ar, t, owner) else {
            return Ok(None);
        };
        let node = self.rd.referent_row(rt, x).node;
        let written = (node != NodeId::NONE)
            .then(|| self.rd.dast.attr_peek(node, name))
            .flatten();
        let Some(a) = written else {
            return Ok(None);
        };
        Ok(match self.rd.attr_text(a) {
            Some(text) => Some(literal_setting(name, &text))
                .filter(|v| !v.is_nan())
                .map(Source::constant),
            // One a value gives, which its echo holds (#4419).
            None => {
                let q = self.rd.plan_with_prop(&mut self.ar, t, owner, name)?;
                Some(Source::reference(q))
            }
        })
    }

    /// The display settings container `e` writes, which what is in it shows
    /// by (INHERITANCE-1.5, #3214), noted for the build, the template graph
    /// and the view: each the value written, or that the container's echo
    /// holds what gives it.
    pub(super) fn container_settings(&mut self, t: TemplateId, e: ElemId) {
        if !self.settings_said.contains(&true) {
            return;
        }
        let row = self.rd.own_row(t, e);
        let (node, d) = (row.node, self.rd.dast);
        if node == NodeId::NONE || !crate::components::derived::passes_settings(row.component_type)
        {
            return;
        }
        for &name in &crate::document::DISPLAY_SETTINGS {
            let Some(a) = d.attr_peek(node, name) else {
                continue;
            };
            let attr = d.attr_name(a).to_string();
            let error = match self.rd.attr_text(a) {
                Some(text) if !literal_setting(name, &text).is_nan() => continue,
                Some(text) => Error::BadNumber {
                    attr,
                    text: text.trim().to_string(),
                },
                // One with settings of its own follows the value (a
                // `<repeatForSequence>`).
                None if row.component_type.prop_index(name).is_some() => {
                    self.item_holds_repeats(t, e, name);
                    continue;
                }
                None => continue,
            };
            self.ar.error_at(node, &error);
        }
        let said = self.container_says(t, e);
        if !said.is_none() {
            self.planned.container_settings.said.insert(node, said);
        }
    }

    /// The display settings container `e` writes, and after them what the
    /// container it is a copy of writes.
    fn container_says(&self, t: TemplateId, e: ElemId) -> crate::document::Settings {
        let d = self.rd.dast;
        let mut at = (t, e);
        let mut said = crate::document::Settings::NONE;
        // A copy of a copy, as far as one written in a source goes.
        for _ in 0..64 {
            let row = self.rd.referent_row(at.0, at.1);
            if row.node == NodeId::NONE
                || !crate::components::derived::passes_settings(row.component_type)
            {
                break;
            }
            let own = row.component_type;
            let mut here = crate::document::Settings::NONE;
            for (k, &name) in crate::document::DISPLAY_SETTINGS.iter().enumerate() {
                let Some(a) = d.attr_peek(row.node, name) else {
                    continue;
                };
                match self.rd.attr_text(a) {
                    Some(text) => here.0[k] = literal_setting(name, &text),
                    None => here.1[k] = own.prop_index(name).is_none(),
                }
            }
            said = said.or(&here);
            let Some(of) = (row.extend).and_then(|p| self.rd.read_target(&self.ar, at.0, p)) else {
                break;
            };
            at = of;
        }
        said
    }

    /// What the containers around element `e` of template `t` write of the
    /// display settings, those a value gives as references from `from`; None
    /// where they write none.
    pub(super) fn settings_around(
        &mut self,
        from: TemplateId,
        t: TemplateId,
        e: ElemId,
    ) -> Option<crate::document::Around<RefId>> {
        if !self.settings_said.contains(&true) {
            return None;
        }
        let mut at = (t, e);
        let around = std::iter::from_fn(|| {
            let (t, e, _) = self.rd.enclosing_row(at.0, at.1)?;
            at = (t, e);
            Some((at, self.container_says(t, e)))
        });
        let around = crate::document::Around::of(around)?;
        let live = (around.live.iter())
            .filter_map(|&(k, (t, e))| Some((k, self.container_echo(from, t, e, k)?)))
            .collect();
        Some(crate::document::Around {
            fixed: around.fixed,
            live,
        })
    }

    /// The echo of container `e` of template `t` that holds display setting
    /// `k`, read from template `from`; None where that is not in it.
    fn container_echo(
        &mut self,
        from: TemplateId,
        t: TemplateId,
        e: ElemId,
        k: usize,
    ) -> Option<RefId> {
        let ty = self.rd.own_row(t, e).component_type;
        let op = crate::components::derived::setting_echo(ty, k)?;
        let mut hops = 0;
        let mut at = from;
        while at != t {
            at = self.rd.template_parent(at)?.0;
            hops += 1;
        }
        let name = crate::document::DISPLAY_SETTINGS[k];
        Some(self.ar.push_ref(RefPlan::made(
            hops,
            vec![Step::Elem(e)],
            Some(RefProp::of(ty, crate::components::derived::echo_sel(op))),
            RefDisplay::Spelled(format!("(container).{name}").into()),
        )))
    }

    /// The texts element `e` makes of its value by its display settings (a
    /// math's `text` and `latex`), by those the containers around it write
    /// where it has none (INHERITANCE-1.5, #3214). Its settings stay as they
    /// are: a reference takes no container's of its source.
    pub(super) fn texts_by_container(&mut self, t: TemplateId, e: ElemId) {
        let Some(around) = self.settings_around(t, t, e) else {
            return;
        };
        let ty = self.rd.own_row(t, e).component_type;
        let rounded = ty.def().flags.shows_rounded_digits;
        let at = crate::document::DISPLAY_SETTINGS.map(|name| ty.prop_index(name));
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        let texts: Vec<usize> = (props.iter().enumerate())
            .filter(|(_, s)| {
                matches!(s, Source::Flow(Flow::Op(op, _))
                    if matches!(**op, OpSpec::Sym(SymKind::MathText { .. })))
            })
            .map(|(pi, _)| pi)
            .collect();
        if texts.is_empty() {
            return;
        }
        let mut filled: [Option<Port>; 6] = [None; 6];
        for k in 0..filled.len() {
            let (Some(pi), true) = (at[k], around.says(k) && !(k < 2 && rounded)) else {
                continue;
            };
            let other = [1, 0].get(k).and_then(|&o| at[o]).map(Port::saturating);
            let mut push = |source: Source| {
                props.push(source);
                Port::saturating(props.len() - 1)
            };
            filled[k] = Some(around.fills(k, Port::saturating(pi), other, &mut push));
        }
        for pi in texts {
            if let Source::Flow(Flow::Op(_, args)) = &mut props[pi] {
                for arg in args.iter_mut() {
                    let Arg::Own(p) = *arg else { continue };
                    let k = at.iter().position(|&a| a == Some(p.index()));
                    if let Some(port) = k.and_then(|k| filled[k]) {
                        *arg = Arg::Own(port);
                    }
                }
            }
        }
    }

    /// A `hide` written as an expression (`hide="not $b"`), a condition
    /// (ATTRIBUTES-1.3, ADR 0113), or as text that is not `true` or `false`
    /// (`hide="1"`, a type mix, #4485), of a type whose planner reads only a
    /// literal or a reference and left it off: a button, a sequence, a
    /// select, a repeat, a collect. Its ports go after the plan's. One hidden
    /// whatever it writes (an action in a `<triggerSet>`) stays so.
    pub(super) fn hide_condition(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        let (component_type, scope) = (row.component_type, row.name_scope);
        let node = row.attr_node(d, "hide");
        if node == NodeId::NONE {
            return Ok(());
        }
        let Some(pi) = component_type
            .prop_index("hide")
            .filter(|&pi| component_type.prop_defs()[pi].from != PropFrom::Display)
        else {
            return Ok(());
        };
        let Some(a) = d.attr_peek(node, "hide") else {
            return Ok(());
        };
        let plan = &self.tables[t.index()].plans[e.index()];
        let off = match plan.props.get(pi) {
            Some(Source::Leaf(Leaf::Const(v) | Leaf::Given(v, _))) => *v != 1.0,
            _ => false,
        };
        if !off || !self.is_flag_condition(a) {
            return Ok(());
        }
        d.attr(node, "hide");
        let n_ports = plan.props.len();
        let nodes = d.attr_children(a);
        let (port, made) = self.plan_condition_after(t, scope, component_type, n_ports, nodes)?;
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        props.extend(made);
        props[pi] = Source::own(port);
        Ok(())
    }

    /// A copy's own `hide`, where it writes none. A copy of an entry of a
    /// list holds the one the entry had when the copy was made (COPIES-1.2,
    /// COPIES-1.5, #4444, #4498). A copy of a component whole has what its
    /// source writes: a reference stays live (COPIES-1.6); a literal, or
    /// nothing, is a value of its own, which one with state starts at its
    /// source's (COPIES-1.2).
    /// A list that reads what its `extend` or `copy` names as its content
    /// (`<list extend="$m"/>`, of a group of one too) and writes no `hide`
    /// has that source's own (INHERITANCE-2.4): the source's, linked, or
    /// as written when copied.
    pub(super) fn hide_of_content_extend(&mut self, t: TemplateId, e: ElemId) {
        if !self.hide_written {
            return;
        }
        let Some(p) = self.rd.content_extend(t, e) else {
            return;
        };
        let row = self.rd.own_row(t, e);
        let (node, component_type, copy) = (row.node, row.component_type, row.copy);
        if node == NodeId::NONE || self.rd.dast.attr_peek(node, "hide").is_some() {
            return;
        }
        let Some(pi) = component_type.prop_index("hide") else {
            return;
        };
        if !self.tables[t.index()].plans[e.index()]
            .props
            .get(pi)
            .is_some_and(is_absent)
        {
            return;
        }
        let Some(q) = self.rd.own_hide_of(&mut self.ar, t, p) else {
            return;
        };
        let source = match self.written_hide(t, q) {
            // One that writes none is never hidden by its own.
            None => return,
            Some(WrittenHide::Literal(on)) if copy.unlinked() => Source::constant(on),
            _ => Source::reference(q),
        };
        self.tables[t.index()].plans[e.index()].props[pi] = source;
    }

    /// One that holds what a case or an option holds is hidden as the
    /// component shown says, where the cases say it differently (#5918).
    pub(super) fn hide_as_the_one_shown(&mut self, t: TemplateId, e: ElemId) {
        let of_cases = self.rd.attrs_of_cases(t, e);
        let Some(&(_, q)) = of_cases.iter().find(|(name, _)| name == "hide") else {
            return;
        };
        if let Some(pi) = self.rd.own_row(t, e).component_type.prop_index("hide") {
            self.tables[t.index()].plans[e.index()].props[pi] = self.rd.shown_attr(t, e, q);
        }
    }

    /// What extends or copies a group of one, read as its one component,
    /// and writes no `hide`, is hidden by the group's own `hide` too
    /// (INHERITANCE-2.4): the group's or the component's.
    pub(super) fn hide_with_group_of_one(&mut self, t: TemplateId, e: ElemId) {
        if !self.hide_written {
            return;
        }
        let Some(group) = self.rd.group_of_one_extend(t, e) else {
            return;
        };
        let row = self.rd.own_row(t, e);
        let (node, component_type, copy, extend) =
            (row.node, row.component_type, row.copy, row.extend);
        if node == NodeId::NONE || self.rd.dast.attr_peek(node, "hide").is_some() {
            return;
        }
        let (Some(pi), Some(p)) = (component_type.prop_index("hide"), extend) else {
            return;
        };
        let Some(q) = self.rd.own_hide_of(&mut self.ar, t, group) else {
            return;
        };
        let source = match self.written_hide(t, q) {
            // A group that writes none is never hidden by its own.
            None => return,
            Some(WrittenHide::Literal(0.0)) => return,
            Some(WrittenHide::Literal(on)) if copy.unlinked() => Source::constant(on),
            _ => Source::op(
                OpSpec::ZeroTo,
                vec![
                    Arg::Ref(q, Sel::Whole),
                    Arg::Ref(p, Sel::Port(u16::try_from(pi).unwrap_or(u16::MAX))),
                ],
            ),
        };
        self.tables[t.index()].plans[e.index()].props[pi] = source;
    }

    pub(super) fn hide_as_copied(&mut self, t: TemplateId, e: ElemId) {
        if !self.hide_written && !self.hide_named {
            return;
        }
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        let (node, component_type, copy) = (row.node, row.component_type, row.copy);
        // One inside an extend has its original's, as the extend has its
        // source's; one inside a copy is planned as its original is.
        let made = row.cloned || node == NodeId::NONE;
        // One over the value of a list, that is it or a copy of it, has no
        // `extend` left to read it by (#5602).
        let list = (self.rd.held_copy(t, e)).or_else(|| self.rd.linked_list(t, e));
        if (made && (copy.unlinked() || !row.cloned) && list.is_none())
            || (node != NodeId::NONE && d.attr_peek(node, "hide").is_some())
        {
            return;
        }
        let (Some(p), Some(pi)) = (row.extend.or(list), component_type.prop_index("hide")) else {
            return;
        };
        // One made as another type reads a value of what it names, and is
        // hidden as that is (INHERITANCE-1.5): it has no referent the view
        // could read it from.
        let whole = self.component_extended(t, p);
        let (as_another, p) = (whole != p && !copy.unlinked(), whole);
        let plan = &self.ar.refs[p.index()];
        // An index into a list, a sort or a collect; one that reaches what
        // a repeat's iteration or a select's pick holds names a component.
        let entry = !plan.entries.is_empty()
            || match plan.steps[..] {
                [.., Step::Item(over, _)] => over != Collection::Picks,
                [.., Step::Iter(_) | Step::InOption(_), Step::Elem(_)] => false,
                _ => plan.node != NodeId::NONE && d.macro_ends_in_index(plan.node),
            };
        // An extend is hidden as its referent is: the view reads it there,
        // and `$x.hide` and `$x.hidden` here.
        if !copy.unlinked()
            && !self.hide_named
            && !self.hidden_named
            && list.is_none()
            && !as_another
        {
            return;
        }
        // A type that plans its own `hide` (a point's) takes what its source
        // writes: only an entry's is held here.
        match self.tables[t.index()].plans[e.index()].props.get(pi) {
            Some(planned) if is_absent(planned) => {}
            Some(Source::Flow(_)) if entry => {}
            _ => return,
        }
        let Some(q) = self.rd.own_hide_of(&mut self.ar, t, p) else {
            return;
        };
        let with_state = copy == CopyKind::CopyWithState;
        let written = if entry { None } else { self.written_hide(t, q) };
        let source = match written {
            _ if !copy.unlinked() => Source::reference(q),
            Some(WrittenHide::Reference) => Source::reference(q),
            None if !entry && !with_state => Source::reference(q),
            Some(WrittenHide::Literal(on)) if !self.hide_named => Source::constant(on),
            Some(WrittenHide::Literal(on)) if !with_state => Source::given(on),
            _ => {
                // Read as true or false: one not given is false.
                if let Some(prop) = self.ar.refs[q.index()].prop
                    && let Some(own) = RefProp::named(prop.of, crate::components::derived::OWN_HIDE)
                {
                    self.ar.ref_mut(q).prop = Some(own);
                }
                Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(Arg::Ref(q, Sel::Whole))))
            }
        };
        self.tables[t.index()].plans[e.index()].props[pi] = source;
    }

    /// A `<group>` made from an iteration, or from a component in one
    /// (`<group extend="$r[2]"/>`), shows nothing while the repeat is too
    /// short to have it (REPEATS-1.3, #3811): hidden then, where it writes
    /// no `hide` of its own.
    pub(super) fn hide_while_withheld(&mut self, t: TemplateId, e: ElemId) {
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        let (node, ty) = (row.node, row.component_type);
        let made = self.rd.iteration_copied(t, e);
        // One a bare `$r[2]` made is written by no element.
        let by_reference = made.is_some() && node == NodeId::NONE;
        if !ty.plays(crate::components::Role::Group)
            || row.copy.unlinked()
            || !by_reference
                && (row.cloned
                    || node == NodeId::NONE
                    || d.kind(node) != NodeKind::Element
                    || d.attr_peek(node, "hide").is_some())
        {
            return;
        }
        let (Some(p), Some(pi)) = (made.or(row.extend), ty.prop_index("hide")) else {
            return;
        };
        let plan = &self.ar.refs[p.index()];
        let Some((i, k)) = plan
            .steps
            .iter()
            .enumerate()
            .rev()
            .find_map(|(i, s)| match s {
                Step::Iter(ix) => Some((i, ix.constant_value()?)),
                _ => None,
            })
        else {
            return;
        };
        let (hops, steps) = (plan.hops, plan.steps[..i].to_vec());
        let q = self.ar.push_ref(RefPlan::made(
            hops,
            steps,
            None,
            RefDisplay::Spelled("(the repeat's count)".into()),
        ));
        let Ok((_, Some((st, x)))) = self.rd.ref_target(&self.ar, t, q) else {
            return;
        };
        if self.rd.written_iterations(st, x).is_some_and(|n| k <= n) {
            return;
        }
        let of = self.rd.referent_row(st, x).component_type;
        let Some(count) = of.resolve_prop("numItems") else {
            return;
        };
        self.ar.ref_mut(q).prop = Some(RefProp::of(of, count));
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        // While it has the iteration, its `hide` is what it was: none given,
        // or that of the group there it extends.
        let own = match props.get(pi) {
            Some(own) if is_absent(own) => own.clone(),
            Some(own @ Source::Flow(Flow::Alias(_))) => own.clone(),
            _ => return,
        };
        let mut hidden = |source| {
            props.push(source);
            Port::table(props.len() - 1)
        };
        let k = hidden(Source::constant(k as f64));
        let count = hidden(Source::reference(q));
        let held = hidden(Source::computed(OpSpec::Le, vec![k, count]));
        let place = hidden(Source::computed_k(OpSpec::Add, held, 1.0));
        let (withheld, own) = (hidden(Source::constant(1.0)), hidden(own));
        props[pi] = Source::computed(
            OpSpec::Vec(crate::program::VecOp::Choose { n: 2 }),
            vec![place, withheld, own],
        );
    }

    /// The `hide` that what `q` names writes, through what it extends; None
    /// where that isn't known until the document is built.
    fn written_hide(&self, t: TemplateId, q: RefId) -> Option<WrittenHide> {
        let (mut t, mut q) = (t, q);
        for _ in 0..32 {
            let (rt, re) = self.rd.target_in_iterations(&self.ar, t, q)?;
            let row = self.rd.referent_row(rt, re);
            if row.node == NodeId::NONE {
                return None;
            }
            if let Some(a) = self.rd.dast.attr_peek(row.node, "hide") {
                return Some(match self.rd.attr_text(a) {
                    Some(text) if let Some(on) = literal_hide(&text) => WrittenHide::Literal(on),
                    _ => WrittenHide::Reference,
                });
            }
            // A list made from one component has that as its content, and its
            // `hide` too ([`Self::hide_of_content_extend`]).
            match row.extend.or_else(|| self.rd.content_extend(rt, re)) {
                None => return Some(WrittenHide::Literal(0.0)),
                Some(p) => (t, q) = (rt, p),
            }
        }
        None
    }

    /// Whether attribute `a`, a `hide`, `fixed` or `disabled`, is read as a
    /// condition: an expression, or text that is neither `true` nor `false`
    /// (`2 > 1`, or `1`, a type mix, VALUES-1.4).
    pub(super) fn is_flag_condition(&self, a: AttrId) -> bool {
        match self.rd.attr_text(a) {
            Some(text) => literal_hide(&text).is_none(),
            None => self.is_attr_expression(a),
        }
    }

    /// The display settings of clone `e`, a component of a module's copy
    /// whose content that copy's attribute gives, `content` and the scope it
    /// is read in: those of what is the whole attribute (`k="$n"`), as of
    /// one written in it (VALUES-2.1), where the component as the module
    /// declares it, or what that extends, writes none.
    fn plan_given_display(
        &mut self,
        t: TemplateId,
        e: ElemId,
        (nodes, scope): (&[NodeId], ElemId),
    ) -> Result<()> {
        let ty = self.rd.own_row(t, e).component_type;
        if ty.def().flags.shows_rounded_digits
            || ty.def().flags.own_display_settings
            || (ty.prop_index("displayDigits")).is_none_or(|pi| ty.prop_defs()[pi].unnamed)
        {
            return Ok(());
        }
        let Some(p) = self.rd.own_row(t, e).extend else {
            return Ok(());
        };
        let sites = self.copy_sites(t, e, p).unwrap_or_default();
        let d = self.rd.dast;
        let writes = |name: &str| super::copies::site_attr(d, &sites, name).is_some();
        if self.tables[t.index()].plans[e.index()].settings().is_none()
            && let Some((from, entry)) =
                self.sole_entry_owner(t, scope, nodes, shows_one_value(ty))?
        {
            let plan = &mut self.tables[t.index()].plans[e.index()];
            plan.set_settings(Some(SettingsOf { from, entry }));
        }
        for (pi, def) in ty.prop_defs().iter().enumerate() {
            if def.from != PropFrom::Display
                || !crate::document::DISPLAY_SETTINGS.contains(&def.name)
                || !(self.tables[t.index()].plans[e.index()].props.get(pi)).is_some_and(is_absent)
                || writes(def.name)
                || match def.name {
                    "displayDigits" => writes("displayDecimals"),
                    "displayDecimals" => writes("displayDigits"),
                    _ => false,
                }
            {
                continue;
            }
            if let Some(source) = self.sole_child_setting(t, e, scope, nodes, def.name)? {
                self.tables[t.index()].plans[e.index()].props[pi] = source;
            }
        }
        Ok(())
    }

    /// Setting `name` of what is the whole content of element `e`, `nodes`
    /// read in `scope`, when that is one reference or one element.
    fn sole_child_setting(
        &mut self,
        t: TemplateId,
        e: ElemId,
        scope: ElemId,
        nodes: &[NodeId],
        name: &'static str,
    ) -> Result<Option<Source>> {
        let d = self.rd.dast;
        let mut sole = None;
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Text if d.str(n).trim().is_empty() => {}
                NodeKind::Macro | NodeKind::Element if sole.is_none() => sole = Some(n),
                NodeKind::Other => {}
                _ => return Ok(None),
            }
        }
        let Some(m) = sole else {
            return Ok(None);
        };
        // A list is no one value: what a number or a math makes of its
        // entries (a `<sum>`) shows by its own settings (INHERITANCE-1.8).
        let one_value = shows_one_value(self.rd.own_row(t, e).component_type);
        let several = |ty: ComponentType| one_value && is_several(ty);
        match d.kind(m) {
            // A value of a function, `<number>$$f(t)</number>`: as the
            // function says, as the `<evaluate>` it is shows (row 159).
            NodeKind::Element if d.attr(m, "function").is_some() => {
                self.function_setting(t, scope, m, name)
            }
            // A value written as the whole content (`<math><math
            // displayDigits="5">…</math></math>`): its setting, as a
            // reference's (#3478).
            NodeKind::Element
                if let Some(k) = (self.rd.elem_children(t, e).into_iter()).find(|&k| {
                    let row = self.rd.own_row(t, k);
                    row.node == m && several(row.component_type)
                }) =>
            {
                let named = RefDisplay::Spelled("(a child)".into());
                let list = RefPlan::made(0, vec![Step::Elem(k)], None, named);
                let list = self.ar.push_ref(list);
                self.setting_of_one_item(t, e, list, name)
            }
            NodeKind::Element => Ok(self.rd.elem_children(t, e).into_iter().find_map(|k| {
                let row = self.rd.own_row(t, k);
                (row.node == m)
                    .then(|| row.component_type.prop_index(name))
                    .flatten()
                    .filter(|&pi| row.component_type.prop_defs()[pi].from == PropFrom::Display)
                    .map(|pi| Source::alias(Arg::Elem(k, Port::saturating(pi))))
            })),
            // A function holding a math input takes only what the input
            // writes, not its own defaults (10 digits), as in the current
            // core; a math or a number holding one takes both (VALUES-2.1).
            _ => {
                let defaults = !self
                    .rd
                    .own_row(t, e)
                    .component_type
                    .plays(crate::components::Role::Function);
                let found = self.ref_setting(t, scope, m, name, defaults, one_value)?;
                if found.is_some()
                    || !one_value
                    || d.macro_has_index(m)
                    // Before the reference is planned again, for each setting.
                    || self.setting_written(name).is_none()
                {
                    return Ok(found);
                }
                let n = self.ar.refs.len();
                // One that can't be planned is refused where the content
                // reads it.
                let Ok(list) = self.rd.plan_ref(&mut self.ar, t, scope, m) else {
                    return Ok(None);
                };
                let several = (self.rd.ref_target_type(&self.ar, t, list)?).is_some_and(is_several);
                match several && self.ar.refs[list.index()].prop.is_none() {
                    true => self.setting_of_one_item(t, e, list, name),
                    false => {
                        self.ar.truncate_refs(n);
                        Ok(None)
                    }
                }
            }
        }
    }

    /// The place of display setting `name` among
    /// [`DISPLAY_SETTINGS`](crate::document::DISPLAY_SETTINGS), where
    /// something in the document writes it.
    fn setting_written(&self, name: &str) -> Option<usize> {
        (crate::document::DISPLAY_SETTINGS.iter())
            .position(|&n| n == name)
            .filter(|&at| self.settings_said[at])
    }

    /// Setting `name` the one item of the list `p` names shows by, for an
    /// operator `e` over it alone, while it has one item: that is then the
    /// one value of its content (VALUES-2.1, #4378). None for a list of any
    /// other count.
    fn setting_of_one_item(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        name: &'static str,
    ) -> Result<Option<Source>> {
        let (Some(at), Some((rt, x))) = (
            self.setting_written(name),
            self.rd.static_target(&self.ar, t, p),
        ) else {
            return Ok(None);
        };
        let row = self.rd.referent_row(rt, x);
        let count = match self.static_entries(t, p) {
            Some(1) => None,
            Some(_) => return Ok(None),
            None => {
                let ty = row.component_type;
                let counted = || {
                    let count = crate::components::AggOp::Count;
                    ty.aggregate_prop(count, Collection::Gathered)
                };
                let Some(prop) = (ty.live_len().or_else(|| ty.count_prop())).or_else(counted)
                else {
                    return Ok(None);
                };
                let mut count = self.ar.refs[p.index()].clone();
                count.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(prop))));
                Some(self.ar.push_ref(count))
            }
        };
        let first = match row.body {
            Body::Repeat { .. } => {
                let mut first = self.ar.refs[p.index()].clone();
                first.steps.push(Step::Iter(IndexPlan::constant(1)));
                self.ar.push_ref(first)
            }
            _ => self.entry_ref(t, p, 1),
        };
        let mut item = self.entry_setting(t, first, name, at)?;
        // A repeat's, as the one component its iteration holds, or as what
        // the list a reference there is an item of writes (`$ev.number`).
        if item.is_none()
            && let Body::Repeat { template } = row.body
        {
            if let Some((_, refs)) = self.first_repeat_objects(t, p, 1) {
                item = self.setting_of(t, refs[0], name, true, false)?;
            } else if let [Child::Macro(id)] = *self.rd.template_children(template)
                && let node = self.rd.ref_child(template, id).node
                && let Ok(q) = self.rd.plan_ref(&mut self.ar, template, ROOT_SCOPE, node)
            {
                let mut owner = self.ar.refs[q.index()].clone();
                (owner.prop, owner.then) = (None, None);
                let owner = self.ar.push_ref(owner);
                item = self.entry_setting(template, owner, name, at)?;
                // A setting a value gives, read from here.
                if let Some(Source::Flow(Flow::Alias(Arg::Ref(q, Sel::Whole)))) = item {
                    let mut of = self.ar.refs[q.index()].clone();
                    let out = of.hops.checked_sub(1);
                    of.hops = out.unwrap_or(0) + self.ar.refs[p.index()].hops;
                    item = (out.is_some()).then(|| Source::reference(self.ar.push_ref(of)));
                }
            }
        }
        let (Some(item), Some(count)) = (item.clone(), count) else {
            return Ok(item);
        };
        let [item, count, one] = [item, Source::reference(count), Source::constant(1.0)]
            .map(|source| self.hide(t, e, source));
        let sole = self.hide(t, e, Source::computed(OpSpec::Eq, vec![count, one]));
        Ok(Some(Source::computed(
            OpSpec::Vec(VecOp::Choose { n: 1 }),
            vec![sole, item],
        )))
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
        // A function that is a component's property (`$ode.numericalSolution`,
        // `$ode.numericalSolutions[1]`) shows as that component says
        // (PROPERTIES-1.1, #5537).
        let d = self.rd.dast;
        // Planned without reporting: the `<evaluate>` reports its own
        // reference where it names nothing.
        if d.macro_path(m).len() == 2
            && let Ok(p) = self.rd.plan_ref_naming(&mut self.ar, t, scope, m)
        {
            let plan = &self.ar.refs[p.index()];
            // `.math` is the referent's own value (`ref_setting`); a path
            // through a choice (`$s.f`) names no one owner.
            let plain = plan.steps.iter().all(|s| matches!(s, Step::Elem(_)));
            if plain && plan.prop.is_some_and(|rp| rp.name() != "math") {
                let mut owner = plan.clone();
                owner.prop = None;
                owner.entries.clear();
                owner.then = None;
                let q = self.ar.push_ref(owner);
                // Only what it writes: its own settings may come from a
                // reference in it (`variables="$v"`), which its solution
                // doesn't show by.
                let has = self
                    .rd
                    .ref_target_type(&self.ar, t, q)?
                    .is_some_and(|ty| ty.prop_index(name).is_some());
                if !has || !self.writes_setting(t, q, name)? {
                    return Ok(None);
                }
                return self.spelled_setting(t, q, name);
            }
            // One in an option (`$o.f`) is named here for no value of it.
            if plan.prop.is_none() {
                self.ar.evaluated_refs.insert(p);
            }
        }
        self.ref_setting(t, scope, m, name, false, false)
    }

    /// Setting `name` of what macro `m` names, when it is one bare name
    /// (no index, no prop) of a component whose type has the setting: a
    /// reference to it. A referent that writes none holds it not given,
    /// so the reader goes on to the default. With `one_value`, a list, which
    /// is several, has none to give.
    fn ref_setting(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        name: &'static str,
        defaults: bool,
        one_value: bool,
    ) -> Result<Option<Source>> {
        let d = self.rd.dast;
        let path = d.macro_path(m);
        let of_math = path.len() == 2 && d.strings.get(path[1]) == "math";
        let of_credit = name == "displayDigits"
            && path.len() > 1
            && (path.last())
                .is_some_and(|&s| crate::components::CREDITS.contains(&d.strings.get(s)));
        if path.len() != 1 && !of_math && !of_credit {
            return Ok(None);
        }
        if d.macro_has_index(m) {
            return Ok(None);
        }
        // A credit's digits are its own setting's (answer.credit-display).
        if of_credit {
            let p = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
            return Ok(self.credit_digits(t, p).map(Source::reference));
        }
        // A select of several named whole has no setting of one value.
        if self.rd.several_picks(&mut self.ar, t, scope, m).is_some() {
            return Ok(None);
        }
        let p = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
        // A number's math keeps its display settings (PROPERTIES-1.1):
        // `$n.math` reads `$n`'s.
        if let Some(rp) = self.ar.refs[p.index()].prop {
            if rp.name() != "math" || !self.ar.refs[p.index()].entries.is_empty() {
                return Ok(None);
            }
            let mut owner = self.ar.refs[p.index()].clone();
            owner.prop = None;
            let q = self.ar.push_ref(owner);
            return self.setting_of(t, q, name, defaults, one_value);
        }
        self.setting_of(t, p, name, defaults, one_value)
    }

    /// Setting `name` of what reference `p`, naming a component whole,
    /// names, when its type has it.
    fn setting_of(
        &mut self,
        t: TemplateId,
        p: RefId,
        name: &'static str,
        defaults: bool,
        one_value: bool,
    ) -> Result<Option<Source>> {
        let has_setting = self
            .rd
            .ref_target_type(&self.ar, t, p)?
            .is_some_and(|ty| ty.prop_index(name).is_some() && !(one_value && is_several(ty)));
        if !has_setting {
            return Ok(None);
        }
        // A math input's own defaults (10 digits, no small number as zero)
        // are no setting it writes: a reader that takes no `defaults` goes
        // on to its own (#3630). An extend may write its settings elsewhere.
        if !defaults
            && let (Some(ty), Some(_)) = self.rd.ref_target(&self.ar, t, p)?
            && crate::components::has_own_display_defaults(ty)
            && !self.writes_setting(t, p, name)?
        {
            return Ok(None);
        }
        self.spelled_setting(t, p, name)
    }

    /// Whether what reference `p` names writes setting `name` (or extends
    /// a referent): a repeat's item over a `<collect>` is written nowhere,
    /// standing for each input gathered, whose settings the view reads
    /// (`settings_from`, `Document::display_settings`).
    fn writes_setting(&mut self, t: TemplateId, p: RefId, name: &'static str) -> Result<bool> {
        let d = self.rd.dast;
        let (_, Some((rt, re))) = self.rd.ref_target(&self.ar, t, p)? else {
            return Ok(false);
        };
        let el = self.rd.outlined_elem(rt, re)?;
        // One made again in a copied container reads its source's.
        let node = match el.node {
            NodeId::NONE => el.source(),
            node => node,
        };
        if node == NodeId::NONE {
            return Ok(false);
        }
        let written = |n: &str| d.attr(node, n).is_some();
        Ok(written_extend(d, node)
            || match name {
                "displayDigits" | "displayDecimals" => {
                    written("displayDigits") || written("displayDecimals")
                }
                _ => written(name),
            })
    }

    /// Setting `name` of what reference `p` names, as a reference the
    /// compile spells.
    fn spelled_setting(
        &mut self,
        t: TemplateId,
        p: RefId,
        name: &'static str,
    ) -> Result<Option<Source>> {
        let d = self.rd.dast;
        let named = self.rd.prop_named(&self.ar, t, p, name)?;
        // A plan the compile spells: the reader takes the setting not
        // given, not the default an author's `$m.displayDigits` reads
        // (`walk`).
        let spelled = format!("{}.{name}", self.ar.ref_display(d, p));
        let plan = self.ar.ref_mut(p);
        plan.prop = named;
        plan.display = RefDisplay::Spelled(spelled.into());
        Ok(Some(Source::reference(p)))
    }
}

impl crate::document::Around<RefId> {
    /// Setting `k`, which a component holds at `own`, filled in by what the
    /// containers around it say where it is not given, nor is `other`, the
    /// one of digits and decimals it is not: the two are one. `push` holds a
    /// source at a port.
    pub(crate) fn fills(
        &self,
        k: usize,
        own: Port,
        other: Option<Port>,
        push: &mut dyn FnMut(Source) -> Port,
    ) -> Port {
        let fixed = self.fixed[k];
        let mut fill = push(Source::constant(fixed));
        let mut live = false;
        for q in self.live(k) {
            let held = push(Source::reference(q));
            fill = push(Source::computed(OpSpec::NanTo, vec![held, fill]));
            live = true;
        }
        if let Some(other) = other {
            let given = push(Source::computed_k(OpSpec::Mul, other, 0.0));
            let free = push(Source::computed_k(OpSpec::NanTo, given, 1.0));
            let some = push(match live {
                true => Source::computed(OpSpec::Mul, vec![free, fill]),
                false => Source::computed_k(OpSpec::Mul, free, fixed),
            });
            fill = push(Source::computed(OpSpec::Div, vec![some, free]));
        }
        push(Source::computed(OpSpec::NanTo, vec![own, fill]))
    }
}

/// The `hide` a component writes ([`Planning::written_hide`]).
enum WrittenHide {
    /// A literal, or nothing: 1 or 0.
    Literal(f64),
    /// A reference or a condition.
    Reference,
}

/// Whether type `ty` is a list of values, whichever way it holds them.
fn holds_values(ty: ComponentType) -> bool {
    use crate::components::values::list::{is_list, is_typed_list};
    is_list(ty) || is_typed_list(ty)
}

/// Whether a component of type `ty` shows one number or math.
fn shows_one_value(ty: ComponentType) -> bool {
    use crate::components::TextKind;
    matches!(
        ty.text_kind(),
        Some(TextKind::Number(_) | TextKind::Math(..))
    )
}

/// Whether type `ty` is a list, written or made: several values, not one. A
/// tag that draws one value unless asked for more (`<selectRandomNumbers>`)
/// stands for it, and is none.
fn is_several(ty: ComponentType) -> bool {
    crate::components::structure::one_draw_count_attr(ty).is_none()
        && (crate::compile::read::values::is_a_list(ty)
            || crate::components::values::list::is_settled_list(ty))
}

/// Whether a `hide` written as `text` hides, 1 or 0: bare or `true`, or
/// `false`, in any case; None for other text, which is read as a condition.
fn literal_hide(text: &str) -> Option<f64> {
    match text.trim().to_ascii_lowercase().as_str() {
        "" | "true" => Some(1.0),
        "false" => Some(0.0),
        _ => None,
    }
}

/// A display setting `name` written as the literal `text`: a number as
/// written; a flag bare or `true` on (`displaySmallAsZero` its default
/// threshold, 1e-14), `false` off; anything else not given (NaN).
fn literal_setting(name: &str, text: &str) -> f64 {
    let text = text.trim().to_ascii_lowercase();
    match text.as_str() {
        "" | "true" if name == "displaySmallAsZero" => 1e-14,
        // A count of digits written `true` (or with no value) is a value it
        // doesn't take: an error at it (ATTRIBUTES-1.1, #5065).
        "true" | "false" if matches!(name, "displayDigits" | "displayDecimals") => f64::NAN,
        "" | "true" => 1.0,
        "false" => 0.0,
        _ => text.parse().unwrap_or(f64::NAN),
    }
}

/// The value literal `text` names among `choices`, as a presentation
/// setting is read (ADR 0089): trimmed and lower-cased, `written=value`
/// read as `value`; None for one it names none of.
fn pick_choice(choices: &'static [&'static str], text: &str) -> Option<&'static str> {
    let written = text.trim().to_ascii_lowercase();
    choices
        .iter()
        .filter(|&&c| !c.starts_with('#'))
        .find_map(|&c| match c.split_once('=') {
            Some((k, v)) => (k == written).then_some(v),
            None => (c == written).then_some(c),
        })
}

/// An echoed attribute written as a literal `text`, read as the current
/// core reads an attribute of its prop's type (ADR 0124): a boolean on when
/// written bare or `true` (in any case), else off; a number as the number
/// the trimmed text writes, else NaN; a text as written.
fn echo_value(kind: Option<ValueKind>, text: &str) -> Option<f64> {
    match kind {
        Some(ValueKind::Boolean) => {
            let on = matches!(text.trim().to_ascii_lowercase().as_str(), "" | "true");
            Some(if on { 1.0 } else { 0.0 })
        }
        Some(ValueKind::Number) => Some(text.trim().parse().unwrap_or(f64::NAN)),
        _ => None,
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
    pub(super) fn hide(&mut self, t: TemplateId, e: ElemId, source: Source) -> Port {
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        props.push(source);
        Port::table(props.len() - 1)
    }

    /// What the nearest graph around element `e` of template `t` writes of
    /// a setting `name` the elements in it take from it: a point's
    /// `hideOffGraphIndicator`, its graph's `hideOffGraphIndicators`, as
    /// the view reads it.
    fn of_its_graph(&self, mut t: TemplateId, mut e: ElemId, name: &str) -> Option<String> {
        if name != "hideOffGraphIndicator" {
            return None;
        }
        while let Some((at, ae, row)) = self.rd.enclosing_row(t, e) {
            if row.component_type.graph_bounds().is_some() {
                if row.node == NodeId::NONE {
                    return None;
                }
                let a = self.rd.dast.attr_peek(row.node, "hideOffGraphIndicators")?;
                return self.rd.attr_text(a);
            }
            (t, e) = (at, ae);
        }
        None
    }

    /// An echoed attribute written as the literal `text` (ADR 0124): a
    /// boolean or a number as [`echo_value`] reads it, else a given text
    /// as written. A prop of another type is no echo: the type tests hold
    /// every echo to these.
    fn echo_literal(&mut self, kind: Option<ValueKind>, text: &str) -> Source {
        match echo_value(kind, text) {
            Some(v) => Source::constant(v),
            None => self.choice_text(text),
        }
    }

    /// `source` as an integer echo holds it ([`Echo::integer`]): rounded
    /// as `Math.round` rounds, `none` where it is no number. A constant at once;
    /// else as computed, which a tick may change.
    ///
    /// [`Echo::integer`]: crate::components::derived::Echo::integer
    fn integer(&mut self, t: TemplateId, e: ElemId, source: Source, none: f64) -> Source {
        if let Source::Leaf(Leaf::Const(v)) = source {
            let v = crate::program::js_round(v);
            return Source::constant(if v.is_nan() { none } else { v });
        }
        let given = self.hide(t, e, source);
        let rounded = self.hide(t, e, Source::computed(OpSpec::Round, vec![given]));
        Source::computed_k(OpSpec::NanTo, rounded, none)
    }

    /// An echoed attribute of text written with references: what is written
    /// together, a number as it shows.
    fn echo_joined(&mut self, t: TemplateId, e: ElemId, a: AttrId) -> Result<Source> {
        let d = self.rd.dast;
        let Elem {
            component_type,
            name_scope: scope,
            ..
        } = *self.rd.own_row(t, e);
        let nodes: Vec<NodeId> = (d.attr_children(a).iter().copied())
            .filter(|&n| matches!(d.kind(n), NodeKind::Text | NodeKind::Macro))
            .collect();
        let ports = std::mem::take(&mut self.tables[t.index()].plans[e.index()].props);
        let mut wiring = ElemWiring::resume(component_type, ports);
        let held = self.plan_text_of(t, e, scope, &mut wiring, &nodes, true);
        self.tables[t.index()].plans[e.index()].props = wiring.into_ports();
        Ok(Source::own(held?))
    }

    /// An echoed attribute written with references (ADR 0124): one
    /// reference as the value it names, a boolean one fitted to a boolean,
    /// a text one to the text a `true`, a `false` or a number shows; a number or a
    /// boolean written as an expression as the value it computes. Anything
    /// else is refused.
    pub(super) fn echo_reference(
        &mut self,
        t: TemplateId,
        e: ElemId,
        a: AttrId,
        name: &str,
        kind: Option<ValueKind>,
    ) -> Result<Source> {
        let Elem {
            component_type,
            name_scope: scope,
            ..
        } = *self.rd.own_row(t, e);
        let d = self.rd.dast;
        match kind {
            Some(ValueKind::Boolean) if self.rd.single_macro(a).is_none() => {
                let ports = std::mem::take(&mut self.tables[t.index()].plans[e.index()].props);
                let mut wiring = ElemWiring::resume(component_type, ports);
                let held = self.plan_condition(t, scope, &mut wiring, d.attr_children(a));
                self.tables[t.index()].plans[e.index()].props = wiring.into_ports();
                Ok(Source::own(held?))
            }
            Some(ValueKind::Boolean | ValueKind::Number) => {
                let source =
                    self.rd
                        .plan_value(&mut self.ar, t, scope, name, d.attr_children(a), None)?;
                Ok(if kind == Some(ValueKind::Boolean) {
                    self.fit_boolean(t, source)
                } else {
                    self.rd.number_of_text_ref(&mut self.ar, t, source)
                })
            }
            _ => {
                // A reference beside other words (`width="$n px"`).
                let Some(m) = self.rd.single_macro(a) else {
                    return self.echo_joined(t, e, a);
                };
                let p = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
                let p = self.rd.word_shown(&mut self.ar, t, p);
                match self.rd.ref_value_kind(&self.ar, t, p) {
                    Some(ValueKind::Text) => Ok(Source::reference(p)),
                    Some(ValueKind::Boolean) => {
                        let at = self.hide(t, e, Source::reference(p));
                        let pick = self.hide(t, e, Source::computed_k(OpSpec::Add, at, 1.0));
                        let no = self.choice_text("false");
                        let no = self.hide(t, e, no);
                        let yes = self.choice_text("true");
                        let yes = self.hide(t, e, yes);
                        Ok(Source::computed(
                            OpSpec::Vec(VecOp::Choose { n: 2 }),
                            vec![pick, no, yes],
                        ))
                    }
                    // A number as it shows: a slider's width, in pixels. One
                    // that names nothing has its own error, and is a blank.
                    Some(ValueKind::Number | ValueKind::Math) => self.echo_joined(t, e, a),
                    _ if self.ar.refs[p.index()].names_nothing() => self.echo_joined(t, e, a),
                    _ => Err(Error::Unsupported(format!(
                        "{name}=\"{}\": only a literal or a reference to a text or a boolean is modelled",
                        d.macro_display(m)
                    ))),
                }
            }
        }
    }

    /// [`Self::plan_setting`] of an echoed attribute of words: the info at
    /// one read from an input is the echo's own
    /// ([`Self::info_setting_from_input`]).
    fn plan_echo_setting(
        &mut self,
        t: TemplateId,
        e: ElemId,
        a: AttrId,
        name: &str,
        choices: &'static [&'static str],
    ) -> Result<Source> {
        let said = self.ar.warnings.len();
        let source = self.plan_setting(t, e, a, name, choices, None);
        let mut k = said;
        while k < self.ar.warnings.len() {
            if self.ar.warnings[k].code == "cells-setting-default" {
                self.ar.warnings.remove(k);
            } else {
                k += 1;
            }
        }
        source
    }

    /// Keep the default of echo row `op`, which a reference reads where
    /// nothing writes it.
    fn plan_echo_default(&mut self, op: u8, echo: crate::components::derived::Echo) {
        if self.planned.echo_defaults.contains_key(&op) {
            return;
        }
        let default = match echo.choices {
            Some(_) => self.echo_text_value(echo.default),
            None => match echo_value(echo_kind(echo), echo.default) {
                Some(v) => v,
                None => self.echo_text_value(echo.default),
            },
        };
        self.planned.echo_defaults.insert(op, default);
    }

    /// A given text cell holding `text`.
    /// Text `text` as a string id's value, for an echo's default.
    fn echo_text_value(&mut self, text: &str) -> f64 {
        self.ar.intern_literal(self.rd.dast, text).to_value()
    }

    /// The defaults a reference to an input of type `input` has as its value
    /// ([`Planned::value_defaults`](crate::compile::ir::Planned::value_defaults)).
    fn plan_value_defaults(&mut self, input: ComponentType) {
        use crate::components::types::StandsIn;
        let Some(StandsIn::IsItsValue { ty, .. }) = input.typing().and_then(|t| t.stands_in) else {
            return;
        };
        for def in ty.prop_defs() {
            // Shown wherever it is (INHERITANCE-1.5), and with no flag of its
            // own (a text's `isLatex`) set.
            let flag = def.boolean && matches!(def.from, PropFrom::ByPlanner);
            let value = if def.name == "hide" || flag {
                Some(0.0)
            } else if let Some(default) = def.echo
                && !crate::compile::unread_derived(def)
            {
                let kind = ty.prop_type(def.name).and_then(|p| p.value_kind());
                Some(match echo_value(kind, default) {
                    Some(v) => v,
                    None => self.echo_text_value(default),
                })
            } else {
                None
            };
            if let Some(value) = value {
                self.planned.value_defaults.insert((ty, def.name), value);
            }
        }
    }

    /// Setting `error` at `node`, a tag of `ty`, its message naming the
    /// tag it is made without (DIAGNOSTICS-2.8): `so the <graph> is made`.
    fn setting_error(&mut self, node: NodeId, ty: ComponentType, error: &Error) {
        let mut d = crate::Diagnostic::error(Some(node), error);
        d.message = d.message.replacen(
            "so the tag is made",
            &format!("so the <{}> is made", ty.tag()),
            1,
        );
        self.ar.report(d);
    }

    pub(super) fn choice_text(&mut self, text: &str) -> Source {
        let id = self.ar.intern_literal(self.rd.dast, text);
        Source::Leaf(Leaf::GivenText(Some(id)))
    }

    /// Reference `m` of a setting, read where it is written: at element
    /// `scope`'s place in template `t`, or at `site` for a copy's.
    fn setting_ref(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        site: Option<&AttrSite>,
    ) -> Result<RefId> {
        let Some(site) = site else {
            return self.rd.plan_ref(&mut self.ar, t, scope, m);
        };
        let p = self.rd.plan_ref(&mut self.ar, site.t, site.scope, m)?;
        match self.read_at_site(site, Source::reference(p)) {
            Source::Flow(Flow::Alias(Arg::Ref(p, _))) => Ok(p),
            _ => Err(Error::Internal("a reference read as one".into())),
        }
    }

    /// The reference element `e` extends or copies, where what it names is
    /// an element of a type with the same setting at port `pi`.
    fn setting_referent(&self, t: TemplateId, e: ElemId, pi: usize) -> Option<RefId> {
        let row = self.rd.own_row(t, e);
        let p = self.tables[t.index()].plans[e.index()]
            .extend
            .or(row.extend)?;
        let plan = &self.ar.refs[p.index()];
        if plan.names_nothing() || plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let theirs = match self.rd.read_target(&self.ar, t, p) {
            Some((rt, re)) if self.tables[rt.index()].is_box(re) => return None,
            Some((rt, re)) => self.rd.referent_row(rt, re).component_type,
            None if self.names_a_made_point(t, p) => return None,
            // One a collect gathers or an index chooses: of its type.
            None => self.rd.ref_target(&self.ar, t, p).ok()?.0?,
        };
        let name = row.component_type.prop_defs()[pi].name;
        (theirs.prop_index(name) == Some(pi)).then_some(p)
    }

    /// Whether reference `p` names a point a shape or a list makes, which
    /// writes nothing of its own.
    pub(super) fn names_a_made_point(&self, t: TemplateId, p: RefId) -> bool {
        match self.ar.refs[p.index()].steps.last() {
            Some(Step::Item(Collection::ListPoints, _)) => true,
            Some(Step::Iter(_)) => (self.rd.ref_target(&self.ar, t, p).ok())
                .and_then(|target| self.rd.iterations_child(target.1?))
                .is_some_and(|(t, e)| self.rd.referent_row(t, e).node == NodeId::NONE),
            _ => false,
        }
    }

    /// An info at attribute `name` of element `e` of template `t` when it
    /// is a choice of settings among `choices` read from text a reader
    /// types: its `default` while that is none of them, at load and for
    /// good (DIAGNOSTICS-2.9, #5180). A choice or boolean input offers the
    /// settings it gives. Not yet an `<animateFromSequence>`'s, whose cases
    /// another stream owns.
    fn info_setting_from_input(
        &mut self,
        t: TemplateId,
        e: ElemId,
        name: &str,
        choices: &'static [&'static str],
        default: &str,
    ) {
        let Elem {
            node,
            component_type,
            name_scope,
            ..
        } = *self.rd.own_row(t, e);
        let d = self.rd.dast;
        if node == NodeId::NONE
            || d.kind(node) != NodeKind::Element
            || component_type.tag() == "animateFromSequence"
        {
            return;
        }
        // `format` says how the source is read, so a reference there is an
        // error at it (ATTRIBUTES-1.2), and nothing of it is followed (#3010).
        if name == "format" {
            return;
        }
        let Some(a) = d.attr_peek(node, name) else {
            return;
        };
        if self.rd.attr_text(a).is_some() {
            return;
        }
        let Some((reference, ty, input)) = self.rd.attr_input_elem_of(t, name_scope, a) else {
            return;
        };
        match ty.response() {
            Some(crate::components::ResponseKind::Text(_)) => {}
            // A choice input holds none until a choice is made (#4210),
            // unless one is chosen from the start, each of its settings.
            Some(crate::components::ResponseKind::Index(_))
                if !self
                    .choice_input_always_gives(input, |t| pick_choice(choices, t).is_some()) => {}
            _ => return,
        }
        let attr = d.attr_name(a).to_string();
        let default = pick_choice(choices, default).unwrap_or(default).to_string();
        let mut info = crate::Diagnostic::info(
            "cells-setting-default",
            Some(node),
            format!(
                "`{attr}` is read from `{reference}`, which a reader enters: while it is none of its settings, `{default}` is used"
            ),
        );
        info.args =
            crate::diagnostics::texts(crate::diagnostics::setting_default(&attr, Some(default)));
        info.attribute = Some(attr);
        self.ar.report(info);
    }

    /// Whether the choice input written at `node` holds a text `takes`
    /// accepts from the start and for good: a choice chosen from the start,
    /// no `bindValueTo`, and each choice the literal text of one.
    pub(super) fn choice_input_always_gives(
        &self,
        node: NodeId,
        takes: impl Fn(&str) -> bool,
    ) -> bool {
        let d = self.rd.dast;
        if node == NodeId::NONE || d.kind(node) != NodeKind::Element {
            return false;
        }
        let kids: Vec<NodeId> = d
            .children(node)
            .iter()
            .copied()
            .filter(|&k| d.kind(k) == NodeKind::Element)
            // What describes it offers no choice.
            .filter(|&k| {
                !["label", "shortDescription", "description"]
                    .iter()
                    .any(|t| d.str(k).eq_ignore_ascii_case(t))
            })
            .collect();
        let chosen = d.attr_peek(node, "preselectChoice").is_some()
            || kids.iter().any(|&k| d.attr_peek(k, "preSelect").is_some());
        let setting = |k: NodeId| {
            d.str(k).eq_ignore_ascii_case("choice")
                && d.children(k).iter().all(|&c| d.kind(c) == NodeKind::Text)
                && takes(&d.children(k).iter().map(|&c| d.str(c)).collect::<String>())
        };
        chosen
            && d.attr_peek(node, "bindValueTo").is_none()
            && !kids.is_empty()
            && kids.iter().all(|&k| setting(k))
    }

    /// A `displayDigits` or `displayDecimals` that node `node` writes as a
    /// value read from what a reader enters can be no number: an info at
    /// it, at load, there for good, the value rounded by default meanwhile
    /// (DIAGNOSTICS-2.9, #3494).
    fn info_rounding_from_input(&mut self, t: TemplateId, scope: ElemId, node: NodeId, name: &str) {
        let d = self.rd.dast;
        if !matches!(name, "displayDigits" | "displayDecimals") || node == NodeId::NONE {
            return;
        }
        let Some(a) = d.attr_peek(node, name) else {
            return;
        };
        if self.rd.attr_text(a).is_some() || !self.rd.reads_an_input(t, scope, d.attr_children(a)) {
            return;
        }
        let attr = d.attr_name(a).to_string();
        let mut info = crate::Diagnostic::info(
            "cells-setting-default",
            Some(node),
            format!(
                "`{attr}` is read from what a reader enters: while that is no number, the value is rounded as if it weren't written"
            ),
        );
        info.args = crate::diagnostics::texts(crate::diagnostics::meanwhile_args(
            &attr,
            crate::diagnostics::Meanwhile::Unwritten,
        ));
        info.attribute = Some(attr);
        self.ar.report(info);
    }

    /// A presentation setting written as a text among `choices` (ADR
    /// 0089), as the current core reads an attribute with valid values:
    /// trimmed and lower-cased, a value it does not take its default (the
    /// first), with a warning when written literally. A reference to a
    /// text is read in the tick (`SymKind::TextChoice`), its inputs
    /// hidden ports after the plan's; a reference to anything else is
    /// refused.
    /// Reference `m`, written in setting `name`, whose value is of a type
    /// none of the setting's words is: a type mix at the reference
    /// (VALUES-1.4, ATTRIBUTES-1.4).
    /// `doenet-w0279` at attribute `a` of `node`, read from a text that
    /// can't change, `text`, which is none of the words of `choices`
    /// (ATTRIBUTES-1.4, #5711, #5713): read as not written.
    pub(super) fn say_text_not_a_word(
        &mut self,
        node: NodeId,
        a: AttrId,
        text: &str,
        choices: &'static [&'static str],
    ) {
        let attr = self.rd.dast.attr_name(a).to_string();
        let (message, args) = text_not_a_word(&attr, text, choices);
        self.ar
            .warn_at_attribute(node, &attr, "doenet-w0279", &message, args);
    }

    pub(super) fn setting_type_mix(&mut self, m: NodeId, name: &str) {
        let message = format!(
            "`${}` isn't a text, so it is none of the words `{name}` takes, and `{name}` is read as not written. Write one of the words, or name a text that holds one.",
            self.rd.dast.macro_display(m)
        );
        self.ar.type_mix(m, &message);
    }

    /// The settings of element `e` written as one reference to a point,
    /// each an error at it, where the element is boxed by another error
    /// before its settings are read: reported beside that one, as the
    /// current core reports each attribute (DIAGNOSTICS-2.8, #3072).
    pub(super) fn report_point_settings(&mut self, t: TemplateId, e: ElemId) {
        let Elem {
            node,
            component_type,
            name_scope: scope,
            ..
        } = *self.rd.own_row(t, e);
        if node == NodeId::NONE || self.rd.dast.kind(node) != crate::dast::NodeKind::Element {
            return;
        }
        // A box's row is the box's: the settings are the tag's as written.
        let component_type =
            ComponentType::from_tag(self.rd.dast.str(node)).unwrap_or(component_type);
        for def in component_type.prop_defs() {
            if def.choices.is_none() || def.echo.is_some() {
                continue;
            }
            let Some(a) = self.rd.dast.attr(node, def.name) else {
                continue;
            };
            let Some(m) = self.rd.single_macro(a) else {
                continue;
            };
            let Ok(p) = self.rd.plan_ref(&mut self.ar, t, scope, m) else {
                continue;
            };
            if self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Point) {
                self.setting_type_mix(m, def.name);
            }
        }
    }

    fn plan_setting(
        &mut self,
        t: TemplateId,
        e: ElemId,
        a: AttrId,
        name: &str,
        choices: &'static [&'static str],
        site: Option<&AttrSite>,
    ) -> Result<Source> {
        let Elem {
            node,
            name_scope: scope,
            component_type,
            ..
        } = *self.rd.own_row(t, e);
        let default = choice_value(choices[0]);
        // A setting that may be two positive numbers instead (a graph's
        // `grid="1 2"`, ADR 0100), when it is not one of its texts.
        if let Some(source) = self.plan_spacings(t, e, a, name, choices, site)? {
            return Ok(source);
        }
        if let Some(text) = self.rd.attr_text(a) {
            let written = text.trim().to_ascii_lowercase();
            let picked = choices
                .iter()
                .filter(|&&c| !c.starts_with('#'))
                .find_map(|&c| match c.split_once('=') {
                    Some((k, v)) => (k == written).then_some(v),
                    None => (c == written).then_some(c),
                });
            let value = match picked {
                Some(v) => v,
                None => {
                    // An error at the attribute, read as not written
                    // (DIAGNOSTICS-2.8, #3072).
                    let error = Error::BadKeyword {
                        attr: self.rd.dast.attr_name(a).to_string(),
                        text: text.trim().to_string(),
                        allowed: choices_allowed(choices),
                    };
                    self.setting_error(node, component_type, &error);
                    default
                }
            };
            return Ok(self.choice_text(value));
        }
        let Some(m) = self.rd.single_macro(a) else {
            return Err(Error::BadValue {
                attr: name.into(),
                text: String::new(),
            });
        };
        let p = self.setting_ref(t, scope, m, site)?;
        // A setting read from what a reader types is its default while
        // that is none of its texts: an info at the attribute, decided at
        // compile and there for good, whatever it holds then
        // (DIAGNOSTICS-2.2, DIAGNOSTICS-2.9, #3072, #5180).
        let from_input = match self.rd.plan_elem_target(&self.ar, t, p) {
            // Not yet an `<animateFromSequence>`'s, whose cases another
            // stream owns.
            _ if component_type.tag() == "animateFromSequence" => false,
            Some(_) => self
                .rd
                .referent_type(
                    &self.ar,
                    self.boxes.visible(&self.tables),
                    &mut self.planned.reads,
                    t,
                    e,
                    p,
                )?
                // An input of typed text: one that chooses among values
                // (a choice or boolean input) gives the settings it offers.
                .is_some_and(|ty| {
                    matches!(
                        ty.response(),
                        Some(crate::components::ResponseKind::Text(_))
                    )
                }),
            None => false,
        };
        if from_input {
            let attr = self.rd.dast.attr_name(a).to_string();
            let mut d = crate::Diagnostic::info(
                "cells-setting-default",
                Some(node),
                format!(
                    "`{attr}` is read from `${}`, which a reader enters: while it is none of its settings, `{}` is used",
                    self.rd.dast.macro_display(m),
                    choice_value(choices[0]),
                ),
            );
            d.args = crate::diagnostics::texts(crate::diagnostics::setting_default(
                &attr,
                Some(choice_value(choices[0]).to_string()),
            ));
            d.attribute = Some(attr);
            self.ar.report(d);
        }
        self.words_setting_of(t, e, a, p, name, choices)
    }

    /// The word of `choices` that text `p` says, in any case, `true` and
    /// `false` none of them; their first where it says none
    /// (ATTRIBUTES-1.4).
    pub(super) fn word_of_text(
        &mut self,
        wiring: &mut ElemWiring,
        p: RefId,
        choices: &'static [&'static str],
    ) -> Source {
        let default = self.choice_text(choice_value(choices[0]));
        let mut inputs = vec![wiring.hidden(Source::reference(p)), wiring.hidden(default)];
        let mut n = 0u8;
        for (k, v) in setting_words(choices) {
            for word in [k, v] {
                let word = self.choice_text(word);
                inputs.push(wiring.hidden(word));
            }
            n += 1;
        }
        Source::computed(
            crate::program::OpSpec::Sym(crate::program::SymKind::TextChoice { n }),
            inputs,
        )
    }

    /// The word of `choices` that boolean `p` stands for (ATTRIBUTES-1.4);
    /// None where `true` or `false` is none of them.
    pub(super) fn word_of_boolean(
        &mut self,
        wiring: &mut ElemWiring,
        p: RefId,
        choices: &'static [&'static str],
    ) -> Option<Source> {
        let stands = |b: &str| {
            choices.iter().find_map(|c| match c.split_once('=') {
                Some((k, v)) if k == b => Some(v),
                _ => None,
            })
        };
        let (no, yes) = (stands("false")?, stands("true")?);
        let at = wiring.hidden(Source::reference(p));
        let pick = wiring.hidden(Source::computed_k(OpSpec::Add, at, 1.0));
        let (no, yes) = (self.choice_text(no), self.choice_text(yes));
        let (no, yes) = (wiring.hidden(no), wiring.hidden(yes));
        Some(Source::computed(
            OpSpec::Vec(VecOp::Choose { n: 2 }),
            vec![pick, no, yes],
        ))
    }

    /// The value setting `name` of words `choices`, written at attribute
    /// `a` of element `e` of template `t`, reads from reference `p`
    /// (ATTRIBUTES-1.4): a text compared with the words, a boolean the word
    /// it stands for where the words take `true` and `false`; any other
    /// type is none of them, an error at the reference. Read as not written
    /// where it is none.
    pub(super) fn words_setting_of(
        &mut self,
        t: TemplateId,
        e: ElemId,
        a: AttrId,
        p: RefId,
        name: &str,
        choices: &'static [&'static str],
    ) -> Result<Source> {
        let Elem {
            node,
            name_scope: scope,
            ..
        } = *self.rd.own_row(t, e);
        let default = choice_value(choices[0]);
        let m = self.ar.refs[p.index()].node;
        // One that takes `true` and `false` among its words (`grid`), where
        // a boolean stands for one; of words only, a boolean is none.
        let takes_booleans = choices
            .iter()
            .any(|&c| c.split_once('=').map_or(c, |(k, _)| k) == "true");
        let p = self.rd.word_shown(&mut self.ar, t, p);
        let kind = self.rd.ref_value_kind(&self.ar, t, p);
        // A text is compared with the words alone: `true` and `false` are
        // none of them (ATTRIBUTES-1.4, #5711). One that can't change and
        // is none is a warning at the attribute, read as not written.
        if kind == Some(ValueKind::Text)
            && let Some(text) = self.rd.fixed_text(t, scope, self.rd.dast.attr_children(a))
            && !is_setting_word(&text, choices)
        {
            self.say_text_not_a_word(node, a, &text, choices);
            return Ok(self.choice_text(default));
        }
        let written = match kind {
            Some(ValueKind::Text) => Source::reference(p),
            // A boolean is the text `true` or `false`.
            Some(ValueKind::Boolean) if takes_booleans => {
                let at = self.hide(t, e, Source::reference(p));
                let pick = self.hide(t, e, Source::computed_k(OpSpec::Add, at, 1.0));
                let no = self.choice_text("false");
                let no = self.hide(t, e, no);
                let yes = self.choice_text("true");
                let yes = self.hide(t, e, yes);
                Source::computed(OpSpec::Vec(VecOp::Choose { n: 2 }), vec![pick, no, yes])
            }
            // Another type, a point's among them, is none of its words: a type mix at the
            // reference, and the attribute read as not written
            // (ATTRIBUTES-1.4, VALUES-1.4, #5713).
            _ => {
                self.setting_type_mix(m, name);
                return Ok(self.choice_text(default));
            }
        };
        let mut inputs = vec![written, self.choice_text(default)];
        let mut n = 0;
        for &c in choices {
            let (k, v) = c.split_once('=').unwrap_or((c, c));
            // What the attribute is written bare is no text a reference
            // holds; the marker is no value. A text's `true` and `false`
            // are no words; a boolean's are.
            if k.is_empty()
                || c.starts_with('#')
                || kind == Some(ValueKind::Text) && matches!(k, "true" | "false")
            {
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

/// The words a setting of `choices` takes, for a message: `` `a`, `b` or `c` ``.
pub(crate) fn words_listed(choices: &'static [&'static str]) -> String {
    let mut words: Vec<&str> = Vec::new();
    for (_, v) in setting_words(choices) {
        if !words.contains(&v) {
            words.push(v);
        }
    }
    let words: Vec<String> = words.iter().map(|w| format!("`{w}`")).collect();
    match words.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        Some((last, _)) => last.clone(),
        None => String::new(),
    }
}

/// The message and arguments of `doenet-w0279` at attribute `attr` of
/// words `choices`, read from text `text`, which can't change and is none
/// of them (ATTRIBUTES-1.4).
pub(crate) fn text_not_a_word(
    attr: &str,
    text: &str,
    choices: &'static [&'static str],
) -> (String, Vec<(&'static str, String)>) {
    let words = words_listed(choices);
    let value = text.trim().to_string();
    let is_empty = value.is_empty();
    let message = format!(
        "`{attr}` is read from {}, which is not {words}, so `{attr}` is read as if it weren't written. To test a text for true or false, write a comparison such as `$t = true`.",
        match is_empty {
            true => "an empty text".to_string(),
            false => format!("the text `{value}`"),
        }
    );
    let args = vec![
        ("attribute", attr.to_string()),
        ("canChange", "false".to_string()),
        ("isEmpty", is_empty.to_string()),
        ("value", value),
        ("words", words),
    ];
    (message, args)
}

/// Whether `text`, trimmed and in any case, is one of the words a setting
/// of `choices` takes, `true` and `false` aside (ATTRIBUTES-1.4).
pub(crate) fn is_setting_word(text: &str, choices: &'static [&'static str]) -> bool {
    let text = text.trim().to_ascii_lowercase();
    setting_words(choices).any(|(k, _)| k == text)
}

/// The words a setting of `choices` takes, as written and as they stand:
/// none for the attribute written bare, the marker, `true` or `false`.
pub(crate) fn setting_words(
    choices: &'static [&'static str],
) -> impl Iterator<Item = (&'static str, &'static str)> {
    choices.iter().filter_map(|&c| {
        let (k, v) = c.split_once('=').unwrap_or((c, c));
        (!k.is_empty() && !c.starts_with('#') && !matches!(k, "true" | "false")).then_some((k, v))
    })
}

/// A choice entry saying the setting may instead be two positive numbers,
/// and naming the two number props that hold them, `#numbers=x,y` (a
/// graph's `grid="1 2"`, ADR 0100).
pub(crate) const NUMBERS: &str = "#numbers=";

/// The two number props a setting's choices name for a value of two
/// numbers ([`NUMBERS`]), if they name them.
fn spacing_props(choices: &'static [&'static str]) -> Option<(&'static str, &'static str)> {
    choices
        .iter()
        .find_map(|c| c.strip_prefix(NUMBERS))
        .and_then(|names| names.split_once(','))
}

/// A piece of a value of numbers: literal text, or a reference.
enum Piece<'s> {
    Text(&'s str),
    Ref(NodeId),
}

/// The value of constant math text `text` (`2`, `pi/2`, `sqrt(2)`), as the
/// current core's `me.fromText(..).evaluate_to_constant()` reads one
/// piece of a grid; None when it is not constant math.
pub(crate) fn constant_math(text: &str) -> Option<f64> {
    let mut toks = Vec::new();
    ir::expr::tokenize(text, &mut toks).ok()?;
    let mut arena: Arena<RefId> = Arena::default();
    let id = crate::compile::ir::lower::parse(&toks, &mut arena).ok()?;
    constant_expr(&arena, id)
}

/// The value of a constant expression: numbers, named constants and the
/// functions the lowering knows; None for anything else.
pub(in crate::compile) fn constant_expr(arena: &Arena<RefId>, id: ExprId) -> Option<f64> {
    let v = |id| constant_expr(arena, id);
    Some(match arena.get(id) {
        Expr::Num(x) => *x,
        Expr::Sym(name) => ir::expr::named_constant(name)?,
        Expr::Add(a, b) => v(*a)? + v(*b)?,
        Expr::Sub(a, b) => v(*a)? - v(*b)?,
        Expr::Mul(a, b) => v(*a)? * v(*b)?,
        Expr::Div(a, b) => v(*a)? / v(*b)?,
        Expr::Pow(a, b) => fmath::powf(v(*a)?, v(*b)?),
        Expr::Neg(a) => -v(*a)?,
        Expr::Call(f, args) => {
            let args = args.iter().map(|&a| v(a)).collect::<Option<Vec<f64>>>()?;
            f.eval(&args)
        }
        _ => return None,
    })
}

use crate::compile::ir::record::choices_allowed;

/// The value a choice entry gives (`true=medium` gives `medium`).
fn choice_value(entry: &'static str) -> &'static str {
    entry.split_once('=').map_or(entry, |(_, v)| v)
}

/// Planning, a setting given as two positive numbers (ADR 0100).
impl Planning<'_> {
    /// The setting `name` of element `e` written as attribute `a`, when
    /// it is no text among `choices` and may be two positive numbers (a
    /// graph's `grid`), as the current core's `Graph.js` reads it: split
    /// as a list is (LISTS-1.6), at the commas outside brackets, else at
    /// white space, into groups, each the product of its pieces (a
    /// constant, `pi/2`, or a reference to a number or a math, `2$gx`),
    /// usable when there are two or more and each is positive. The two
    /// number props `spacings` names hold the first two, and the setting
    /// is the empty text; when unusable, both are missing and the setting
    /// is its default (`none`), with the current core's warning when
    /// written in full. None for a value the text path reads: one of its
    /// texts, or a lone reference.
    fn plan_spacings(
        &mut self,
        t: TemplateId,
        e: ElemId,
        a: AttrId,
        name: &str,
        choices: &'static [&'static str],
        site: Option<&AttrSite>,
    ) -> Result<Option<Source>> {
        let Some((xs, ys)) = spacing_props(choices) else {
            return Ok(None);
        };
        let d = self.rd.dast;
        let Elem {
            node,
            component_type,
            name_scope: scope,
            ..
        } = *self.rd.own_row(t, e);
        let mut groups: Vec<Vec<Piece<'_>>> = Vec::new();
        let mut open: Vec<Piece<'_>> = Vec::new();
        let mut has_ref = false;
        let text = || {
            let nodes = d.attr_children(a).iter();
            nodes
                .filter(|&&n| d.kind(n) == NodeKind::Text)
                .flat_map(|&n| d.str(n).chars())
        };
        let balanced = crate::components::values::list::brackets_balance(text());
        let bracket = |c: char| match c {
            '(' | '[' | '{' | '⟨' if balanced => 1,
            ')' | ']' | '}' | '⟩' if balanced => -1,
            _ => 0,
        };
        let mut depth = 0;
        let commas = text().any(|c| {
            depth += bracket(c);
            c == ',' && depth <= 0
        });
        depth = 0;
        for &n in d.attr_children(a) {
            match d.kind(n) {
                NodeKind::Macro => {
                    has_ref = true;
                    open.push(Piece::Ref(n));
                }
                NodeKind::Text => {
                    let s = d.str(n);
                    let mut start = 0;
                    for (i, c) in s.char_indices() {
                        depth += bracket(c);
                        let separates = if commas { c == ',' } else { c.is_whitespace() };
                        if depth > 0 || !separates {
                            continue;
                        }
                        if !s[start..i].trim().is_empty() {
                            open.push(Piece::Text(&s[start..i]));
                        }
                        start = i + c.len_utf8();
                        // Between commas an entry may be empty, which is
                        // no spacing.
                        if commas || !open.is_empty() {
                            groups.push(std::mem::take(&mut open));
                        }
                    }
                    if !s[start..].trim().is_empty() {
                        open.push(Piece::Text(&s[start..]));
                    }
                }
                NodeKind::Element => return Ok(None),
                NodeKind::Other => {}
            }
        }
        if commas || !open.is_empty() {
            groups.push(open);
        }
        let empty = groups.iter().any(Vec::is_empty);
        let (Some(x), Some(y)) = (component_type.prop_index(xs), component_type.prop_index(ys))
        else {
            return Err(Error::Internal(format!("no props {xs} and {ys}")));
        };
        let default = choice_value(choices[0]);
        let none = |p: &mut Self| p.choice_text(default);
        if !has_ref {
            let text = self.rd.attr_text(a).unwrap_or_default();
            let written = text.trim().to_ascii_lowercase();
            let a_choice = choices
                .iter()
                .filter(|c| !c.starts_with('#'))
                .any(|c| c.split_once('=').map_or(*c, |(k, _)| k) == written);
            if a_choice {
                return Ok(None);
            }
            let values: Option<Vec<f64>> = (groups.len() >= 2 && !empty)
                .then(|| {
                    groups
                        .iter()
                        .map(|g| {
                            let mut product = 1.0;
                            for piece in g {
                                let Piece::Text(s) = piece else { return None };
                                product *= constant_math(s)?;
                            }
                            (product > 0.0).then_some(product)
                        })
                        .collect()
                })
                .flatten();
            return Ok(Some(match values {
                Some(v) => {
                    let plan = &mut self.tables[t.index()].plans[e.index()].props;
                    plan[x] = Source::constant(v[0]);
                    plan[y] = Source::constant(v[1]);
                    self.choice_text("")
                }
                None => {
                    // An error at the attribute, and no grid is drawn
                    // (DIAGNOSTICS-2.8, #3072).
                    let (attr, text) = (self.rd.dast.attr_name(a), text.trim());
                    let error = Error::UnusableParameters {
                        // graph-grid-invalid: the one such setting.
                        code: "doenet-w0119",
                        attr: Some(attr.to_string()),
                        message: format!(
                            "{attr}=\"{text}\" is not one of the values {attr} takes ({}, or two positive numbers separated by a space, such as {name}=\"1 0.5\"), so the tag is made as if {attr} were not written",
                            choices_allowed(choices)
                        ),
                        args: vec![("grid", text.to_string())],
                    };
                    self.setting_error(node, component_type, &error);
                    none(self)
                }
            }));
        }
        // A lone reference is read as a text (a reader's `dense`).
        if let [group] = &groups[..]
            && let [Piece::Ref(_)] = &group[..]
        {
            return Ok(None);
        }
        // With a reference, an unusable value is not the author's to fix:
        // no warning (the current core's `authoredInFull`).
        if groups.len() < 2 || empty {
            return Ok(Some(none(self)));
        }
        let mut usable = Vec::with_capacity(groups.len());
        let mut values = Vec::with_capacity(2);
        // Read from what a reader enters, by any chain of references.
        let from_input = self.rd.reads_an_input(t, scope, d.attr_children(a));
        for group in &groups {
            let mut toks = Vec::new();
            for piece in group {
                match piece {
                    Piece::Text(s) => {
                        if ir::expr::tokenize(s, &mut toks).is_err() {
                            return Ok(Some(none(self)));
                        }
                    }
                    Piece::Ref(m) => {
                        let p = self.setting_ref(t, scope, *m, site)?;
                        match self.rd.ref_value_kind(&self.ar, t, p) {
                            Some(ValueKind::Number | ValueKind::Math) => {}
                            _ => {
                                return Err(Error::Unsupported(format!(
                                    "{name}=\"{}\": a piece of a value of numbers that is not a number or a math",
                                    d.macro_display(*m)
                                )));
                            }
                        }
                        toks.push(Token::Cell(p));
                    }
                }
            }
            let id = match crate::compile::ir::lower::parse(&toks, &mut self.ar.arena) {
                Ok(id) => id,
                Err(_) => return Ok(Some(none(self))),
            };
            let source = self.rd.plan_from_expr(&self.ar, id);
            let value = self.hide(t, e, source);
            if values.len() < 2 {
                values.push(value);
            }
            usable.push(self.hide(
                t,
                e,
                Source::op(OpSpec::Lt, vec![Arg::Const(0.0), Arg::Own(value)]),
            ));
        }
        // Spacings read from what a reader enters: the default while they
        // are not positive numbers, an info at the attribute, decided at
        // compile and there for good (DIAGNOSTICS-2.2, #3072, #3949), as
        // for a setting read from typed text.
        if from_input {
            let attr = d.attr_name(a).to_string();
            let mut info = crate::Diagnostic::info(
                "cells-setting-default",
                Some(node),
                format!(
                    "`{attr}` is read from what a reader enters: while its spacings are not two positive numbers, `{default}` is used"
                ),
            );
            info.args = crate::diagnostics::texts(crate::diagnostics::setting_default(
                &attr,
                Some(default.to_string()),
            ));
            info.attribute = Some(attr);
            self.ar.report(info);
        }
        let mut all = usable[0];
        for &u in &usable[1..] {
            all = self.hide(t, e, Source::computed(OpSpec::Mul, vec![all, u]));
        }
        for (pi, v) in [(x, values[0]), (y, values[1])] {
            let source = Source::computed(OpSpec::Vec(VecOp::Choose { n: 1 }), vec![all, v]);
            self.tables[t.index()].plans[e.index()].props[pi] = source;
        }
        let pick = self.hide(t, e, Source::computed_k(OpSpec::Add, all, 1.0));
        let no = none(self);
        let no = self.hide(t, e, no);
        let yes = self.choice_text("");
        let yes = self.hide(t, e, yes);
        Ok(Some(Source::computed(
            OpSpec::Vec(VecOp::Choose { n: 2 }),
            vec![pick, no, yes],
        )))
    }
}

/// What an echo row reads its attribute as: a flag, a number, or a text.
fn echo_kind(echo: crate::components::derived::Echo) -> Option<ValueKind> {
    if echo.boolean() {
        Some(ValueKind::Boolean)
    } else if echo.text() {
        Some(ValueKind::Text)
    } else {
        Some(ValueKind::Number)
    }
}

/// Whether the element at `node` extends or copies another, whose
/// settings it may take.
fn written_extend(d: &crate::dast::Dast, node: NodeId) -> bool {
    d.attr(node, "extend").is_some() || d.attr(node, "copy").is_some()
}

/// Whether element `node` writes a `<title>` child.
fn has_title_child(d: &crate::dast::Dast, node: NodeId) -> bool {
    d.children(node)
        .iter()
        .any(|&c| d.kind(c) == NodeKind::Element && d.str(c).eq_ignore_ascii_case("title"))
}
