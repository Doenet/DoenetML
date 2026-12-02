//! What outlining hands on: what it settled, which every later stage
//! reads and none changes ([`Settled`]), and the work it found for them
//! ([`Outline`]).

use crate::compile::*;

/// What outlining hands to the stages after it: the work it found for
/// them, in the order the walk made it.
#[derive(Default)]
pub(in crate::compile) struct Outline {
    /// Every element to plan.
    pub(in crate::compile) to_plan: Vec<(TemplateId, ElemId)>,
    /// Every `$ref` child to plan.
    pub(in crate::compile) macros: Vec<(TemplateId, RefChildId)>,
    /// Each `<math>`'s text, tokenized where its type was settled.
    pub(in crate::compile) math_texts: Vec<((TemplateId, ElemId), Result<MathText>)>,
    /// Every read outlining recorded: a container copy's of its referent's
    /// type, and each clone's of its original.
    pub(in crate::compile) reads: Vec<Read>,
    /// What each container copy's clones were cloned from (ADR 0056).
    pub(in crate::compile) clones: Clones,
}

/// What container copies' clones were cloned from: what planning reads to
/// plan a clone of a copy (ADR 0056) as its original, its references into
/// the copied part naming the clones.
#[derive(Default)]
pub(in crate::compile) struct Clones {
    /// Each clone, by (template, clone): the element it was cloned from
    /// and the container copy it belongs to.
    pub(in crate::compile) of: HashMap<(TemplateId, ElemId), (ElemId, ElemId)>,
    /// Each container copy's clones, by (template, copy): the element
    /// each clone was cloned from, to the clone. The copy's referent maps
    /// to the copy.
    pub(in crate::compile) maps: HashMap<(TemplateId, ElemId), HashMap<ElemId, ElemId>>,
    /// Each `$ref` child of a clone of a copy, by (template, child): the
    /// child it was cloned from and the container copy it belongs to.
    pub(in crate::compile) ref_children: HashMap<(TemplateId, RefChildId), (RefChildId, ElemId)>,
}

impl Clones {
    /// What clone `e` of template `t` was cloned from, followed to the
    /// element written in the source, and the maps of the copies on the
    /// way, the one nearest that element first. `None` for an element no
    /// copy cloned.
    pub(in crate::compile) fn origin(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(ElemId, Vec<&HashMap<ElemId, ElemId>>)> {
        let mut maps = Vec::new();
        let mut at = e;
        while let Some(&(from, root)) = self.of.get(&(t, at)) {
            maps.push(&self.maps[&(t, root)]);
            at = from;
        }
        maps.reverse();
        (at != e).then_some((at, maps))
    }

    /// [`Self::origin`] of a `$ref` child.
    pub(in crate::compile) fn ref_child_origin(
        &self,
        t: TemplateId,
        id: RefChildId,
    ) -> Option<(RefChildId, Vec<&HashMap<ElemId, ElemId>>)> {
        let mut maps = Vec::new();
        let mut at = id;
        while let Some(&(from, root)) = self.ref_children.get(&(t, at)) {
            maps.push(&self.maps[&(t, root)]);
            at = from;
        }
        maps.reverse();
        (at != id).then_some((at, maps))
    }
}

/// What outlining settles that the stages after it read and never change,
/// beside what it settles of each element in the templates.
#[derive(Default)]
pub(in crate::compile) struct Settled {
    /// Outlining's part of every template: its elements' rows, its children
    /// and its `$ref` children, by [`TemplateId`].
    pub(in crate::compile) templates: Vec<Outlined>,
    /// Every choice as outlining made it, by [`ChoiceId`].
    pub(in crate::compile) choices: Vec<ChoiceDef>,
    /// The name table.
    pub(in crate::compile) names: NameTable,
    /// The references in an answer's whens, by macro node.
    pub(in crate::compile) when_refs: HashMap<NodeId, RefId>,
    /// Each `$mi` in an answer's `<when>` that names an input, with the
    /// answer's `response` for that input, which it stands for.
    pub(in crate::compile) submitted: HashMap<NodeId, ElemId>,
    /// By (template, answer), the `response` outlining made for each input
    /// its whens read.
    pub(in crate::compile) answer_responses: HashMap<(TemplateId, ElemId), Vec<(InputKey, ElemId)>>,
    /// By (template, answer), the inputs outside it that name it with
    /// `forAnswer` (ADR 0094), in document order, each with a reference to
    /// it from the answer: its inputs, a response each.
    pub(in crate::compile) for_answer: HashMap<(TemplateId, ElemId), Vec<(InputKey, RefId)>>,
}

/// A recorded cross-element read: the reader, and the reference to what it
/// read.
pub(in crate::compile) type Read = (TemplateId, ElemId, RefId);

/// An input an answer's when reads, as `input_named` keys it: how many
/// templates up, and which element.
pub(in crate::compile) type InputKey = (u32, ElemId);
