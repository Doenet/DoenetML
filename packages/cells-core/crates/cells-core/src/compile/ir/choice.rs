//! Choices, a `<select>`'s or a `<conditionalContent>`'s branches and
//! interface: as outlining makes it ([`ChoiceDef`]), and what sealing finds
//! of it ([`ChoiceSeal`]).

use crate::compile::*;

crate::index::index_type! {
    /// An interface name of a choice, as a position in its `used`.
    pub(crate) struct IfaceIdx;
}

crate::index::index_type! {
    /// A choice (a select or conditional content), indexing the compile's
    /// choices.
    pub(crate) struct ChoiceId;
}

/// How a choice made for a copy through an index a value gives picks its
/// case ([`ChoiceDef::by_index`]).
#[derive(Debug, Clone)]
pub(crate) struct ByIndex {
    /// The index, read from the choice's own template.
    pub(crate) index: IndexPlan,
    /// How many iterations the index picks among.
    pub(crate) count: u32,
    /// The blank's: its one case is shown while the index names no
    /// iteration. Else branch `k` is shown while the index is `k`, and
    /// none while it names no iteration.
    pub(crate) blank: bool,
    /// A copy's: the case the index names at load, held (COPIES-2.2).
    pub(crate) held: bool,
    /// A blank shown while conditional `.1`, with no else, shows no case:
    /// the reference to a name in its cases it stands for.
    pub(crate) no_case: Option<(NodeId, ChoiceId)>,
}

/// A choice as compiled: one template per branch, its
/// branch interface, and how it chooses.
#[derive(Debug, Clone)]
pub(crate) struct ChoiceDef {
    /// The choice element: (template, element).
    pub(crate) at: (TemplateId, ElemId),
    /// `<conditionalContent>` (reactive) or `<select>` (load-time).
    pub(crate) reactive: bool,
    /// One template per case or option, in document order.
    pub(crate) branches: Vec<TemplateId>,
    /// Each branch's stable key: the case's or option's name,
    /// else its tag and its position among the choice's branches with that
    /// tag (`option#2`); `body` for a choice that is its own one branch.
    pub(crate) branch_keys: Vec<Box<str>>,
    /// Reactive: each case's `condition` attribute (None: an else).
    pub(crate) conditions: Vec<Option<AttrId>>,
    /// Load-time: picks, with replacement or not, and a weight per option.
    /// How many picks is known while outlining only when `numToSelect`
    /// is a literal; every build reads the number the check found
    /// ([`Plans::num_to_select`], ADR 0037).
    pub(crate) num_to_select: Option<u32>,
    /// The `numToSelect` it picks by, its own or the one it takes from the
    /// select it is made from; None when no one wrote it.
    pub(crate) count_at: Option<AttrId>,
    pub(crate) with_replacement: bool,
    /// Its `withReplacement`, where no literal, and the element its names
    /// are read from; settled into `with_replacement` or `replacement_by`
    /// once every name is made.
    pub(crate) replacement_at: Option<(AttrId, (TemplateId, ElemId))>,
    /// The select whose pick says whether it picks with replacement, by its
    /// place, and what each of its options says (CHOICES-2.6);
    /// `with_replacement` is then false, the stricter.
    pub(crate) replacement_by: Option<((TemplateId, ElemId), Vec<bool>)>,
    /// How likely each option is to be picked, against the others: 1 where
    /// not written, and for one written with a reference, until the check
    /// evaluates it; NaN for one the iteration or the variant decides,
    /// which a build reads as the build before found it.
    pub(crate) weights: Vec<f64>,
    /// Each option's `selectWeight` that is no literal, by the option's
    /// position, and the element that writes it: a document constant the check evaluates into `weights`
    /// (#5805), at the hidden ports after `numToSelect`'s.
    pub(crate) weights_at: Vec<(usize, NodeId, AttrId)>,
    /// Load-time: each option's `selectForVariants`, lower case, the
    /// variant names it is picked for (ADR 0085); empty when no option
    /// writes one.
    pub(crate) for_variants: Vec<Vec<String>>,
    /// The branch interface: name -> type and the element carrying it in
    /// each branch. Filled once every element is planned.
    pub(crate) iface: HashMap<String, (ComponentType, Vec<ElemId>)>,
    /// Interface names that references use, in the order the reference
    /// plans first name them.
    pub(crate) used: Vec<String>,
    /// Each used name's position in `used`, by its path of name-table
    /// ids.
    pub(crate) used_at: HashMap<Box<[NameId]>, IfaceIdx>,
    /// A select cloned into a copy of a pick (#3894): the reference to
    /// the select it is a clone of, whose draws it takes, so the copy
    /// shows the same picks (CHOICES-1.1). None for any other.
    pub(crate) follows: Option<RefId>,
    /// With `follows`: the one pick of the followed select this choice
    /// picks as, from 1 (a copy of `$o[k]` of a select of several, #3894).
    pub(crate) follow_pick: Option<u32>,
    /// A conditional made for a copy of an interface name (`<p
    /// copy="$cc.p"/>`, #3840) follows the choice `follows` names: its
    /// case is that choice's, held at load for a copy (`copy`, COPIES-1.1)
    /// and kept in step for an extend.
    pub(crate) follow_held: bool,
    /// The item of a repeat over content (ADR 0144): a reactive choice
    /// whose case is its iteration's position, branch `k` holding item
    /// `k`'s components, never a condition.
    pub(crate) by_iteration: bool,
    /// With `by_iteration`, of a repeat over a `<sort>` or a `<shuffle>`:
    /// the entry of its `componentOrder` at the iteration's position, which
    /// is the case shown (LISTS-2.5).
    pub(crate) in_order: Option<RefId>,
    /// A copy of a repeat's iteration through an index a value gives
    /// (`<p extend="$r[$n]">`, #3811): a reactive choice whose case
    /// follows the index.
    pub(crate) by_index: Option<ByIndex>,
}

impl ChoiceDef {
    /// Whether it is a conditional with no else, which at times shows no
    /// case.
    pub(crate) fn may_show_none(&self) -> bool {
        self.reactive && self.conditions.iter().all(Option::is_some)
    }

    /// The variant the options' `selectForVariants` name the most times, and
    /// how many; none where none names any.
    pub(crate) fn most_named_variant(&self) -> Option<(&str, usize)> {
        let names = || self.for_variants.iter().flatten();
        names()
            .map(|name| (name.as_str(), names().filter(|n| *n == name).count()))
            .max_by_key(|&(_, n)| n)
    }
}

/// What sealing finds of a choice: its branch interface and the interface
/// names references use.
#[derive(Debug, Clone, Default)]
pub(crate) struct ChoiceSeal {
    pub(crate) iface: HashMap<String, (ComponentType, Vec<ElemId>)>,
    pub(crate) used: Vec<String>,
    pub(crate) used_at: HashMap<Box<[NameId]>, IfaceIdx>,
    /// The used names some reference reads as what they stand for, not
    /// only as a path into a pick of a select they name (`$o[2].s[1]`,
    /// #3894): those alone need a stand-in.
    pub(crate) read_whole: crate::fx::HashSet<String>,
}

impl ChoiceSeal {
    /// `def`, as outlining made it, with what sealing found.
    pub(crate) fn into_def(self, def: ChoiceDef) -> ChoiceDef {
        ChoiceDef {
            iface: self.iface,
            used: self.used,
            used_at: self.used_at,
            ..def
        }
    }
}

/// The hidden port, right after its table's props, that holds a load-time
/// choice's `numToSelect`: a document constant the check evaluates (ADR
/// 0037) and a build reads as the number it recorded
/// ([`Plans::num_to_select`](crate::compile::ir::Plans::num_to_select)).
/// The choice machinery lays it out so (`plan_choice`).
pub(crate) fn num_to_select_port(component_type: ComponentType) -> usize {
    component_type.prop_defs().len()
}
