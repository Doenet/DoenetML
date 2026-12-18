//! A text given whole to a number or a math. A prop planned as the value of
//! a reference given whole (`<point x="$ti"/>`, `<repeatForSequence
//! to="$s.sectionNumber">`) takes it as it is held. Where the reference is
//! a text and the prop a number, it reads the number the text writes
//! (`SymKind::TextAsNumber`); a math, the expression the text writes
//! (`SymKind::TextAsMath`): as a `<number>` or a `<math>` reads a text in
//! its content (REFERENCES-2.2, ADR 0064 §3). Planned for every element
//! after its planner, so each type's planner needs nothing of its own.
//!
//! A bound prop (`bindValueTo`) is a two-way binding, which a conversion
//! does not give: it is left for the alias-fit check, which refuses it. A
//! prop an action writes, and a code, are left as they are.

use super::Planning;
use crate::compile::*;
use crate::components::PropType;
use crate::program::{OpSpec, SymKind};

impl Planning<'_> {
    /// Rewrite each table prop of element `e` of template `t` that aliases
    /// a reference given whole to a text, where the prop is a number or a
    /// math and not bound, as the conversion of that text, read through a
    /// hidden port pushed after the element's ports.
    pub(super) fn plan_text_conversions(&mut self, t: TemplateId, e: ElemId) {
        use crate::compile::api::ValueKind as K;
        let ty = self.rd.own_row(t, e).planned_as;
        let mut convert = Vec::new();
        {
            let props = &self.tables[t.index()].plans[e.index()].props;
            for (pi, def) in ty.prop_defs().iter().enumerate() {
                // A binding, or a prop an action writes (an
                // `<updateValue>`'s target), writes back through the alias.
                if def.bind.is_some() || def.written_by_action {
                    continue;
                }
                let Some(&Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole)))) = props.get(pi)
                else {
                    continue;
                };
                // A type an author names: not a code, which may be held
                // as anything, nor one the element decides.
                let Some(want @ PropType::Is(_)) = ty.prop_type(def.name) else {
                    continue;
                };
                let op = match want.value_kind() {
                    Some(K::Number) => SymKind::TextAsNumber,
                    Some(K::Math) => SymKind::TextAsMath,
                    _ => continue,
                };
                if self.rd.ref_value_kind(&self.ar, t, p) == Some(K::Text) {
                    convert.push((pi, op));
                }
            }
        }
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        for (pi, op) in convert {
            let held = Port::table(props.len());
            let alias = std::mem::replace(
                &mut props[pi],
                Source::computed(OpSpec::Sym(op), vec![held]),
            );
            props.push(alias);
        }
    }
}
