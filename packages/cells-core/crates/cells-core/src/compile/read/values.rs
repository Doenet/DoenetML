//! A value planned from its source text, which parsing does for every
//! record and a planner does for what it reads itself: a literal or a
//! reference, a math, a tuple, a point, and whether a reference reads
//! text.

use super::types::Typed;
use crate::compile::*;
use crate::components::PropType;
use crate::program::TextRead;

/// Reading the source, a value from its text: a literal or a reference, a math,
/// a tuple, a point. Run by parsing for every record, and by a planner for what
/// it reads itself.
impl<'a> SourceReader<'a> {
    /// Whether `m`, a `$t` or `$t.prop` not yet planned, reads a text
    /// value: a prop its referent's type declares as text (a `<text>`'s or
    /// `<textInput>`'s `value`).
    pub(in crate::compile) fn macro_reads_text(
        &self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> bool {
        let d = self.dast;
        // An element written where a value is read (ADR 0113): its type's
        // default prop.
        if d.kind(m) == NodeKind::Element {
            return ComponentType::from_tag(d.str(m)).is_some_and(|ty| prop_is_text(ty, None))
                || (self.value_elem(t, m)).is_some_and(|x| self.choice_is_text(t, x));
        }
        let names = d.macro_path(m);
        if names.is_empty() || names.len() > 2 {
            return false;
        }
        let Ok(Some((hops, e))) = self.lookup(t, scope, names[0]) else {
            return false;
        };
        let cur_t = self.template_up(t, hops);
        let elem = &self.outlined(cur_t).elems[e.index()];
        // An interface name of a choice (`$cc.op`): what its branch
        // element reads.
        if let (Body::Choice(cid), [_, name]) = (&elem.body, names)
            && let Some(id) = self.names().id_of(d, *name)
            && let Some((bt, be)) = self.iface_path_target(*cid, &[id])
        {
            return prop_is_text(self.outlined(bt).elems[be.index()].component_type, None);
        }
        // A choice of one text in each of its branches: the one shown.
        if names.len() == 1 && !d.macro_has_index(m) && self.choice_is_text(cur_t, e) {
            return true;
        }
        // A whole `<select type="text">`: the text it picks.
        if let (Body::Choice(_), [_]) = (&elem.body, names)
            && elem.node != NodeId::NONE
            && d.attr_peek(elem.node, "type")
                .and_then(|a| self.attr_text(a))
                .is_some_and(|ty| ty.trim().eq_ignore_ascii_case("text"))
        {
            return true;
        }
        let prop = names.get(1).map(|&p| d.strings.get(p).trim());
        // An entry of a list of texts (`$l[1]`), or of a named sequence of
        // texts (`$ci.choiceTexts[1]`, #2995), is a text.
        if d.macro_has_index(m) {
            let ty = elem.component_type;
            return match prop {
                None => ty.list_entry() == Some(crate::components::EntryKind::Text),
                Some(name) => {
                    let name = ty.canonical_prop(name);
                    matches!(
                        ty.resolve_prop(name),
                        Some(PropSel::At(PropAt::Sequence(_)))
                    ) && matches!(
                        ty.prop_type(name),
                        Some(crate::components::PropType::ListOf(of))
                            if crate::components::PropType::Is(of).value_kind() == Some(ValueKind::Text)
                    )
                }
            };
        }
        // A descendant by name (`$a.hex2`, a module's text, a copy's too),
        // where the name is no prop of the type: what it reads.
        if let (Some(name), [_, child]) = (prop, names)
            && !super::refs::names_prop(elem.component_type, name)
            && let Ok(Some(x)) = self.child_named(cur_t, e, *child)
        {
            return prop_is_text(self.outlined(cur_t).elems[x.index()].component_type, None);
        }
        prop_is_text(elem.component_type, prop)
    }

    /// Whether element `e` of template `t` is a choice each of whose
    /// branches holds one text ([`Self::ones_of_choice`]).
    pub(super) fn choice_is_text(&self, t: TemplateId, e: ElemId) -> bool {
        self.ones_of_choice(t, e).is_some_and(|ones| {
            ones.iter()
                .all(|&(b, x)| prop_is_text(self.outlined(b).elems[x.index()].component_type, None))
        })
    }

    /// What planned ref `p`, planned from template `t`, reads: the typing
    /// stage's type of it (ADR 0076 §8), as planning reads values. `None`
    /// where the templates do not tell (an iteration of several
    /// components, a branch interface its branches disagree on), for a
    /// reference that names nothing, and for an object.
    /// Whether plan `p`, read from template `t`, names a list as a whole
    /// (`$l`, no prop, no index): a value list, or a list over a value.
    pub(in crate::compile) fn names_a_list(&self, ar: &Arenas, t: TemplateId, p: RefId) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        let Some((cur_t, e)) = self.read_target(ar, t, p) else {
            return false;
        };
        let ty = self.outlined(cur_t).elems[e.index()].component_type;
        self.is_a_list(ar, p, ty)
    }

    /// Whether reference `p` names whole a sampler or a selection that
    /// draws a literal count of more than one (`numToSelect="2"`): among a
    /// point's coordinates, that many, as a sequence's entries are (ADR
    /// 0041 decision 2, #4849).
    pub(in crate::compile) fn draws_several_written(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        let Some((cur_t, e)) = self.read_target(ar, t, p) else {
            return false;
        };
        let el = &self.outlined(cur_t).elems[e.index()];
        let Some(attr) = crate::components::structure::one_draw_count_attr(el.component_type)
        else {
            return false;
        };
        el.node != NodeId::NONE
            && el.component_type.lists_entries()
            && !plan.steps.iter().any(|s| matches!(s, Step::Item(..)))
            && !(self.dast.is_macro(plan.node) && self.dast.macro_has_index(plan.node))
            && self
                .dast
                .attr_peek(el.node, attr)
                .and_then(|a| self.attr_text(a))
                .and_then(|v| v.trim().parse::<u32>().ok())
                .is_some_and(|n| n > 1)
    }

    /// Whether reference `p` names whole a conditional, or the pick of a
    /// select, that shows a repeat or a collect: the list of its values,
    /// where a case holds nothing else (CHOICES-1.8, LISTS-1.2).
    pub(in crate::compile) fn collection_in_a_choice(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.then.is_some() {
            return false;
        }
        let cid = match plan.steps[..] {
            [.., Step::Iface(cid, ref path)] if path.is_empty() => cid,
            [Step::Elem(x)] | [Step::Elem(x), Step::Item(Collection::Picks, _)] => {
                match self.outlined(self.template_up(t, plan.hops)).elems[x.index()].body {
                    Body::Choice(cid) => cid,
                    _ => return false,
                }
            }
            _ => return false,
        };
        let def = self.choice(cid);
        (def.reactive || def.num_to_select == Some(1))
            && !def.branches.is_empty()
            && def.branches.iter().all(|&b| {
                self.one_elem(b).is_some_and(|x| {
                    let ty = self.outlined(b).elems[x.index()].component_type;
                    gathers_values(ty) || values_over(ty, Collection::Iterations)
                })
            })
    }

    /// [`Self::names_a_list`], in math: a name every case of a conditional
    /// gives a list too (`$cc.x`, ADR 0143), of the type they share, and an
    /// iteration's or a pick's.
    pub(in crate::compile) fn names_a_list_anywhere(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        match self.read_target(ar, t, p) {
            Some(_) => self.names_a_list(ar, t, p),
            None => matches!(self.ref_target_type(ar, t, p),
                Ok(Some(ty)) if self.is_a_list(ar, p, ty)),
        }
    }

    /// Whether reference `p`, which names whole an element of type `ty`,
    /// names a list ([`Self::names_a_list`]).
    fn is_a_list(&self, ar: &Arenas, p: RefId, ty: ComponentType) -> bool {
        let plan = &ar.refs[p.index()];
        matches!(ty.type_decl(), crate::components::TypeDecl::ListOf(_))
            || crate::components::values::over_value::is_over_value(ty)
            || crate::components::values::list::is_list(ty)
            // A type whose value is its list of entries (a `<sequence>`'s
            // `numbers`, #4315); not a sampler or a selection, whose draws
            // a count may make one (ADR 0041 decision 2). Named whole: an
            // index into a list holding one names one of its entries.
            || (ty.lists_entries()
                && crate::components::structure::one_draw_count_attr(ty).is_none()
                && ty
                    .default_prop()
                    .is_some_and(|d| ty.list().is_some_and(|l| l.names.contains(&d)))
                && !plan.steps.iter().any(|s| matches!(s, Step::Item(..)))
                && !(self.dast.is_macro(plan.node)
                    && self.dast.macro_has_index(plan.node)))
    }

    /// Whether reference `p` names, whole, a sampler or a selection of
    /// numbers that draws one: no count written, or a literal 1. The
    /// current core reads it as the one number drawn (LISTS-1.7).
    pub(in crate::compile) fn draws_one(&self, ar: &Arenas, t: TemplateId, p: RefId) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        let Some((cur_t, e)) = self.read_target(ar, t, p) else {
            return false;
        };
        self.is_one_draw(cur_t, e)
    }

    /// [`Self::draws_one`] of what `p`, whose path is read to `(rt, x)`,
    /// names in an iteration, or in a case or an option of the choice `x`:
    /// one draw in one of them is one value.
    pub(in crate::compile) fn draws_one_within(
        &self,
        ar: &Arenas,
        p: RefId,
        (rt, x): (TemplateId, ElemId),
    ) -> bool {
        let (cid, path): (_, &[NameId]) = match ar.refs[p.index()].steps.last() {
            Some(Step::Iface(cid, path)) => (*cid, path),
            Some(Step::Item(Collection::Picks, _)) => {
                match self.outlined(rt).elems[x.index()].body {
                    Body::Choice(cid) => (cid, &[]),
                    _ => return false,
                }
            }
            _ => return self.is_one_draw(rt, x),
        };
        self.choice(cid).branches.iter().any(|&b| {
            let held = match path {
                [] => self.one_elem(b),
                path => self.iface_member(b, path),
            };
            held.is_some_and(|x| self.is_one_draw(b, self.stands_in_element(b, x).unwrap_or(x)))
        })
    }

    /// Whether element `e` of template `t` is a sampler or a selection that
    /// draws one.
    fn is_one_draw(&self, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        let Some(attr) = crate::components::structure::one_draw_count_attr(el.component_type)
        else {
            return false;
        };
        if el.node == NodeId::NONE {
            return false;
        }
        match self.dast.attr_peek(el.node, attr) {
            None => true,
            Some(a) => self.attr_text(a).is_some_and(|v| v.trim() == "1"),
        }
    }

    /// Whether reference `p` names a list where one value is read (a
    /// math's text, a math attribute): [`Self::names_a_list`], or a
    /// `<mathInput list>`, whose value is a list (LISTS-1.7,
    /// CORE-REQUESTS row 147).
    pub(in crate::compile) fn names_a_list_value(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        // An answer's record of several responses (#3706).
        if self.record_responses(ar, t, p).is_some() {
            return true;
        }
        if self.names_a_list_anywhere(ar, t, p) {
            return !self.draws_one(ar, t, p);
        }
        if self.collection_in_a_choice(ar, t, p) {
            return true;
        }
        let plan = &ar.refs[p.index()];
        // A `<list>` settled as the items it holds (one of a repeat).
        if plan.prop.is_none()
            && plan.entries.is_empty()
            && self.read_target(ar, t, p).is_some_and(|(rt, re)| {
                self.outlined(rt).elems[re.index()]
                    .component_type
                    .plays(Role::ItemList)
            })
        {
            return true;
        }
        // A point's or a vector's `xs`, its coordinates: several values,
        // unless the DoenetML fixes it one (#2989, LISTS-1.7).
        if let Some(rp) = plan.prop
            && plan.entries.is_empty()
            && matches!(rp.sel, PropSel::Parts { .. })
            && RefProp::named(rp.of, "xs") == Some(rp)
            && matches!(
                rp.of.text_kind(),
                Some(crate::components::TextKind::Coords(..))
            )
        {
            return match self.read_target(ar, t, p) {
                Some((rt, re)) => self.written_dims(rt, re) != Some(1),
                None => true,
            };
        }
        self.names_list_input(ar, t, p)
    }

    /// Whether reference `p`, planned from `t`, names whole a math input
    /// whose value is a list (`<mathInput list>`).
    pub(in crate::compile) fn names_list_input(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        let Some((cur_t, e)) = self.static_target(ar, t, p) else {
            return false;
        };
        self.is_list_input(ar, cur_t, e)
    }

    /// Whether element `e` of template `t` is an input whose value is a list
    /// (`<mathInput list>`), or an extend of one
    /// ([`Self::input_holds_a_list`]).
    pub(in crate::compile) fn is_list_input(&self, ar: &Arenas, t: TemplateId, e: ElemId) -> bool {
        self.input_holds_a_list(ar, t, e) == Some(true)
    }

    /// Whether element `e` of template `t` is an input that could hold a
    /// list (`<mathInput list>`) and holds one value: neither it nor what
    /// it extends says `list`. Its response has no entry (ANSWERS-1.2).
    pub(in crate::compile) fn holds_one_entry(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> bool {
        self.input_holds_a_list(ar, t, e) == Some(false)
    }

    /// Whether element `e` of template `t`, an input that could hold a list,
    /// holds one: as it says, else as what it extends does (LISTS-1.7,
    /// #4680). None for anything else.
    pub(in crate::compile) fn input_holds_a_list(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<bool> {
        let (mut t, mut e) = (t, e);
        // As many links as a chain of extends is followed elsewhere.
        for _ in 0..16 {
            let el = &self.outlined(t).elems[e.index()];
            if !crate::components::inputs::math_input::list_attr_makes_a_list(el.component_type) {
                return None;
            }
            if el.node != NodeId::NONE
                && let Some(list) = self.dast.says_list(el.node)
            {
                return Some(list);
            }
            let Some(p) = el.extend else {
                return Some(false);
            };
            (t, e) = self.read_target(ar, t, p)?;
        }
        None
    }

    pub(in crate::compile) fn ref_value_kind(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<ValueKind> {
        let plan = &ar.refs[p.index()];
        // A prop of several cells of a list's row (`$s[1].anchor` of a sort,
        // #4378) is read as a point's are, as the row's own would be.
        if plan.entries.is_empty()
            && matches!(
                plan.steps.last(),
                Some(Step::Item(Collection::ListPoints, _))
            )
            && let Some(rp) = plan.prop
            && let crate::components::PropSel::Parts { list, .. } = rp.sel
        {
            return Some(if list {
                ValueKind::List
            } else {
                ValueKind::Point
            });
        }
        let rt = self.ref_type(ar, t, p);
        let Typed::Is(ty) = rt else {
            return None;
        };
        if plan.then.is_some() {
            return ty.value_kind();
        }
        // An entry two cells wide is a point (an entry of a sort of points,
        // #4313).
        if plan.entries.last().is_some_and(|x| x.width == 2) {
            return Some(ValueKind::Point);
        }
        if plan.entries.is_empty()
            && let Some((cur_t, e)) = self.read_target(ar, t, p)
        {
            let of = self.outlined(cur_t).elems[e.index()].component_type;
            let sel = match plan.prop {
                None => of.default_sel(),
                Some(rp) => rp.sel_on(of),
            };
            match sel {
                // Several cells are read as a point's are, whatever they are
                // to an author: a math the core holds as a tuple (ADR 0064
                // §1, a fact about its shape, ADR 0105).
                // A point's `xs` is a list of its coordinates (#2989).
                Some(PropSel::Parts { list: true, .. }) => return Some(ValueKind::List),
                Some(PropSel::Parts { .. }) => return Some(ValueKind::Point),
                // A group of one text stands for the text (LISTS-2.4),
                // read as a number as the text is (#5342).
                None if of.plays(crate::components::Role::Group)
                    && matches!(ty, PropType::Is(_))
                    && ty.value_kind() == Some(ValueKind::Text)
                    && plan.prop.is_none() =>
                {
                    return Some(ValueKind::Text);
                }
                // An object with no value of its own to a reference (a
                // vector, which its reader reads by its displacement).
                None => return None,
                // A selection or a sample of one math is that math
                // (CHOICES-1.8), not the number a list of numbers' is.
                Some(_)
                    if let PropType::ListOf(item) = ty
                        && PropType::Is(item).value_kind() == Some(ValueKind::Math)
                        && plan.prop.is_none()
                        && self.makes_one_value(ar, cur_t, e, 0) =>
                {
                    return Some(ValueKind::Math);
                }
                Some(_) => {}
            }
        }
        ty.value_kind()
            .or_else(|| self.ordered_entry_kind(ar, t, p))
    }

    /// The kind of the one value `p`, planned from template `t`, names of a
    /// collection by an index: an entry of a list or a sort (`$so[2]`), or
    /// the value an iteration or a pick is (`$r[2]`). None for any other
    /// reference, and for an item that is no value.
    pub(in crate::compile) fn one_entry_kind(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<EntryKind> {
        let plan = &ar.refs[p.index()];
        let one = match (&plan.entries[..], plan.steps.last()) {
            ([EntryIndex { width: 1, .. }], _) => plan
                .prop
                .is_none_or(|rp| matches!(rp.sel, PropSel::At(PropAt::List))),
            ([], Some(Step::Iter(_) | Step::Item(..))) => plan.prop.is_none(),
            _ => false,
        };
        if !one || plan.then.is_some() {
            return None;
        }
        match self.ref_value_kind(ar, t, p)? {
            ValueKind::Number => Some(EntryKind::Number),
            ValueKind::Text => Some(EntryKind::Text),
            ValueKind::Boolean => Some(EntryKind::Boolean),
            ValueKind::Math => Some(EntryKind::Math),
            _ => None,
        }
    }

    /// The kind of an entry `p` names of a `<sort>` or `<shuffle>`, whose
    /// entries are of the kind of its operands (LISTS-1.2, #4185), when
    /// its record tells it: a written `type`, else its children, plain
    /// text that is no decimal number a math (TYPES-2.6), a `<text>` or a
    /// list of texts a text. None when a child only planning knows (a
    /// reference) could decide it.
    fn ordered_entry_kind(&self, ar: &Arenas, t: TemplateId, p: RefId) -> Option<ValueKind> {
        if ar.refs[p.index()].entries.len() != 1 {
            return None;
        }
        self.ordered_kind(ar, t, p)
    }

    /// The kind of the entries of a `<sort>` or `<shuffle>` reference `p`
    /// names whole (`$so`, read as the list of them), as its record tells
    /// it ([`Self::ordered_entry_kind`]): what a list holding it takes as
    /// its items' type (#3855).
    pub(in crate::compile) fn ordered_items_kind(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<ValueKind> {
        let plan = &ar.refs[p.index()];
        if !plan.entries.is_empty() {
            return None;
        }
        self.ordered_kind(ar, t, p)
    }

    /// The sort or shuffle reference `p` names whole, by a path of names
    /// alone.
    pub(in crate::compile) fn names_an_order(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<(TemplateId, ElemId)> {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return None;
        };
        let rt = self.template_up(t, plan.hops);
        let el = &self.outlined(rt).elems[x.index()];
        (el.node != NodeId::NONE && el.component_type.reads_literals_as_math()).then_some((rt, x))
    }

    /// The kind of the values reference `p` names, one or all: those of a
    /// `<sort>` or `<shuffle>`, or of a tally's `categories`.
    pub(in crate::compile) fn ordered_kind(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<ValueKind> {
        let (at, e) = self.ordered_values(ar, t, p)?;
        self.record_order_kind(at, e)
            .or_else(|| self.settled.order_kinds.get(&(at, e)).copied())
    }

    /// Whether [`Self::ordered_kind`]'s reference `p` names such values.
    pub(in crate::compile) fn names_ordered_value(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        self.ordered_values(ar, t, p).is_some()
    }

    /// The sort, shuffle or tally whose values reference `p` names.
    fn ordered_values(&self, ar: &Arenas, t: TemplateId, p: RefId) -> Option<(TemplateId, ElemId)> {
        let plan = &ar.refs[p.index()];
        let mut last = None;
        for step in &plan.steps {
            match step {
                Step::Elem(e) => last = Some(*e),
                _ => return None,
            }
        }
        let (at, e) = (self.template_up(t, plan.hops), last?);
        let ty = self.outlined(at).elems[e.index()].component_type;
        ty.names_its_operands(plan.prop).then_some((at, e))
    }

    /// The kind of the operands of the sort, shuffle or tally `e` of
    /// template `t`, as its record alone tells it; None where a reference or
    /// what it extends could decide it.
    pub(in crate::compile) fn record_order_kind(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<ValueKind> {
        let el = &self.outlined(t).elems[e.index()];
        if el.node == NodeId::NONE {
            return None;
        }
        let d = self.dast;
        let named = |a: Option<AttrId>| {
            a.and_then(|a| self.attr_text(a))
                .map(|s| s.trim().to_ascii_lowercase())
        };
        let kind_named = |s: &str| match s {
            "text" => Some(ValueKind::Text),
            "math" => Some(ValueKind::Math),
            "number" => Some(ValueKind::Number),
            "boolean" => Some(ValueKind::Boolean),
            _ => None,
        };
        // A tally's declared categories are texts as written.
        if el.component_type.declares_what_it_lists()
            && let Some(a) = d.attr_peek(el.node, "categories")
        {
            return self.attr_text(a).map(|_| ValueKind::Text);
        }
        if let Some(written) = named(d.attr_peek(el.node, "type")) {
            return kind_named(&written);
        }
        if el.extend.is_some()
            || ["extend", "copy"]
                .iter()
                .any(|a| d.attr_peek(el.node, a).is_some())
        {
            return None;
        }
        let mut kinds = Vec::new();
        for &c in d.children(el.node) {
            match d.kind(c) {
                NodeKind::Text => kinds.extend(literals_kind(d.str(c))),
                NodeKind::Element => kinds.push(match d.str(c).to_ascii_lowercase().as_str() {
                    "text" => ValueKind::Text,
                    "math" => ValueKind::Math,
                    "number" | "integer" => ValueKind::Number,
                    "boolean" => ValueKind::Boolean,
                    "list" => named(d.attr_peek(c, "type")).and_then(|s| kind_named(&s))?,
                    _ => return None,
                }),
                NodeKind::Macro => return None,
                NodeKind::Other => {}
            }
        }
        Some(joined_kind(&kinds))
    }

    /// The error of attribute `a` of element `node` when it reads one math
    /// value and is written with a comma outside brackets (LISTS-1.7): at
    /// the attribute, which is as if not written (DIAGNOSTICS-2.8).
    pub(in crate::compile) fn attr_commas(&self, node: NodeId, a: AttrId) -> Option<Error> {
        let d = self.dast;
        if node.is_none() || d.kind(node) != NodeKind::Element {
            return None;
        }
        let (tag, name) = (d.str(node), d.attr_name(a));
        let items = self.several_written(d.attr_children(a))?;
        let fix = ComponentType::from_tag(tag)?.attr_one_value(name)?;
        if d.says_list(node) == Some(true) {
            return None;
        }
        let message = crate::components::one_value::comma_message(tag, Some(name), fix, &items);
        Some(Error::MathCommas(message).at_attr(name))
    }

    /// `nodes` as written, when a comma in their text is outside brackets.
    pub(in crate::compile) fn several_written(&self, nodes: &[NodeId]) -> Option<String> {
        let d = self.dast;
        // Only a text with a comma can have one outside brackets: most
        // have none, and are not written out.
        if !nodes
            .iter()
            .any(|&n| d.kind(n) == NodeKind::Text && d.str(n).contains(','))
        {
            return None;
        }
        // The text written, the references left out, and as written.
        let (mut text, mut items) = (String::new(), String::new());
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Text => {
                    text.push_str(d.str(n));
                    items.push_str(d.str(n));
                }
                NodeKind::Macro => {
                    text.push(' ');
                    items.push('$');
                    items.push_str(&d.macro_display(n));
                }
                _ => {}
            }
        }
        crate::components::one_value::comma_outside_brackets(&text)
            .then(|| items.trim().to_string())
    }

    /// The value of number attribute `a` of element `node`
    /// ([`Self::plan_value`]); None where it is text that is no number, an
    /// error at the attribute, which is as if not written
    /// (DIAGNOSTICS-2.8).
    pub(in crate::compile) fn plan_number_attr(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        node: NodeId,
        a: AttrId,
    ) -> Result<Option<Source>> {
        let d = self.dast;
        let nodes = d.attr_children(a);
        match self.plan_value(ar, t, scope, d.attr_name(a), nodes, None) {
            Err(Error::BadValue { text, .. })
                if !text.is_empty() && node != NodeId::NONE && !self.reads_values(nodes) =>
            {
                let attr = d.attr_name(a).to_string();
                ar.error_at(node, &Error::BadNumber { attr, text });
                Ok(None)
            }
            r => r.map(|v| {
                let v = self.no_boolean(ar, t, v);
                Some(self.number_of_text_ref(ar, t, v))
            }),
        }
    }

    /// Number `v` as an attribute reads it: one reference to a boolean, or
    /// to a label, is a type mix, the blank with an error at it, as in a
    /// number's content (VALUES-1.4, #4541, #4976).
    pub(in crate::compile) fn no_boolean(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        v: Source,
    ) -> Source {
        match v {
            Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole)))
                if self.ref_value_kind(ar, t, p) == Some(ValueKind::Boolean) =>
            {
                let node = ar.refs[p.index()].node;
                let message = boolean_as_number(&self.dast.macro_display(node));
                ar.type_mix(node, &message)
            }
            Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) => {
                self.label_as_number(ar, t, p).unwrap_or(v)
            }
            v => v,
        }
    }

    /// A number attribute's value (ATTRIBUTES-1.1 to ATTRIBUTES-1.3, ADR 0113): a literal
    /// number or a single reference; an expression over references or
    /// elements, read as math and recomputed from them, which takes a
    /// write as a `<math>` does; plain text that is a number as math
    /// reads it (`2+2`, `-1e308`). Else `BadValue`: text that is no
    /// number (`x`, blank) stays an error.
    pub(in crate::compile) fn plan_value(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        attr: &str,
        nodes: &[NodeId],
        ref_prop: Option<&'static str>,
    ) -> Result<Source> {
        let bad = || Error::BadValue {
            attr: attr.into(),
            text: self.value_text(nodes).trim().into(),
        };
        if let Some(source) = self.try_value(ar, t, scope, nodes, ref_prop)? {
            return Ok(source);
        }
        if self.reads_values(nodes) {
            let id = self.plan_math(ar, t, scope, nodes)?;
            return Ok(self.plan_from_expr(ar, id));
        }
        let text = self.value_text(nodes);
        let text = text.trim();
        // A number in scientific notation, as a number attribute reads it.
        if text
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E'))
            && let Ok(v) = text.parse::<f64>()
        {
            return Ok(Source::given(v));
        }
        match self.plan_math(ar, t, scope, nodes) {
            Ok(id) if ar.arena.is_numeric(id) => Ok(self.plan_from_expr(ar, id)),
            _ => Err(bad()),
        }
    }

    /// Whether `nodes` read a value: a reference or an element written
    /// among them, which an expression of them is recomputed from.
    pub(in crate::compile) fn reads_values(&self, nodes: &[NodeId]) -> bool {
        let d = self.dast;
        nodes.iter().any(|&n| match d.kind(n) {
            NodeKind::Macro => true,
            NodeKind::Element => !self.is_presentation_child(n),
            _ => false,
        })
    }

    /// `plan_value`, with `None` for what is not a single literal or
    /// reference (math text, most often).
    pub(in crate::compile) fn try_value(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
        ref_prop: Option<&'static str>,
    ) -> Result<Option<Source>> {
        let _s = crate::trace::tally("plan value");
        let d = self.dast;
        let (mut macros, mut macro_node) = (0, NodeId::NONE);
        let (mut texts, mut text) = (0, "");
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Macro => {
                    macros += 1;
                    macro_node = n;
                }
                NodeKind::Text => {
                    let s = d.str(n).trim();
                    if !s.is_empty() {
                        texts += 1;
                        text = s;
                    }
                }
                // An element is content no literal holds: not one value
                // with the element dropped (PLACEMENT-1.1).
                NodeKind::Element if !self.is_presentation_child(n) => return Ok(None),
                _ => {}
            }
        }
        match (macros, texts) {
            (1, 0) => {
                let p = self.plan_read_ref(ar, t, scope, macro_node)?;
                if let (None, Some(rp)) = (&ar.refs[p.index()].prop, ref_prop) {
                    let named = self.prop_named(ar, t, p, rp)?;
                    ar.ref_mut(p).prop = named;
                }
                Ok(Some(Source::reference(p)))
            }
            (0, 1) => Ok(literal_value(text)),
            // Text in several nodes reads as one (the parser seldom splits it).
            (0, _) if texts > 1 => Ok(literal_value(self.value_text(nodes).trim())),
            _ => Ok(None),
        }
    }

    /// The text among `nodes`, as one string: for an error, or the rare
    /// value split across text nodes.
    fn value_text(&self, nodes: &[NodeId]) -> String {
        let d = self.dast;
        nodes
            .iter()
            .filter(|&&n| d.kind(n) == NodeKind::Text)
            .map(|&n| d.str(n))
            .collect()
    }

    /// Math text and `$ref` children to an expression template whose cell
    /// leaves are plan ids, its text kept for the symbolic engine: an
    /// operator over math reads it as math (ADR 0043).
    pub(in crate::compile) fn plan_math(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> Result<ExprId> {
        let _s = crate::trace::tally("plan math");
        self.plan_sym_math(ar, t, scope, nodes)
    }

    /// Math text and `$ref` children to an expression template, recording
    /// the text for the symbolic engine in case the math turns out symbolic.
    pub(in crate::compile) fn plan_sym_math(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> Result<ExprId> {
        let mt = self.math_text(nodes)?;
        self.parse_math_text(ar, t, scope, &mt)
    }

    /// The source for one scalar attribute value: literal, reference, or
    /// math; a reference to a text the number it writes
    /// ([`number_of_text_ref`](Self::number_of_text_ref)).
    pub(in crate::compile) fn plan_scalar(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> Result<Source> {
        let source = self.plan_scalar_as_held(ar, t, scope, nodes)?;
        Ok(self.number_of_text_ref(ar, t, source))
    }

    /// [`plan_scalar`](Self::plan_scalar), a reference to a text left as it
    /// is, for a planner that reads the text.
    pub(in crate::compile) fn plan_scalar_as_held(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> Result<Source> {
        match self.try_value(ar, t, scope, nodes, None)? {
            // One reference to an entry that is a math (an untyped list's,
            // `slope="$l[1]"`): the number it evaluates to, never its
            // handle read as a number; a request inverts through it.
            Some(Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))))
                if !ar.refs[p.index()].entries.is_empty()
                    && self.ref_value_kind(ar, t, p) == Some(ValueKind::Math) =>
            {
                Ok(Source::op(
                    OpSpec::Sym(SymKind::Evaluate),
                    vec![Arg::Ref(p, Sel::Whole)],
                ))
            }
            Some(p) => Ok(p),
            None => {
                let id = self.plan_math(ar, t, scope, nodes)?;
                Ok(self.plan_from_expr(ar, id))
            }
        }
    }

    /// `source`, read where a number is: one reference to a text is the
    /// number the text writes, NaN where it writes none, as a `<number>`
    /// of it reads it (REFERENCES-2.2, VALUES-2.8), never the string's id
    /// read as a number. Anything else is `source` itself.
    pub(in crate::compile) fn number_of_text_ref(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        source: Source,
    ) -> Source {
        match source {
            Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole)))
                if self.ref_value_kind(ar, t, p) == Some(ValueKind::Text) =>
            {
                // A label's text is a text's where a text is read and
                // nowhere else (REFERENCES-2.2, #4976).
                if let Some(mix) = self.label_as_number(ar, t, p) {
                    return mix;
                }
                Source::op(
                    OpSpec::Sym(SymKind::TextAsNumber {
                        nan: true,
                        latex: false,
                    }),
                    vec![Arg::Ref(p, Sel::Whole)],
                )
            }
            source => source,
        }
    }

    /// The type mix of a reference an author wrote that names a label (or
    /// a `<title>`), read where a number is: the blank, with an error at it.
    fn label_as_number(&self, ar: &mut Arenas, t: TemplateId, p: RefId) -> Option<Source> {
        let ty = self.names_what_shows_its_text(ar, t, p)?;
        let node = ar.refs[p.index()].node;
        if node == NodeId::NONE || !self.dast.is_macro(node) {
            return None;
        }
        let shown = format!("${}", self.dast.macro_display(node));
        let message = format!(
            "{shown} is a <{}>, which has no value a number is read from. To read one of its properties, name it, as {shown}.prop",
            ty.tag()
        );
        Some(ar.type_mix(node, &message))
    }

    /// The items of `atoms`, the runs of a list of scalars, split at each
    /// comma outside brackets, the runs between joined: None where there is
    /// no such comma, as the list is then split at its spaces (LISTS-1.6).
    /// An empty item is a lone comma, which is refused.
    fn comma_items(atoms: &[ListAtom]) -> Option<Vec<ListAtom>> {
        let at_top = |atom: &ListAtom, depth: &mut i32| {
            let mut top = Vec::new();
            for (k, tok) in atom.toks.iter().enumerate() {
                if tok.opens() {
                    *depth += 1;
                } else if tok.closes() {
                    *depth -= 1;
                } else if *tok == Token::Comma && *depth == 0 {
                    top.push(k);
                }
            }
            top
        };
        let mut depth = 0;
        let commas: Vec<Vec<usize>> = atoms.iter().map(|a| at_top(a, &mut depth)).collect();
        // Brackets that don't balance are refused as they are.
        if depth != 0 || commas.iter().all(Vec::is_empty) {
            return None;
        }
        let mut items = vec![ListAtom::default()];
        for (atom, commas) in atoms.iter().zip(commas) {
            let item = items.last_mut().expect("an item");
            if commas.is_empty() && item.toks.is_empty() {
                *item = atom.clone();
                continue;
            }
            let mut macros = atom.macros.iter().copied();
            let mut start = 0;
            for end in commas.into_iter().chain([atom.toks.len()]) {
                let item = items.last_mut().expect("an item");
                item.word = None;
                for tok in &atom.toks[start..end] {
                    if matches!(tok, Token::Cell(_)) {
                        item.macros.extend(macros.next());
                    }
                    item.toks.push(tok.clone());
                }
                if end < atom.toks.len() {
                    items.push(ListAtom::default());
                }
                start = end + 1;
            }
        }
        for item in &mut items {
            if item.toks.is_empty() {
                item.toks.push(Token::Comma);
            }
        }
        Some(items)
    }

    /// A list of scalars ([`AttrKind::Scalars`](crate::components::AttrKind::Scalars)): items separated by spaces, as
    /// DoenetML writes a list, each a literal number, one reference, or an
    /// expression of them (`xs="2$n+1 1"`, ATTRIBUTES-1.3, ADR 0113) recomputed
    /// from its references. Spaces inside brackets do not end an item; one
    /// that is half an expression, as the `-` of `$a - $b` is, is a warning
    /// in a point's coordinates and refused among numbers (#5906). With a comma outside brackets, the commas end the
    /// items instead (LISTS-1.6). An empty item, or text that is no math,
    /// is refused.
    pub(in crate::compile) fn plan_scalar_list(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        node: NodeId,
        a: AttrId,
        exact: bool,
    ) -> Result<Vec<Source>> {
        let d = self.dast;
        let nodes = d.attr_children(a);
        let bad = |s: &Self| Error::BadValue {
            attr: d.attr_name(a).into(),
            text: s.value_text(nodes).trim().into(),
        };
        // Runs of tokens and references with no space between, each with
        // its text when it is one word of text alone.
        let mut atoms: Vec<ListAtom> = Vec::new();
        let mut cur = ListAtom::default();
        let flush = |cur: &mut ListAtom, atoms: &mut Vec<ListAtom>| {
            if !cur.toks.is_empty() {
                atoms.push(std::mem::take(cur));
            }
        };
        for &n in nodes {
            match d.kind(n) {
                NodeKind::Macro => {
                    cur.toks.push(Token::Cell(RefId::NONE));
                    cur.macros.push(n);
                    cur.word = None;
                }
                NodeKind::Text => {
                    let text = d.str(n);
                    for (k, word) in text.split_whitespace().enumerate() {
                        if k > 0 || text.starts_with(char::is_whitespace) {
                            flush(&mut cur, &mut atoms);
                        }
                        let alone = cur.toks.is_empty();
                        expr::tokenize(word, &mut cur.toks).map_err(|_| bad(self))?;
                        cur.word = alone.then(|| word.to_string());
                    }
                    if text.ends_with(char::is_whitespace) {
                        flush(&mut cur, &mut atoms);
                    }
                }
                // An evaluation (`$$f(1)`), read as math reads one.
                NodeKind::Element if d.str(n) == "evaluate" => {
                    cur.toks.push(Token::Cell(RefId::NONE));
                    cur.macros.push(n);
                    cur.word = None;
                }
                _ => {}
            }
        }
        flush(&mut cur, &mut atoms);
        // A comma outside brackets separates the items, and then spaces
        // don't (LISTS-1.6, #5771): `xs="$a+$b, $b"` is two.
        let commas = Self::comma_items(&atoms);
        // Else an item goes on across a space inside brackets alone.
        let mut items: Vec<ListAtom> = Vec::new();
        let mut depth = 0i32;
        for atom in atoms.into_iter().filter(|_| commas.is_none()) {
            let opens = |x: &ListAtom| {
                x.toks.iter().filter(|k| k.opens()).count() as i32
                    - x.toks.iter().filter(|k| k.closes()).count() as i32
            };
            let delta = opens(&atom);
            match items.last_mut() {
                Some(last) if depth > 0 => {
                    last.toks.extend(atom.toks);
                    last.macros.extend(atom.macros);
                    last.word = None;
                }
                _ => items.push(atom),
            }
            depth += delta;
        }
        let items = commas.unwrap_or(items);
        let mut out = Vec::new();
        for item in items {
            if item.toks.contains(&Token::Comma) {
                return Err(bad(self));
            }
            out.push(match (&item.word, item.toks.as_slice()) {
                (Some(word), _) if word.parse::<f64>().is_ok() => {
                    Source::given(word.parse::<f64>().expect("a number"))
                }
                (_, [Token::Cell(_)]) if d.kind(item.macros[0]) == NodeKind::Macro => {
                    let p = self.plan_read_ref(ar, t, scope, item.macros[0])?;
                    // A label is no number (REFERENCES-2.2, #4976).
                    if let Some(mix) = self.label_as_number(ar, t, p) {
                        out.push(mix);
                        continue;
                    }
                    // A coordinate naming a math is the math where it gives
                    // no number, as in the content (`($m, 2)`).
                    // A text is the math it writes.
                    if exact && self.coord_may_be_math(ar, t, p) {
                        let id = ar.arena.push(Expr::Cell(p));
                        self.plan_coord(ar, t, id, &[])
                    } else {
                        Source::reference(p)
                    }
                }
                _ => {
                    if expr::dangling_operator(&item.toks) {
                        if !exact {
                            return Err(bad(self));
                        }
                        // One written with a reference is quoted by the
                        // whole attribute.
                        let text = (item.word.clone())
                            .unwrap_or_else(|| self.value_text(nodes).trim().to_string());
                        ar.warn_at_attribute(
                            node,
                            d.attr_name(a),
                            expr::MISSING_OPERAND,
                            &expr::missing_operand(&text),
                            [("text", text.clone())].into(),
                        );
                        out.push(if item.macros.is_empty() {
                            let id = ar.arena.push(Expr::Written(Vec::new()));
                            self.plan_coord(ar, t, id, &item.toks)
                        } else {
                            Source::constant(crate::program::MISSING)
                        });
                        continue;
                    }
                    let mt = MathText {
                        toks: item.toks,
                        macros: item.macros,
                        nodes: nodes.into(),
                        read: None,
                    };
                    let id = self.parse_math_text(ar, t, scope, &mt)?;
                    let slopes = d.attr_name(a).eq_ignore_ascii_case("throughSlopes");
                    let letter =
                        |t: &Token| matches!(t, Token::Ident(w) if expr::is_a_letter(w) && w.len() == 1);
                    if slopes && mt.toks.iter().any(letter) {
                        out.push(Source::constant(f64::NAN));
                        continue;
                    }
                    if exact && ar.arena.no_cells(id) {
                        // The item's text, not the whole attribute's.
                        ar.sym_text
                            .insert(id, SymText::Spelled(expr::spelled(&mt.toks)));
                        out.push(self.plan_coord(ar, t, id, &mt.toks));
                        continue;
                    }
                    if !ar.arena.is_numeric(id) {
                        // The other slopes stay those of their points
                        // (function.points-not-numbers, #5201).
                        if slopes {
                            out.push(Source::constant(f64::NAN));
                            continue;
                        }
                        return Err(bad(self));
                    }
                    if exact && !ar.arena.no_cells(id) {
                        // The item's text, each reference its plan.
                        if let Some(SymText::Nodes { plans, .. }) = ar.sym_text.get(&id) {
                            let mut plans = plans.iter();
                            let mut toks = mt.toks.clone();
                            for tok in &mut toks {
                                if let Token::Cell(p) = tok {
                                    *p = *plans.next().expect("a plan for each reference");
                                }
                            }
                            ar.sym_text
                                .insert(id, SymText::Spelled(expr::spelled(&toks)));
                        }
                        out.push(self.plan_coord(ar, t, id, &[]));
                        continue;
                    }
                    let source = self.plan_from_expr(ar, id);
                    if exact {
                        self.exact_literal(ar, source, &mt.toks)
                    } else {
                        source
                    }
                }
            });
        }
        Ok(out)
    }

    /// A source from an expression template: a constant is an essential
    /// literal, a lone reference an alias, anything else a lowered math.
    pub(in crate::compile) fn plan_from_expr(&self, ar: &Arenas, id: ExprId) -> Source {
        match ar.arena.get(id) {
            Expr::Num(v) => Source::given(*v),
            Expr::Cell(p) => Source::reference(*p),
            _ => Source::math(id),
        }
    }

    /// Whether `p`, a coordinate's one reference, names a value that may be
    /// no number: a math, a text (the math it writes), a list of either,
    /// read as the one item it holds (a letter drawn from a sequence; one of
    /// several is an arity error, as any list is), or a value only the build
    /// knows the type of.
    pub(in crate::compile) fn coord_may_be_math(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        match (self.ref_value_kind(ar, t, p), self.ref_type(ar, t, p)) {
            (Some(ValueKind::Math | ValueKind::Text), _) | (None, Typed::Unknown) => true,
            // A conditional's, before its branches are read, has a type and
            // no kind.
            (None, Typed::Is(PropType::Is(of)))
            | (Some(ValueKind::List), Typed::Is(PropType::ListOf(of))) => {
                matches!(
                    PropType::Is(of).value_kind(),
                    Some(ValueKind::Math | ValueKind::Text)
                )
            }
            _ => false,
        }
    }

    /// A coordinate's source from its expression ([`Self::plan_from_expr`]).
    /// One that is no real number and reads nothing, `a`, keeps its text,
    /// which its symbolic number shows (#3441).
    pub(in crate::compile) fn plan_coord(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        id: ExprId,
        toks: &[Token],
    ) -> Source {
        // A number that is no real one, `sqrt(-1)`, is its math too, `i`
        // (#3373).
        let not_real = || {
            use crate::compile::stages::plan::display::constant_expr;
            !toks.is_empty() && constant_expr(&ar.arena, id).is_some_and(f64::is_nan)
        };
        if ar.arena.no_cells(id) && (!ar.arena.is_numeric(id) || not_real()) {
            ar.sym_text
                .entry(id)
                .or_insert_with(|| SymText::Spelled(expr::spelled(toks)));
            return Source::Flow(Flow::Symbol(id));
        }
        // Math with references, `2$m`: its number, or its math where what it
        // reads is math that gives none.
        if !ar.arena.no_cells(id)
            && !matches!(ar.arena.get(id), Expr::Cell(_))
            && !ar.arena.has_call(id)
        {
            if !toks.is_empty() {
                ar.sym_text
                    .entry(id)
                    .or_insert_with(|| SymText::Spelled(expr::spelled(toks)));
            }
            if ar.sym_text.contains_key(&id) {
                ar.coord_maths.insert(id);
            }
        }
        // A reference to a math, `($x, 2)`: its number, or the math when it
        // gives none, as a written one is. To a text: the math it writes,
        // which the build parses (REFERENCES-2.2).
        if let Expr::Cell(p) = *ar.arena.get(id)
            && self.coord_may_be_math(ar, t, p)
        {
            // Of a conditional, the case shown (CHOICES-1.8).
            let p = self.shown_by_choice(ar, t, p).unwrap_or(p);
            if self.reads_latex(ar, t, p, false) {
                ar.text_reads.insert(
                    p,
                    TextRead {
                        latex: true,
                        ..Default::default()
                    },
                );
            }
            // Of a value whose number is its expression evaluated (a math
            // input's `value`), the expression, and the number for a
            // numeric math, which holds no expression.
            let number = p;
            let mut p = p;
            // By its name alone, or its value named too (`$m.value`).
            if (ar.refs[p.index()].prop).is_none_or(|rp| rp.of.default_prop() == Some(&*rp.name()))
                && ar.refs[p.index()].entries.is_empty()
                && let Ok(Some(ty)) = self.ref_target_type(ar, t, p)
                && let Some(d) = ty.default_prop()
                && let Some(di) = ty.prop_defs().iter().position(|pd| pd.name == d)
                && let Some(of) = ty.expr_of(di)
                && usize::from(of.at) != di
                && let Some(expr) = RefProp::named(ty, ty.prop_defs()[usize::from(of.at)].name)
            {
                let mut plan = ar.refs[p.index()].clone();
                plan.prop = Some(expr);
                p = ar.push_ref(plan);
            }
            return Source::op(
                OpSpec::Sym(SymKind::Coordinate),
                vec![Arg::Ref(p, Sel::Whole), Arg::Ref(number, Sel::Whole)],
            );
        }
        let source = self.plan_from_expr(ar, id);
        // A number written with a named constant (`2e`) is one given, which
        // a drag writes, as `2pi` is.
        let source = match source {
            Source::Flow(Flow::Math(id)) if ar.arena.no_cells(id) => {
                match crate::compile::stages::plan::display::constant_expr(&ar.arena, id) {
                    Some(v) if v.is_finite() => Source::given(v),
                    _ => source,
                }
            }
            source => source,
        };
        self.exact_literal(ar, source, toks)
    }

    /// `source`, a coordinate's written as `toks`: a given number written
    /// with a quotient or a name, `1/2`, `1.5e`, has beside its number the
    /// text its math is read from (ADR 0141), which gives none where it
    /// comes to a decimal; anything else as it is.
    pub(in crate::compile) fn exact_literal(
        &self,
        ar: &mut Arenas,
        source: Source,
        toks: &[Token],
    ) -> Source {
        match source {
            Source::Leaf(Leaf::Given(..)) => self.exact_text(ar, source, &expr::spelled(toks)),
            source => source,
        }
    }

    /// [`Self::exact_literal`] of a number written as `text`.
    pub(in crate::compile) fn exact_text(
        &self,
        ar: &mut Arenas,
        source: Source,
        text: &str,
    ) -> Source {
        match source {
            Source::Leaf(Leaf::Given(v, _))
                if v.is_finite()
                    && v.fract() != 0.0
                    && text.contains(|c: char| c == '/' || c.is_alphabetic()) =>
            {
                Source::Leaf(Leaf::Given(v, ar.intern_literal(self.dast, text)))
            }
            source => source,
        }
    }

    /// `(a, b)`: two scalar sources from tuple text, with `$ref` leaves.
    pub(in crate::compile) fn plan_tuple(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> Result<[Source; 2]> {
        let d = self.dast;
        let macros: Vec<NodeId> = nodes
            .iter()
            .copied()
            .filter(|&n| d.kind(n) == NodeKind::Macro)
            .collect();
        let text_blank = nodes
            .iter()
            .all(|&n| d.kind(n) != NodeKind::Text || d.str(n).trim().is_empty());
        if macros.len() == 1 && text_blank {
            // `<point>$q</point>`: alias the referent's coordinates.
            let mut p = self.plan_read_ref(ar, t, scope, macros[0])?;
            // A text: the math it writes, read as `<math>$t</math>` reads
            // it (LISTS-2.8: a text read as `<point>` reads it).
            if ar.refs[p.index()].prop.is_none()
                && self.ref_value_kind(ar, t, p) == Some(ValueKind::Text)
                && let Ok(Some(ty)) = self.ref_target_type(ar, t, p)
                && let Some(math) = RefProp::named(ty, "math")
            {
                let mut plan = ar.refs[p.index()].clone();
                plan.prop = Some(math);
                p = ar.push_ref(plan);
            }
            if let Some(blank) = self.several_as_coords(ar, t, p, macros[0]) {
                return Ok(blank);
            }
            return Ok([Source::coord(p, 0), Source::coord(p, 1)]);
        }
        // A `<text>` written there alone: the math it writes, as a
        // reference to it reads (COPIES-1.10, #4969).
        let elems: Vec<NodeId> = nodes
            .iter()
            .copied()
            .filter(|&n| d.kind(n) == NodeKind::Element)
            .collect();
        if let (&[n], true, true) = (&elems[..], macros.is_empty(), text_blank)
            && let Some(x) = self.value_elem(t, n)
        {
            let p = self.plan_value_elem(ar, x, n);
            if ar.refs[p.index()].prop.is_none()
                && self.ref_value_kind(ar, t, p) == Some(ValueKind::Text)
                && let Ok(Some(ty)) = self.ref_target_type(ar, t, p)
                && let Some(math) = RefProp::named(ty, "math")
            {
                let mut plan = ar.refs[p.index()].clone();
                plan.prop = Some(math);
                let p = ar.push_ref(plan);
                return Ok([Source::coord(p, 0), Source::coord(p, 1)]);
            }
        }
        let (toks, src) = self.math_tokens(ar, t, scope, nodes)?;
        let Some(entries) = expr::tuple_entries(&toks) else {
            // Arithmetic over pairs and points (ADR 0083).
            if let Some([x, y]) = self.vector_point(ar, t, &toks)? {
                return Ok([x, y].map(|id| self.plan_vector_coord(ar, t, id)));
            }
            return Err(Error::BadMath {
                text: src.text(self.dast),
                reason: crate::error::NO_TUPLE.into(),
            });
        };
        let mut point = self.point_from_entries(ar, t, &entries, src)?;
        // A coordinate an evaluation gives is computed, not given: a drag
        // doesn't write it (CORE-REQUESTS row 50).
        for (coord, evaluated) in point.iter_mut().zip(self.evaluated_entries(nodes)) {
            if evaluated && let Some(v) = coord.literal() {
                *coord = Source::constant(v);
            }
        }
        Ok(point)
    }

    /// A point's coordinates from tuple tokens `toks` (written text with
    /// lists spliced into their entries, #4315): a pair as
    /// [`Self::point_from_entries`] reads it, one or three entries each a
    /// coordinate, none the blank. `None` when `toks` is no tuple.
    pub(in crate::compile) fn coords_from_tokens(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        toks: &[Token],
        src: MathSrc<'_>,
    ) -> Result<Option<Vec<Source>>> {
        if toks == [Token::LParen, Token::RParen] {
            return Ok(Some(vec![Source::constant(crate::program::MISSING)]));
        }
        let Some(entries) = expr::tuple_entries(toks) else {
            return Ok(None);
        };
        match entries.len() {
            2 => Ok(Some(self.point_from_entries(ar, t, &entries, src)?.into())),
            n if n > crate::limits::MAX_POINT_DIMS => {
                Err(Error::Unsupported(format!("a point of {n} coordinates")))
            }
            _ => {
                self.refuse_live_coords(ar, t, &entries)?;
                let mut out = Vec::with_capacity(entries.len());
                for entry in &entries {
                    let id = self.parse_coord(ar, entry, src)?;
                    out.push(self.plan_coord(ar, t, id, entry));
                }
                Ok(Some(out))
            }
        }
    }

    /// Refuses coordinates one of which is a list whose count follows a
    /// value (`coords="($s, 7)"`), where how many there are is fixed: the
    /// list's one cell is no number (#4315).
    fn refuse_live_coords(&self, ar: &Arenas, t: TemplateId, entries: &[Vec<Token>]) -> Result<()> {
        let live =
            |p: RefId| self.names_a_collect(ar, t, p) || self.names_iterations(ar, t, p, false);
        match entries
            .iter()
            .any(|entry| matches!(entry[..], [Token::Cell(p)] if live(p)))
        {
            true => Err(Error::Unsupported(
                "a list among coordinates whose count follows a value".into(),
            )),
            false => Ok(()),
        }
    }

    /// The entries of `(a, b)` (`tuple_entries`), as two scalar sources.
    pub(in crate::compile) fn point_from_entries(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        parts: &[Vec<Token>],
        src: MathSrc<'_>,
    ) -> Result<[Source; 2]> {
        let [x, y] = parts else {
            return Err(Error::BadMath {
                text: src.text(self.dast),
                reason: format!("expected 2 coordinates, got {}", parts.len()),
            });
        };
        self.refuse_live_coords(ar, t, parts)?;
        let (xt, yt) = (&x[..], &y[..]);
        let (x, y) = (self.parse_coord(ar, x, src)?, self.parse_coord(ar, y, src)?);
        Ok([self.plan_coord(ar, t, x, xt), self.plan_coord(ar, t, y, yt)])
    }

    /// A coordinate's tokens as an expression, as [`Self::parse_tokens`]
    /// reads them, but one with an operand missing (`(1+, 2)`) as the engine
    /// reads it, the operand a blank (`math.display-blanks`): `(1 + ＿, 2)`.
    fn parse_coord(&self, ar: &mut Arenas, toks: &[Token], src: MathSrc<'_>) -> Result<ExprId> {
        match self.parse_tokens(ar, toks, src) {
            Err(Error::BadMath { reason, .. }) if reason == crate::compile::ir::lower::MISSING => {
                let leaves = (toks.iter())
                    .filter_map(|tok| match tok {
                        Token::Cell(p) => Some(*p),
                        _ => None,
                    })
                    .map(|p| ar.arena.push(expr::Expr::Cell(p)))
                    .collect();
                let id = ar.arena.push(expr::Expr::Written(leaves));
                ar.sym_text
                    .insert(id, SymText::Spelled(expr::spelled(toks)));
                Ok(id)
            }
            parsed => parsed,
        }
    }

    /// Math text that is a point of other than two dimensions (#2989): a
    /// tuple of one, three or four entries, `(1)`, `(1, 2, 3)`, or a single
    /// value, `1`, as its coordinates. `None` for anything else, a pair
    /// or arithmetic over pairs included, which [`Self::plan_tuple`] reads.
    pub(in crate::compile) fn plan_other_dims(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        nodes: &[NodeId],
    ) -> Result<Option<Vec<Source>>> {
        let d = self.dast;
        let elements = nodes.iter().any(|&n| d.kind(n) == NodeKind::Element);
        let Ok((toks, src)) = self.math_tokens(ar, t, scope, nodes) else {
            return Ok(None);
        };
        // A lone `<math>` holding a scalar written as one
        // (`<point><math>5</math></point>`): one coordinate, its value.
        if elements {
            return Ok(match toks[..] {
                [Token::Cell(p)]
                    if ar.refs[p.index()].prop.is_none()
                        && self
                            .read_target(ar, t, p)
                            .is_some_and(|(rt, re)| self.holds_scalar(rt, re)) =>
                {
                    Some(vec![Source::reference(p)])
                }
                _ => None,
            });
        }
        if toks.is_empty() {
            return Ok(None);
        }
        match expr::tuple_entries(&toks) {
            Some(entries)
                if entries.len() == 1
                    || (3..=crate::limits::MAX_POINT_DIMS).contains(&entries.len()) =>
            {
                self.refuse_live_coords(ar, t, &entries)?;
                let mut out = Vec::with_capacity(entries.len());
                for entry in &entries {
                    let id = self.parse_coord(ar, entry, src)?;
                    out.push(self.plan_coord(ar, t, id, entry));
                }
                Ok(Some(out))
            }
            Some(entries) if entries.len() > crate::limits::MAX_POINT_DIMS => Err(
                Error::Unsupported(format!("a point of {} coordinates", entries.len())),
            ),
            Some(_) => Ok(None),
            None => {
                // A single value, not a pair, a point or arithmetic over them.
                // One holding a pair (`(1,1)+2`) is arithmetic over pairs
                // the core doesn't do (ADR 0083 §5): refused, as `$a+(1,1)`
                // is, not a coordinate of no value (CORE-REQUESTS row 127).
                if self.vector_point(ar, t, &toks)?.is_some()
                    || toks
                        .iter()
                        .any(|t| matches!(t, Token::Cell(_) | Token::Comma))
                {
                    return Ok(None);
                }
                match self.plan_scalar(ar, t, scope, nodes) {
                    // One that is no number, `a`, shows its math (#3441).
                    Ok(Source::Flow(Flow::Math(id))) => {
                        Ok(Some(vec![self.plan_coord(ar, t, id, &toks)]))
                    }
                    Ok(s) => Ok(Some(vec![s])),
                    Err(_) => Ok(None),
                }
            }
        }
    }

    /// Whether `toks`, holding no reference or tuple, is a number (`3`,
    /// `1+2`).
    pub(in crate::compile) fn whole_number(&self, ar: &mut Arenas, toks: &[Token]) -> bool {
        !toks
            .iter()
            .any(|t| matches!(t, Token::Cell(_) | Token::Comma))
            && crate::compile::ir::lower::parse(toks, &mut ar.arena)
                .is_ok_and(|id| ar.arena.is_numeric(id))
    }

    /// The point a math that is no point, `A` or `2A`, is where a point is
    /// written (`center="A"`, `vertices="(1,2) A"`): its whole math in the
    /// first coordinate and [`crate::program::WHOLE`] in the second, which
    /// reads back as the math and isn't drawn (#4070). `None` for a
    /// number, for text that holds a reference, a tuple or a relation, and
    /// for text that is no math.
    pub(in crate::compile) fn whole_math_point(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        toks: &[Token],
    ) -> Option<GivenPoint> {
        if toks.is_empty()
            || toks.iter().any(|t| {
                matches!(
                    t,
                    Token::Cell(_) | Token::Comma | Token::Eq | Token::Open(_) | Token::Close(_)
                )
            })
        {
            return None;
        }
        let id = crate::compile::ir::lower::parse(toks, &mut ar.arena).ok()?;
        if ar.arena.is_numeric(id) {
            return None;
        }
        Some(GivenPoint::Tuple([
            self.plan_coord(ar, t, id, toks),
            Source::constant(crate::program::WHOLE),
        ]))
    }

    /// A point-valued attribute: a reference (`center="$p"`) or a tuple.
    pub(in crate::compile) fn plan_point_attr(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        a: AttrId,
    ) -> Result<GivenPoint> {
        match self.single_macro(a) {
            Some(m) => {
                let p = self.plan_ref(ar, t, scope, m)?;
                // A point a conditional shows at times is a blank one while
                // it doesn't (CHOICES-1.5).
                let p = self.cases_in_math(ar, t, p).unwrap_or(p);
                Ok(match self.several_as_coords(ar, t, p, m) {
                    Some(blank) => GivenPoint::Tuple(blank),
                    // A boolean is no coordinates (VALUES-1.4, #3311).
                    None if self.ref_value_kind(ar, t, p) == Some(ValueKind::Boolean) => {
                        let w = super::maths::written(&self.dast.macro_display(m));
                        let message = format!(
                            "`{w}` is true or false, not coordinates, so it is a blank here"
                        );
                        let blank = ar.type_mix(m, &message);
                        GivenPoint::Tuple([blank.clone(), blank])
                    }
                    None => GivenPoint::Ref(p),
                })
            }
            None => {
                let nodes = self.dast.attr_children(a);
                // An evaluation alone (`center="$$f(3)"`): the pair it
                // gives (#5958).
                if nodes.iter().any(|&n| self.dast.is_from_function_macro(n))
                    && let (toks, _) = self.math_tokens(ar, t, scope, nodes)?
                    && let [Token::Cell(p)] = toks[..]
                {
                    return Ok(GivenPoint::Ref(p));
                }
                Ok(GivenPoint::Tuple(self.plan_tuple(ar, t, scope, nodes)?))
            }
        }
    }

    /// Whether reference `p` names a list as a whole, of any count: a
    /// list, a collect, a property of several values (`$pg.vertices`).
    pub(in crate::compile) fn names_a_whole_list(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        self.names_a_list_value(ar, t, p)
            || self.names_a_collect(ar, t, p)
            || self.names_iterations(ar, t, p, false)
            || self.names_a_list_prop(ar, t, p)
    }

    /// Whether reference `p` names whole a property of several values
    /// (`$pg.vertices`, `$sbs.widths`), written: a choice input that
    /// selects several, named bare, is its value there (`<math>$ci</math>`).
    pub(in crate::compile) fn names_a_list_prop(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        if self.names_a_list_math(ar, t, p) {
            return true;
        }
        let plan = &ar.refs[p.index()];
        let Some(prop) = plan.prop else {
            return false;
        };
        let bare_input =
            prop.of.is_input()
                && self.dast.kind(plan.node) == NodeKind::Macro
                && self.dast.macro_path(plan.node).last().is_none_or(|&last| {
                    prop.of.resolve_prop(self.dast.strings.get(last)).is_none()
                });
        !bare_input
            && plan.entries.is_empty()
            && matches!(
                self.ref_type(ar, t, p),
                Typed::Is(crate::components::PropType::ListOf(_))
            )
    }

    /// Whether reference `p` names whole a list held as one math: a
    /// function's `extrema`, or the iterates of a `<functionIterates>`, by
    /// the property or by its name alone (#3311).
    pub(in crate::compile) fn names_a_list_math(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        use crate::components::structure::function_iterates::iterates_count;
        let plan = &ar.refs[p.index()];
        if !plan.entries.is_empty() || plan.then.is_some() {
            return false;
        }
        match plan.prop {
            Some(prop) => {
                prop.is_points_as_math()
                    || matches!(prop.sel, crate::components::PropSel::At(PropAt::Position(at))
                        if iterates_count(prop.of, Some(at)).is_some())
            }
            None => {
                !(self.dast.is_macro(plan.node) && self.dast.macro_has_index(plan.node))
                    && (self.ref_target_type(ar, t, p).ok().flatten())
                        .is_some_and(|ty| iterates_count(ty, None).is_some())
            }
        }
    }

    /// The blank coordinates reference `p`, written alone at `m`, gives
    /// where it names a list: coordinates are one value, a tuple, so it is
    /// a type mismatch, whatever the list's count (point.coordinates,
    /// LISTS-1.7). `None` for any other reference.
    fn several_as_coords(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        m: NodeId,
    ) -> Option<[Source; 2]> {
        if !self.names_a_whole_list(ar, t, p) {
            return None;
        }
        let w = super::maths::written(&self.dast.macro_display(m));
        let blank = ar.type_mix(
            m,
            &format!(
                "`{w}` is a list, several values, and coordinates are one value, a tuple, so it is a blank here. To use its items as the coordinates, write them in brackets, `({w})`"
            ),
        );
        Some([blank.clone(), blank])
    }
}

/// What a reference reads, as its referent's type declares it
/// ([`SourceReader::ref_value_kind`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ValueKind {
    /// A number.
    Number,
    /// A string id.
    Text,
    /// A boolean, 1 or 0.
    Boolean,
    /// An expression, or a number where it is one (a `<math>`'s value).
    Math,
    /// A point's coordinates.
    Point,
    /// A whole list (several cells).
    List,
}

/// A literal value: `true`, `false` (in any case, as every keyword in an
/// attribute's value is; NAMES-1.1) or a number as math text reads one
/// (`number_as_math`: `0.001` is a number; `1e-3` is math, `1·e − 3`).
pub(in crate::compile) fn literal_value(text: &str) -> Option<Source> {
    if text.eq_ignore_ascii_case("true") {
        Some(Source::given(1.0))
    } else if text.eq_ignore_ascii_case("false") {
        Some(Source::given(0.0))
    } else {
        crate::compile::ir::expr::number_as_math(text).map(Source::given)
    }
}

/// The number an attribute that is a number writes in scientific notation
/// and nothing else (`1e-6`, `2.5E3`), as the current core reads one. In
/// content, and in an attribute that is a math, `e` is a letter
/// (VALUES-2.8, math.scientific-notation).
pub(in crate::compile) fn scientific_literal(text: &str) -> Option<f64> {
    let (mantissa, exponent) = text.trim().split_once(['e', 'E'])?;
    let digits = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
    let whole = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
    let decimal = |b: u8| b.is_ascii_digit() || matches!(b, b'.' | b'+' | b'-');
    (whole && mantissa.bytes().all(decimal))
        .then(|| text.trim().parse().ok())
        .flatten()
}

/// Whether prop `prop` (the default prop when `None`) of `component_type`
/// is a text, as its type declares (ADR 0076 §7).
pub(super) fn prop_is_text(component_type: ComponentType, prop: Option<&str>) -> bool {
    let sel = match prop {
        Some(name) => component_type.named_prop(name),
        None => component_type.default_sel(),
    };
    sel.and_then(|sel| component_type.sel_type(sel))
        .is_some_and(|t| t.value_kind() == Some(ValueKind::Text))
}

/// A run of a list attribute's tokens with no space between
/// (`Reader::plan_scalar_list`), with the `$ref` nodes its placeholders
/// stand for, and its text when it is one word of text alone.
#[derive(Default, Clone)]
struct ListAtom {
    toks: Vec<Token>,
    macros: Vec<NodeId>,
    word: Option<String>,
}

/// What a reference given to a function as an argument names that is no
/// value a function takes (LISTS-1.7, VALUES-1.4, #4581): how it names it
/// (`form`) and what it is (`item_type`), the arguments of `doenet-w0203`'s
/// `functionGivenNotValues`.
pub(in crate::compile) struct NotAValue {
    /// `one`: it names one component; `list`: a list whose items are
    /// those; `shown`: a conditional or a chooser that can show one.
    pub form: &'static str,
    /// Its tag, `content` for content such as a `<p>`, or `several` for
    /// several components together (a `<group>` of several).
    pub item_type: String,
}

impl NotAValue {
    /// The warning's message, for `source`, the reference as written.
    pub(in crate::compile) fn message(&self, source: &str) -> String {
        let s = source;
        match (self.form, self.item_type.as_str()) {
            ("one", "several") => format!(
                "`{s}` holds several components, a container, not a value, so a function can't take it as an argument, and it is a blank here. To give a function the maths it holds, make them a list first, such as `<collect name=\"x\" componentType=\"math\" from=\"{s}\"/>`, and give the function `$x`."
            ),
            ("one", "content") => format!(
                "`{s}` is content, not a value, so a function can't take it as an argument, and it is a blank here. To give a function a value from it, write its property, as `{s}.` followed by the property's name."
            ),
            ("one", ty) => format!(
                "`{s}` is a `<{ty}>`, which isn't a value, so a function can't take it as an argument, and it is a blank here. To give a function a value from it, write its property, as `{s}.` followed by the property's name."
            ),
            ("shown", "several") => format!(
                "`{s}` can show several components together, a container, not a value, so a function can't take what it shows as an argument, and it is a blank here. To give a function the maths it shows, make them a list first, such as `<collect name=\"x\" componentType=\"math\" from=\"{s}\"/>`, and give the function `$x`."
            ),
            ("shown", "content") => format!(
                "`{s}` can show content, which isn't a value, so a function can't take what it shows as an argument, and it is a blank here. To give a function a value from it, write a property of what it shows, as `{s}.` followed by the property's name."
            ),
            ("shown", ty) => format!(
                "`{s}` can show a `<{ty}>`, which isn't a value, so a function can't take what it shows as an argument, and it is a blank here. To give a function a value from it, write a property of what it shows, as `{s}.` followed by the property's name."
            ),
            (_, "several") => format!(
                "`{s}` holds an item of several components, which isn't a value, so a function can't take its items as arguments, and it is a blank here. To give a function a value an item holds, give it a name, such as `name=\"P\"`, and write `{s}[1].P`."
            ),
            (_, "content") => format!(
                "`{s}` holds content, not values, so a function can't take its items as arguments, and it is a blank here. To give a function a value from an item, write the item's property, as `{s}[1].` followed by the property's name."
            ),
            (_, ty) => format!(
                "`{s}` holds `<{ty}>`s, which aren't values, so a function can't take its items as arguments, and it is a blank here. To give a function a value from an item, write the item's property, as `{s}[1].` followed by the property's name."
            ),
        }
    }
}

impl<'a> SourceReader<'a> {
    /// What reference `p`, planned from `t` and given to a function as an
    /// argument, names whole that is no value a function takes (#4581):
    /// an object or content, a group of several, a list holding those, or
    /// a conditional or chooser that can show one. Decided from the
    /// DoenetML; anything not known so is `None`.
    pub(in crate::compile) fn argument_not_a_value(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<NotAValue> {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        // A name whose cases are all lists of one type of component.
        if let Some(Step::Iface(cid, id)) = plan.steps.last()
            && !id.is_empty()
            && self.iface_collection(*cid, id).is_some()
        {
            let items: Vec<String> = self
                .choice(*cid)
                .branches
                .iter()
                .map(|&b| match self.iface_hit(b, id) {
                    NameHit::One(x) if self.is_written_list(b, x) => {
                        self.list_item_not_a_value(b, x)
                    }
                    _ => None,
                })
                .collect::<Option<_>>()?;
            return Some(NotAValue {
                form: "list",
                item_type: items.into_iter().next()?,
            });
        }
        // An iteration of a repeat (`$r[1]`): what it holds (LISTS-2.5).
        if let [.., Step::Elem(x), Step::Iter(_)] = plan.steps[..] {
            let mut rt = self.template_up(t, plan.hops);
            // A repeat inside another names an iteration by a path this
            // doesn't follow.
            if plan.steps.len() > 2 {
                return None;
            }
            let Body::Repeat { template } = self.outlined(rt).elems[x.index()].body else {
                return None;
            };
            rt = template;
            return Some(NotAValue {
                form: "one",
                item_type: self.content_not_a_value(rt, &self.outlined(rt).children, 0)?,
            });
        }
        let (rt, re) = self.read_target(ar, t, p)?;
        if !matches!(plan.steps.last(), Some(&Step::Elem(x)) if x == re) {
            return None;
        }
        let el = &self.outlined(rt).elems[re.index()];
        if let Body::Choice(cid) = el.body {
            let item = self
                .choice(cid)
                .branches
                .iter()
                .find_map(|&b| self.content_not_a_value(b, &self.outlined(b).children, 0))?;
            return Some(NotAValue {
                form: "shown",
                item_type: item,
            });
        }
        if self.is_written_list(rt, re) {
            return Some(NotAValue {
                form: "list",
                item_type: self.list_item_not_a_value(rt, re)?,
            });
        }
        Some(NotAValue {
            form: "one",
            item_type: self.elem_not_a_value(rt, re, 0)?,
        })
    }

    /// Whether element `e` of `t` is written as a `<list>`. One of what has
    /// no value is outlined as what holds them, not a list of values, so it
    /// is read by its items.
    fn is_written_list(&self, t: TemplateId, e: ElemId) -> bool {
        let node = self.outlined(t).elems[e.index()].node;
        node != NodeId::NONE
            && self.dast.kind(node) == NodeKind::Element
            && self.dast.str(node) == "list"
    }

    /// What an item of the written list `e` of `t` is, when it is no value
    /// a function takes.
    fn list_item_not_a_value(&self, t: TemplateId, e: ElemId) -> Option<String> {
        let el = &self.outlined(t).elems[e.index()];
        let ty = el.component_type;
        let no_value = ty.default_prop().is_none() && ty.value_sel().is_none();
        el.children.iter().find_map(|c| match *c {
            Child::Elem(k) => self.elem_not_a_value(t, k, 0).or_else(|| {
                // Content that shows a text (a `<label>`) is no item a
                // function takes either, as the current core's.
                let ty = self.outlined(t).elems[k.index()].component_type;
                ty.typing()
                    .is_some_and(|ty| {
                        no_value
                            && ty.kind == crate::components::types::TypeKind::Content
                            && ty.stands_in.is_none_or(|s| s.ty().tag() != "math")
                    })
                    .then(|| "content".to_string())
            }),
            _ => None,
        })
    }

    /// Whether reference `p`, planned from `t` and written, names whole
    /// what makes several components, none of them its one value: a
    /// `<repeat>`, a `<select>` of several picks, or a `<group>` holding a
    /// repeat. Read where one value is (a `<number>`), it is a type
    /// mismatch (LISTS-1.7, #3015).
    pub(in crate::compile) fn names_several_whole(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.node == NodeId::NONE {
            return false;
        }
        let Some((rt, re)) = self.read_target(ar, t, p) else {
            return false;
        };
        if !matches!(plan.steps.last(), Some(&Step::Elem(x)) if x == re) {
            return false;
        }
        let repeat = |el: &Elem| {
            matches!(
                el.component_type.structure_kind(),
                Some(crate::components::StructureKind::Repeat { .. })
            )
        };
        let el = &self.outlined(rt).elems[re.index()];
        if repeat(el) {
            return true;
        }
        if let Body::Choice(cid) = el.body {
            let def = self.choice(cid);
            return !def.reactive && def.num_to_select != Some(1);
        }
        el.component_type.plays(Role::Group)
            && el.children.iter().any(|c| match *c {
                Child::Elem(k) => repeat(&self.outlined(rt).elems[k.index()]),
                _ => false,
            })
    }

    /// What element `e` of `t` is, when it is one component that is no
    /// value a function takes, or a group of several.
    fn elem_not_a_value(&self, t: TemplateId, e: ElemId, depth: usize) -> Option<String> {
        let el = &self.outlined(t).elems[e.index()];
        let ty = el.component_type;
        if depth > 8 || ty.plays(Role::Refused) {
            return None;
        }
        // A function and an interval read as one where a value does, and
        // are no argument (LISTS-1.7, #4655).
        if ty.plays(Role::Function) || ty.tag() == "interval" {
            return Some(ty.tag().into());
        }
        if ty.default_prop().is_some() {
            return None;
        }
        if crate::components::values::boolean::valueless_in_math(ty) {
            let content = matches!(
                ty.typing().map(|t| t.kind),
                Some(crate::components::types::TypeKind::Content)
            );
            return Some(if content {
                "content".into()
            } else {
                ty.tag().into()
            });
        }
        if ty.plays(Role::Group) && !matches!(el.body, Body::Choice(_)) {
            return self.content_not_a_value(t, &el.children, depth + 1);
        }
        None
    }

    /// What `children`, of `t`, written together, are when they are no
    /// value a function takes: several components, or one that is none.
    /// Nothing known so where a reference is among them.
    fn content_not_a_value(
        &self,
        t: TemplateId,
        children: &[Child],
        depth: usize,
    ) -> Option<String> {
        if children.iter().any(|c| matches!(c, Child::Macro(_))) {
            return None;
        }
        let elems: Vec<ElemId> = children
            .iter()
            .filter_map(|c| match *c {
                Child::Elem(k) => Some(k),
                _ => None,
            })
            .collect();
        match elems[..] {
            [] => None,
            [one] => self.elem_not_a_value(t, one, depth),
            _ => Some("several".into()),
        }
    }
}

impl SourceReader<'_> {
    /// Whether reference `p`, planned from `t`, names a repeat, or a
    /// sequence whose count follows a value, whole: its value is the
    /// values of its iterations, as many as the build finds.
    pub(in crate::compile) fn names_iterations(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
        sequence: bool,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        self.read_target(ar, t, p).is_some_and(|(ct, e)| {
            let ty = self.outlined(ct).elems[e.index()].component_type;
            (!sequence || ty.tag() == "sequence")
                && values_over(ty, crate::components::Collection::Iterations)
        })
    }

    /// Whether reference `p` names whole a list of components, a `<list>`
    /// holding no list among them: one read as a value says it has none.
    pub(in crate::compile) fn names_a_list_of_no_values(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        plan.prop.is_none()
            && plan.entries.is_empty()
            && self.read_target(ar, t, p).is_some_and(|(rt, re)| {
                self.outlined(rt).elems[re.index()]
                    .component_type
                    .plays(Role::ItemList)
                    && !self
                        .elem_children(rt, re)
                        .into_iter()
                        .any(|k| is_a_list(self.outlined(rt).elems[k.index()].component_type))
            })
    }

    /// Whether reference `p` names a collect whole, the list of what it
    /// gathers (LISTS-1.2): beside other text in a math, a list where one
    /// value is read (LISTS-1.7); a math's whole content, its list (ADR
    /// 0041 decision 5).
    pub(in crate::compile) fn names_a_collect(&self, ar: &Arenas, t: TemplateId, p: RefId) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        self.read_target(ar, t, p).is_some_and(|(ct, e)| {
            gathers_values(self.outlined(ct).elems[e.index()].component_type)
        })
    }
}

/// Whether a component of type `ty` named whole in brackets in math is the
/// items of a list there (LISTS-2.9).
pub(in crate::compile) fn is_a_list(ty: crate::components::ComponentType) -> bool {
    matches!(ty.type_decl(), crate::components::TypeDecl::ListOf(_))
        || crate::components::values::over_value::is_over_value(ty)
        || crate::components::values::list::is_list(ty)
        || (ty.lists_entries() && crate::components::structure::one_draw_count_attr(ty).is_none())
        || gathers_values(ty)
        || values_over(ty, crate::components::Collection::Iterations)
}

/// Whether `ty`'s value is the values it gathers (a `<collect>`): no
/// default prop, and a prop of the values of what it gathers.
fn gathers_values(ty: crate::components::ComponentType) -> bool {
    values_over(ty, crate::components::Collection::Gathered)
}

/// Whether `ty` has no default prop, and a prop of the values of the
/// components it holds as `over` names.
fn values_over(ty: crate::components::ComponentType, over: crate::components::Collection) -> bool {
    use crate::components::{AggOp, Aggregate, PropFrom};
    ty.default_prop().is_none()
        && !ty.is_graphical()
        && ty.prop_defs().iter().any(|d| {
            matches!(
                d.from,
                PropFrom::Aggregate(Aggregate {
                    op: AggOp::Values { first: None },
                    over: o,
                }) if o == over
            )
        })
}

/// What plain text among a sort's operands is: maths, numbers where every
/// piece is a decimal (TYPES-2.6); None for blanks.
pub(in crate::compile) fn literals_kind(text: &str) -> Option<ValueKind> {
    let mut words = text.split_whitespace().peekable();
    words.peek()?;
    Some(
        match words.all(crate::components::operators::sort::decimal) {
            true => ValueKind::Number,
            false => ValueKind::Math,
        },
    )
}

/// The one kind a sort reads operands of `kinds` as
/// (`crate::components::operators::sort::mode_of`): booleans alone, else
/// texts where one is, else maths where one is, else numbers.
pub(in crate::compile) fn joined_kind(kinds: &[ValueKind]) -> ValueKind {
    let has = |k: ValueKind| kinds.contains(&k);
    if has(ValueKind::Boolean) && kinds.iter().all(|&k| k == ValueKind::Boolean) {
        ValueKind::Boolean
    } else if has(ValueKind::Text) || has(ValueKind::Boolean) {
        ValueKind::Text
    } else if has(ValueKind::Math) {
        ValueKind::Math
    } else {
        ValueKind::Number
    }
}
