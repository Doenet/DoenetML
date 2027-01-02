//! How an element lays out its given list: its type's layout, with the
//! kind of entry the element holds when its type leaves that to the
//! element (ADR 0053): a `<sort>` or `<shuffle>` of points has entries
//! of two cells, which its rows draw and drag as points, though its type
//! declares entries of one ([`EntryKind::Any`]).
//!
//! Every reader of a list's cells (a reference's slots, the rows, the
//! text) reads them through an element's shape: `n_props` public props
//! are the table's, then `width` cells an entry, then each named
//! sequence's one cell an entry, then, for a capped list, its hide
//! sequence's one cell an entry (ADR 0086).

use super::{ComponentType, EntryKind, Role};
use std::borrow::Cow;

/// An element's list layout: its type, and the kind of its entries when
/// the element decides it (`entry`), else the type's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListShape {
    /// The element's type.
    pub ty: ComponentType,
    /// The kind of its entries, when the element decides it: only for a
    /// type whose entries are its operands' ([`EntryKind::Any`]).
    pub own: Option<EntryKind>,
}

/// What [`ListShape::same_cell`] finds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SameCell {
    /// The prop at this position.
    At(usize),
    /// An entry past the list's end, the missing value.
    Past,
    /// The hide of such an entry's row: hidden.
    PastHidden,
    /// No cell of the other's, but this number: the length of a list that
    /// has no cell for it, or the hide of an entry it always shows.
    Is(usize),
}

/// The 1-based place of position `pi` in `slots`, if it is one of them.
fn position_in(slots: std::ops::Range<usize>, pi: usize) -> Option<usize> {
    slots.contains(&pi).then(|| pi - slots.start + 1)
}

impl EntryKind {
    /// How many cells an entry of this kind is: two for a point, one for
    /// a value.
    pub fn width(self) -> usize {
        match self {
            EntryKind::Point => 2,
            _ => 1,
        }
    }
}

impl ListShape {
    /// Whether an element of type `ty` decides what its entries are: its
    /// operands', or its `type`'s.
    pub fn decides(ty: ComponentType) -> bool {
        ty.list_entry() == Some(EntryKind::Any) || ty.entries_by_type()
    }

    /// The shape of an element of type `ty` whose entries are `own` when
    /// it decides them; None for the type's.
    pub fn new(ty: ComponentType, own: Option<EntryKind>) -> ListShape {
        debug_assert!(
            own.is_none() || Self::decides(ty),
            "only an element of a type whose entries are its operands', or follow its `type`, \
             decides its entries"
        );
        ListShape { ty, own }
    }

    /// What an entry is: the element's own kind, else the type's.
    pub fn entry(self) -> Option<EntryKind> {
        self.own.or_else(|| self.ty.list_entry())
    }

    /// How many cells an entry is: the element's own kind's width, else
    /// the type's (two for a point, one for a value); 0 without a given
    /// list.
    pub fn width(self) -> usize {
        match self.own {
            Some(entry) => entry.width(),
            None => self.ty.given_coords().map_or(0, <[_]>::len),
        }
    }

    /// Whether an entry is a point, two cells.
    pub fn lists_points(self) -> bool {
        self.width() == 2
    }

    /// The list's named sequences of one cell an entry
    /// ([`super::ListProp::sequences`]).
    pub fn sequences(self) -> &'static [&'static str] {
        self.ty.list().map_or(&[], |l| l.sequences)
    }

    /// The list's named sequences of points, two cells an entry
    /// ([`super::ListProp::point_sequences`]).
    pub fn point_sequences(self) -> &'static [&'static str] {
        self.ty.list().map_or(&[], |l| l.point_sequences)
    }

    /// How many named sequences the list has, of either width.
    pub fn n_sequences(self) -> usize {
        self.sequences().len() + self.point_sequences().len()
    }

    /// The name of named sequence `i` ([`PropAt::Sequence`]'s position).
    ///
    /// [`PropAt::Sequence`]: super::PropAt::Sequence
    pub fn sequence_name(self, i: usize) -> Option<&'static str> {
        let one = self.sequences();
        match one.get(i) {
            Some(&name) => Some(name),
            None => self.point_sequences().get(i - one.len()).copied(),
        }
    }

    /// The position of the named sequence `name`, of either width.
    pub fn sequence_position(self, name: &str) -> Option<usize> {
        (0..self.n_sequences()).find(|&i| self.sequence_name(i) == Some(name))
    }

    /// How many cells an entry of named sequence `i` is: two for a
    /// sequence of points, else one.
    pub fn sequence_width(self, i: usize) -> usize {
        if i < self.sequences().len() { 1 } else { 2 }
    }

    /// Whether named sequence `i` holds a value in every entry: not a
    /// choice input's places chosen (`selectedIndices`, `selectedValues`),
    /// whose first `numSelectedIndices` are live and the rest missing; its
    /// `choiceOrder` and `choiceTexts` are one per choice.
    pub fn sequence_is_full(self, i: usize) -> bool {
        !(matches!(
            self.ty.response(),
            Some(crate::components::ResponseKind::Index(_))
        ) && self
            .sequence_name(i)
            .is_some_and(|n| n.starts_with("selected")))
    }

    /// The table prop holding the live length of list prop `sel` (ADR
    /// 0041 decision 2), its entries past it missing: a capped list's
    /// `live`; a named sequence's own (`sequence_lives`), or a choice
    /// input's places chosen (`numSelectedIndices`). None for a list
    /// every entry of which holds a value.
    pub fn live_of(self, sel: super::PropSel) -> Option<Live> {
        use super::{PropAt, PropSel};
        match sel {
            PropSel::At(PropAt::List) => self.ty.live_len().map(Live::Prop),
            PropSel::At(PropAt::Sequence(i)) => {
                let name = self.sequence_name(i)?;
                let own = self
                    .ty
                    .list()?
                    .sequence_lives
                    .iter()
                    .find(|(s, _)| *s == name);
                let lists = self.ty.def().submit.and_then(|s| s.lists);
                let recorded = lists.is_some_and(|(a, b)| name == a || name == b);
                // The submitted one is a blank until the first submission.
                let unsubmitted = lists
                    .filter(|&(_, b)| name == b)
                    .and_then(|_| self.ty.prop_index("numSubmissions"));
                match own {
                    Some(&(_, live)) => self.ty.prop_index(live).map(Live::Prop),
                    None if !self.sequence_is_full(i) => {
                        self.ty.prop_index("numSelectedIndices").map(Live::Prop)
                    }
                    // An answer's recorded places, missing past their
                    // length, which no prop holds.
                    None if recorded => Some(Live::Counted { unsubmitted }),
                    None => None,
                }
            }
            _ => None,
        }
    }

    /// Whether the list is capped, and so has a hide sequence
    /// ([`super::ListProp::live`]).
    pub(crate) fn capped(self) -> bool {
        self.ty.list().is_some_and(|l| l.live.is_some())
    }

    /// How many cells an entry has beyond its own: one per named sequence
    /// of values, two per one of points, and one of the hide sequence for
    /// a capped list.
    fn beside(self) -> usize {
        self.sequences().len()
            + 2 * self.point_sequences().len()
            + usize::from(self.capped())
            + usize::from(self.own_hides())
    }

    /// Whether the list holds, past its hide sequence, the own `hide` of
    /// the component each entry shows ([`super::ListProp::own_hides`]).
    pub(crate) fn own_hides(self) -> bool {
        self.capped() && self.ty.list().is_some_and(|l| l.own_hides)
    }

    /// How many entries the list of an element with `n_props` props holds:
    /// a list of no cells an entry (`sequence: name`) has its named
    /// sequence's.
    pub fn list_len(self, n_props: usize) -> usize {
        match self.width() + self.beside() {
            0 => 0,
            w => n_props.saturating_sub(self.ty.prop_defs().len()) / w,
        }
    }

    /// How many public props an element with `n` list entries has after
    /// its table's: the entries' cells, then the named sequences', then
    /// the hide sequence's.
    pub fn list_props(self, n: usize) -> usize {
        (self.width() + self.beside()) * n
    }

    /// The position of cell `j` of entry `k` (1-based) in an element with
    /// `n_props` props, if the element has that entry.
    pub fn list_slot(self, n_props: usize, k: usize, j: usize) -> Option<usize> {
        let (n_table, w) = (self.ty.prop_defs().len(), self.width());
        (w > 0 && j < w && k >= 1 && k <= self.list_len(n_props)).then(|| n_table + w * (k - 1) + j)
    }

    /// The positions of named sequence `i` (its position among the
    /// list's [`sequences`](Self::sequences), then its
    /// [`point_sequences`](Self::point_sequences)) of an element with
    /// `n_props` props, [`sequence_width`](Self::sequence_width) cells an
    /// entry (a point's x then y); none for a sequence the list does not
    /// name.
    pub fn sequence_slots(self, n_props: usize, i: usize) -> std::ops::Range<usize> {
        if i >= self.n_sequences() {
            return 0..0;
        }
        let n = self.list_len(n_props);
        let one = self.sequences().len();
        // The cells an entry has before this sequence's.
        let before = self.width() + i.min(one) + 2 * i.saturating_sub(one);
        let start = self.ty.prop_defs().len() + before * n;
        start..start + self.sequence_width(i) * n
    }

    /// The positions of the hide sequence of an element with `n_props`
    /// props: a capped list's, one cell an entry after its named
    /// sequences (ADR 0086); none for a list that is not capped.
    pub fn hide_slots(self, n_props: usize) -> std::ops::Range<usize> {
        if !self.capped() {
            return 0..0;
        }
        let n = self.list_len(n_props);
        let before = self.width() + self.sequences().len() + 2 * self.point_sequences().len();
        let start = self.ty.prop_defs().len() + before * n;
        start..start + n
    }

    /// The positions of the own-hide sequence of an element with `n_props`
    /// props, one cell an entry after the hide sequence
    /// ([`Self::own_hides`]); none for a list that has none.
    pub fn own_hide_slots(self, n_props: usize) -> std::ops::Range<usize> {
        if !self.own_hides() {
            return 0..0;
        }
        let hides = self.hide_slots(n_props);
        hides.end..hides.end + hides.len()
    }

    /// The position of the cell a made row of entry `k` (1-based) hides
    /// by, in an element with `n_props` props: a capped list's hide
    /// sequence's entry (ADR 0041, decision 2: 1 past the live length);
    /// None where a row is never hidden by its list.
    pub fn row_hide_slot(self, n_props: usize, k: usize) -> Option<usize> {
        let slots = self.hide_slots(n_props);
        (k >= 1 && k <= slots.len()).then(|| slots.start + k - 1)
    }

    /// The position of the cell that says whether entry `k` (1-based) is
    /// hidden by a hide of its own, not by its list's
    /// ([`Self::own_hide_slots`]).
    pub fn row_own_hide_slot(self, n_props: usize, k: usize) -> Option<usize> {
        let slots = self.own_hide_slots(n_props);
        (k >= 1 && k <= slots.len()).then(|| slots.start + k - 1)
    }

    /// The cell of an element of shape `of` with `of_props` props that is
    /// prop `pi` of one of this shape with `n_props`: a table prop at the
    /// same position, a list's entry or named sequence's entry at the same
    /// place, wherever the two lists' lengths put it. An entry the other
    /// list lacks is [`SameCell::Past`], or [`SameCell::PastHidden`] in the
    /// sequence that hides its row.
    pub(crate) fn same_cell(
        self,
        n_props: usize,
        pi: usize,
        of: ListShape,
        of_props: usize,
    ) -> SameCell {
        if pi < self.ty.prop_defs().len() || n_props == of_props && self == of {
            return SameCell::At(pi);
        }
        let in_slots = |mine: std::ops::Range<usize>, theirs: std::ops::Range<usize>| {
            mine.contains(&pi)
                .then(|| Some(theirs.start + pi - mine.start).filter(|q| theirs.contains(q)))
        };
        for hides in [Self::hide_slots, Self::own_hide_slots] {
            if let Some(q) = in_slots(hides(self, n_props), hides(of, of_props)) {
                return q.map_or(SameCell::PastHidden, SameCell::At);
            }
        }
        for i in 0..self.n_sequences() {
            if let Some(q) = in_slots(
                self.sequence_slots(n_props, i),
                of.sequence_slots(of_props, i),
            ) {
                return q.map_or(SameCell::Past, SameCell::At);
            }
        }
        let n_table = self.ty.prop_defs().len();
        let w = self.width();
        if w == 0 {
            return SameCell::At(pi);
        }
        let (k, j) = ((pi - n_table) / w + 1, (pi - n_table) % w);
        ListShape::list_slot(of, of_props, k, j).map_or(SameCell::Past, SameCell::At)
    }

    /// [`Self::same_cell`] of an element of any type: of another, a table
    /// prop by its name; and, where this one was given list entries, each
    /// entry's cell, a capped list's length and what hides its rows, as a
    /// list that is not capped has them.
    pub(crate) fn cell_in(
        self,
        n_props: usize,
        pi: usize,
        of: ListShape,
        of_props: usize,
    ) -> SameCell {
        let n_table = self.ty.prop_defs().len();
        let lists = n_props > n_table;
        let cell = if self.ty == of.ty {
            self.same_cell(n_props, pi, of, of_props)
        } else if lists && self.ty.live_len() == Some(pi) {
            match of.ty.live_len() {
                Some(q) => SameCell::At(q),
                None => SameCell::Is(of.list_len(of_props)),
            }
        } else if pi < n_table {
            (self.ty.stand_in_prop(of.ty, pi)).map_or(SameCell::Past, SameCell::At)
        } else if let Some(k) = position_in(self.hide_slots(n_props), pi) {
            match of.row_hide_slot(of_props, k) {
                Some(q) => SameCell::At(q),
                None if k <= of.list_len(of_props) => SameCell::Is(0),
                None => SameCell::PastHidden,
            }
        } else if let Some(k) = position_in(self.own_hide_slots(n_props), pi) {
            (of.row_own_hide_slot(of_props, k)).map_or(SameCell::Is(0), SameCell::At)
        } else {
            // An entry's own cell: where the other list's lengths put it.
            self.same_cell(n_props, pi, of, of_props)
        };
        match cell {
            SameCell::At(q) if q >= of_props => SameCell::Past,
            cell => cell,
        }
    }

    /// How many public props a stand-in of this shape for `members`, each
    /// with its count of them, has: as many as the most any has; for
    /// members of other types, read by prop name, its type's props, and
    /// where it is as long as a value says and each of them is a list of
    /// what it lists, or each has points as it does, the entries of the
    /// longest too.
    pub(crate) fn stand_in_props(self, members: &[(ListShape, usize)]) -> usize {
        let table = self.ty.prop_defs().len();
        if members.iter().all(|(of, _)| of.ty == self.ty) {
            return members.iter().map(|m| m.1).max().unwrap_or(table);
        }
        let lists = self.ty.live_len().is_some()
            && members
                .iter()
                .all(|(of, _)| of.any_length() == Some(self.ty));
        // Or each is one of this type by its tag, with its points (a
        // rectangle and a triangle, polygons: REPEATS-2.1).
        let lists = lists
            || self.lists_points()
                && (members.iter())
                    .all(|(of, _)| of.lists_points() && super::types::is_a(of.ty, self.ty));
        if !lists {
            return table;
        }
        let longest = members.iter().map(|&(of, n)| of.list_len(n)).max();
        table + self.list_props(longest.unwrap_or(0))
    }

    /// The type that shows whichever of several lists of this shape an
    /// index from a value names, each as long as it is: the capped list of
    /// its entries. None for what is no list to show, or a sort whose kind
    /// is undecided.
    pub(crate) fn any_length(self) -> Option<ComponentType> {
        use super::Role;
        use super::types::TypeKind;
        use super::{PropAt, PropSel};
        // Its own value is the list: a `<math>`, whose list is what is in
        // it, is one value.
        if self.ty.value_sel() != Some(PropSel::At(PropAt::List)) {
            return None;
        }
        let value = || (self.ty.typing()).is_none_or(|t| t.kind != TypeKind::Object);
        let role = match self.entry()? {
            EntryKind::Point => {
                let points = [Role::PointValues, Role::CappedPointValues];
                points.iter().any(|r| r.ty() == self.ty).then_some(())?;
                Role::CappedPointValues
            }
            EntryKind::Any => return None,
            EntryKind::Number if value() => Role::CappedNumberValues,
            EntryKind::Text if value() => Role::CappedTextValues,
            EntryKind::Boolean if value() => Role::CappedBooleanValues,
            EntryKind::Math if value() => Role::CappedMathValues,
            _ => return None,
        };
        Some(role.ty())
    }

    /// The slot of a named sequence's entry that [`Self::prop_name`] names
    /// `name` (`submittedIndices2`, `nextControls2_1`) in an element with
    /// `n_props` public props, if it has that entry.
    pub fn sequence_slot_named(self, n_props: usize, name: &str) -> Option<usize> {
        let index = |s: &str| s.parse::<usize>().ok().filter(|&k| k >= 1);
        (0..self.n_sequences()).find_map(|i| {
            let rest = name.strip_prefix(self.sequence_name(i)?)?;
            let w = self.sequence_width(i);
            let at = match (w, rest.split_once('_')) {
                (1, None) => index(rest)? - 1,
                (w, Some((k, j))) if w > 1 => {
                    let j = index(j).filter(|&j| j <= w)?;
                    (index(k)? - 1) * w + j - 1
                }
                _ => return None,
            };
            let slots = self.sequence_slots(n_props, i);
            (at < slots.len()).then_some(slots.start + at)
        })
    }

    /// The name of prop `pi` of an element with `n_props` public props:
    /// the table's, a list cell (`throughX2`; a point entry of a list
    /// whose type names one cell an entry, `value2_1` and `value2_2`), or
    /// a named sequence's (`componentOrder2`); None for a hidden slot and
    /// for the hide sequence's.
    pub fn prop_name(self, n_props: usize, pi: usize) -> Option<Cow<'static, str>> {
        let ty = self.ty;
        let n_table = ty.prop_defs().len();
        if pi < n_table {
            return Some(ty.prop_defs()[pi].name.into());
        }
        let coords = ty.given_coords().filter(|_| pi < n_props)?;
        for i in 0..self.n_sequences() {
            let slots = self.sequence_slots(n_props, i);
            if slots.contains(&pi) {
                let name = self.sequence_name(i).unwrap_or("");
                let at = pi - slots.start;
                return Some(match self.sequence_width(i) {
                    1 => format!("{name}{}", at + 1).into(),
                    w => format!("{name}{}_{}", at / w + 1, at % w + 1).into(),
                });
            }
        }
        if self.hide_slots(n_props).contains(&pi) || self.own_hide_slots(n_props).contains(&pi) {
            return None;
        }
        let w = self.width().max(1);
        let (k, j) = ((pi - n_table) / w + 1, (pi - n_table) % w);
        if coords.is_empty() {
            return None;
        }
        Some(match coords.get(j) {
            Some(c) if coords.len() == w => format!("{c}{k}").into(),
            _ => format!("{}{k}_{}", coords[0], j + 1).into(),
        })
    }

    /// The type of a row of an entry (ADR 0041, decision 4), when the
    /// entries are the element's own: a number, a text, a boolean, a math
    /// value or a point, as the entry is.
    pub fn entry_row(self) -> Option<ComponentType> {
        let row = self.ty.entry_row()?;
        if self.width() == 0 {
            return None;
        }

        Some(match self.own {
            None => row,
            Some(entry) => entry_row_type(entry),
        })
    }
}

/// The row type of an entry of kind `entry`: a number, a text, a boolean,
/// a math value (what the cell holds, read as it holds it) or a point.
pub(crate) fn entry_row_type(entry: EntryKind) -> ComponentType {
    match entry {
        EntryKind::Number => Role::Value,
        EntryKind::Text => Role::TextValue,
        EntryKind::Boolean => Role::BooleanValue,
        EntryKind::Math | EntryKind::Any => Role::MathValue,
        EntryKind::Point => Role::ListPoint,
    }
    .ty()
}

/// Where a list's live length is ([`ListShape::live_of`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Live {
    /// The table prop at this position.
    Prop(usize),
    /// Its entries that hold a value, each missing past the length; one
    /// more, a blank, while the table prop at `unsubmitted` (an answer's
    /// `numSubmissions`) is 0.
    Counted {
        /// The count of submissions, while 0 of which it is a blank.
        unsubmitted: Option<usize>,
    },
}

/// The author type of an item of a collection whose entries are of kind
/// `entry` (a `<selectFromSequence>` of several picks beside a repeat,
/// ADR 0143 decision 2): a number, a text, a boolean, a math or a point;
/// none for an entry of any kind.
pub(crate) fn entry_item_type(entry: EntryKind) -> Option<ComponentType> {
    Some(match entry {
        EntryKind::Number => ComponentType::Number,
        EntryKind::Text => ComponentType::Text,
        EntryKind::Boolean => ComponentType::Boolean,
        EntryKind::Math => ComponentType::Math,
        EntryKind::Point => ComponentType::Point,
        EntryKind::Any => return None,
    })
}
