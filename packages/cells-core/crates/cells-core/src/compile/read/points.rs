//! Point lists: the points of an attribute such as a circle's `through`
//! or a polygon's `vertices` (bare references, tuples, and list props, one
//! point per item), and how many a list holds, known at compile time.

use crate::compile::*;

/// What a point list keeps of a point written with three coordinates.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::compile) enum PointDims {
    /// Its three, a math point (a list of numbers that may be any).
    Any,
    /// Its first two, with a warning (#2989, #4072).
    Planar,
    /// Its three, x and y as cells and the third apart (ADR 0137).
    Spatial,
}

/// What a reference read as points gives when it names a collect whole
/// ([`SourceReader::collect_points`]).
pub(in crate::compile) enum CollectPoints {
    /// It names no collect whole.
    Not,
    /// A reference to each point it gathers, as many as its source says.
    Each(Vec<RefId>),
    /// Points, as many as a repeat, a choice or an action makes.
    Live,
    /// A collect of another type.
    NoPoints,
}

/// The error of a collect read as points where its count is no fixed one,
/// or it gathers no points.
pub(in crate::compile) fn collect_as_points() -> Error {
    Error::Unsupported(
        "a collect read as points (a polygon's vertices, a list of points): name each point, as `$c[1] $c[2]`".into(),
    )
}

/// Reading the source, point lists: an attribute's points and how many a list
/// holds. Run by parsing, for an element's record.
impl<'a> SourceReader<'a> {
    /// The points of attribute `a` of the element at `node`: bare
    /// references, parenthesized tuples (which may contain references), and
    /// references to list props (`$l.points`), which contribute one point
    /// per item. `dims` is what a point of three coordinates becomes.
    /// With `live`, a collect whose count a build decides is given whole,
    /// one reference, for the planner to read.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::compile) fn plan_point_list(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        node: NodeId,
        a: AttrId,
        dims: PointDims,
        live: bool,
    ) -> Result<Vec<GivenPoint>> {
        let d = self.dast;
        let mut dropped = false;
        let (toks, src) = self.math_tokens(ar, t, scope, d.attr_children(a))?;
        let mut out = Vec::new();
        let mut i = 0;
        while i < toks.len() {
            match &toks[i] {
                Token::Cell(p) => {
                    let p = *p;
                    i += 1;
                    // A list of points named whole (`through="$pts"`): a
                    // point per entry, where its source counts them
                    // (#4058).
                    if ar.refs[p.index()].prop.is_none()
                        && let Some((n_ty, n)) = self
                            .static_target(ar, t, p)
                            .and_then(|(cur_t, e)| self.literal_point_list_len(cur_t, e))
                    {
                        for (ty, k) in (1..=n).map(|k| (n_ty, k)) {
                            let mut plan = ar.refs[p.index()].clone();
                            plan.prop =
                                crate::compile::ir::RefProp::named(ty, &format!("point{k}"));
                            out.push(GivenPoint::Ref(ar.push_ref(plan)));
                        }
                        continue;
                    }
                    // A collect's points (#3847): each it gathers, where
                    // its source counts them; where a repeat, a choice or
                    // an action does, the collect whole for a type that
                    // reads it live, else refused, not read as one point.
                    match self.collect_points(ar, t, p, node) {
                        CollectPoints::Not => {}
                        CollectPoints::Each(refs) => {
                            out.extend(refs.into_iter().map(GivenPoint::Ref));
                            continue;
                        }
                        CollectPoints::Live if live => {
                            out.push(GivenPoint::Ref(p));
                            continue;
                        }
                        CollectPoints::Live | CollectPoints::NoPoints => {
                            return Err(collect_as_points());
                        }
                    }
                    // A repeat: a point per iteration (CORE-REQUESTS row
                    // 208), none where its iterations hold nothing drawn.
                    if let Some(points) = self.repeat_iteration_points(ar, t, p) {
                        out.extend(points);
                        continue;
                    }
                    // A list prop expands to its items.
                    let items = self.array_items_of_plan(ar, t, p)?;
                    match items {
                        Some(n) => out.extend((0..n).map(|k| GivenPoint::Item(p, k))),
                        None => out.push(GivenPoint::Ref(p)),
                    }
                }
                Token::LParen => {
                    let start = i;
                    let mut depth = 0i32;
                    loop {
                        match toks.get(i) {
                            Some(Token::LParen) => depth += 1,
                            Some(Token::RParen) => depth -= 1,
                            None => {
                                return Err(Error::BadMath {
                                    text: src.text(d),
                                    reason: "missing ')'".into(),
                                });
                            }
                            _ => {}
                        }
                        i += 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    // The scan above balances parentheses only; a run
                    // they close whose other brackets don't balance,
                    // `(1,2] 3)`, is no tuple.
                    let Some(entries) = expr::tuple_entries(&toks[start..i]) else {
                        return Err(Error::BadMath {
                            text: src.text(d),
                            reason: "unbalanced brackets".into(),
                        });
                    };
                    // In the plane, a third coordinate is dropped, with
                    // one warning at the attribute (#2989, #4072).
                    let entries = match entries.len() {
                        3 if dims == PointDims::Planar => {
                            dropped = true;
                            &entries[..2]
                        }
                        _ => &entries[..],
                    };
                    // In space, a third coordinate is kept (ADR 0137).
                    if dims == PointDims::Spatial && entries.len() == 3 {
                        let [x, y] = self.point_from_entries(ar, t, &entries[..2], src)?;
                        let z = self.parse_tokens(ar, &entries[2], src)?;
                        let z = self.plan_from_expr(ar, z);
                        out.push(GivenPoint::Tuple3([x, y, z]));
                        continue;
                    }
                    out.push(GivenPoint::Tuple(
                        self.point_from_entries(ar, t, entries, src)?,
                    ));
                }
                Token::Comma => i += 1,
                other => {
                    // Points written as vector arithmetic (ADR 0083).
                    if let Some(points) =
                        self.vector_point_list(ar, t, d.attr_children(a), &toks)?
                    {
                        return Ok(points);
                    }
                    // A symbol or another math that is no point
                    // (`through="A 2B"`) keeps its math (#4070): the piece
                    // between spaces, else the symbol alone (`A(1,2)`).
                    let item = self.item_at(d.attr_children(a), &toks, i);
                    let symbol = matches!(other, Token::Ident(_)).then_some(&toks[i..=i]);
                    if let Some((len, point)) = item
                        .into_iter()
                        .chain(symbol)
                        .find_map(|it| Some((it.len(), self.whole_math_point(ar, t, it)?)))
                    {
                        out.push(point);
                        i += len;
                        continue;
                    }
                    // A number (`vertices="(1,2) 3"`), signed or worked out
                    // (`1+2`), is no point: an error at the attribute, and
                    // the point blank; the element is made with the others
                    // (#4070).
                    let len = match (other, toks.get(i + 1)) {
                        _ if let Some(item) = item
                            && self.whole_number(ar, item) =>
                        {
                            item.len()
                        }
                        (Token::Num(_) | Token::Ident(_), _) => 1,
                        (Token::Op('-' | '+'), Some(Token::Num(_))) => 2,
                        _ => 0,
                    };
                    let alone = len > 0
                        && matches!(
                            toks.get(i + len),
                            None | Some(
                                Token::Comma
                                    | Token::LParen
                                    | Token::Cell(_)
                                    | Token::Ident(_)
                                    | Token::Num(_)
                                    | Token::Op('-' | '+')
                            )
                        );
                    if alone {
                        let error = Error::BadMath {
                            text: src.text(d),
                            reason: "a number is no point".into(),
                        }
                        .at_attr(d.attr_name(a));
                        ar.error_at(node, &error);
                        // The blank, which shows as one (ADR 0046).
                        let blank = || Source::constant(crate::program::MISSING);
                        out.push(GivenPoint::Tuple([blank(), blank()]));
                        i += len;
                        continue;
                    }
                    return Err(Error::BadMath {
                        text: src.text(d),
                        reason: format!("unexpected {other:?} in a point list"),
                    });
                }
            }
        }
        // In space, a point of two beside one of three is given a third
        // coordinate of 0, with one warning at the attribute (ADR 0137,
        // #4072).
        if out.iter().any(|p| matches!(p, GivenPoint::Tuple3(_))) {
            let mut padded = false;
            for p in &mut out {
                if let GivenPoint::Tuple(xy) = p {
                    let [x, y] =
                        std::mem::replace(xy, [Source::constant(0.0), Source::constant(0.0)]);
                    *p = GivenPoint::Tuple3([x, y, Source::constant(0.0)]);
                    padded = true;
                }
            }
            if padded {
                let _ = ar.warn_at_attribute(
                    node,
                    d.attr_name(a),
                    "cells-padded-coordinate",
                    &format!(
                        "a point of `{}` has two coordinates beside one of three: its third is 0",
                        d.attr_name(a)
                    ),
                    Default::default(),
                );
            }
        }
        if dropped {
            let _ = ar.warn_at_attribute(
                node,
                d.attr_name(a),
                "cells-dropped-coordinate",
                &format!(
                    "a point of `{}` has a third coordinate, which is dropped: it is in the plane",
                    d.attr_name(a)
                ),
                Default::default(),
            );
        }
        Ok(out)
    }

    /// The points of the collect reference `p`, planned from `t`, names
    /// whole by a path of names alone (`vertices="$c"`): an entry each
    /// (LISTS-1.2). `reader` is the node of the element that reads them,
    /// refused by the check if the count proves wrong.
    pub(in crate::compile) fn collect_points(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        reader: NodeId,
    ) -> CollectPoints {
        if ar.refs[p.index()].prop.is_some() {
            return CollectPoints::Not;
        }
        let Some((ct, ce)) = self.static_target(ar, t, p) else {
            return CollectPoints::Not;
        };
        let Body::Collect { component_type } = self.outlined(ct).elems[ce.index()].body else {
            return CollectPoints::Not;
        };
        if component_type != crate::components::Role::ListPoint.ty() {
            return CollectPoints::NoPoints;
        }
        let Some(&n) = self.settled.gathered.get(&(ct, ce)) else {
            return CollectPoints::Live;
        };
        ar.gathered_counts.push(crate::compile::ir::GatheredCount {
            reader,
            collect: (ct, ce),
            n,
        });
        let plan = ar.refs[p.index()].clone();
        CollectPoints::Each(
            (1..=n)
                .map(|k| {
                    let mut q = plan.clone();
                    q.steps.push(Step::Item(
                        crate::components::Collection::Gathered,
                        IndexPlan::constant(k as i64),
                    ));
                    ar.push_ref(q)
                })
                .collect(),
        )
    }

    /// How many points the collect reference `p` of template `t` names
    /// gathers, where its source says ([`Settled::gathered`]).
    pub(in crate::compile) fn gathered_points(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<usize> {
        let at = self.static_target(ar, t, p)?;
        self.settled.gathered.get(&at).copied()
    }

    /// How many components collect `e` of template `t` gathers, where its
    /// source alone says: none for one whose `from` holds a repeat, a
    /// choice or children an action adds, or whose `maxNumber` is no
    /// literal. Later stages read [`Settled::gathered`].
    pub(in crate::compile) fn gathered_count(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<usize> {
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        let Body::Collect { component_type } = el.body else {
            return None;
        };
        let Some(Settle::CollectsByAttr(_, attr)) = el.component_type.def().settle else {
            return None;
        };
        // One made again in a copied container reads its source's (#3868).
        let node = match el.node {
            NodeId::NONE => el.source,
            node => node,
        };
        if node == NodeId::NONE {
            return None;
        }
        let max = match d.attr_peek(node, "maxNumber") {
            None => usize::MAX,
            Some(a) => {
                let m = self.attr_text(a)?.trim().parse::<f64>().ok()?;
                if !m.is_finite() {
                    return None;
                }
                m.max(0.0).floor() as usize
            }
        };
        let m = self.single_macro(d.attr_peek(node, attr)?)?;
        let n = self.speculatively(ar, |ar| {
            let from = self.plan_ref_naming(ar, t, el.name_scope, m).ok()?;
            if ar.refs[from.index()].prop.is_some() {
                return None;
            }
            let (ft, fe) = self.static_target(ar, t, from)?;
            self.count_under(ar, ft, fe, component_type)
        })?;
        Some(n.min(max)).filter(|&n| n <= crate::limits::MAX_VEC_IN)
    }

    /// `f`, with the references it plans dropped after.
    fn speculatively<T>(&self, ar: &mut Arenas, f: impl FnOnce(&mut Arenas) -> T) -> T {
        let n = ar.refs.len();
        let out = f(ar);
        ar.truncate_refs(n);
        out
    }

    /// How many components of type `ty` are under element `e` of template
    /// `t`, not entering one, as a collect gathers them; None where what a
    /// build makes decides it.
    fn count_under(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        ty: ComponentType,
    ) -> Option<usize> {
        let el = &self.outlined(t).elems[e.index()];
        if !matches!(el.body, Body::Plain) || el.component_type.holds_list_points() {
            return None;
        }
        let mut n = 0;
        for ch in &el.children {
            match *ch {
                Child::Elem(x) => {
                    let row = &self.outlined(t).elems[x.index()];
                    if row.value {
                        continue;
                    }
                    if row.component_type == ty {
                        n += 1;
                    } else if ty != crate::components::Role::ListPoint.ty()
                        && !ty.container()
                        && (row.component_type.lists_entries()
                            || crate::components::types::is_a(row.component_type, ty))
                    {
                        // A list's entries (#3849), and a tag built on the
                        // collect's (#3846), are items it doesn't gather
                        // yet.
                        return None;
                    } else if row.component_type.collected_through() {
                        n += self.count_under(ar, t, x, ty)?;
                    }
                }
                // A copy of what it names: one of the type is one.
                Child::Macro(id) => {
                    let m = self.outlined(t).ref_children[id.index()].node;
                    let p = self.plan_ref_naming(ar, t, e, m).ok()?;
                    let (rt, re) = self.static_target(ar, t, p)?;
                    let named = &self.outlined(rt).elems[re.index()];
                    if ar.refs[p.index()].prop.is_none() && named.component_type == ty {
                        n += 1;
                    } else if !matches!(named.body, Body::Plain) || !named.children.is_empty() {
                        return None;
                    }
                }
                Child::Text(_) => {}
            }
        }
        Some(n)
    }

    /// The points reference `p`, planned from `t`, gives among a point
    /// list's when it names a repeat whole: none when its iterations hold
    /// nothing but what the repeat makes for itself (its value and index),
    /// whatever its count; each iteration's when they hold points alone
    /// and a `<repeatForSequence>`'s literal parameters count them. None
    /// for any other reference.
    fn repeat_iteration_points(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<Vec<GivenPoint>> {
        let mut plan = ar.refs[p.index()].clone();
        if !plan.entries.is_empty() {
            return None;
        }
        let (rt, re) = self.static_target(ar, t, p)?;
        let el = &self.outlined(rt).elems[re.index()];
        // Named whole, a repeat of several an iteration is read as the
        // property a bare reference has: the reference names no property,
        // its path ending at the repeat's own name.
        if plan.prop.take().is_some()
            && (plan.node == NodeId::NONE
                || el.name == StrId::NONE
                || self.dast.macro_path(plan.node).last() != Some(&el.name))
        {
            return None;
        }
        let Body::Repeat { template } = el.body else {
            return None;
        };
        if !matches!(
            el.component_type.structure_kind(),
            Some(StructureKind::Repeat { .. })
        ) {
            return None;
        }
        let body = self.outlined(template);
        let held = body.children.iter().any(|ch| match *ch {
            Child::Elem(x) => body.elems[x.index()].node != NodeId::NONE,
            Child::Text(s) => !self.dast.strings.get(s).trim().is_empty(),
            _ => true,
        });
        if !held {
            return Some(Vec::new());
        }
        // The points each iteration holds, in order, when it holds nothing
        // else (#3015: two steps of a curve, say).
        let mut points = Vec::new();
        for ch in &body.children {
            match *ch {
                Child::Elem(x)
                    if body.elems[x.index()].component_type
                        == crate::components::Role::ListPoint.ty() =>
                {
                    points.push(x);
                }
                Child::Text(s) if self.dast.strings.get(s).trim().is_empty() => {}
                _ => return None,
            }
        }
        let d = self.dast;
        if el.node == NodeId::NONE || d.str(el.node) != "repeatForSequence" {
            return None;
        }
        let number = |name: &str| -> Option<Option<f64>> {
            match d.attr_peek(el.node, name) {
                None => Some(None),
                Some(a) => self.attr_text(a)?.trim().parse::<f64>().ok().map(Some),
            }
        };
        if d.attr_peek(el.node, "exclude").is_some() {
            return None;
        }
        let (from, to, step, length) = (
            number("from")?,
            number("to")?,
            number("step")?,
            number("length")?,
        );
        // With neither, its count is missing: no iterations (a
        // `<repeatForSequence>`'s, not a `<sequence>`'s 10).
        if to.is_none() && length.is_none() {
            return None;
        }
        let (_, _, n) = crate::program::sequence_parameters(from, to, step, length)?;
        let most = crate::limits::MAX_VEC_IN as f64;
        if !(n.is_finite() && (0.0..=most).contains(&(n * points.len() as f64))) {
            return None;
        }
        Some(
            (1..=n as i64)
                .flat_map(|k| points.iter().map(move |&x| (k, x)))
                .map(|(k, x)| {
                    let mut q = plan.clone();
                    q.steps.push(Step::Iter(IndexPlan::constant(k)));
                    q.steps.push(Step::Elem(x));
                    GivenPoint::Ref(ar.push_ref(q))
                })
                .collect(),
        )
    }

    /// The element of type `item` each iteration of repeat-like element
    /// `e` of template `t` holds, when that is all it holds (ADR 0075): its
    /// element in the body template. A repeat whose body is one `<point>`,
    /// a point list over a math value, a shape over a repeat's points.
    pub(in crate::compile) fn point_per_iteration(
        &self,
        t: TemplateId,
        e: ElemId,
        item: ComponentType,
    ) -> Option<ElemId> {
        let el = &self.outlined(t).elems[e.index()];
        let Body::Repeat { template } = el.body else {
            return None;
        };
        if !matches!(
            el.component_type.structure_kind(),
            Some(StructureKind::Repeat { .. })
        ) {
            return None;
        }
        let body = self.outlined(template);
        let mut found = None;
        for ch in &body.children {
            match *ch {
                Child::Elem(x) if found.is_none() => found = Some(x),
                Child::Text(s) if self.dast.strings.get(s).trim().is_empty() => {}
                _ => return None,
            }
        }
        let x = found?;
        (body.elems[x.index()].component_type == item).then_some(x)
    }

    /// The one component each iteration of repeat-like element `e` of
    /// template `t` holds, its element in the repeat's body: None when
    /// an iteration holds text or more than one.
    pub(in crate::compile) fn one_per_iteration(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(TemplateId, ElemId)> {
        let el = &self.outlined(t).elems[e.index()];
        let Body::Repeat { template } = el.body else {
            return None;
        };
        if !matches!(
            el.component_type.structure_kind(),
            Some(StructureKind::Repeat { .. })
        ) {
            return None;
        }
        let body = self.outlined(template);
        let mut found = None;
        for ch in &body.children {
            match *ch {
                Child::Elem(x)
                    if body.elems[x.index()].node == NodeId::NONE
                        || body.elems[x.index()].component_type.tag() == "setup" => {}
                Child::Elem(x) if found.is_none() => found = Some(x),
                Child::Text(s) if self.dast.strings.get(s).trim().is_empty() => {}
                _ => return None,
            }
        }
        Some((template, found?))
    }

    /// If plan `p` names a list prop, how many items it has (known at
    /// compile time from the referent element).
    pub(in crate::compile) fn array_items_of_plan(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Result<Option<usize>> {
        let Some(prop) = &ar.refs[p.index()].prop else {
            return Ok(None);
        };
        // The element the path ends at, if it is in this template chain.
        let Some((cur_t, e)) = self.static_target(ar, t, p) else {
            return Ok(None);
        };
        let el = &self.outlined(cur_t).elems[e.index()];
        let sel = prop.sel_on(el.component_type);
        // A list holds the points its attribute gives, up to its type's
        // most: a circle's `through`, up to three.
        if sel == Some(PropSel::At(PropAt::List))
            && let Some((attribute, max)) = el.component_type.given_from()
        {
            let n = self.count_points_in_attr(el.node, attribute.name())?;
            return Ok(Some(max.map_or(n, |max| n.min(max))));
        }
        if sel != Some(PropSel::TableList) {
            return Ok(None);
        }
        Ok(el.component_type.table_points().map(|items| items.len()))
    }

    /// The points of list of points `e` of template `t` (`<pointList>`,
    /// which plays `PointValues`) and its type, counted
    /// from its source, where its children are tuples written out alone;
    /// None otherwise (a reference among them may name several).
    fn literal_point_list_len(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(crate::components::ComponentType, usize)> {
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        if !el
            .component_type
            .plays(crate::components::Role::PointValues)
            || el.node == NodeId::NONE
        {
            return None;
        }
        let mut n = 0;
        let mut depth = 0i32;
        for &node in d.children(el.node) {
            match d.kind(node) {
                NodeKind::Text => {
                    for c in d.str(node).chars() {
                        match c {
                            '(' => {
                                if depth == 0 {
                                    n += 1;
                                }
                                depth += 1;
                            }
                            ')' => depth -= 1,
                            _ => {}
                        }
                    }
                }
                _ => return None,
            }
        }
        (n > 0).then_some((el.component_type, n))
    }

    /// Points in a point-list attribute, counted from its text alone: its
    /// parentheses, its references, and the pieces between them that are
    /// no point, a number or a symbol (#4070).
    pub(in crate::compile) fn count_points_in_attr(&self, el: NodeId, name: &str) -> Result<usize> {
        let d = self.dast;
        let Some(a) = (el != NodeId::NONE).then(|| d.attr(el, name)).flatten() else {
            return Ok(0);
        };
        let mut n = 0;
        let mut depth = 0i32;
        for &node in d.attr_children(a) {
            match d.kind(node) {
                NodeKind::Macro if depth == 0 => n += 1,
                NodeKind::Text => {
                    // A word of letters and digits outside parentheses,
                    // between spaces, commas and parentheses.
                    let mut word = String::new();
                    let alone = |w: &mut String| {
                        let w = std::mem::take(w);
                        let w = w.strip_prefix(['-', '+']).unwrap_or(&w);
                        usize::from(
                            !w.is_empty()
                                && w.chars()
                                    .all(|c| c.is_alphanumeric() || matches!(c, '.' | '_')),
                        )
                    };
                    for c in d.str(node).chars() {
                        match c {
                            '(' => {
                                if depth == 0 {
                                    n += 1;
                                    // `2(1,2)`: one point.
                                    word.clear();
                                }
                                depth += 1;
                            }
                            ')' => depth -= 1,
                            _ if depth != 0 => {}
                            _ if c == ',' || c.is_whitespace() => n += alone(&mut word),
                            _ => word.push(c),
                        }
                    }
                    n += alone(&mut word);
                }
                _ => {}
            }
        }
        Ok(n)
    }
}

/// Point lists against `<testList>`.
#[cfg(test)]
mod tests {
    use crate::testing::dast::{document, el, load, mac};
    use crate::testing::prop_value as value;

    #[test]
    fn a_symbol_keeps_its_math_with_no_diagnostic() {
        let doc = load(document([el("testList")
            .name("l")
            .attr("points", "A 2B+1 (1,2)")]))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let whole = |i: usize| {
            crate::program::is_whole(
                value(&doc, &format!("l.px{i}")),
                value(&doc, &format!("l.py{i}")),
            )
        };
        assert!(whole(1) && whole(2) && !whole(3));
        assert_eq!((value(&doc, "l.px3"), value(&doc, "l.py3")), (1.0, 2.0));
    }

    #[test]
    fn a_tuple_whose_brackets_dont_balance_is_bad_math() {
        // The parentheses balance and the bracket inside doesn't: a fuzz
        // crash (#3281, #3283), which unwrapped the tuple's entries.
        let doc = load(document([el("testList")
            .name("l")
            .attr("points", "(1,2] 3)")]))
        .unwrap();
        let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert_eq!(codes, ["cells-bad-math"]);
    }

    #[test]
    fn a_list_prop_gives_as_many_points_as_its_referent_has() {
        let doc = load(document([
            el("testList").name("l").attr("points", "(1,2) (3,4)"),
            el("testList").name("m").attr("points", mac("l.points")),
        ]))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(value(&doc, "m.numPoints"), 2.0);
        assert_eq!((value(&doc, "m.px2"), value(&doc, "m.py2")), (3.0, 4.0));
    }
}
