//! Reference plans: a path through the template nesting and the prop it
//! ends on ([`RefPlan`]), resolved per instance by a build, and the plans
//! of a template's `$ref` children ([`RefChildPlan`]).

use crate::compile::*;
use crate::components::Collection;

/// A reference plan, indexing the compile's reference plans. A compiled
/// math's `$ref` leaves are these, until a build binds them to slots.
///
/// An index type like those of [`crate::index`], held as its number plus
/// one, so an `Option` of it is no wider: every element holds one.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct RefId(std::num::NonZeroU32);

impl RefId {
    /// No position: a sentinel for "none", never an index.
    pub(crate) const NONE: RefId = RefId(std::num::NonZeroU32::MAX);

    /// The index of raw number `i`; [`NONE`](Self::NONE) for the largest
    /// two.
    #[inline(always)]
    pub(crate) fn new(i: u32) -> RefId {
        RefId(std::num::NonZeroU32::MIN.saturating_add(i))
    }

    /// The index at position `i`. Panics if `i` does not fit.
    #[inline(always)]
    pub(crate) fn from_index(i: usize) -> RefId {
        RefId::new(u32::try_from(i).expect("RefId out of range"))
    }

    /// The position, to index the list with.
    #[inline(always)]
    pub(crate) fn index(self) -> usize {
        self.get() as usize
    }

    /// The raw number.
    #[inline(always)]
    pub(crate) fn get(self) -> u32 {
        self.0.get() - 1
    }
}

impl std::fmt::Debug for RefId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.get(), f)
    }
}

impl crate::sym::Leaf for RefId {
    fn raw(self) -> u32 {
        self.get()
    }
    fn from_raw(raw: u32) -> Self {
        Self::new(raw)
    }
}

crate::index::index_type! {
    /// A `$ref` child of a template's elements or of the template itself,
    /// indexing its template's `$ref` children and their plans.
    pub(crate) struct RefChildId;
}

/// What outlining knows of a `$ref` child: its node, the
/// element whose child it is (`None` for the template's own children), and
/// whether its path carries an index.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RefChild {
    pub(crate) node: NodeId,
    pub(crate) owner: Option<ElemId>,
    pub(crate) has_index: bool,
}

impl RefChild {
    /// Whether it names a property or an entry (`$m.value`, `$l[2]`): what
    /// makes a value where it is.
    pub(crate) fn makes_a_value(&self, d: &crate::dast::Dast) -> bool {
        d.macro_path(self.node).len() > 1 || d.macro_has_index(self.node)
    }
}

/// A `$ref` child's plan: a reference, or a box when it cannot be planned.
/// `Unplanned` is under a box: no build reaches it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum RefChildPlan {
    #[default]
    Unplanned,
    Ref(RefId),
    Boxed,
}

/// A reference site (a core API `showReference`, ADR 0120): the site, by
/// its place in the DAST's sites; the element it stands in as if its last
/// child (`None`: the template's own, a repeat's iteration); and what it
/// is, a `$ref` child or, for a reference to a container, the container
/// copy made in its place. It is in no element's children, so the
/// document is as it would be without it.
#[derive(Debug, Clone)]
pub(crate) struct SiteEntry {
    pub(crate) site: u32,
    pub(crate) owner: Option<ElemId>,
    pub(crate) child: Child,
}

/// One step of a reference path.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum Step {
    /// An element of the current template.
    Elem(ElemId),
    /// `[k]` on the repeat just selected: enters its template, at the
    /// iteration the index names.
    Iter(IndexPlan),
    /// `[k]` on a collection of the element just selected: a gathered
    /// item (a collect's), a point of a point list, or a
    /// pick of a select, which enters the option's template.
    Item(Collection, IndexPlan),
    /// An interface name of a choice, by its name-table ids: `$cc.x`, or
    /// `$s[1].x` after an index into a select's picks; a path of names,
    /// `$cc.h.P`, names `P` inside `h` in whichever branch is chosen.
    Iface(ChoiceId, Box<[NameId]>),
    /// A name after `[k]` on a collect of containers (`$ps[k].n1`,
    /// CORE-REQUESTS 89): in the gathered item, the component its original
    /// names so. For each element of the gathered type that has one, by
    /// its template: the element and its descendant of that name.
    Named(Box<[(TemplateId, ElemId, ElemId)]>),
    /// After a pick of a select of several options, in a copy of that
    /// pick (#3894): the pick when it is the option of this template, else
    /// nothing; its clones read through it, each in its own option.
    InOption(TemplateId),
    /// A reference that names nothing (no referent, an ambiguous name, a
    /// property the referent's type does not have): it is the missing
    /// value, with an error where it is written that boxes nothing (ADR
    /// 0046, DIAGNOSTICS-2.7). The one step
    /// of its plan.
    Nothing,
}

impl Step {
    /// The step read from `by` templates further down: each iteration's
    /// position it names is that many levels further up.
    pub(crate) fn shifted(&self, by: u32) -> Step {
        let shift = |ix: &IndexPlan| IndexPlan {
            terms: ix
                .terms
                .iter()
                .map(|t| match *t {
                    IndexTerm::Iter(k) => IndexTerm::Iter(k + by),
                    IndexTerm::Holding(h) => IndexTerm::Holding(h.up(by)),
                    ref other => other.clone(),
                })
                .collect(),
        };
        match self {
            Step::Iter(ix) => Step::Iter(shift(ix)),
            Step::Item(c, ix) => Step::Item(*c, shift(ix)),
            other => other.clone(),
        }
    }
}

/// One term of an index: a constant, an iteration's position, or a cell's
/// value.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) enum IndexTerm {
    Const(i64),
    /// The position of the iteration `hops` template levels up from the
    /// referencing element.
    Iter(u32),
    /// Which iteration of a repeat holds the item at a position, where
    /// each holds as many (#4852: a shape's vertex `i`, over a repeat of
    /// two points an iteration, is in its iteration `⌈i/2⌉`).
    Holding(Holding),
    /// The value of the cell the plan names (`$r[$n]`): a dynamic index;
    /// with `true`, subtracted (`$s[$i-$j]`, row 8 of the viewer's core
    /// requests).
    Cell(RefId, bool),
}

/// [`IndexTerm::Holding`]: of the position of the iteration `hops`
/// template levels up, less `skip`, the group of `each` it is in,
/// counting from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Holding {
    pub(crate) hops: u32,
    pub(crate) skip: i64,
    pub(crate) each: i64,
}

impl Holding {
    /// The group position `at` is in, at most 0 before the first.
    pub(crate) fn of(self, at: i64) -> i64 {
        (at - self.skip - 1).div_euclid(self.each) + 1
    }

    /// The same, `by` template levels further up.
    pub(crate) fn up(self, by: u32) -> Holding {
        Holding {
            hops: self.hops + by,
            ..self
        }
    }

    /// Its terms where the position is `at`'s value: None where a cell, or
    /// more than one position, gives that.
    pub(crate) fn at(self, at: &IndexPlan) -> Option<IndexTerm> {
        let (mut shift, mut position) = (0, None);
        for term in &at.terms {
            match *term {
                IndexTerm::Const(k) => shift += k,
                IndexTerm::Iter(hops) if position.is_none() => {
                    position = Some(Holding {
                        hops,
                        skip: 0,
                        each: 1,
                    });
                }
                IndexTerm::Holding(h) if position.is_none() => position = Some(h),
                _ => return None,
            }
        }
        let Some(inner) = position else {
            return Some(IndexTerm::Const(self.of(shift)));
        };
        // ⌈(⌈(p - s)/m⌉ + shift - skip)/each⌉ is one group of m·each.
        Some(IndexTerm::Holding(Holding {
            hops: inner.hops,
            skip: inner.skip + inner.each * (self.skip - shift),
            each: inner.each * self.each,
        }))
    }
}

/// An index into a list (`$r[k]`): the sum of its terms.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct IndexPlan {
    pub(crate) terms: Vec<IndexTerm>,
}

impl IndexPlan {
    /// The literal index `k`.
    pub(crate) fn constant(k: i64) -> IndexPlan {
        IndexPlan {
            terms: vec![IndexTerm::Const(k)],
        }
    }

    /// Its value when it is one literal.
    pub(crate) fn constant_value(&self) -> Option<i64> {
        match self.terms[..] {
            [IndexTerm::Const(k)] => Some(k),
            _ => None,
        }
    }

    /// The entry (1-based) of `n` it names when it is a literal in range.
    pub(crate) fn entry_in(&self, n: usize) -> Option<usize> {
        self.constant_value()
            .filter(|&k| k >= 1 && k as u64 <= n as u64)
            .map(|k| k as usize)
    }

    /// Whether the index reads a cell, so which item it names is known
    /// only when the document runs.
    pub(crate) fn is_dynamic(&self) -> bool {
        self.terms.iter().any(|t| matches!(t, IndexTerm::Cell(..)))
    }
}

/// `[k]` on the sequence a port holds (ADR 0041, decision 3): entry `k`
/// of its cells taken `width` at a time, a coordinate (`$P[$k]`, width 1)
/// or a point of a list (`$l.points[$k]`, width 2). An index that is not
/// an integer from 1 to the count names the missing value. A literal in
/// range is no entry step: planning binds it as the port's own entry.
/// Of width [`EntryIndex::IN_HANDLE`], it is entry `k` of the value the
/// one cell holds (`$mi[2]`), a projection inside its math handle when it
/// stands for an expression, else the cell itself as a sequence of one.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct EntryIndex {
    pub(crate) index: IndexPlan,
    pub(crate) width: u8,
}

impl EntryIndex {
    /// The width of an entry inside the value one cell holds (ADR 0041,
    /// decision 2: a dynamic sequence with no cap stays inside the math
    /// handle, `Item(k)` a symbolic projection).
    pub(crate) const IN_HANDLE: u8 = 0;

    /// The width of an entry an author's index names inside the value one
    /// cell holds (`$x[1]`, `$l[2][1]`): as [`Self::IN_HANDLE`], but a
    /// scalar is no sequence of one, so it has none (NAMES-1.3, #3816).
    pub(crate) const INSIDE: u8 = u8::MAX;

    /// The width of one a coordinate's name names (`$m.x`): as
    /// [`Self::INSIDE`], of a tuple or a vector alone (LISTS-1.3, #3241).
    pub(crate) const COORDINATE: u8 = u8::MAX - 1;

    /// The width of an item of a list input's value (`$mi[1]`): as
    /// [`Self::IN_HANDLE`], but one tuple is one item, not its entries
    /// (LISTS-1.2).
    pub(crate) const ITEM: u8 = u8::MAX - 2;

    /// Whether an author names it, by an index or as a coordinate, so a
    /// scalar has none.
    pub(crate) fn authored(&self) -> bool {
        matches!(self.width, Self::INSIDE | Self::COORDINATE)
    }

    /// Whether it is an entry inside the value one cell holds.
    pub(crate) fn in_handle(&self) -> bool {
        matches!(self.width, Self::IN_HANDLE | Self::ITEM) || self.authored()
    }

    /// The operator that projects it from a math.
    pub(crate) fn projection(&self) -> crate::program::SymKind {
        match self.width {
            Self::INSIDE => crate::program::SymKind::EntryInside { coordinate: false },
            Self::COORDINATE => crate::program::SymKind::EntryInside { coordinate: true },
            Self::ITEM => crate::program::SymKind::ListItem,
            _ => crate::program::SymKind::Entry,
        }
    }
}

/// A reference planned: the template levels up to where its first name is, the
/// steps of its path, the prop it ends on, and the entries it takes of
/// that prop's sequence. Expansion resolves it per instance.
#[derive(Debug, Clone)]
pub(crate) struct RefPlan {
    /// Template levels up from the referencing element to where the first
    /// name was found.
    pub(crate) hops: u32,
    pub(crate) steps: Vec<Step>,
    /// The port the final part names, if any, resolved on the type the
    /// path reaches.
    pub(crate) prop: Option<RefProp>,
    /// `[k]` steps on the sequence the prop holds, in order, each over
    /// the cells the one before it left; empty for most plans.
    pub(crate) entries: Vec<EntryIndex>,
    /// How the plan is shown in an error.
    pub(crate) display: RefDisplay,
    /// The macro node the plan came from, or NONE for a plan the build
    /// made itself; what an error in resolving it is reported on.
    pub(crate) node: NodeId,
    /// A property of the value the plan reaches, named after its prop
    /// (`$Q.x.latex`, PROPERTIES-1.3): that math's or number's text or
    /// LaTeX, a text. None for most plans.
    pub(crate) then: Option<ValueText>,
}

// A document holds one plan per reference: what few plans need is kept
// beside them, by id, not in them.
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<RefPlan>() <= 128);

/// A math's or a number's text (`.text`) or LaTeX (`.latex`), or a
/// boolean's text, read after the prop a reference reaches
/// (PROPERTIES-1.3, #4417, #4378).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ValueText {
    pub(crate) latex: bool,
    /// The value is a boolean: its text is `true` or `false`.
    pub(crate) boolean: bool,
    /// Not its text: a math's number, as a math (`$c[2].number`, #3646,
    /// #4378).
    pub(crate) number: bool,
    /// Not its value: the `hide` of an entry the list made from its own
    /// text or values, which has no `hide` attribute, so false
    /// (`$s[1].hide`, #4378).
    pub(crate) hide: bool,
    /// Not its value: entry `k`'s cell of the list's hide or own-hide
    /// sequence, of a list that orders components the run decides (a
    /// `<sort>`'s, a `<shuffle>`'s: `$s[k].hidden`, `$s[k].hide`, #2982).
    pub(crate) entry_hide: Option<EntryHide>,
    /// Not its value: the function symbols of an entry the list made from
    /// its own text, a math that writes none (`$l[1].functionSymbols`,
    /// #2987): the text of them all (0), or of the one at this place. The
    /// texts are the document's (`Plans::entry_words`), so a plan holds a
    /// byte.
    pub(crate) words: Option<u8>,
    /// Not its value: whether it is something, 1 or 0.
    pub(crate) whether: Option<Whether>,
}

/// What a reference asks of the math or number it reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Whether {
    /// Whether it is a number (`$c[2].isNumber`, #4176).
    Number,
    /// Whether it is `true`, of an entry of a math that lists booleans (a
    /// subset's `$s.pointsClosed[1]`, #5470).
    True,
}

/// Which of an ordered list's per-entry hides a reference reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum EntryHide {
    /// The component's own `hide`.
    Own,
    /// Whether it is hidden: by its path or with the list.
    Hidden,
}

impl ValueText {
    /// The value's text.
    pub(crate) const TEXT: ValueText = ValueText {
        latex: false,
        boolean: false,
        number: false,
        hide: false,
        entry_hide: None,
        words: None,
        whether: None,
    };

    /// The type of what it reads: a boolean for a hide or whether it is a
    /// number, a math for a
    /// number, else a text.
    pub(crate) fn role(&self) -> crate::components::Role {
        if self.hide || self.entry_hide.is_some() || self.whether.is_some() {
            crate::components::Role::BooleanValue
        } else if self.number {
            crate::components::Role::MathValue
        } else {
            crate::components::Role::TextValue
        }
    }
}

impl RefPlan {
    /// Whether what it reads, or lists before its entries, is a math whose
    /// entries are booleans: a subset's `pointsClosed` (#5470).
    pub(crate) fn lists_booleans(&self) -> bool {
        self.then.is_none() && (self.prop.as_ref()).is_some_and(|rp| rp.name() == "pointsClosed")
    }

    /// Whether it names, or reads through, an item a collect gathers
    /// (`$c[2]`), known once the collects have gathered.
    pub(crate) fn names_gathered(&self) -> bool {
        self.steps
            .iter()
            .any(|s| matches!(s, Step::Item(crate::components::Collection::Gathered, _)))
    }

    /// Whether an index of the plan comes from a value (`$l[$i]`).
    pub(crate) fn indexed_by_a_value(&self) -> bool {
        self.entries.iter().any(|e| e.index.is_dynamic())
            || (self.steps.iter())
                .any(|s| matches!(s, Step::Iter(ip) | Step::Item(_, ip) if ip.is_dynamic()))
    }

    /// Whether what the plan names, held as a number or as a point, is a
    /// math to an author: a point's coordinate or its `coords`, a line's
    /// slope, or an entry of a math. A `<collect>` of maths gathers a
    /// reference to one, and one of numbers or of points doesn't, as the
    /// current core does (#5039).
    pub(crate) fn names_a_math(&self, dast: &crate::dast::Dast) -> bool {
        match (self.prop, self.then) {
            _ if self.names_coords(dast) => true,
            (Some(rp), None) => rp.of.math_held_as_number(rp.sel, !self.entries.is_empty()),
            _ => false,
        }
    }

    /// Whether it names the math of a point's or a vector's coordinates
    /// (`$P.coords`), held as a point.
    pub(crate) fn names_coords(&self, dast: &crate::dast::Dast) -> bool {
        self.prop.is_some()
            && self.then.is_none()
            && dast.macro_path(self.node).last().is_some_and(|&name| {
                let name = dast.strings.get(name).trim();
                (crate::components::types::COORDS_AS_MATH.iter())
                    .any(|n| n.eq_ignore_ascii_case(name))
            })
    }

    /// A plan the compile makes itself, from no macro: `steps` from `hops`
    /// templates up, ending on `prop`, shown as `display` in an error.
    pub(crate) fn made(
        hops: u32,
        steps: Vec<Step>,
        prop: Option<RefProp>,
        display: RefDisplay,
    ) -> Self {
        RefPlan {
            then: None,
            hops,
            steps,
            prop,
            entries: Vec::new(),
            display,
            node: NodeId::NONE,
        }
    }

    /// Whether the compile made and spelled the plan, as it reads a
    /// display setting from a sole child (`ref_setting`): not a
    /// reference an author wrote.
    pub(crate) fn is_spelled(&self) -> bool {
        matches!(self.display, RefDisplay::Spelled(_))
    }

    /// The plan of reference `node` by `steps`, from `hops` templates up, to
    /// `prop`, with no entry.
    pub(crate) fn written(
        hops: u32,
        steps: Vec<Step>,
        prop: Option<RefProp>,
        node: NodeId,
    ) -> Self {
        RefPlan {
            node,
            ..RefPlan::made(hops, steps, prop, RefDisplay::Written)
        }
    }

    /// The plan of reference `node` where it names nothing.
    pub(in crate::compile) fn nothing(node: NodeId) -> Self {
        RefPlan::written(0, vec![Step::Nothing], None, node)
    }

    /// Whether the plan names nothing (an unknown name or prop, ADR
    /// 0046): an `extend` of it extends nothing (ADR 0073).
    pub(crate) fn names_nothing(&self) -> bool {
        matches!(self.steps[..], [Step::Nothing])
    }

    /// Whether it names a flag (`fixed`, `fixLocation`, …) of what it
    /// reaches: a prop of every type that holds it (ADR 0087).
    pub(crate) fn names_a_flag(&self) -> bool {
        self.prop.is_some_and(|prop| {
            matches!(prop.sel, PropSel::At(PropAt::Position(i))
                if prop.of.prop_defs().get(i).is_some_and(|d| d.from == PropFrom::Hold))
        })
    }
}

/// The port a reference plan names, resolved on the type the path
/// reaches: `sel` of `of`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct RefProp {
    pub(crate) of: ComponentType,
    pub(crate) sel: crate::components::PropSel,
}

impl RefProp {
    /// `sel` of `of`.
    pub(crate) fn of(of: ComponentType, sel: crate::components::PropSel) -> RefProp {
        RefProp { of, sel }
    }

    /// Prop `name` of a referent of type `of`; None when the type has no
    /// such prop.
    pub(crate) fn named(of: ComponentType, name: &str) -> Option<RefProp> {
        of.resolve_prop(name).map(|sel| RefProp { of, sel })
    }

    /// Whether the prop is several points held as one math, a list of them
    /// (a function's `maxima`).
    pub(crate) fn is_points_as_math(&self) -> bool {
        crate::components::types::POINTS_AS_MATH.contains(&&*self.of.sel_name(self.sel))
    }

    /// The prop's name, for an error.
    pub(crate) fn name(&self) -> std::borrow::Cow<'static, str> {
        self.of.sel_name(self.sel)
    }

    /// The selector on a component of type `ty`: the resolved one, since
    /// a path reaches the type it was planned to. The type pass alone
    /// may reach another, through a branch the interface check will
    /// refuse, and then finds the prop by name.
    pub(crate) fn sel_on(&self, ty: ComponentType) -> Option<crate::components::PropSel> {
        if self.of == ty {
            Some(self.sel)
        } else {
            ty.resolve_prop(&self.name())
        }
    }

    /// Whether it is several cells that are its type's own value (a
    /// point's `coords`, a vector's `displacement`): a reference
    /// to it presents as the referent (ADR 0024).
    pub(crate) fn is_own_parts(&self) -> bool {
        matches!(self.sel, crate::components::PropSel::Parts { .. })
            && self.of.default_sel() == Some(self.sel)
    }

    /// Whether it is two cells that are a point (a circle's `center`, a
    /// segment's `midpoint`).
    pub(crate) fn is_pair(&self) -> bool {
        matches!(
            self.sel,
            crate::components::PropSel::Parts { list: false, .. }
        ) && (self.sel.parts().len() == 2 || self.is_coords())
    }

    /// Whether it is a point's or a vector's coordinates, a part for each
    /// of up to three (#2989): as many cells as it has.
    pub(crate) fn is_coords(&self) -> bool {
        matches!(
            self.sel,
            crate::components::PropSel::Parts { list: false, .. }
        ) && self.sel.parts().len() == crate::limits::MAX_POINT_DIMS
            && matches!(
                self.of.text_kind(),
                Some(crate::components::TextKind::Coords(..))
            )
    }

    /// Whether this is the table prop `name` (`value`, `expr`): for the
    /// compile's few checks of what a reference reads.
    pub(crate) fn is(&self, name: &str) -> bool {
        match self.sel {
            crate::components::PropSel::At(crate::components::PropAt::Position(i)) => {
                self.of.prop_defs()[i].name == name
            }
            _ => false,
        }
    }
}

/// How a reference plan is shown in an error, spelled only then.
#[derive(Debug, Clone)]
pub(crate) enum RefDisplay {
    /// The plan's macro node as written.
    Written,
    /// Another display, then `.prop`: a plan of another's prop.
    Prop(Box<RefDisplay>, &'static str),
    /// Spelled by the compile, for a plan it made itself.
    Spelled(Box<str>),
}

/// How `plan` is shown in an error, spelled from `dast`.
pub(crate) fn display_of(dast: &Dast, plan: &RefPlan) -> String {
    spell_display(dast, &plan.display, plan.node)
}

fn spell_display(dast: &Dast, display: &RefDisplay, node: NodeId) -> String {
    match display {
        RefDisplay::Written => dast.macro_display(node).to_string(),
        RefDisplay::Prop(base, prop) => format!("{}.{prop}", spell_display(dast, base, node)),
        RefDisplay::Spelled(text) => text.to_string(),
    }
}
