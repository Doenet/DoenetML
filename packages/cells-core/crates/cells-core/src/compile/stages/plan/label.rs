//! An object's label as text (INHERITANCE-1.9), for every type that has a
//! `label` prop, whatever its planner: what a reference to it reads where
//! it has no `<label>` child (a reference reads that child first, ADR
//! 0075, which keeps its markup).

use super::Planning;
use crate::compile::*;

impl Planning<'_> {
    /// Plan the `label` prop of element `e`, as the current core's label
    /// is found: its last `<label>` child's text; else its `label`
    /// attribute; else an extend's or a copy's referent's label; else, with
    /// `labelIsName`, its name made a label, a value a reader may change
    /// (`<textInput>$P.label</textInput>`); else empty.
    pub(super) fn plan_label(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let Elem {
            node,
            component_type,
            ..
        } = *self.rd.own_row(t, e);
        let Some(pi) = component_type.prop_index("label") else {
            return Ok(());
        };
        let d = self.rd.dast;
        // An element the author did not write (a list's item, a clone)
        // keeps what its making gave it: a clone aliases its original's.
        if node == NodeId::NONE {
            let planned = &self.tables[t.index()].plans[e.index()].props;
            if planned
                .get(pi)
                .is_some_and(|s| !matches!(s, Source::Leaf(Leaf::Const(v)) if v.is_nan()))
            {
                return Ok(());
            }
            let id = self.ar.intern_literal(d, "");
            self.tables[t.index()].plans[e.index()].props[pi] = Source::constant(id.to_value());
            return Ok(());
        }
        let child = self
            .rd
            .own_row(t, e)
            .children
            .iter()
            .rev()
            .find_map(|ch| match *ch {
                Child::Elem(k) => {
                    let n = self.rd.own_row(t, k).node;
                    (n != NodeId::NONE && d.kind(n) == NodeKind::Element && d.str(n) == "label")
                        .then_some(k)
                }
                _ => None,
            });
        let literal = |name: &str| {
            (node != NodeId::NONE)
                .then(|| d.attr(node, name))
                .flatten()
                .and_then(|a| self.rd.attr_text(a))
        };
        let source = if let Some(k) = child {
            let p = self.ar.push_ref(RefPlan {
                hops: 0,
                steps: vec![Step::Elem(k)],
                prop: None,
                entries: Vec::new(),
                display: RefDisplay::Spelled("(a label)".into()),
                node: NodeId::NONE,
            });
            Source::reference(p)
        } else if let Some(text) = literal("label") {
            let id = self.ar.intern_literal(d, &text);
            Source::constant(id.to_value())
        } else if let Some(p) = self.rd.own_row(t, e).extend
            && let Ok(named) = self.rd.plan_with_prop(&mut self.ar, t, p, "label")
        {
            // An extend's or a copy's: its referent's label, whatever it
            // writes of `labelIsName` (INHERITANCE-1.9).
            Source::reference(named)
        } else if let Some(flag) = literal("labelIsName")
            && !flag.trim().eq_ignore_ascii_case("false")
        {
            let el = self.rd.own_row(t, e);
            let name = if el.name == crate::dast::StrId::NONE {
                String::new()
            } else {
                d.strings.get(el.name).to_string()
            };
            let id = self.ar.intern_literal(d, &name_as_label(&name));
            Source::Leaf(Leaf::GivenText(Some(id)))
        } else {
            let id = self.ar.intern_literal(d, "");
            Source::constant(id.to_value())
        };
        self.tables[t.index()].plans[e.index()].props[pi] = source;
        Ok(())
    }
}

/// A name made a label, as the current core's `labelIsName` makes it:
/// words split at `_` and `-`, or at the capitals of a camel-case or
/// Pascal-case name; a name the normalizer made (`_…`) is no label.
pub(super) fn name_as_label(name: &str) -> String {
    let name = name.trim();
    if name.is_empty() || name.starts_with('_') {
        return String::new();
    }
    if name.contains(['_', '-']) {
        return name.replace(['_', '-'], " ");
    }
    let lower = name.starts_with(|c: char| c.is_ascii_lowercase());
    let upper = name.starts_with(|c: char| c.is_ascii_uppercase());
    let has_upper = name.chars().any(|c| c.is_ascii_uppercase());
    let has_lower = name.chars().any(|c| c.is_ascii_lowercase());
    let spaced = || {
        let mut out = String::new();
        for c in name.chars() {
            if c.is_ascii_uppercase() {
                out.push(' ');
            }
            out.push(c);
        }
        out
    };
    if lower && has_upper {
        spaced().to_lowercase()
    } else if upper && has_lower {
        spaced()[1..].to_string()
    } else {
        name.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::name_as_label;

    #[test]
    fn a_name_is_made_a_label_as_the_current_core_makes_it() {
        assert_eq!(name_as_label("Pt"), "Pt");
        assert_eq!(name_as_label("my_point"), "my point");
        assert_eq!(name_as_label("myPoint"), "my point");
        assert_eq!(name_as_label("MyPoint"), "My Point");
        assert_eq!(name_as_label("_p1"), "");
        assert_eq!(name_as_label("A"), "A");
    }
}
