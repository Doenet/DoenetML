//! The alias-fit check, run when linking. A prop planned as the value of a
//! reference given whole (`<textInput bindValueTo="$n"/>`, a choice input
//! bound into a `<mathInput>`) takes that value as it is held. Where the
//! reference's type is a text and the prop's is not, or the other way
//! round, the element is refused with an error naming both types, and
//! boxed in place (ADR 0076 §4, ADR 0105): a type rule, read off the
//! typing stage's types, never off how a port is held.
//!
//! A conversion between the two (a number shown as a text, a text parsed
//! as a math) is not run in an alias, so it is refused too, for now. A
//! repeat or a collect named whole, a list, is refused where one text is
//! wanted.

use super::Linking;
use crate::compile::*;
use crate::components::PropType;

/// Linking, the alias-fit check.
impl Linking<'_, '_> {
    /// Box every element, outside every box, one of whose props is the
    /// value of a whole reference whose type is held otherwise than the
    /// prop's: a text for a non-text, a non-text for a text. On the root,
    /// which cannot be boxed, the error is returned for the document's
    /// list.
    pub(super) fn box_aliases_that_do_not_fit(&mut self) -> Vec<Diagnostic> {
        let mut found = Vec::new();
        let mut misfits: Vec<(TemplateId, ElemId, Error)> = Vec::new();
        let mut converts: Vec<(TemplateId, ElemId, usize, RefId)> = Vec::new();
        for ti in 0..self.tables.len() {
            let t = TemplateId::from_index(ti);
            for (ei, el) in self.rd.outlined(t).elems.iter().enumerate() {
                let e = ElemId::from_index(ei);
                if self.tables[ti].is_box(e) {
                    continue;
                }
                match self.alias_misfit(t, e, el.component_type) {
                    Some(Misfit::Refused(error)) => misfits.push((t, e, error)),
                    Some(Misfit::TextAsNumber(pi, p)) => converts.push((t, e, pi, p)),
                    None => {}
                }
            }
        }
        // A text given whole where a number is wanted, by an element that
        // writes nothing back to it (a count, `numToSelect="$s.sectionNumber"`):
        // the number the text writes, as a `<number>` of it reads it (#4346).
        for (t, e, pi, p) in converts {
            self.tables[t.index()].plans[e.index()].props[pi] = Source::op(
                crate::program::OpSpec::Sym(crate::program::SymKind::TextAsNumber {
                    nan: false,
                    latex: false,
                }),
                vec![Arg::Ref(p, Sel::Whole)],
            );
        }
        for (t, e, error) in misfits {
            if self.tables[t.index()].is_box(e) {
                continue;
            }
            if (t, e) == (TemplateId::new(0), ElemId::from_index(0)) {
                let node = self.rd.outlined(t).elems[e.index()].node;
                found.push(Diagnostic::error(
                    (node != NodeId::NONE).then_some(node),
                    &error,
                ));
                continue;
            }
            self.boxes
                .box_in_place(&self.rd.settled().templates, self.tables, t, e, error);
        }
        found
    }

    /// The error for element `e` of template `t`, of type `ty`, at its first
    /// prop that aliases a whole reference whose type does not fit, if any.
    fn alias_misfit(&self, t: TemplateId, e: ElemId, ty: ComponentType) -> Option<Misfit> {
        let plan = &self.tables[t.index()].plans[e.index()];
        for (pi, def) in ty.prop_defs().iter().enumerate() {
            let src = plan.props.get(pi)?;
            let Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) = src else {
                continue;
            };
            let Some(want) = ty.prop_type(def.name) else {
                continue;
            };
            // A repeat or a collect named whole is a list, which one text
            // is not (ADR 0076 §5).
            if want.held_as_text() == Some(true)
                && matches!(want, PropType::Is(_))
                && self.rd.ref_names_a_list(self.ar, t, *p)
            {
                return Some(Misfit::Refused(Error::ValueDoesNotFit {
                    referent: self.ar.ref_display(self.rd.dast, *p),
                    have: match self.rd.ref_type(self.ar, t, *p) {
                        Typed::Is(have @ PropType::ListOf(_)) => have.described().into(),
                        _ => "a list".into(),
                    },
                    list: true,
                    wants_text: true,
                    prop: def.name,
                    tag: ty.tag(),
                    want: want.described().into(),
                }));
            }
            // The missing value is a value of every type (ADR 0046), and a
            // type the templates do not tell is not judged here.
            let Typed::Is(have) = self.rd.ref_type(self.ar, t, *p) else {
                continue;
            };
            let (Some(want_text), Some(have_text)) = (want.held_as_text(), have.held_as_text())
            else {
                continue;
            };
            if want_text == have_text {
                continue;
            }
            if have_text && want.wants_number() && !ty.is_input() {
                return Some(Misfit::TextAsNumber(pi, *p));
            }
            return Some(Misfit::Refused(Error::ValueDoesNotFit {
                referent: self.ar.ref_display(self.rd.dast, *p),
                have: have.described().into(),
                list: false,
                wants_text: want_text,
                prop: def.name,
                tag: ty.tag(),
                want: want.described().into(),
            }));
        }
        None
    }
}

/// What the alias-fit check finds at an element's prop.
enum Misfit {
    /// The element is refused, with this error.
    Refused(Error),
    /// Prop `.0` reads the text of reference `.1` as the number it writes.
    TextAsNumber(usize, RefId),
}
