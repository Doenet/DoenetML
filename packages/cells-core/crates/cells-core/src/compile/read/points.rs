//! Point lists: the points of an attribute such as a circle's `through`
//! or a polygon's `vertices` (bare references, tuples, and list props, one
//! point per item), and how many a list holds, known at compile time.

use super::Numbers;
use crate::compile::*;
use crate::components::types::Wanted;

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

/// The error of a repeat of points read beside other points (a polygon's
/// `through="(1,2) $r"`) where a value gives its count: not read as one
/// point (#4852). A polygon's or a polyline's vertices take one, alone or
/// beside other points: the shape is over its points (ADR 0075).
pub(crate) fn repeat_beside_points(attr: &str) -> Error {
    Error::Unsupported(format!(
        "a repeat whose count a value gives, read as points beside other points in `{attr}`: only a polygon's or a polyline's vertices take one there, and a curve's `through` as its last; write it alone in `{attr}`, or give the repeat a count the DoenetML fixes"
    ))
}

/// Whether path `steps` goes by an index into a repeat or into what a
/// collect gathers, or by a name every branch of a choice declares.
pub(in crate::compile) fn goes_by_index(steps: &[Step]) -> bool {
    use crate::components::Collection;
    steps.iter().any(|s| {
        matches!(
            s,
            Step::Iter(_) | Step::Item(Collection::Gathered, _) | Step::Iface(..)
        )
    })
}

/// The error of a list of points whose count is a cell (a cobweb's
/// `vertices`) where the points are as many as the source says: not read as
/// its first point.
pub(in crate::compile) fn live_points() -> Error {
    Error::Unsupported(
        "a list of points whose length a value gives, read as points here: name each point, as `$c.vertices[1] $c.vertices[2]`".into(),
    )
}

/// Whether elements of type `ty` are lists of the maths written in them
/// (`<list>(1,2) (3,4)</list>`), a point each where points are read.
fn is_list_of_maths(ty: ComponentType) -> bool {
    ty.list_entry() == Some(crate::components::EntryKind::Math)
        && ty.def().children.kind == crate::components::ChildrenKind::List
        && ty.list_from_children().is_some()
        && ty.def().static_count.is_none()
        && ty.def().counted_entries.is_none()
        && ty.live_len().is_none()
}

/// The error of a list of maths, or one math holding several values, read
/// as points: not read as one point, its coordinates the list's entries.
pub(in crate::compile) fn points_in_a_math() -> Error {
    Error::Unsupported(
        "a list of maths read as points here: name each of its entries, as `$l[1] $l[2]`, or a `<list type=\"point\">` of them".into(),
    )
}

/// A reference not planned yet, of element `e` of template `t`, that
/// counting points reads.
struct Unplanned {
    t: TemplateId,
    e: ElemId,
    m: NodeId,
}

/// Reading the source, point lists: an attribute's points and how many a list
/// holds. Run by parsing, for an element's record.
impl<'a> SourceReader<'a> {
    /// `doenet-i0053` at attribute `a` of the element at `node` where `p`,
    /// read there as a point, names a math written as what isn't coordinates
    /// (`<math>[3,4]</math>`, #5844): a warning, or an info where a reader
    /// can change the math (DIAGNOSTICS-2.2), said only with `changeable`.
    pub(in crate::compile) fn say_array_named(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        node: NodeId,
        a: AttrId,
        p: RefId,
        changeable: bool,
    ) {
        use crate::components::geometry::point::{not_coordinates, says_not_coordinates};
        let d = self.dast;
        let r = &ar.refs[p.index()];
        if r.prop.is_some() || !r.entries.is_empty() {
            return;
        }
        let Some((rt, e)) = self.read_target(ar, t, p) else {
            return;
        };
        let el = self.elem(rt, e);
        let input = match el.component_type.tag() {
            "math" => false,
            "mathInput" => true,
            _ => return,
        };
        let (Some(ty), true) = (
            ComponentType::from_tag(d.str(node)),
            el.node != NodeId::NONE,
        ) else {
            return;
        };
        let text = match d.attr_peek(el.node, "prefill").filter(|_| input) {
            Some(prefill) => self.attr_text(prefill),
            None => (d.children(el.node).iter())
                .map(|&n| (d.kind(n) == NodeKind::Text).then(|| d.str(n)))
                .collect(),
        };
        let Some((text, (kind, tuple))) =
            text.and_then(|t| Some((t.clone(), not_coordinates(&t)?)))
        else {
            return;
        };
        let attr = d.attr_name(a);
        let (message, args) = says_not_coordinates(ty, Some(attr), &text, kind, tuple);
        let changes = input || self.bound_by_input(el) || self.action_writes(rt, e);
        if changes && !changeable {
            return;
        }
        let mut said = if changes {
            Diagnostic::info("doenet-i0053", Some(node), message)
        } else {
            Diagnostic::warning("doenet-i0053", Some(node), message)
        };
        said.args = crate::diagnostics::texts(args.to_vec());
        said.attribute = Some(attr.to_string());
        ar.report(said);
    }

    /// The points of attribute `a` of the element at `node`: bare
    /// references, parenthesized tuples (which may contain references), and
    /// references to list props (`$l.points`), which contribute one point
    /// per item. `dims` is what a point of three coordinates becomes.
    /// With `live`, a collect whose count a build decides is given whole,
    /// one reference, for the planner to read. With `first`, a list last
    /// among them whose length a value gives gives its entries up to that
    /// many points in all.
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
        first: Option<usize>,
    ) -> Result<Vec<GivenPoint>> {
        let d = self.dast;
        let mut dropped = false;
        let mut arrays = 0;
        let (toks, src) = self.math_tokens(ar, t, scope, d.attr_children(a))?;
        let mut out = Vec::new();
        let mut i = 0;
        while i < toks.len() {
            match &toks[i] {
                Token::Cell(p) => {
                    let p = *p;
                    i += 1;
                    // The entries of a list input, or of a list holding one
                    // (#5779): as many as are read, where nothing follows.
                    if live && i == toks.len() && self.names_points_as_math(ar, t, p) {
                        out.push(GivenPoint::Ref(p));
                        continue;
                    }
                    if self.names_points_as_math(ar, t, p) && ar.refs[p.index()].prop.is_none() {
                        let n = first
                            .filter(|_| i == toks.len())
                            .ok_or_else(points_in_a_math)?;
                        let n = n.saturating_sub(out.len());
                        let entries = self.list_input_entries(ar, t, p, n);
                        out.extend(entries.into_iter().map(GivenPoint::Iteration));
                        continue;
                    }
                    // How many points it names, planning what tells.
                    let counted = self.count_points_named(ar, t, p);
                    // A list of points named whole (`through="$pts"`): a
                    // point per entry, where its source counts them
                    // (#4058); else refused, not read as its first.
                    if ar.refs[p.index()].prop.is_none()
                        && let Some((cur_t, e)) = self.read_target(ar, t, p)
                        && let ty = self.outlined(cur_t).elems[e.index()].component_type
                        && ty.plays(Role::PointValues)
                        && !(live && counted.is_none() && self.names_live_points(ar, t, p))
                    {
                        let n = counted.ok_or_else(live_points)?;
                        for k in 1..=n {
                            let mut plan = ar.refs[p.index()].clone();
                            plan.prop =
                                crate::compile::ir::RefProp::named(ty, &format!("point{k}"));
                            out.push(GivenPoint::Ref(ar.push_ref(plan)));
                        }
                        continue;
                    }
                    // So is a list of points each option or case holds.
                    if let Some((cid, ty)) = self.picks_points(ar, t, p) {
                        let mut counts = (self.choice(cid).branches.iter())
                            .map(|&b| self.count_points_of(ar, b, self.one_elem(b)?));
                        let n = (counts.next().flatten())
                            .filter(|&n| counts.all(|m| m == Some(n)))
                            .ok_or_else(live_points)?;
                        for k in 1..=n {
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
                    // The first points of a list a value sizes, where only so
                    // many are read and nothing follows it.
                    if let Some(first) = first
                        && i == toks.len()
                        && let Some(entries) =
                            self.first_live_points(ar, t, p, first.saturating_sub(out.len()))
                    {
                        out.extend(entries);
                        continue;
                    }
                    // A list prop expands to its items.
                    let items = self.array_items_of_plan(ar, t, p)?;
                    match items {
                        Some(n) => out.extend((0..n).map(|k| GivenPoint::Item(p, k))),
                        None if live && self.names_live_points(ar, t, p) => {
                            out.push(GivenPoint::Ref(p));
                        }
                        None if self.names_live_points(ar, t, p)
                            || self.names_points_by_index(ar, t, p) =>
                        {
                            return Err(live_points());
                        }
                        // A list of maths, a point from each where its
                        // source counts them.
                        None if self.names_math_list(ar, t, p) => {
                            let n = counted
                                .filter(|_| self.names_pairs(ar, t, p, 0))
                                .ok_or_else(points_in_a_math)?;
                            let whole = self.ref_target_type(ar, t, p)?;
                            for k in 1..=n {
                                let mut plan = ar.refs[p.index()].clone();
                                plan.prop =
                                    whole.map(|ty| RefProp::of(ty, PropSel::At(PropAt::List)));
                                plan.entries.push(EntryIndex {
                                    index: IndexPlan::constant(k as i64),
                                    width: 1,
                                });
                                out.push(GivenPoint::Ref(ar.push_ref(plan)));
                            }
                        }
                        // A repeat of points a value counts: refused, not
                        // read as one point (#4852).
                        None if !live
                            && toks.len() > 1
                            && (self.names_repeat_of_points(ar, t, p)
                                || self.names_repeat_of_several_points(ar, t, p)) =>
                        {
                            return Err(repeat_beside_points(d.attr_name(a)));
                        }
                        None => {
                            self.say_array_named(ar, t, node, a, p, true);
                            out.push(GivenPoint::Ref(p));
                        }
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
                // An array or a set (`[3, 4]`) isn't coordinates: a blank
                // point, with a warning at the attribute naming it and the
                // tuple to write (DIAGNOSTICS-2.3, #3327, #4868).
                Token::Open(open @ ('[' | '{'))
                    if let Some(len) = closed_by(&toks[i..], *open)
                        && let Some(text) = top_level_groups(&src.text(d), *open).nth(arrays) =>
                {
                    arrays += 1;
                    i += len;
                    ar.error_at(node, &not_coordinates_error(&text, d.attr_name(a)));
                    let blank = Source::constant(crate::program::MISSING);
                    out.push(GivenPoint::Tuple([blank.clone(), blank]));
                }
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
                            reason: crate::error::NO_POINT.into(),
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
        // A reference to a point of three gives its three, or, in the
        // plane, loses its third as one written so does (#2989).
        if dims != PointDims::Any {
            for given in &mut out {
                if let GivenPoint::Ref(p) = *given
                    && self.names_three(ar, t, p, 0)
                {
                    if dims == PointDims::Planar {
                        dropped = true;
                    } else {
                        let z = match ar.refs[p.index()].prop {
                            // An entry of a list is a pair with a `z`.
                            None => Source::reference(self.plan_with_prop(ar, t, p, "z")?),
                            Some(_) => Source::coord(p, 2),
                        };
                        *given = GivenPoint::Tuple3([Source::coord(p, 0), Source::coord(p, 1), z]);
                    }
                }
            }
        }
        // In space, a point of two beside one of three is given a third
        // coordinate of 0, with one warning at the attribute (ADR 0137,
        // #4072).
        if out.iter().any(|p| matches!(p, GivenPoint::Tuple3(_))) {
            let mut padded = false;
            for p in &mut out {
                let two = match p {
                    GivenPoint::Tuple(_) | GivenPoint::Item(..) | GivenPoint::Iteration(_) => true,
                    GivenPoint::Ref(q) => self.names_two(ar, t, *q),
                    GivenPoint::Tuple3(_) => false,
                };
                if two {
                    let [x, y] = [p.coord(0), p.coord(1)];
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
                    [("attribute", d.attr_name(a).to_string())].into(),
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
                [
                    ("reason", "attribute".to_string()),
                    ("attribute", d.attr_name(a).to_string()),
                ]
                .into(),
            );
        }
        Ok(out)
    }

    /// Whether reference `p`, planned from `t`, names whole an entry of a
    /// list of points over a value, whose count of coordinates follows it
    /// (`$pl[2]` of a list holding a list input, #2989).
    pub(in crate::compile) fn names_live_entry(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        depth: u8,
    ) -> bool {
        if depth >= 32 {
            return false;
        }
        // A point of a shape whose own points are such; a math; a point
        // whose coordinates are one reference to any of these.
        if self.names_live_math(ar, t, p) || self.live_vertex(ar, t, p, depth + 1).is_some() {
            return true;
        }
        if let Some((rt, e)) = self.whole_coords(ar, t, p)
            && (self.follows_dims(ar, rt, e, depth + 1)
                || self.is_item_of_a_value(ar, rt, e, depth + 1))
        {
            return true;
        }
        let plan = &ar.refs[p.index()];
        let ([Step::Elem(list), Step::Iter(_)] | [Step::Elem(list), Step::Iter(_), Step::Elem(_)]) =
            plan.steps[..]
        else {
            return false;
        };
        if plan.prop.is_some_and(|rp| !rp.is_own_parts())
            || !plan.entries.is_empty()
            || plan.then.is_some()
        {
            return false;
        }
        let ty = self
            .elem(self.template_up(t, plan.hops), list)
            .component_type;
        crate::components::values::over_value::point_entry(ty).is_some()
            && self
                .entry_of_three(ar, t, p, 0, &mut HashMap::default())
                .is_none()
    }

    /// Whether `e` of template `t` is a repeat's item, and what its `for`
    /// names holds points of other than two coordinates, or of as many as
    /// a value's: the item has those of its iteration's.
    pub(in crate::compile) fn is_item_of_a_value(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        depth: u8,
    ) -> bool {
        let el = self.elem(t, e);
        let Some((rt, re)) = self.outlined(t).parent else {
            return false;
        };
        if el.node != NodeId::NONE || e.index() != 0 {
            return false;
        }
        let of = self.elem(rt, re);
        if !matches!(of.body, Body::Repeat { .. }) {
            return false;
        }
        let d = self.dast;
        let Some(a) = d.attr_peek(of.attr_node(d, "for"), "for") else {
            return false;
        };
        self.lone_macros(d.attr_children(a)).iter().any(|&m| {
            let Ok(q) = self.plan_ref_naming(ar, rt, of.name_scope, m) else {
                return false;
            };
            self.is_in_space(ar, rt, q)
                || self.names_three(ar, rt, q, 0)
                || self.names_live_entry(ar, rt, q, depth)
                || self.read_target(ar, rt, q).is_some_and(|(lt, le)| {
                    ar.refs[q.index()].prop.is_none()
                        && crate::components::values::over_value::point_entry(
                            self.elem(lt, le).component_type,
                        )
                        .is_some()
                })
        })
    }

    /// Whether the coordinates of point or vector `e` of template `t` are
    /// one reference to what has as many as a value
    /// ([`names_live_entry`](Self::names_live_entry)), or it is an
    /// extension of such a one that writes none of its own.
    fn follows_dims(&self, ar: &mut Arenas, t: TemplateId, e: ElemId, depth: u8) -> bool {
        let (d, el) = (self.dast, self.elem(t, e));
        if el.node == NodeId::NONE || d.attr_peek(el.node, "z").is_some() {
            return false;
        }
        let one = |nodes: &[NodeId]| {
            let mut said = nodes.iter().copied().filter(|&n| {
                !self.is_not_content(n)
                    && (d.kind(n) != NodeKind::Text || !d.str(n).trim().is_empty())
            });
            (said.next(), said.next().is_some())
        };
        let given = ["coords", "displacement", "head", "tail", "xs"]
            .iter()
            .find_map(|a| d.attr_peek(el.node, a));
        match one(given.map_or_else(|| d.children(el.node), |a| d.attr_children(a))) {
            (Some(m), false) if d.kind(m) == NodeKind::Macro => self
                .plan_ref_naming(ar, t, el.name_scope, m)
                .is_ok_and(|q| self.names_live_entry(ar, t, q, depth)),
            (Some(_), _) => false,
            (None, _) => el
                .extend
                .is_some_and(|q| self.names_live_entry(ar, t, q, depth)),
        }
    }

    /// Whether what reference `p` gives coordinates of may have none, and a
    /// point made of it is then the blank (VALUES-1.3): a value or a list's
    /// entry (a choice's, a spreadsheet's place), and not one point or
    /// vector, a math written with coordinates, nor a shape's point, whose blank coordinates show.
    pub(in crate::compile) fn may_have_no_coords(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        if let Some(rp) = plan.prop {
            // A shape's point, reached through an index a value decides
            // (`$r[$tn].l.points[1]`), names nothing while the index names
            // no iteration or item: the blank, as the shape itself is
            // (LISTS-1.2, #4592).
            let dynamic = plan.steps.iter().any(|s| match s {
                Step::Iter(i) | Step::Item(_, i) => i.constant_value().is_none(),
                _ => false,
            });
            return dynamic || !rp.of.gives_its_own_points();
        }
        if !plan.entries.is_empty() {
            return true;
        }
        // An entry of a list of points, where one written there may.
        if let [Step::Elem(list), Step::Item(Collection::ListPoints, _)] = plan.steps[..] {
            return self.lists_a_missing_point(ar, self.template_up(t, plan.hops), list);
        }
        let Some((rt, re)) = self.static_target(ar, t, p) else {
            return true;
        };
        !matches!(
            self.elem(rt, re).component_type.text_kind(),
            Some(crate::components::TextKind::Coords(..))
        ) && self.held_entries(ar, rt, re).is_none()
    }

    /// Whether an entry of list of points `e` of template `t` may have no
    /// coordinates: one a reference written in it gives may
    /// ([`Self::may_have_no_coords`]), or it takes its entries, or an
    /// element in it its value, from elsewhere.
    fn lists_a_missing_point(&self, ar: &mut Arenas, t: TemplateId, e: ElemId) -> bool {
        let (d, el) = (self.dast, self.elem(t, e));
        if el.node == NodeId::NONE
            || el.extend.is_some()
            || d.attr_peek(el.node, "extend").is_some()
        {
            return true;
        }
        let content = |n: &NodeId| {
            !self.is_not_content(*n)
                && (d.kind(*n) != NodeKind::Text || !d.str(*n).trim().is_empty())
        };
        d.children(el.node)
            .iter()
            .filter(|n| content(n))
            .any(|&n| match d.kind(n) {
                NodeKind::Text => false,
                NodeKind::Macro => self
                    .plan_ref_naming(ar, t, el.name_scope, n)
                    .is_ok_and(|q| match ar.refs[q.index()].steps[..] {
                        // No list in a list, which may be itself.
                        [.., Step::Item(..)] => true,
                        _ => self.may_have_no_coords(ar, t, q),
                    }),
                _ => {
                    let mut inside = d.children(n).iter().filter(|n| content(n)).peekable();
                    d.attr_peek(n, "extend").is_some()
                        || d.attr_peek(n, "copy").is_some()
                        || inside.peek().is_some() && inside.all(|&n| d.kind(n) != NodeKind::Text)
                }
            })
    }

    /// Whether reference `p`, planned from `t`, names one math whose value
    /// may be a point of any number of coordinates: a math input's, a
    /// math's that isn't written as one tuple of two (#2989).
    pub(in crate::compile) fn names_live_math(&self, ar: &Arenas, t: TemplateId, p: RefId) -> bool {
        let d = self.dast;
        // A math's `vector` is its tuple in one cell (#3444).
        let plan = &ar.refs[p.index()];
        if plan.entries.is_empty()
            && plan.then.is_none()
            && (plan.prop.as_ref()).is_some_and(|rp| rp.name() == "vector")
        {
            return true;
        }
        if self.ref_value_kind(ar, t, p) != Some(ValueKind::Math) || self.names_math_list(ar, t, p)
        {
            return false;
        }
        let Some((mt, me)) = self.read_target(ar, t, p) else {
            return true;
        };
        let node = self.elem(mt, me).node;
        if node == NodeId::NONE {
            return true;
        }
        // One number is one coordinate, and has no entries to read.
        if d.str(node) == "math" && self.content_one_number(mt, me, node, Numbers::Lowered, 8) {
            return false;
        }
        // A list input's value is its items.
        let listed = self.is_list_input(ar, mt, me);
        // Its tuple's written entries, a reference or a tag inside one of
        // them no more than part of it, unless a list is among them.
        let text: String = (d.children(node).iter().copied())
            .filter(|&n| !self.is_not_content(n))
            .map(|n| match d.kind(n) {
                NodeKind::Text => d.str(n),
                _ => "\u{ff3f}",
            })
            .collect();
        // Two fixed coordinates, or more than a point has.
        let fixed = crate::compile::tuple_dims(&text).is_some_and(|n| n != 3)
            && !self.holds_a_listed_tuple(mt, me)
            && !self.settled.rewritten_maths.contains(&(mt, me));
        !listed && !fixed
    }

    /// Whether reference `p`, planned from `t`, names whole a `<math>`
    /// written as a tuple whose text names nothing: one expression, which
    /// takes a tuple of any size (#3480).
    pub(in crate::compile) fn names_held_tuple(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.then.is_some() {
            return false;
        }
        let (d, target) = (self.dast, self.read_target(ar, t, p));
        target.is_some_and(|(mt, me)| {
            let node = self.elem(mt, me).node;
            node != NodeId::NONE
                && d.str(node) == "math"
                && d.children(node)
                    .iter()
                    .all(|&n| d.kind(n) == NodeKind::Text)
                && self.held_entries(ar, mt, me).is_some()
        })
    }

    /// Whether reference `p`, planned from `t`, names whole a point or a
    /// vector whose coordinates are one reference to a math of as many as
    /// it has as the document runs (`coords="$mi"`).
    pub(in crate::compile) fn names_live_dims(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        depth: u8,
    ) -> bool {
        let Some((t, e)) = self.whole_coords(ar, t, p).filter(|_| depth < 32) else {
            return false;
        };
        let (el, d) = (self.elem(t, e), self.dast);
        if el.node == NodeId::NONE {
            return false;
        }
        let nodes = match d.attr_peek(el.node, "coords") {
            Some(a) => d.attr_children(a),
            None => d.children(el.node),
        };
        let said: Vec<NodeId> = (nodes.iter().copied())
            .filter(|&n| !self.is_not_content(n))
            .filter(|&n| d.kind(n) != NodeKind::Text || !d.str(n).trim().is_empty())
            .collect();
        match said[..] {
            [] => (el.extend).is_some_and(|q| self.names_live_dims(ar, t, q, depth + 1)),
            [m] if d.kind(m) == NodeKind::Macro => (self.plan_ref_naming(ar, t, el.name_scope, m))
                .is_ok_and(|q| {
                    self.names_live_math(ar, t, q)
                        || self.names_held_tuple(ar, t, q)
                        || self.names_live_dims(ar, t, q, depth + 1)
                }),
            _ => false,
        }
    }

    /// Whether reference `p`, planned from `t`, names whole a point or a
    /// vector the DoenetML gives three coordinates (#2989): by its `z`, by
    /// what it writes as its coordinates, or by a point of three that gives
    /// them. One whose count follows a value is not.
    pub(in crate::compile) fn names_three(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        depth: u8,
    ) -> bool {
        self.names_three_within(ar, t, p, depth, &mut HashMap::default())
    }

    /// [`Self::names_three`], `known` holding what was found of each point
    /// or vector on the way: one may name another in several attributes,
    /// each asked again would double the work at every step, without end
    /// where they name each other (false until found, a cycle giving none).
    fn names_three_within(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        depth: u8,
        known: &mut HashMap<(TemplateId, ElemId), bool>,
    ) -> bool {
        const DEEPEST: u8 = 32;
        if let Some(three) = self.entry_of_three(ar, t, p, depth, known) {
            return three;
        }
        let Some((t, e)) = self.whole_coords(ar, t, p).filter(|_| depth < DEEPEST) else {
            return false;
        };
        if let Some(&three) = known.get(&(t, e)) {
            return three;
        }
        known.insert((t, e), false);
        let three = self.elem_has_three(ar, t, e, depth, known);
        known.insert((t, e), three);
        three
    }

    /// Whether point or vector `e` of template `t` is given three
    /// coordinates, as [`Self::names_three`] asks.
    fn elem_has_three(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        depth: u8,
        known: &mut HashMap<(TemplateId, ElemId), bool>,
    ) -> bool {
        let el = self.elem(t, e);
        let (d, node) = (self.dast, el.node);
        let mut written = false;
        if node != NodeId::NONE {
            if d.attr_peek(node, "z").is_some() {
                return true;
            }
            let attrs = ["coords", "displacement", "head", "tail"];
            let given = attrs.iter().filter_map(|a| d.attr_peek(node, a));
            for nodes in given
                .map(|a| d.attr_children(a))
                .chain(std::iter::once(d.children(node)))
            {
                let nodes: Vec<NodeId> = nodes
                    .iter()
                    .copied()
                    .filter(|&n| !self.is_not_content(n))
                    .collect();
                let mut said = nodes
                    .iter()
                    .filter(|&&n| d.kind(n) != NodeKind::Text || !d.str(n).trim().is_empty());
                let (first, more) = (said.next(), said.next().is_some());
                let Some(&first) = first else {
                    continue;
                };
                written = true;
                let three = if d.kind(first) == NodeKind::Macro && !more {
                    self.plan_ref_naming(ar, t, el.name_scope, first)
                        .is_ok_and(|q| self.names_three_within(ar, t, q, depth + 1, known))
                } else {
                    self.math_text(&nodes).is_ok_and(|mt| {
                        expr::tuple_entries(mt.tokens()).is_some_and(|e| e.len() == 3)
                    })
                };
                if three {
                    return true;
                }
            }
        }
        // It writes none of its own: its referent's.
        !written
            && el
                .extend
                .is_some_and(|q| self.names_three_within(ar, t, q, depth + 1, known))
    }

    /// Whether reference `p`, planned from `t`, names whole an entry of a
    /// list of points written as its own pieces (`$pl[2]`), and that piece,
    /// or every one where the index isn't a literal, has three coordinates.
    /// None for any other reference. A list read already on the way, one
    /// that names an entry of itself, gives none: `known` holds it
    /// meanwhile.
    fn entry_of_three(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        depth: u8,
        known: &mut HashMap<(TemplateId, ElemId), bool>,
    ) -> Option<bool> {
        let plan = &ar.refs[p.index()];
        let ([Step::Elem(list), Step::Iter(k)]
        | [Step::Elem(list), Step::Iter(k), Step::Elem(_)]
        | [Step::Elem(list), Step::Item(Collection::ListPoints, k)]) = &plan.steps[..]
        else {
            return None;
        };
        let (list, k) = (*list, k.constant_value());
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.then.is_some() {
            return None;
        }
        let t = self.template_up(t, plan.hops);
        let el = self.elem(t, list);
        let ty = el.component_type;
        if el.node == NodeId::NONE
            || !(ty.lists_points() || crate::components::values::over_value::is_over_value(ty))
        {
            return None;
        }
        if known.contains_key(&(t, list)) {
            return Some(false);
        }
        known.insert((t, list), false);
        let pieces = self.pieces_of_three(ar, t, el, depth, known);
        known.remove(&(t, list));
        // One with components written in it: what is written there.
        let Some(pieces) = pieces else {
            let k = usize::try_from(k?).ok().filter(|&k| k > 0)?;
            return Some(self.dims_written_at(ar, t, list, k)? == 3);
        };
        Some(match k {
            Some(k) => usize::try_from(k - 1).is_ok_and(|k| pieces.get(k) == Some(&true)),
            None => !pieces.is_empty() && pieces.iter().all(|&three| three),
        })
    }

    /// Whether each piece the list of points `el` of template `t` writes
    /// has three coordinates; None where its pieces can't be counted.
    fn pieces_of_three(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        el: &Elem,
        depth: u8,
        known: &mut HashMap<(TemplateId, ElemId), bool>,
    ) -> Option<Vec<bool>> {
        const DEEPEST: u8 = 32;
        let (d, mut pieces, mut at) = (self.dast, Vec::new(), 0);
        let nodes = d.children(el.node);
        let mt = self.math_text(nodes).ok()?;
        let toks = mt.tokens();
        let mut macros = nodes.iter().filter(|&&n| d.kind(n) == NodeKind::Macro);
        while at < toks.len() {
            let start = at;
            let mut depth_in = 0;
            loop {
                match toks.get(at)? {
                    Token::LParen => depth_in += 1,
                    Token::RParen => depth_in -= 1,
                    _ => {}
                }
                at += 1;
                if depth_in == 0 {
                    break;
                }
            }
            let piece = &toks[start..at];
            let cells = piece.iter().filter(|x| matches!(x, Token::Cell(_)));
            let names: Vec<NodeId> = cells.filter_map(|_| macros.next().copied()).collect();
            pieces.push(match (piece, &names[..]) {
                ([Token::Cell(_)], &[m]) => {
                    let q = self.plan_ref_naming(ar, t, el.name_scope, m).ok()?;
                    if depth >= DEEPEST {
                        return None;
                    }
                    match self.entry_of_three(ar, t, q, depth + 1, known) {
                        Some(three) => three,
                        // One naming a list is as many pieces as it has.
                        None => {
                            self.whole_coords(ar, t, q)?;
                            self.names_three_within(ar, t, q, depth + 1, known)
                        }
                    }
                }
                ([Token::LParen, ..], _) => {
                    expr::tuple_entries(piece).is_some_and(|e| e.len() == 3)
                }
                ([Token::Comma], _) => continue,
                _ => return None,
            });
        }
        Some(pieces)
    }

    /// Whether reference `p`, planned from `t`, names whole a point the
    /// DoenetML writes with two coordinates.
    fn names_two(&self, ar: &Arenas, t: TemplateId, p: RefId) -> bool {
        self.whole_coords(ar, t, p)
            .is_some_and(|(t, e)| self.written_dims(t, e) == Some(2))
    }

    /// The point or the vector reference `p` names whole, its coordinates
    /// what the reference reads.
    fn whole_coords(&self, ar: &Arenas, t: TemplateId, p: RefId) -> Option<(TemplateId, ElemId)> {
        let plan = &ar.refs[p.index()];
        let whole = plan.then.is_none()
            && plan.prop.is_none_or(|rp| {
                matches!(rp.sel, PropSel::Parts { list: false, .. })
                    && rp.sel.parts().len() == crate::limits::MAX_POINT_DIMS
            });
        let whole = whole && plan.entries.is_empty();
        let (t, e) = self.target_in_iterations(ar, t, p).filter(|_| whole)?;
        let ty = self.elem(t, e).component_type;
        matches!(
            ty.text_kind(),
            Some(crate::components::TextKind::Coords(..))
        )
        .then_some((t, e))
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
        let Some((ct, ce)) = self.read_target(ar, t, p) else {
            return CollectPoints::Not;
        };
        let Body::Collect { component_type, .. } = self.outlined(ct).elems[ce.index()].body else {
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
        let at = self.read_target(ar, t, p)?;
        self.settled.gathered.get(&at).copied()
    }

    /// The lists collect `e` of template `t` gathers, where its source says
    /// ([`Settled::gathered_lists`]).
    pub(in crate::compile) fn gathered_lists(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<&[(TemplateId, ElemId)]> {
        self.settled.gathered_lists.get(&(t, e)).map(Vec::as_slice)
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
        self.gathered_members(ar, t, e).map(|found| found.len())
    }

    /// The components collect `e` of template `t` gathers, in order, as
    /// [`Self::gathered_count`] counts them: each where it is written, that
    /// of a `$ref` what it names.
    pub(in crate::compile) fn gathered_members(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<Vec<(TemplateId, ElemId)>> {
        let d = self.dast;
        let (mut t, mut e) = (t, e);
        // A copy gathers what the one it is made from does, unless it says
        // where from, or how many, itself.
        for _ in 0..16 {
            let Some(&p) = self.settled.collect_copies.get(&(t, e)) else {
                break;
            };
            let el = &self.outlined(t).elems[e.index()];
            let own = |name| el.node != NodeId::NONE && d.attr_peek(el.node, name).is_some();
            let Some(Settle::CollectsByAttr(_, attr)) = el.component_type.def().settle else {
                return None;
            };
            if own(attr) || own("maxNumber") {
                break;
            }
            (t, e) = self.read_target(ar, t, p)?;
        }
        let el = &self.outlined(t).elems[e.index()];
        let Body::Collect {
            component_type,
            numbers,
        } = el.body
        else {
            return None;
        };
        let Some(Settle::CollectsByAttr(_, attr)) = el.component_type.def().settle else {
            return None;
        };
        // One made again in a copied container reads its source's (#3868).
        let node = match el.node {
            NodeId::NONE => el.source(),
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
        let mut found = self.speculatively(ar, |ar| {
            let from = self.plan_ref_naming(ar, t, el.name_scope, m).ok()?;
            if ar.refs[from.index()].prop.is_some() {
                return None;
            }
            let (ft, fe) = self.read_target(ar, t, from)?;
            let mut found = Vec::new();
            self.found_under(ar, ft, fe, (component_type, numbers), &mut found)?;
            // A list of values written as words (`<list type="number">7 2
            // 9</list>`) makes its entries of that type, none of them an
            // element here: what it gathers the load can't name (#5884).
            if found.is_empty() && self.words_of_type(ft, fe, component_type) {
                return None;
            }
            Some(found)
        })?;
        found.truncate(max);
        Some(found).filter(|found| found.len() <= crate::limits::MAX_VEC_IN)
    }

    /// Whether element `e` of template `t` is a list whose entries are of
    /// `component_type`, with words written among its content.
    fn words_of_type(&self, t: TemplateId, e: ElemId, component_type: ComponentType) -> bool {
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        el.node != NodeId::NONE
            && d.kind(el.node) == NodeKind::Element
            && d.str(el.node) == "list"
            && match d.attr_peek(el.node, "type").and_then(|a| self.attr_text(a)) {
                // Numbers are maths (VALUES-1.8).
                Some(ty) => component_type
                    .list_types_gathered()
                    .any(|tag| ty.trim().eq_ignore_ascii_case(tag)),
                None => component_type.tag() == "math",
            }
            && d.children(el.node)
                .iter()
                .any(|&k| d.kind(k) == NodeKind::Text && !d.str(k).trim().is_empty())
    }

    /// The capped type of the lists collect `e` of template `t` gathers,
    /// where every one written under its `from`, in a repeat or a choice
    /// there too, has a live length; None where one hasn't, or where what a
    /// reference there names is not known.
    pub(in crate::compile) fn gathers_live_lists(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> Option<ComponentType> {
        let el = &self.outlined(t).elems[e.index()];
        let Body::Collect { component_type, .. } = el.body else {
            return None;
        };
        let capped = crate::components::values::list::capped_of(component_type)?;
        let of = |ty| (ty == component_type || ty == capped).then_some(ty == capped);
        self.gathers_all(ar, t, e, &of).then_some(capped)
    }

    /// Whether collect `e` of template `t`, one of numbers, surely gathers
    /// components that are numbers whatever their values, no math that is
    /// one only while its value is (VALUES-1.8).
    pub(in crate::compile) fn gathers_only_numbers(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
    ) -> bool {
        self.gathers_all(ar, t, e, &ComponentType::gathered_surely_a_number)
    }

    /// Whether what collect `e` of template `t` gathers, under each `from`'s
    /// repeats and choices too, is all what `of` says true of, and something
    /// is ([`Self::all_under`]).
    fn gathers_all(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        of: &dyn Fn(ComponentType) -> Option<bool>,
    ) -> bool {
        self.gathers_all_from(ar, t, e, of).unwrap_or(false)
    }

    fn gathers_all_from(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        of: &dyn Fn(ComponentType) -> Option<bool>,
    ) -> Option<bool> {
        let el = &self.outlined(t).elems[e.index()];
        let Some(Settle::CollectsByAttr(_, attr)) = el.component_type.def().settle else {
            return None;
        };
        let node = match el.node {
            NodeId::NONE => el.source(),
            node => node,
        };
        if node == NodeId::NONE {
            return None;
        }
        let m = self.single_macro(self.dast.attr_peek(node, attr)?)?;
        self.speculatively(ar, |ar| {
            let from = self.plan_ref_naming(ar, t, el.name_scope, m).ok()?;
            if ar.refs[from.index()].prop.is_some() {
                return None;
            }
            let (ft, fe) = self.read_target(ar, t, from)?;
            let mut any = false;
            let all = self.all_under(ar, ft, fe, of, &mut any);
            Some(all && any)
        })
    }

    /// Whether each component under element `e` of template `t` whose type
    /// `of` tells of is one it says true of; `any` set where there is one.
    /// A reference there that names what may hold one is not followed: false.
    fn all_under(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        of: &dyn Fn(ComponentType) -> Option<bool>,
        any: &mut bool,
    ) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        let held: Vec<TemplateId> = match el.body {
            Body::Plain => Vec::new(),
            Body::Repeat { template } => vec![template],
            Body::Choice(cid) => self.choice(cid).branches.clone(),
            _ => return false,
        };
        // What an extend takes from its source may not be here yet.
        if el.extend.is_some() && matches!(el.body, Body::Plain) {
            return false;
        }
        let mut children: Vec<(TemplateId, ElemId, &Child)> =
            el.children.iter().map(|ch| (t, e, ch)).collect();
        for b in held {
            children.extend(
                self.outlined(b)
                    .children
                    .iter()
                    .map(|ch| (b, ROOT_SCOPE, ch)),
            );
        }
        children.into_iter().all(|(t, scope, ch)| match *ch {
            Child::Elem(x) => {
                let row = &self.outlined(t).elems[x.index()];
                // What a repeat makes for itself is never gathered.
                if row.is_value() {
                    return true;
                }
                let ty = row.component_type;
                if let Some(is) = of(ty) {
                    *any = true;
                    return is;
                }
                !ty.collected_through() || ty.lists_entries() || self.all_under(ar, t, x, of, any)
            }
            Child::Macro(id) => {
                let m = self.outlined(t).ref_children[id.index()].node;
                if m == NodeId::NONE {
                    return false;
                }
                let Ok(p) = self.plan_ref_naming(ar, t, scope, m) else {
                    return false;
                };
                // A property or an entry of what it names shows as a
                // component of its own type.
                let plan = &ar.refs[p.index()];
                if plan.prop.is_some() || !plan.entries.is_empty() {
                    return false;
                }
                let Some((rt, re)) = self.read_target(ar, t, p) else {
                    return false;
                };
                let named = &self.outlined(rt).elems[re.index()];
                let ty = named.component_type;
                if let Some(is) = of(ty) {
                    *any = true;
                    return is;
                }
                matches!(named.body, Body::Plain) && named.children.is_empty()
            }
            Child::Text(_) => true,
        })
    }

    /// `f`, with the references it plans dropped after.
    pub(super) fn speculatively<T>(&self, ar: &mut Arenas, f: impl FnOnce(&mut Arenas) -> T) -> T {
        let n = ar.refs.len();
        let out = f(ar);
        ar.truncate_refs(n);
        out
    }

    /// Adds to `found` the components of type `wanted.0` (of numbers alone,
    /// with `wanted.1`) under element `e` of
    /// template `t`, not entering one, as a collect gathers them; None where
    /// what a build makes decides it.
    fn found_under(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        wanted: (ComponentType, bool),
        found: &mut Vec<(TemplateId, ElemId)>,
    ) -> Option<()> {
        let (ty, numbers) = wanted;
        let is_one = |row: ComponentType| row.surely_gathered_by(Wanted { ty, numbers });
        let el = &self.outlined(t).elems[e.index()];
        if !matches!(el.body, Body::Plain) || el.component_type.holds_list_points() {
            return None;
        }
        for ch in &el.children {
            match *ch {
                Child::Elem(x) => {
                    let row = &self.outlined(t).elems[x.index()];
                    if row.is_value() {
                        continue;
                    }
                    if is_one(row.component_type) {
                        found.push((t, x));
                    } else if ty != crate::components::Role::ListPoint.ty()
                        && !ty.container()
                        && (row.component_type.lists_entries()
                            || crate::components::types::is_a(row.component_type, ty))
                    {
                        // A list's entries (#3849), and a value built on
                        // the collect's, are items it doesn't gather yet.
                        return None;
                    } else if row.component_type.collected_through() {
                        self.found_under(ar, t, x, wanted, found)?;
                    }
                }
                // A copy of what it names: one of the type is one.
                Child::Macro(id) => {
                    let m = self.outlined(t).ref_children[id.index()].node;
                    // One made in place of what is written there.
                    if m == NodeId::NONE {
                        return None;
                    }
                    let p = self.plan_ref_naming(ar, t, e, m).ok()?;
                    // A property or an entry of what it names (`$n.value`,
                    // `$l[2]`) shows as a component of its own type.
                    let plan = &ar.refs[p.index()];
                    if plan.prop.is_some()
                        || !plan.entries.is_empty()
                        || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
                    {
                        return None;
                    }
                    let (rt, re) = self.read_target(ar, t, p)?;
                    let named = &self.outlined(rt).elems[re.index()];
                    // An input stands for its value, which the build
                    // gathers when it is of the type (REFERENCES-1.3,
                    // #5038): no element here to count.
                    let value_of_type = named.component_type.is_input()
                        && named.component_type.typing().and_then(|t| t.stands_in).is_some_and(
                            |s| matches!(s, crate::components::types::StandsIn::IsItsValue { ty: v, .. } if v == ty || crate::components::types::is_a(v, ty)),
                        );
                    if value_of_type {
                        return None;
                    }
                    if is_one(named.component_type) {
                        found.push((rt, re));
                    } else if !matches!(named.body, Body::Plain)
                        || !named.children.is_empty()
                        || named.component_type.lists_entries()
                        || crate::components::types::is_a(named.component_type, ty)
                    {
                        return None;
                    }
                }
                Child::Text(_) => {}
            }
        }
        Some(())
    }

    /// The points reference `p`, planned from `t`, gives among a point
    /// list's when it names a repeat whole: none when its iterations hold
    /// nothing but what the repeat makes for itself (its value and index),
    /// whatever its count; each iteration's when they hold points alone
    /// and a `<repeatForSequence>`'s literal parameters count them. None
    /// for any other reference.
    pub(in crate::compile) fn repeat_iteration_points(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<Vec<GivenPoint>> {
        let mut plan = ar.refs[p.index()].clone();
        if !plan.entries.is_empty() {
            return None;
        }
        let (rt, re) = self.read_target(ar, t, p)?;
        let el = &self.outlined(rt).elems[re.index()];
        if !self.names_whole(&plan, el) {
            return None;
        }
        plan.prop = None;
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
            // Points it makes (`$rp.vertices` of a `<regularPolygon>`), as
            // many as its count, which a point beside them can't follow.
            let points = el.component_type.def().item.map(|i| i.ty)
                == Some(crate::components::Role::ListPoint.ty());
            return (!points).then(Vec::new);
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

    /// The path to the `left`th container, counting from 1, that collect `e` of
    /// template `t` gathers, from the template it starts in: one written
    /// under its source, in an iteration of a repeat of a written count, or
    /// in a container a `$ref` there copies (#5547). None where a build
    /// decides it, `left` then none, or where it gathers fewer. An error
    /// where the clones of a container on the way aren't made yet.
    pub(in crate::compile) fn gathered_container(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        e: ElemId,
        left: &mut usize,
    ) -> Result<Option<(TemplateId, Vec<Step>)>> {
        let k = std::mem::take(left);
        let el = &self.outlined(t).elems[e.index()];
        let Body::Collect { component_type, .. } = el.body else {
            return Ok(None);
        };
        if !component_type.container()
            || component_type.copyable()
            || el.node == NodeId::NONE
            || self.dast.attr_peek(el.node, "maxNumber").is_some()
        {
            return Ok(None);
        }
        let Some(Settle::CollectsByAttr(_, attr)) = el.component_type.def().settle else {
            return Ok(None);
        };
        let Some(m) = (self.dast.attr_peek(el.node, attr)).and_then(|a| self.single_macro(a))
        else {
            return Ok(None);
        };
        self.speculatively(ar, |ar| {
            let from = self.plan_ref_naming(ar, t, el.name_scope, m)?;
            if ar.refs[from.index()].prop.is_some() {
                return Ok(None);
            }
            let Some((ft, fe)) = self.read_target(ar, t, from) else {
                return Ok(None);
            };
            *left = k;
            self.container_under(ar, (ft, &[]), ft, fe, component_type, left)
        })
    }

    /// The container of type `ty` that `left` counts down to, in order, under
    /// element `e` of template `t`, whose path from template `at.0` is
    /// `at.1`; None where there are fewer, `left` then how many are left, or
    /// where a build decides it, `left` then none.
    fn container_under(
        &self,
        ar: &mut Arenas,
        at: (TemplateId, &[Step]),
        t: TemplateId,
        e: ElemId,
        ty: ComponentType,
        left: &mut usize,
    ) -> Result<Option<(TemplateId, Vec<Step>)>> {
        let el = self.outlined_elem(t, e)?;
        // Undecided before the build.
        let undecided = |left: &mut usize| {
            *left = 0;
            Ok(None)
        };
        let (children, ct, n) = match el.body {
            Body::Plain => (&el.children, t, None),
            Body::Repeat { template } => {
                let Some(n) = self.written_iterations(t, e) else {
                    return undecided(left);
                };
                (&self.outlined(template).children, template, Some(n))
            }
            _ => return undecided(left),
        };
        for k in 1..=n.unwrap_or(1) {
            let mut path = at.1.to_vec();
            if n.is_some() {
                path.extend([Step::Elem(e), Step::Iter(IndexPlan::constant(k))]);
            }
            for ch in children {
                let (at, xt, x) = match *ch {
                    Child::Text(_) => continue,
                    Child::Elem(x) => ((at.0, &path[..]), ct, x),
                    Child::Macro(id) => {
                        let m = self.outlined(ct).ref_children[id.index()].node;
                        // In an iteration, what it names may be there too.
                        if m == NodeId::NONE || !path.is_empty() {
                            return undecided(left);
                        }
                        let p = self.plan_ref_naming(ar, ct, e, m)?;
                        let plan = &ar.refs[p.index()];
                        if plan.prop.is_some()
                            || !plan.entries.is_empty()
                            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
                        {
                            return undecided(left);
                        }
                        let Some((rt, re)) = self.read_target(ar, ct, p) else {
                            return undecided(left);
                        };
                        ((rt, &[][..]), rt, re)
                    }
                };
                let row = &self.outlined(xt).elems[x.index()];
                if row.is_value() {
                    continue;
                }
                if row.component_type == ty {
                    *left -= 1;
                    if *left == 0 {
                        let mut steps = at.1.to_vec();
                        steps.push(Step::Elem(x));
                        return Ok(Some((at.0, steps)));
                    }
                } else if !matches!(row.body, Body::Plain) || row.component_type.collected_through()
                {
                    let found = self.container_under(ar, at, xt, x, ty, left)?;
                    if *left == 0 {
                        return Ok(found);
                    }
                }
            }
        }
        Ok(None)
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

    /// The elements of type `item` each iteration of repeat-like element
    /// `e` of template `t` holds, in order, where it holds nothing else
    /// (#4852: two points of a step curve), as [`Self::point_per_iteration`]
    /// gives the one. None where it holds none.
    pub(in crate::compile) fn points_per_iteration(
        &self,
        t: TemplateId,
        e: ElemId,
        item: ComponentType,
    ) -> Option<Vec<ElemId>> {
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
        let mut points = Vec::new();
        for ch in &body.children {
            match *ch {
                Child::Elem(x) if body.elems[x.index()].component_type == item => points.push(x),
                Child::Text(s) if self.dast.strings.get(s).trim().is_empty() => {}
                _ => return None,
            }
        }
        (!points.is_empty()).then_some(points)
    }

    /// Whether `plan` names repeat `el` whole. In math, a repeat of several
    /// an iteration is read as the property a bare reference has: the
    /// reference names no property, its path ending at the repeat's own name.
    fn names_whole(&self, plan: &RefPlan, el: &Elem) -> bool {
        plan.prop.is_none()
            || plan.node != NodeId::NONE
                && el.name != StrId::NONE
                && self.dast.macro_path(plan.node).last() == Some(&el.name)
    }

    /// Whether what reference `p` of template `t` names is a repeat's
    /// points, several an iteration, as a shape's vertices or a point list
    /// (#4852): one whose count a value gives. One the DoenetML counts is
    /// that many vertices, read as they are.
    pub(in crate::compile) fn names_repeat_of_several_points(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        plan.entries.is_empty()
            && plan.then.is_none()
            && plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            && self.read_target(ar, t, p).is_some_and(|(rt, x)| {
                let point = crate::components::Role::ListPoint.ty();
                self.names_whole(plan, &self.outlined(rt).elems[x.index()])
                    && self
                        .points_per_iteration(rt, x, point)
                        .is_some_and(|points| points.len() > 1)
            })
            && self.repeat_iteration_points(ar, t, p).is_none()
    }

    /// The one component each iteration of repeat-like element `e` of
    /// template `t` holds, its element in the repeat's body: None when
    /// an iteration holds text or more than one. A bare reference to the
    /// iteration's own value (`<repeat …>$v</repeat>`) is that value.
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
                Child::Elem(x) if body.elems[x.index()].node == NodeId::NONE => {}
                ref c if self.uncounted(template, c) => {}
                Child::Elem(x) if found.is_none() => found = Some(x),
                Child::Macro(id) if found.is_none() => {
                    let m = body.ref_children[id.index()].node;
                    let ([name], None) = (
                        self.dast.macro_path(m),
                        self.dast
                            .macro_parts(m)
                            .find(|&p| self.dast.part_indices(p).next().is_some()),
                    ) else {
                        return None;
                    };
                    match self.lookup_in_doc(template, ROOT_SCOPE, *name, 0, m) {
                        Ok(Some((0, x))) if body.elems[x.index()].is_iteration_value() => {
                            found = Some(x);
                        }
                        _ => return None,
                    }
                }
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
        match self.read_target(ar, t, p) {
            Some((rt, x)) => self.points_in_prop(ar, rt, x, prop),
            None => Ok(None),
        }
    }

    /// How many items list prop `prop` of element `e` of template `cur_t`
    /// has ([`Self::array_items_of_plan`]).
    pub(in crate::compile) fn points_in_prop(
        &self,
        ar: &Arenas,
        cur_t: TemplateId,
        e: ElemId,
        prop: &RefProp,
    ) -> Result<Option<usize>> {
        let el = &self.outlined(cur_t).elems[e.index()];
        let sel = prop.sel_on(el.component_type);
        // A shape holds the points its attribute gives, one by one or by a
        // list of them, up to its type's most: a circle's `through`, up to
        // three; its own number of them, a triangle's three.
        if sel == Some(PropSel::At(PropAt::List))
            && el.component_type.given_from().is_some()
            && el.component_type.live_len().is_none()
        {
            return match self.points_held(ar, cur_t, e, 0) {
                Ok(Some(n)) => Ok(Some(n)),
                Ok(None) | Err(_) => Err(live_points()),
            };
        }
        // One that shows as many as a count says, written as a number
        // (`numPoints="3"`): that many.
        if sel == Some(PropSel::At(PropAt::List)) {
            return Ok(self.written_live_len(cur_t, e));
        }
        if sel != Some(PropSel::TableList) {
            return Ok(None);
        }
        Ok(el.component_type.table_points().map(|items| items.len()))
    }

    /// How many points element `e` of template `t` holds, a shape's or a
    /// list of points', as many as the source counts: those written in it,
    /// each reference to a list of them its own, and an extend's its
    /// referent's. None where the source doesn't count them (a repeat's
    /// among them). Every reference it reads is planned, else
    /// the one that is not is the error.
    fn points_held(
        &self,
        ar: &Arenas,
        t: TemplateId,
        e: ElemId,
        depth: usize,
    ) -> std::result::Result<Option<usize>, Unplanned> {
        // A list that reads itself.
        if depth > 32 {
            return Ok(None);
        }
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        let ty = el.component_type;
        if let Some(n) = ty.fixed_points() {
            return Ok(Some(n));
        }
        if ty.live_len().is_some() {
            return Ok(self.written_live_len(t, e));
        }
        // What the element it extends holds, where that is one.
        let referent = || match el.extend {
            None => Ok(Some(0)),
            Some(q) => match self.read_target(ar, t, q) {
                Some((rt, x)) if ar.refs[q.index()].prop.is_none() => {
                    self.points_held(ar, rt, x, depth + 1)
                }
                // A shape's points, all of them.
                Some((rt, x)) if ar.refs[q.index()].entries.is_empty() => {
                    let prop = ar.refs[q.index()].prop.as_ref();
                    Ok(prop.and_then(|prop| self.points_in_prop(ar, rt, x, prop).ok().flatten()))
                }
                _ => Ok(None),
            },
        };
        let held = |m: NodeId| match d.kind(m) {
            // The first planned of it: later ones are of its entries.
            NodeKind::Macro => match ar.refs.iter().position(|r| r.node == m) {
                Some(p) => self.points_named(ar, t, RefId::from_index(p), depth + 1),
                None => Err(Unplanned { t, e, m }),
            },
            _ => {
                let row = el.children.iter().find_map(|c| match *c {
                    Child::Elem(x) if self.outlined(t).elems[x.index()].node == m => Some(x),
                    _ => None,
                });
                match row {
                    Some(x) => self.points_of(ar, t, x, depth + 1),
                    None => Ok(None),
                }
            }
        };
        if let Some((attribute, max)) = ty.given_from() {
            let given = (el.node != NodeId::NONE)
                .then(|| d.attr(el.node, attribute.name()))
                .flatten();
            let n = match given {
                Some(a) => self.points_among(d.attr_children(a), held)?,
                None => referent()?,
            };
            return Ok(n.map(|n| max.map_or(n, |max| n.min(max))));
        }
        if !(ty.plays(Role::PointValues) || is_list_of_maths(ty)) || el.node == NodeId::NONE {
            return Ok(None);
        }
        let max = match d.attr(el.node, "maxNumber") {
            None => usize::MAX,
            Some(a) => match self.attr_text(a).and_then(|s| s.trim().parse().ok()) {
                Some(max) => max,
                None => return Ok(None),
            },
        };
        let own = self.points_among(d.children(el.node), held)?;
        Ok(own
            .zip(referent()?)
            .map(|(own, before)| (own + before).min(max)))
    }

    /// How many points element `x` of template `t` is among a list's: a
    /// list of them its own, any other value one.
    fn points_of(
        &self,
        ar: &Arenas,
        t: TemplateId,
        x: ElemId,
        depth: usize,
    ) -> std::result::Result<Option<usize>, Unplanned> {
        let el = &self.outlined(t).elems[x.index()];
        let ty = el.component_type;
        if ty.lists_points() && ty.default_sel() == Some(PropSel::At(PropAt::List)) {
            return self.points_held(ar, t, x, depth);
        }
        // A list of maths among points: a point from each.
        if is_list_of_maths(ty) {
            return self.points_held(ar, t, x, depth);
        }
        // A collect's, where its source counts them.
        if let Body::Collect { .. } = el.body {
            return Ok(self.settled.gathered.get(&(t, x)).copied());
        }
        // A repeat's or a choice's are not counted here, nor a group's.
        let one = matches!(el.body, Body::Plain) && ty.structure_kind().is_none();
        Ok(one.then_some(1))
    }

    /// How many points reference `p`, planned from template `t`, names: a
    /// list of them its own, any other value one.
    fn points_named(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
        depth: usize,
    ) -> std::result::Result<Option<usize>, Unplanned> {
        let plan = &ar.refs[p.index()];
        if !plan.entries.is_empty() || plan.then.is_some() {
            return Ok(Some(1));
        }
        let Some((rt, x)) = self.read_target(ar, t, p) else {
            // One item (`$pts[2]`, `$r[1].P`), or a choice's.
            let choice = plan.steps.iter().any(|s| matches!(s, Step::Iface(..)));
            return Ok((!choice).then_some(1));
        };
        let ty = self.outlined(rt).elems[x.index()].component_type;
        match plan.prop {
            None => self.points_of(ar, rt, x, depth),
            Some(rp) if ty.lists_points() && rp == RefProp::of(ty, PropSel::At(PropAt::List)) => {
                self.points_held(ar, rt, x, depth)
            }
            Some(rp) if rp.of == ty && rp.sel == PropSel::TableList => {
                Ok(ty.table_points().map(|points| points.len()))
            }
            Some(_) => Ok(Some(1)),
        }
    }

    /// Plans each reference that counting the points `p` names reads
    /// ([`Self::points_named`]), and how many they are.
    fn count_points_named(&self, ar: &mut Arenas, t: TemplateId, p: RefId) -> Option<usize> {
        for _ in 0..10_000 {
            match self.points_named(ar, t, p, 0) {
                Ok(n) => return n,
                Err(Unplanned { t, e, m }) => {
                    self.plan_ref(ar, t, e, m).ok()?;
                }
            }
        }
        None
    }

    /// How many points element `x` of template `t` holds, as
    /// [`Self::count_points_named`] counts those named.
    fn count_points_of(&self, ar: &mut Arenas, t: TemplateId, x: ElemId) -> Option<usize> {
        for _ in 0..10_000 {
            match self.points_of(ar, t, x, 0) {
                Ok(n) => return n,
                Err(Unplanned { t, e, m }) => {
                    self.plan_ref(ar, t, e, m).ok()?;
                }
            }
        }
        None
    }

    /// The select of one, or the conditional with an else, whose pick or case
    /// reference `p` of template `t` names whole, each of whose options or cases holds one
    /// list of points, and the type of those. None for anything else.
    fn picks_points(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<(crate::compile::ir::ChoiceId, ComponentType)> {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let cid = match plan.steps.last()? {
            Step::Iface(cid, path) if path.is_empty() => *cid,
            _ => self.choice_picked(ar, t, p)?,
        };
        let def = self.choice(cid);
        let mut types = (def.branches.iter())
            .map(|&b| Some(self.outlined(b).elems[self.one_elem(b)?.index()].component_type));
        let ty = types.next()??;
        (def.always_one() && ty.plays(Role::PointValues) && types.all(|of| of == Some(ty)))
            .then_some((cid, ty))
    }

    /// The live length of list of points `e` of template `t`, where the
    /// attribute of its name writes it as a whole number (a cobweb's
    /// `numPoints="3"`).
    fn written_live_len(&self, t: TemplateId, e: ElemId) -> Option<usize> {
        let el = &self.outlined(t).elems[e.index()];
        let ty = el.component_type;
        let live = ty.live_len().filter(|_| ty.lists_points())?;
        let a = self.dast.attr_peek(el.node, ty.prop_defs()[live].name)?;
        self.attr_text(a)?.trim().parse().ok()
    }

    /// Whether reference `p` of template `t` names whole a list whose
    /// entries are maths: a list, a list input, a function's `maxima`.
    pub(in crate::compile) fn names_math_list(&self, ar: &Arenas, t: TemplateId, p: RefId) -> bool {
        let plan = &ar.refs[p.index()];
        if !plan.entries.is_empty() || plan.then.is_some() {
            return false;
        }
        let of_points = |ty: ComponentType| {
            matches!(
                ty.text_kind(),
                Some(crate::components::TextKind::Coords(..))
            )
        };
        if let Some(rp) = plan.prop {
            // A function's `maxima` is one math, a list of points.
            return rp.is_points_as_math()
                || matches!(
                    self.ref_type(ar, t, p),
                    Typed::Is(crate::components::PropType::ListOf(ty)) if !of_points(ty)
                );
        }
        let Some((rt, x)) = self.read_target(ar, t, p) else {
            return false;
        };
        let el = self.elem(rt, x);
        let ty = el.component_type;
        if ty.lists_points()
            || matches!(ty.type_decl(), crate::components::TypeDecl::ListOf(ty) if of_points(ty))
        {
            return false;
        }
        self.names_a_list(ar, t, p) || self.is_list_input(ar, rt, x)
    }

    /// Whether reference `p` of template `t` names whole the vertices of a
    /// shape that is, or may be, over a repeat's points (`$pl.vertices`).
    pub(in crate::compile) fn names_a_shapes_vertices(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        plan.entries.is_empty()
            && plan.prop.is_some_and(|rp| rp.name() == "vertices")
            && self.read_target(ar, t, p).is_some_and(|(st, se)| {
                let ty = self.outlined(st).elems[se.index()].component_type;
                ty.is_graphical()
                    && (ty.over_iterations().is_some()
                        || ty.def().machinery == Some(Machinery::OverIterations))
            })
    }

    /// Whether reference `p` of template `t` names whole one math that is a
    /// list of points: a function's `maxima`, a list input, or a list of
    /// points over a value.
    pub(in crate::compile) fn names_points_as_math(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        self.names_math_list(ar, t, p)
            && match ar.refs[p.index()].prop {
                Some(rp) => rp.is_points_as_math() && self.read_target(ar, t, p).is_some(),
                None => self.read_target(ar, t, p).is_some_and(|(rt, x)| {
                    self.is_list_input(ar, rt, x)
                        || self.list_of_a_list_input(ar, rt, x)
                        || self.list_of_pairs_written_whole(rt, x)
                        || self.elem(rt, x).component_type.is_over_a_value_of_points()
                }),
            }
    }

    /// Whether element `x` of template `t` is a list of maths an action or an
    /// input writes as a whole (ACTIONS-1.4), so that its count follows, and
    /// each of the maths it writes as text is a pair: a point for each.
    fn list_of_pairs_written_whole(&self, t: TemplateId, x: ElemId) -> bool {
        let d = self.dast;
        let el = self.elem(t, x);
        if !crate::components::values::over_value::is_over_value_of_values(el.component_type)
            || el.node == NodeId::NONE
        {
            return false;
        }
        const HELD: &str = "\u{ff3f}";
        let text: String = (d.children(el.node).iter())
            .map(|&n| match d.kind(n) {
                NodeKind::Text => d.str(n),
                _ if self.is_not_content(n) => "",
                _ => HELD,
            })
            .collect();
        let pieces = crate::components::values::list::split_pieces(&text);
        let held = |p: &str| p.trim() == HELD;
        pieces.iter().any(|p| !held(p))
            && (pieces.iter()).all(|p| held(p) || crate::compile::tuple_dims(p) == Some(2))
    }

    /// The first `n` entries of the list input, or of the list holding one,
    /// reference `p` names whole ([`Self::names_points_as_math`]): past its
    /// end each a blank.
    pub(in crate::compile) fn list_input_entries(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        n: usize,
    ) -> Vec<RefId> {
        let of = (self.ref_target_type(ar, t, p).ok().flatten()).filter(|ty| ty.is_input());
        (1..=n)
            .map(|k| {
                let index = IndexPlan::constant(k as i64);
                let mut plan = ar.refs[p.index()].clone();
                if let Some(ty) = of {
                    plan.prop = RefProp::named(ty, "value");
                    let width = EntryIndex::ITEM;
                    plan.entries.push(EntryIndex { index, width });
                } else {
                    plan.steps.push(Step::Iter(index));
                }
                ar.push_ref(plan)
            })
            .collect()
    }

    /// Whether element `x` of template `t` is a list of values (no points)
    /// over a value whose content is one reference, by a bare name, to a list
    /// input (`<list type="math">$i</list>`): that input's list of points
    /// (#5779).
    pub(in crate::compile) fn list_of_a_list_input(
        &self,
        ar: &Arenas,
        t: TemplateId,
        x: ElemId,
    ) -> bool {
        let d = self.dast;
        let el = self.elem(t, x);
        if !crate::components::values::over_value::is_over_value_of_values(el.component_type)
            || el.node == NodeId::NONE
        {
            return false;
        }
        let mut kids = (d.children(el.node).iter().copied())
            .filter(|&n| d.kind(n) != NodeKind::Text || !d.str(n).trim().is_empty());
        let (Some(m), None) = (kids.next(), kids.next()) else {
            return false;
        };
        if d.kind(m) != NodeKind::Macro || d.macro_has_index(m) {
            return false;
        }
        let &[name] = d.macro_path(m) else {
            return false;
        };
        self.lookup(t, x, name)
            .ok()
            .flatten()
            .is_some_and(|(hops, r)| self.is_list_input(ar, self.template_up(t, hops), r))
    }

    /// Whether reference `p` of template `t` names whole a list of maths
    /// each written as a pair, so a point of two coordinates: a piece of
    /// it, or what one names. One of three would lose its third.
    pub(in crate::compile) fn names_pairs(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        depth: u8,
    ) -> bool {
        if depth >= 32 || ar.refs[p.index()].prop.is_some() {
            return false;
        }
        self.read_target(ar, t, p)
            .is_some_and(|(rt, x)| self.holds_pairs(ar, rt, x, depth))
    }

    /// [`names_pairs`](Self::names_pairs) of list `x` of template `rt`; an
    /// empty one holds none that is not. A list in it is its entries.
    fn holds_pairs(&self, ar: &mut Arenas, rt: TemplateId, x: ElemId, depth: u8) -> bool {
        if depth >= 32 {
            return false;
        }
        let (d, el) = (self.dast, self.elem(rt, x));
        if !is_list_of_maths(el.component_type) || el.node == NodeId::NONE {
            return false;
        }
        if let Some(q) = el.extend
            && (!d.children(el.node).is_empty() || !self.names_pairs(ar, rt, q, depth + 1))
        {
            return false;
        }
        const HELD: &str = "\u{ff3f}";
        let mut text = String::new();
        let mut held = Vec::new();
        for &n in d.children(el.node) {
            match d.kind(n) {
                NodeKind::Text => text.push_str(d.str(n)),
                _ if self.is_not_content(n) => {}
                _ => {
                    text.push_str(HELD);
                    held.push(n);
                }
            }
        }
        let mut held = held.into_iter();
        crate::components::values::list::split_pieces(&text)
            .iter()
            .all(|piece| {
                let alone = piece.trim() == HELD;
                let first = held.by_ref().take(piece.matches(HELD).count()).last();
                if !alone {
                    return crate::compile::tuple_dims(piece) == Some(2);
                }
                if let Some(n) = first
                    && d.kind(n) == NodeKind::Element
                {
                    let elems = &self.outlined(rt).elems;
                    return (elems.iter().position(|x| x.node == n)).is_some_and(|k| {
                        self.holds_pairs(ar, rt, ElemId::from_index(k), depth + 1)
                    });
                }
                first
                    .and_then(|m| self.plan_ref_naming(ar, rt, el.name_scope, m).ok())
                    .is_some_and(|q| {
                        self.names_pairs(ar, rt, q, depth + 1)
                            || (!self.names_math_list(ar, rt, q)
                                && !self.names_three(ar, rt, q, 0)
                                && !self.names_live_entry(ar, rt, q, 0))
                    })
            })
    }

    /// The first `n` points of the list reference `p` names whole, where a
    /// value gives how many there are (an `<intersection>`, a function's
    /// `maxima`): past its end each a blank. A repeat of points so too. None
    /// for anything else.
    fn first_live_points(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
        n: usize,
    ) -> Option<Vec<GivenPoint>> {
        // A repeat of a point each time, its count a value's: each
        // iteration's point, a shape's own while there are fewer
        // (LISTS-2.2, #5777), in the plane.
        if self.names_repeat_of_points(ar, t, p) {
            let (rt, re) = self.read_target(ar, t, p)?;
            let x = self.point_per_iteration(rt, re, Role::ListPoint.ty())?;
            let mut points = Vec::with_capacity(n);
            for k in 1..=n as i64 {
                let mut plan = ar.refs[p.index()].clone();
                plan.steps.push(Step::Iter(IndexPlan::constant(k)));
                plan.steps.push(Step::Elem(x));
                let q = ar.push_ref(plan);
                if self.names_three(ar, t, q, 0) {
                    return None;
                }
                points.push(GivenPoint::Iteration(q));
            }
            return Some(points);
        }
        let (prop, width) = if self.names_live_points(ar, t, p) {
            let ty = self.ref_target_type(ar, t, p).ok()??;
            (RefProp::of(ty, PropSel::At(PropAt::List)), 2)
        } else {
            let rp = ar.refs[p.index()].prop?;
            let points = ar.refs[p.index()].entries.is_empty()
                && ar.refs[p.index()].then.is_none()
                && rp.is_points_as_math();
            if !points {
                return None;
            }
            (rp, EntryIndex::IN_HANDLE)
        };
        let entries = (1..=n).map(|k| {
            let mut plan = ar.refs[p.index()].clone();
            plan.prop = Some(prop);
            plan.entries.push(EntryIndex {
                index: IndexPlan::constant(k as i64),
                width,
            });
            GivenPoint::Ref(ar.push_ref(plan))
        });
        Some(entries.collect())
    }

    /// Whether reference `p` of template `t` names a list of points whole
    /// by an index into a repeat or a collect, or by a name every branch of
    /// a choice declares: a `<list>` of them (`$r[$i]`), or a
    /// shape's (`$r[$i].P.vertices`).
    pub(in crate::compile) fn names_points_by_index(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        plan.entries.is_empty()
            && plan.then.is_none()
            && goes_by_index(&plan.steps)
            && match plan.prop {
                None => matches!(self.ref_target_type(ar, t, p),
                    Ok(Some(ty)) if ty.lists_points()),
                Some(rp) => rp.of.lists_points() && rp.sel == PropSel::At(PropAt::List),
            }
    }

    /// Whether reference `p` of template `t` names whole a list by an index
    /// into a repeat or a collect, or a shape's points so.
    pub(in crate::compile) fn names_list_by_index(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() {
            return self.names_points_by_index(ar, t, p);
        }
        plan.entries.is_empty()
            && plan.then.is_none()
            && goes_by_index(&plan.steps)
            && matches!(self.ref_target_type(ar, t, p),
                Ok(Some(ty)) if crate::components::values::list::is_list(ty)
                    || crate::components::values::list::is_typed_list(ty))
    }

    /// Whether reference `p` of template `t` names whole, by a path of
    /// names alone, a list of points whose count is a cell: a cobweb's
    /// `vertices`, an `<intersection>`'s points; or a list of points by an
    /// index (`$r[$i]`) or by a name in cases (`$cc.x`), once it has a live
    /// length.
    pub(in crate::compile) fn names_live_points(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        self.live_points_within(ar, t, p, 0)
    }

    /// Whether reference `p` of template `t` names whole, by a path of
    /// names alone, a repeat each iteration of which is one point.
    pub(in crate::compile) fn names_repeat_of_points(
        &self,
        ar: &Arenas,
        t: TemplateId,
        p: RefId,
    ) -> bool {
        let plan = &ar.refs[p.index()];
        plan.prop.is_none()
            && plan.entries.is_empty()
            && plan.then.is_none()
            && plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            && self.read_target(ar, t, p).is_some_and(|(rt, x)| {
                let point = crate::components::Role::ListPoint.ty();
                self.point_per_iteration(rt, x, point).is_some()
            })
    }

    /// The one reference attribute `a` writes beside other points (not
    /// within a tuple) that names whole a repeat each iteration of which
    /// is one point, or several, and whose count a value gives (#4852): a shape whose
    /// vertices these are is over that repeat's points, the others before
    /// and after them (ADR 0075, amended). None where it is the
    /// attribute's only reference, or there are two.
    pub(in crate::compile) fn repeat_among_points(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        a: AttrId,
    ) -> Option<NodeId> {
        let d = self.dast;
        if self.single_macro(a).is_some() {
            return None;
        }
        let (mut found, mut depth) = (None, 0i32);
        for &n in d.attr_children(a) {
            match d.kind(n) {
                NodeKind::Text => {
                    for ch in d.str(n).chars() {
                        match ch {
                            '(' | '[' | '{' => depth += 1,
                            ')' | ']' | '}' => depth -= 1,
                            _ => {}
                        }
                    }
                }
                NodeKind::Macro if depth == 0 => {
                    let Ok(p) = self.plan_ref_naming(ar, t, scope, n) else {
                        continue;
                    };
                    if self.names_repeat_of_points(ar, t, p)
                        && self.repeat_iteration_points(ar, t, p).is_none()
                        || self.names_repeat_of_several_points(ar, t, p)
                    {
                        if found.is_some() {
                            return None;
                        }
                        found = Some(n);
                    }
                }
                _ => {}
            }
        }
        found
    }

    /// Whether sort or shuffle `e` of template `t`, of points alone, orders
    /// a list of them of a live length.
    fn orders_live_points(&self, ar: &Arenas, t: TemplateId, e: ElemId, depth: usize) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        let live = |x: ElemId| {
            let ty = self.outlined(t).elems[x.index()].component_type;
            ty.lists_points() && ty.live_len().is_some()
        };
        (el.children.iter()).any(|c| matches!(*c, Child::Elem(x) if live(x)))
            || el.node != NodeId::NONE
                && (self.dast.children(el.node).iter()).any(|&m| {
                    self.dast.kind(m) == NodeKind::Macro
                        && (ar.refs.iter().position(|r| r.node == m)).is_some_and(|p| {
                            self.live_points_within(ar, t, RefId::from_index(p), depth + 1)
                        })
                })
    }

    /// [`Self::names_live_points`], `depth` orders in.
    fn live_points_within(&self, ar: &Arenas, t: TemplateId, p: RefId, depth: usize) -> bool {
        let plan = &ar.refs[p.index()];
        if !plan.entries.is_empty() {
            return false;
        }
        if !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return plan.prop.is_none()
                && plan.then.is_none()
                && (goes_by_index(&plan.steps)
                    || matches!(plan.steps.last(), Some(Step::Iface(..))))
                && matches!(self.ref_target_type(ar, t, p),
                    Ok(Some(ty)) if ty.lists_points() && ty.live_len().is_some());
        }
        let Some((rt, x)) = self.read_target(ar, t, p) else {
            return false;
        };
        let ty = self.outlined(rt).elems[x.index()].component_type;
        let whole = match plan.prop {
            // A curve named whole is not the points it goes through.
            None => ty.given_from().is_none(),
            Some(rp) => rp.of == ty && rp.sel == PropSel::At(PropAt::List),
        };
        if self.settled.point_orders.contains(&(rt, x)) {
            return whole
                && plan.then.is_none()
                && depth < 32
                && self.orders_live_points(ar, rt, x, depth);
        }
        whole
            && plan.then.is_none()
            && ty.lists_points()
            && ty.live_len().is_some()
            && self.written_live_len(rt, x).is_none()
    }

    /// Points in a point-list attribute, counted from its text alone: its
    /// parentheses, its references, and the pieces between them that are
    /// no point, a number or a symbol (#4070).
    pub(in crate::compile) fn count_points_in_attr(&self, el: NodeId, name: &str) -> Result<usize> {
        let d = self.dast;
        let Some(a) = (el != NodeId::NONE).then(|| d.attr(el, name)).flatten() else {
            return Ok(0);
        };
        Ok(self
            .points_among(d.attr_children(a), |_| Ok(Some(1)))
            .ok()
            .flatten()
            .unwrap_or(0))
    }

    /// The points `nodes` write: their text's tuples, and the pieces
    /// between them that are no point, a number or a symbol (#4070); and
    /// what `held` says each reference and element outside a tuple holds.
    /// None where `held` can't say.
    fn points_among(
        &self,
        nodes: &[NodeId],
        mut held: impl FnMut(NodeId) -> std::result::Result<Option<usize>, Unplanned>,
    ) -> std::result::Result<Option<usize>, Unplanned> {
        let d = self.dast;
        let mut n = 0;
        let mut depth = 0i32;
        for &node in nodes {
            match d.kind(node) {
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
                _ if depth != 0 => {}
                _ => match held(node)? {
                    Some(k) => n += k,
                    None => return Ok(None),
                },
            }
        }
        Ok(Some(n))
    }
}

/// Point lists against `<testList>`.
/// The error at attribute `attr` that reads `text`, an array or a set
/// (`[3, 4]`), as a point: what it is, and the tuple to write (#3327).
pub(in crate::compile) fn not_coordinates_error(text: &str, attr: &str) -> Error {
    let reason = match crate::components::geometry::point::not_coordinates(text) {
        Some((kind, Some(tuple))) => format!(
            "{} {kind} isn't coordinates; for coordinates, write a tuple in parentheses, such as {tuple}",
            if kind == "array" { "an" } else { "a" }
        ),
        Some((kind, None)) => format!(
            "{} {kind} isn't coordinates; for coordinates, write a tuple in parentheses",
            if kind == "array" { "an" } else { "a" }
        ),
        None => "it isn't coordinates; for coordinates, write a tuple in parentheses".into(),
    };
    Error::BadMath {
        text: text.to_string(),
        reason,
    }
    .at_attr(attr)
}

/// The length of the run of `toks` that bracket `open` (`[`, `{`) opens
/// and its own closing bracket closes (`]`, `}`), at the depth it opens:
/// an array or a set. None where something else closes it (an interval).
fn closed_by(toks: &[Token], open: char) -> Option<usize> {
    let close = if open == '[' { ']' } else { '}' };
    let mut depth = 0i32;
    for (k, tok) in toks.iter().enumerate() {
        match tok {
            Token::Open(_) | Token::LParen => depth += 1,
            Token::Close(_) | Token::RParen => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return matches!(tok, Token::Close(c) if *c == close).then_some(k + 1);
        }
    }
    None
}

/// The groups of `text` that bracket `open` opens at the top level and its
/// own bracket closes, as written: its arrays or sets, as [`closed_by`]
/// finds them.
fn top_level_groups(text: &str, open: char) -> impl Iterator<Item = String> + '_ {
    let mut depth = 0i32;
    let mut start = None;
    let mut out = Vec::new();
    for (k, c) in text.char_indices() {
        match c {
            '(' | '[' | '{' | '⟨' => {
                if depth == 0 && c == open {
                    start = Some(k);
                }
                depth += 1;
            }
            ')' | ']' | '}' | '⟩' => {
                depth -= 1;
                let own = c == if open == '[' { ']' } else { '}' };
                if depth == 0
                    && let Some(s) = start.take()
                    && own
                {
                    out.push(text[s..k + c.len_utf8()].to_string());
                }
            }
            _ => {}
        }
    }
    out.into_iter()
}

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
