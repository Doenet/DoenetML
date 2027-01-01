//! A coordinate read of a math holding its entries (ADR 0064 §1, the math
//! entries plan, step 2): a point's coordinates from `$m` (`coords="$m"`,
//! `<point>$m</point>`, a vertex), the initial value of a
//! `<functionIterates>`. Each planner reads a reference's coordinates as
//! it reads a point's (`Sel::Coord`); this pass, once every element is
//! planned, makes a bare reference to a math holding its entries read
//! those entries, so the type pass, the build and the template graph read
//! them as they read any prop of several cells.

use crate::compile::*;

use super::Planning;

impl Planning<'_> {
    /// Every reference a plan reads at coordinates (`Sel::Coord`) that
    /// names a math holding its entries, with no prop or index of its own:
    /// its `entries` where it holds as many as it is read at (a pair as a
    /// point's coordinates, three as an iterate's), else the missing value
    /// with `doenet-i0053`, which says it is not a pair (REFERENCES-2.2, ADR 0064
    /// §3).
    pub(super) fn coords_of_entries(&mut self) {
        // Each reference, with the template it is planned from and how
        // many coordinates are read of it.
        let mut read: Vec<(TemplateId, RefId, usize)> = Vec::new();
        for (ti, tables) in self.tables.iter().enumerate() {
            let t = TemplateId::from_index(ti);
            for plan in &tables.plans {
                for src in &plan.props {
                    for (p, j) in coordinates(src) {
                        match read.iter_mut().find(|(rt, rp, _)| *rt == t && *rp == p) {
                            Some((_, _, n)) => *n = (*n).max(j + 1),
                            None => read.push((t, p, j + 1)),
                        }
                    }
                }
            }
        }
        for (t, p, wanted) in read {
            let plan = &self.ar.refs[p.index()];
            if plan.prop.is_some() || !plan.entries.is_empty() {
                continue;
            }
            let Some((rt, e)) = self.rd.static_target(&self.ar, t, p) else {
                continue;
            };
            let Some(held) = self.rd.held_entries(&self.ar, rt, e) else {
                continue;
            };
            // A point reads a fourth coordinate of what may hold four: of
            // a triple, the blank (#4315).
            let fourth_of_three = held == 3 && wanted == crate::limits::MAX_POINT_DIMS;
            if held == wanted || fourth_of_three {
                let Ok(el) = self.rd.outlined_elem(rt, e) else {
                    continue;
                };
                let ty = el.component_type;
                let sel = ty
                    .resolve_prop("entries")
                    .expect("a math holding its entries has `entries`");
                self.ar.ref_mut(p).prop = Some(RefProp::of(ty, sel));
                continue;
            }
            // One that something may make a tuple of another number of entries
            // is read at each of its coordinates as the document runs
            // (#3444).
            if self.rd.may_change_its_entries(rt, e) {
                continue;
            }
            let node = plan.node;
            let shown = display_of(self.rd.dast, plan);
            let message = if wanted == 2 {
                format!(
                    "`${shown}` holds {held} entries, not a pair: it gives no point's coordinates"
                )
            } else {
                format!("`${shown}` holds {held} entries where {wanted} are read")
            };
            self.ar.warn(node, "doenet-i0053", &message);
            self.ar.ref_mut(p).steps = vec![Step::Nothing];
            self.ar.ref_mut(p).hops = 0;
        }
    }
}

/// The references `src` reads at a coordinate, each with the coordinate.
fn coordinates(src: &Source) -> Vec<(RefId, usize)> {
    let coord = |a: &Arg| match a {
        Arg::Ref(p, Sel::Coord(j)) => Some((*p, usize::from(*j))),
        _ => None,
    };
    match src {
        Source::Flow(Flow::Alias(a)) => coord(a).into_iter().collect(),
        Source::Flow(Flow::Op(_, args)) => args.iter().filter_map(coord).collect(),
        // An iterate's first value, or the iterates after it.
        Source::Specialize(_, first, rest) => {
            let mut out = coordinates(first);
            out.extend(coordinates(rest));
            out
        }
        _ => Vec::new(),
    }
}
