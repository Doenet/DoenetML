//! What outlining makes in each branch of a choice for what is read through
//! it ([`MadeInBranches`]): one table for every question of a choice.

use crate::compile::*;

/// What an element was made for in each branch of a choice. They carry one
/// name, which no author can write, so a reference reads them as an
/// interface name the branches declare.
pub(in crate::compile) enum MadeFor {
    /// A property read after the choice that each branch's one component
    /// gives in its own way, or that some lack (`$cc.x`, LISTS-2.4, #4514):
    /// each element extends the property of the branch's component, or
    /// nothing where that component lacks it.
    Prop {
        name: Box<str>,
        /// The tag of the first branch's component that lacks the property,
        /// where one does: a warning at each reference that reads it.
        lacked: Option<Box<str>>,
    },
    /// Of a conditional whose cases each hold a math or a text, not all one
    /// type, read bare in a math: the math the math reads through it
    /// (CHOICES-1.8, #5017).
    Math,
    /// Of a conditional one of whose cases holds nothing, or only what is in
    /// error, and each other one component, of types that join: the
    /// component a tag made from the conditional is, a blank in that one
    /// (LISTS-2.4, #5009).
    One,
    /// Of a choice whose text what holds it reads (a `<p>`'s `text`, a
    /// `<choice>`'s): its content as it shows (CHOICES-1.3).
    Text,
    /// An interface path that goes through a choice in some branch
    /// (`$cc.dd.w`, CHOICES-1.5).
    Path(Box<[NameId]>),
    /// The list of the collection the interface path names there, which a
    /// list reading it whole reads (`<list extend="$cc.x"/>`, LISTS-1.8,
    /// #3840); of the whole of what each case holds, for the empty path.
    List(Box<[NameId]>),
    /// A name that is a list in one branch and a sort, a shuffle or a group
    /// of one of these in another: what references through it read (ADR
    /// 0143).
    Ordered {
        name: NameId,
        /// Whether a branch names a sort or a shuffle, so that only the
        /// lists are of one type.
        of_sorts: bool,
        /// Whether each is one value, not a list: a group of a reference to
        /// one beside one.
        value: bool,
    },
    /// An index after a name every case of a conditional declares
    /// (`$cc.x[2]`, `$cc.x[$k].y`, `$cc[1]`), where each case's is a repeat
    /// or a select of several (ADR 0143, decision 3, #4584): each element
    /// extends what the index reads there, or nothing where that case has no
    /// such entry.
    Item {
        /// The interface path the index follows, empty for the
        /// conditional's.
        path: Box<[NameId]>,
        /// The index, as read from a case.
        index: IndexPlan,
        /// Whether what it reads in every case is a group, which each
        /// element made stands for the one component of.
        of_groups: bool,
        /// The names after the index, a `.` before each.
        rest: Box<str>,
    },
}

impl MadeFor {
    /// Whether `other` is made for the same question, so that one replaces
    /// the other. Of two items each has its own.
    fn same(&self, other: &MadeFor) -> bool {
        match (self, other) {
            (MadeFor::Prop { name: a, .. }, MadeFor::Prop { name: b, .. }) => a == b,
            (MadeFor::Math, MadeFor::Math)
            | (MadeFor::One, MadeFor::One)
            | (MadeFor::Text, MadeFor::Text) => true,
            (MadeFor::Path(a), MadeFor::Path(b)) | (MadeFor::List(a), MadeFor::List(b)) => a == b,
            (MadeFor::Ordered { name: a, .. }, MadeFor::Ordered { name: b, .. }) => a == b,
            _ => false,
        }
    }
}

/// What was made, and the name it carries in each branch.
pub(in crate::compile) struct MadeEach {
    pub(in crate::compile) of: MadeFor,
    pub(in crate::compile) id: NameId,
}

/// What was made in the branches of each choice, in the order made.
#[derive(Default)]
pub(in crate::compile) struct MadeInBranches(HashMap<ChoiceId, Vec<MadeEach>>);

impl MadeInBranches {
    /// What was made in the branches of `cid`.
    pub(in crate::compile) fn of(&self, cid: ChoiceId) -> &[MadeEach] {
        self.0.get(&cid).map_or(&[], |made| made)
    }

    /// The name of what was made there for what `of` tells.
    pub(in crate::compile) fn id(
        &self,
        cid: ChoiceId,
        of: impl Fn(&MadeFor) -> bool,
    ) -> Option<NameId> {
        self.of(cid).iter().find(|m| of(&m.of)).map(|m| m.id)
    }

    /// The name of the component made for a tag made from `cid`.
    pub(in crate::compile) fn one(&self, cid: ChoiceId) -> Option<NameId> {
        self.id(cid, |of| matches!(of, MadeFor::One))
    }

    /// The name of what was made for interface path `path`.
    pub(in crate::compile) fn path(&self, cid: ChoiceId, path: &[NameId]) -> Option<NameId> {
        self.id(cid, |of| matches!(of, MadeFor::Path(p) if **p == *path))
    }

    /// The name of the list made for interface path `path`.
    pub(in crate::compile) fn list(&self, cid: ChoiceId, path: &[NameId]) -> Option<NameId> {
        self.id(cid, |of| matches!(of, MadeFor::List(p) if **p == *path))
    }

    /// Notes what was made, in place of what was for the same.
    pub(in crate::compile) fn set(&mut self, cid: ChoiceId, of: MadeFor, id: NameId) {
        let made = self.0.entry(cid).or_default();
        made.retain(|m| !m.of.same(&of));
        made.push(MadeEach { of, id });
    }

    /// All of it, in no order of the choices.
    pub(in crate::compile) fn iter(&self) -> impl Iterator<Item = (ChoiceId, &MadeEach)> {
        (self.0.iter()).flat_map(|(&cid, made)| made.iter().map(move |m| (cid, m)))
    }

    /// Takes what `of` tells of.
    pub(in crate::compile) fn take(
        &mut self,
        of: impl Fn(&MadeFor) -> bool,
    ) -> Vec<(ChoiceId, MadeEach)> {
        let mut out = Vec::new();
        #[allow(
            clippy::iter_over_hash_type,
            reason = "each choice keeps or gives its own"
        )]
        for (&cid, made) in &mut self.0 {
            out.extend(made.extract_if(.., |m| of(&m.of)).map(|m| (cid, m)));
        }
        out
    }
}
