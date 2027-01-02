//! The lists that read a collection every case of a conditional names
//! (`<list extend="$cc.x"/>` of a `<repeat>` or a `<select>` in each case,
//! LISTS-1.8, #3840): `<list extend="$x"/>` written after the document's
//! nodes, which outlining makes in each case to read the case's collection
//! as a list of its own.

use super::{Dast, DastWriter, DocumentPart, NodeId, NodeKind, PathPart, StrId};
use crate::components::{ComponentType, PropType};

/// What the tree has for lists of collections named in cases.
#[derive(Debug, Clone, Default)]
pub(crate) struct CaseLists {
    /// The references a list reads that may name one, by node.
    pub(crate) reads: Vec<NodeId>,
    /// The lists written, by the path each extends.
    pub(crate) lists: Vec<(Vec<StrId>, NodeId)>,
    /// The references a `copy` is of, which holds the case shown when it is
    /// made (COPIES-1.1).
    pub(crate) copied: Vec<NodeId>,
    /// The references read as a list's items or its value: an operand of a
    /// list, of an operator or of a value, or what a list extends.
    pub(crate) operands: Vec<NodeId>,
    /// The conditionals read whole as lists.
    pub(crate) wholes: Vec<WholeCases>,
}

impl CaseLists {
    /// Whether reference `m` reads a conditional whole, as a list.
    pub(crate) fn reads_whole(&self, m: NodeId) -> bool {
        self.wholes.iter().any(|w| w.reads.contains(&m))
    }
}

/// A `<conditionalContent>` read whole, by its name, as a list's or an
/// operator's items or a function's inputs (`$$f($cc)`), whose cases hold
/// different numbers of values: each case has a list of what it holds, which
/// those references read (CHOICES-1.8, #4581).
#[derive(Debug, Clone)]
pub(crate) struct WholeCases {
    pub(crate) choice: NodeId,
    /// The references that read it so.
    pub(crate) reads: Vec<NodeId>,
    /// The name, one no author can write, of what each case holds there.
    pub(crate) held: String,
    /// The list for each case, and whether it reads what the case holds by
    /// that name.
    pub(crate) cases: Vec<(NodeId, bool)>,
}

/// What a case of such a conditional holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    Nothing,
    /// A value, or a list, of as many values as it writes, if that is text.
    Value,
    List(Option<usize>),
    /// A conditional.
    Cases(NodeId),
}

/// The tags that read their children as items (LISTS-2.5), where what a
/// conditional shows is joined into them.
const READS_ITEMS: &[&str] = &[
    "list",
    "numberList",
    "mathList",
    "textList",
    "booleanList",
    "sum",
    "product",
    "mean",
    "median",
    "min",
    "max",
    "gcd",
    "lcm",
    "count",
    "variance",
    "standardDeviation",
    "sort",
    "shuffle",
    "sortIndices",
    "tally",
    "cumulativeSum",
    "cumulativeProduct",
    "cumulativeMin",
    "cumulativeMax",
    "differences",
];

/// Those that make one value of them, whatever their order.
const REDUCES: &[&str] = &[
    "sum",
    "product",
    "mean",
    "median",
    "min",
    "max",
    "gcd",
    "lcm",
    "count",
    "variance",
    "standardDeviation",
];

/// The tags of a repeat.
const REPEATS: &[&str] = &["repeat", "repeatForSequence"];

/// The tags of a collection that is no list itself.
const COLLECTIONS: &[&str] = &[
    "repeat",
    "repeatForSequence",
    "select",
    "collect",
    "sequence",
    "sort",
    "shuffle",
];

/// The tags of one value.
const VALUES: &[&str] = &["number", "math", "text", "boolean", "integer"];
/// The tags of one that is a tuple where maths are computed over.
const TUPLES: &[&str] = &["point", "vector"];
/// The tags of a list of values, by a literal `type` or none for `list`.
const LISTS: &[&str] = &["list", "numberList", "mathList", "textList", "booleanList"];

/// What a conditional shows, as an item of a list.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shows {
    /// One value, whichever case is shown.
    One,
    /// As many values as the case shown has, or none.
    Any,
    /// Components of other types, or several in a case.
    Other,
}

/// What an item, or what a case holds, is put in.
#[derive(Clone, Copy)]
enum Made {
    /// A `<list>`, of this `type` if it writes one.
    List(Option<&'static str>),
    /// An extend, of this tag: the item is a reference to one.
    Extend(&'static str),
}

/// The elements of a tree, in order.
pub(crate) struct Elements<'a>(&'a Dast, usize);

impl Iterator for Elements<'_> {
    type Item = NodeId;

    #[inline(never)]
    fn next(&mut self) -> Option<NodeId> {
        while self.1 < self.0.len() {
            let n = NodeId::from_index(self.1);
            self.1 += 1;
            if self.0.kind_inline(n) == NodeKind::Element {
                return Some(n);
            }
        }
        None
    }
}

/// Whether `n` is list `l`, one written after the document's nodes, or the
/// reference it holds, written just before it.
fn is_of(n: NodeId, l: NodeId) -> bool {
    n == l || l.index().checked_sub(1) == Some(n.index())
}

impl Dast {
    /// The elements, in order.
    pub(crate) fn elements(&self) -> Elements<'_> {
        Elements(self, 0)
    }

    /// The elements that write a name, each with it.
    #[inline(never)]
    pub(super) fn named_elements(&self) -> Vec<(&str, NodeId)> {
        let mut out = Vec::new();
        for n in self.elements() {
            if let Some(name) = self.written_name(n) {
                out.push((name, n));
            }
        }
        out
    }

    /// Whether an element `tag` writes `name`.
    #[inline(never)]
    pub(crate) fn writes_as(&self, tag: &str, name: &str) -> bool {
        self.elements()
            .any(|n| self.str(n) == tag && self.written_name(n) == Some(name))
    }

    /// Whether reference `n` names something in a case, or ends at the name
    /// of a `<group>` or a `<conditionalContent>`, which is the label its
    /// case shows (#4513): its type is that of what is held there.
    pub(crate) fn names_by_what_holds_it(&self, n: NodeId) -> bool {
        self.names_in_a_case(n)
            || self.kind(n) == NodeKind::Macro
                && self.macro_path(n).last().is_some_and(|&name| {
                    let name = self.strings.get(name).trim();
                    self.writes_as("group", name) || self.writes_as("conditionalContent", name)
                })
    }

    /// Whether macro `m` names something a conditional's case or a
    /// select's option holds (`$mi`, `$cc.mi`), told by name.
    pub(crate) fn names_in_a_case(&self, m: NodeId) -> bool {
        if self.kind(m) != NodeKind::Macro {
            return false;
        }
        let path = self.macro_path(m);
        let named = |n: NodeId| {
            self.written_name(n)
                .is_some_and(|name| path.iter().any(|&s| self.strings.get(s).trim() == name))
        };
        self.elements()
            .filter(|&n| self.is_in(n, &["conditionalContent", "select"]))
            .any(|n| self.holds_such(n, &named))
    }

    /// Whether an element under `n` is such.
    fn holds_such(&self, n: NodeId, such: &dyn Fn(NodeId) -> bool) -> bool {
        self.children(n)
            .iter()
            .any(|&k| self.kind(k) == NodeKind::Element && (such(k) || self.holds_such(k, such)))
    }

    /// Whether the tree has a `<conditionalContent>`.
    #[inline(never)]
    pub(super) fn has_conditional(&self) -> bool {
        self.elements().any(|n| self.str(n) == "conditionalContent")
    }

    /// What each case of `<conditionalContent>` `n` holds, but blank text and
    /// a `<setup>`, with the element that is its parent.
    #[inline(never)]
    pub(super) fn cases_hold(&self, n: NodeId) -> Vec<(NodeId, Vec<NodeId>)> {
        let kids = self.children(n).iter().copied();
        let mut cases: Vec<NodeId> = kids.filter(|&k| self.is_in(k, &["case", "else"])).collect();
        if cases.is_empty() {
            cases.push(n);
        }
        let held = |case: NodeId| {
            // The parser puts what a case holds in a group.
            let case = match self.children(case) {
                &[k] if self.is_in(k, &["group"]) && self.attrs(k).next().is_none() => k,
                _ => case,
            };
            let kids = (self.children(case).iter().copied())
                .filter(|&k| !self.is_space(k) && !self.is_in(k, &["setup"]));
            (case, kids.collect())
        };
        cases.into_iter().map(held).collect()
    }

    /// Whether `n` is an element of one of `tags`.
    #[inline(never)]
    fn is_in(&self, n: NodeId, tags: &[&str]) -> bool {
        self.kind(n) == NodeKind::Element && tags.contains(&self.str(n))
    }

    /// Whether `n` is text that shows nothing.
    #[inline(never)]
    pub(crate) fn is_space(&self, n: NodeId) -> bool {
        self.kind(n) == NodeKind::Text && self.str(n).trim().is_empty()
    }

    /// The name element `n` writes, as text.
    pub(crate) fn written_name(&self, n: NodeId) -> Option<&str> {
        self.word(n, "name")
    }

    /// Attribute `name` of element `n`, where it is text alone.
    #[inline(never)]
    pub(crate) fn word(&self, n: NodeId, name: &str) -> Option<&str> {
        match self.attr_children(self.attr_peek(n, name)?) {
            &[k] if self.kind(k) == NodeKind::Text => Some(self.str(k).trim()),
            _ => None,
        }
    }

    /// Whether attribute `a` is one reference that ends in the name of `el`.
    pub(crate) fn names_alone(&self, a: super::AttrId, el: NodeId) -> bool {
        let &[m] = self.attr_children(a) else {
            return false;
        };
        self.kind(m) == NodeKind::Macro
            && (self.macro_path(m).last())
                .is_some_and(|&s| self.written_name(el) == Some(self.strings.get(s).trim()))
    }

    /// The elements macro `m`, of one name, may name; None for a longer path.
    #[inline(never)]
    fn those_named(&self, m: NodeId, named: &[(&str, NodeId)]) -> Option<Vec<NodeId>> {
        let [name] = self.macro_path(m) else {
            return None;
        };
        let name = self.strings.get(*name).trim();
        let of_it = named.iter().filter(|(x, _)| *x == name);
        Some(of_it.map(|&(_, x)| x).collect())
    }

    /// The one element macro `m` names, of a name alone.
    pub(super) fn one_named(&self, m: NodeId, named: &[(&str, NodeId)]) -> Option<NodeId> {
        match self.those_named(m, named)?[..] {
            [x] if !self.macro_has_index(m) => Some(x),
            _ => None,
        }
    }

    /// The one element macro `m`, an item, names: of a name alone, or a
    /// conditional by a longer path (`$r[1].c`), or the one that is all an
    /// iteration holds (`$r[1]`).
    fn item_named(&self, m: NodeId, named: &[(&str, NodeId)]) -> Option<NodeId> {
        if let Some(x) = self.one_named(m, named) {
            return Some(x);
        }
        let last = self.strings.get(*self.macro_path(m).last()?).trim();
        let mut of_it = named.iter().filter(|(x, _)| *x == last);
        let (Some(&(_, x)), None) = (of_it.next(), of_it.next()) else {
            return None;
        };
        let x = match self.macro_ends_in_index(m) {
            false => x,
            true if !self.is_in(x, REPEATS) => return None,
            true => {
                let mut held = (self.children(x).iter())
                    .filter(|&&k| !self.is_space(k) && !self.is_in(k, &["setup", "_repeatSetup"]));
                match (held.next(), held.next()) {
                    (Some(&k), None) => k,
                    _ => return None,
                }
            }
        };
        self.is_in(x, &["conditionalContent"]).then_some(x)
    }

    /// Each `<slider>` bound to what one element is named, by the last name
    /// in its `bindValueTo`, and that element.
    pub(crate) fn bound_sliders(&self) -> std::sync::Arc<[(NodeId, NodeId)]> {
        let bound = |n: NodeId| {
            let a = (self.str(n) == "slider").then(|| self.attr_peek(n, "bindValueTo"))??;
            match self.attr_children(a) {
                &[m] if self.kind(m) == NodeKind::Macro => Some((n, m)),
                _ => None,
            }
        };
        let sliders: Vec<(NodeId, NodeId)> = self.elements().filter_map(bound).collect();
        if sliders.is_empty() {
            return [].into();
        }
        let named = self.named_elements();
        (sliders.into_iter())
            .filter_map(|(n, m)| {
                // Before the property it ends in (`$P.x`).
                (self.macro_path(m).iter().rev()).find_map(|&part| {
                    let name = self.strings.get(part).trim();
                    let mut of_it = named.iter().filter(|&&(x, _)| x == name);
                    match (of_it.next(), of_it.next()) {
                        (Some(&(_, to)), None) => Some((n, to)),
                        _ => None,
                    }
                })
            })
            .collect()
    }

    /// The document's own nodes, which those written after them are not.
    fn mark_document(&mut self) {
        if self.document.is_none() {
            self.document = Some(DocumentPart {
                nodes: self.len(),
                path: self.path.len(),
                hash: self.hash_all(),
            });
        }
    }

    /// The lists written for collections named in cases, if any.
    pub(crate) fn case_lists(&self) -> Option<&CaseLists> {
        self.rare.as_ref()?.case_lists.as_deref()
    }

    /// Whether `n` is a node of a list written for a collection named in
    /// cases: of no source.
    pub(crate) fn is_case_list_node(&self, n: NodeId) -> bool {
        self.case_lists().is_some_and(|c| {
            c.lists.iter().any(|&(_, l)| is_of(n, l))
                || (c.wholes.iter()).any(|w| w.cases.iter().any(|&(l, _)| is_of(n, l)))
        })
    }

    /// Whether `n` is a node of a list made of the whole of what a case
    /// holds, which has no items while no case is shown (CHOICES-1.8),
    /// where a list that a case names is one blank (CHOICES-1.5).
    pub(crate) fn is_whole_case_list(&self, n: NodeId) -> bool {
        self.case_lists()
            .is_some_and(|c| (c.wholes.iter()).any(|w| w.cases.iter().any(|&(l, _)| is_of(n, l))))
    }

    /// The reference written in the document that list node `n`
    /// ([`Dast::is_case_list_node`]) was written for: where what is wrong
    /// with it is told.
    pub(crate) fn case_list_read(&self, n: NodeId) -> Option<NodeId> {
        let made = self.case_lists()?;
        // One in a case of another is read by the list made there.
        let mut read = None;
        while let Some(w) = (made.wholes.iter())
            .find(|w| (w.cases.iter()).any(|&(l, _)| is_of(read.unwrap_or(n), l)))
        {
            read = Some(w.reads[0]);
        }
        if read.is_some() {
            return read;
        }
        let (path, _) = made.lists.iter().find(|&&(_, l)| is_of(n, l))?;
        made.reads
            .iter()
            .copied()
            .find(|&m| self.macro_path(m).ends_with(path))
    }

    /// The references a list reads whose last name is a collection's that
    /// a case or an option may hold, and the paths they may name one by
    /// there. None for a document with none, or with its lists written.
    pub(crate) fn case_list_reads(&self) -> Option<(Vec<NodeId>, Vec<Vec<StrId>>)> {
        if self.case_lists().is_some() {
            return None;
        }
        if !self
            .elements()
            .any(|n| matches!(self.str(n), "conditionalContent" | "select"))
        {
            return None;
        }
        let collections: Vec<&str> = self
            .elements()
            .filter(|&n| COLLECTIONS.contains(&self.str(n)))
            .filter_map(|n| self.written_name(n))
            .collect();
        let mut paths = self.ordered_paths();
        if collections.is_empty() && paths.is_empty() {
            return None;
        }
        let mut reads = Vec::new();
        for n in self.elements() {
            // What reads a list: a list, an operator, or a value, which
            // tells that a list is not one.
            if self.str(n) != "list"
                && !ComponentType::from_tag(self.str(n)).is_some_and(|ty| {
                    crate::components::values::list::holds_sources(ty)
                        || ty.list_entry().is_some()
                        || PropType::Is(ty).value_kind().is_some()
                })
            {
                continue;
            }
            // A `copy` holds the case shown when it is made, which these
            // lists don't (COPIES-1.1).
            let extended = self
                .attr_peek(n, "extend")
                .filter(|_| self.copy_kind(n).is_some_and(|k| !k.unlinked()))
                .map_or(&[][..], |a| self.attr_children(a));
            for &m in self.children(n).iter().chain(extended) {
                if self.kind(m) != NodeKind::Macro {
                    continue;
                }
                let names = self.macro_path(m);
                let parts: Vec<PathPart> = self.macro_parts(m).collect();
                let whole = |i: usize| self.part_indices(parts[i]).next().is_none();
                let last = names.len() - 1;
                if !whole(last) || !collections.contains(&self.strings.get(names[last]).trim()) {
                    continue;
                }
                reads.push(m);
                for i in (0..names.len()).rev().take_while(|&i| whole(i)) {
                    let path = names[i..].to_vec();
                    if !paths.contains(&path) {
                        paths.push(path);
                    }
                }
            }
        }
        (!paths.is_empty()).then_some((reads, paths))
    }

    /// The names a reference goes through a conditional or a select by
    /// (`x` of `$cc.x`) that a sort or a shuffle has, or a group of one
    /// reference (`<group name="x">$s</group>`), and what those references
    /// name, a few groups deep: a list of each is what the name reads
    /// beside another case's list.
    fn ordered_paths(&self) -> Vec<Vec<StrId>> {
        let mut paths: Vec<Vec<StrId>> = Vec::new();
        // The named sorts, and the named groups with what each names.
        let mut named: Vec<(&str, Option<StrId>)> = Vec::new();
        for n in self.elements() {
            let tag = self.str(n);
            if !matches!(tag, "sort" | "shuffle" | "collect" | "group") {
                continue;
            }
            let Some(name) = self.written_name(n) else {
                continue;
            };
            let holds = match tag {
                "group" => match self.one_reference(n) {
                    Some(name) => Some(name),
                    None => continue,
                },
                _ => None,
            };
            named.push((name, holds));
        }
        if named.is_empty() {
            return paths;
        }
        let mut open: Vec<StrId> = NodeId::below(self.len())
            .filter(|&n| self.kind(n) == NodeKind::Macro)
            .flat_map(|m| self.macro_path(m).iter().skip(1).copied())
            .filter(|&name| {
                let written = self.strings.get(name).trim();
                named.iter().any(|&(x, _)| x == written)
            })
            .collect();
        while let Some(name) = open.pop() {
            let path = vec![name];
            if paths.contains(&path) {
                continue;
            }
            paths.push(path);
            let written = self.strings.get(name).trim();
            open.extend(
                (named.iter().filter(|(x, _)| *x == written)).filter_map(|&(_, held)| held),
            );
        }
        paths
    }

    /// The name of the one reference element `n` holds, with nothing else
    /// written in it (`<group>$s</group>`).
    fn one_reference(&self, n: NodeId) -> Option<StrId> {
        let mut held = (self.children(n).iter()).filter(|&&c| !self.is_space(c));
        let (Some(&m), None) = (held.next(), held.next()) else {
            return None;
        };
        if self.kind(m) != NodeKind::Macro || self.macro_has_index(m) {
            return None;
        }
        match self.macro_path(m) {
            &[name] => Some(name),
            _ => None,
        }
    }

    /// Write, after the document's nodes, a `<list extend="$x"/>` for each
    /// path of [`Dast::case_list_reads`]. The version hash stays the
    /// document's.
    pub(crate) fn append_case_lists(&mut self) {
        let wholes = self.whole_cases();
        let (reads, paths) = match self.case_list_reads() {
            Some(found) => found,
            None if wholes.is_empty() => return,
            None => Default::default(),
        };
        let (mut copied, mut operands) = (Vec::new(), Vec::new());
        for n in self.elements() {
            if let Some(a) = self.attr_peek(n, "copy") {
                copied.extend_from_slice(self.attr_children(a));
            }
            let tag = self.str(n);
            if READS_ITEMS.contains(&tag) || VALUES.contains(&tag) {
                operands.extend_from_slice(self.children(n));
            }
            if LISTS.contains(&tag)
                && let Some(a) = self.attr_peek(n, "extend")
            {
                operands.extend_from_slice(self.attr_children(a));
            }
        }
        operands.retain(|&n| self.kind(n) == NodeKind::Macro);
        self.mark_document();
        let mut b = DastWriter::resume(std::mem::take(self));
        let (list, extend) = (b.intern("list"), b.intern("extend"));
        let lists = paths
            .into_iter()
            .map(|path| {
                let m = b.macro_(path.iter().map(|&s| (s, Vec::new())).collect());
                let l = b.element(list, vec![(extend, vec![m])], &[]);
                (path, l)
            })
            .collect();
        let mut made: Vec<WholeCases> = Vec::with_capacity(wholes.len());
        for (choice, reads, cases) in wholes {
            let held = format!("..={}", choice.index());
            let name = b.intern(&held);
            let cases = cases
                .into_iter()
                .map(|h| {
                    let (kid, by_name) = match h {
                        Held::Nothing => (None, false),
                        _ => (Some(b.macro_(vec![(name, Vec::new())])), true),
                    };
                    // The inner conditional is read whole there.
                    if let (Held::Cases(inner), Some(m)) = (h, kid)
                        && let Some(w) = made.iter_mut().find(|w| w.choice == inner)
                    {
                        w.reads.push(m);
                    }
                    (b.element(list, Vec::new(), kid.as_slice()), by_name)
                })
                .collect();
            made.push(WholeCases {
                choice,
                reads,
                held,
                cases,
            });
        }
        *self = b.dast;
        self.rare_mut().case_lists = Some(Box::new(CaseLists {
            reads,
            lists,
            copied,
            operands,
            wholes: made,
        }));
    }

    /// The conditionals read whole as lists ([`WholeCases`]), those in a
    /// case of one before it, each with the references that read it and what
    /// its cases hold.
    fn whole_cases(&self) -> Vec<(NodeId, Vec<NodeId>, Vec<Held>)> {
        let mut out = Vec::new();
        if self.case_lists().is_some() {
            return out;
        }
        if !self.has_conditional() {
            return out;
        }
        let named = self.named_elements();
        let written = self.elements().any(|n| {
            self.is_in(n, &["updateValue"])
                || self.is_in(n, &["mathInput"]) && self.says_list(n) == Some(true)
        });
        for n in self.elements() {
            // In a math, only what is in brackets is its items (LISTS-2.9).
            let in_math = self.is_in(n, &["math", "number"]);
            let read = match self.str(n) {
                "evaluate" => self
                    .attr_peek(n, "input")
                    .map_or(&[][..], |a| self.attr_children(a)),
                _ if in_math || self.is_in(n, READS_ITEMS) => self.children(n),
                _ => continue,
            };
            let mut depth = 0;
            for &m in read {
                if self.kind(m) == NodeKind::Text {
                    for c in self.str(m).bytes() {
                        depth += i32::from(matches!(c, b'(' | b'[' | b'{'))
                            - i32::from(matches!(c, b')' | b']' | b'}'));
                    }
                }
                if in_math && depth <= 0 {
                    continue;
                }
                if self.kind(m) != NodeKind::Macro {
                    continue;
                }
                let Some(x) = self.one_named(m, &named) else {
                    continue;
                };
                let x = self.held_by_groups(x, &named);
                if !self.is_in(x, &["conditionalContent"]) || self.is_function_macro(m) {
                    continue;
                }
                if let Some(at) = out.iter().position(|(y, ..)| *y == x) {
                    let (_, reads, _): &mut (NodeId, Vec<NodeId>, Vec<Held>) = &mut out[at];
                    reads.push(m);
                    continue;
                }
                let Some(held) = self.held_by_cases(x) else {
                    continue;
                };
                // Values, or lists of one length, are read as they are, those
                // but where a list may be written whole (ACTIONS-1.4, #4273).
                if held.iter().all(|&h| h == Held::Value)
                    || !written
                        && matches!(held[0], Held::List(Some(_)))
                        && held.iter().all(|h| *h == held[0])
                {
                    continue;
                }
                if self.add_inner_cases(&held, &mut out) {
                    out.push((x, vec![m], held));
                }
            }
        }
        out
    }

    /// Adds the conditionals among `held`, and those in their cases first;
    /// false where one holds what no list is made of.
    fn add_inner_cases(
        &self,
        held: &[Held],
        out: &mut Vec<(NodeId, Vec<NodeId>, Vec<Held>)>,
    ) -> bool {
        for &h in held {
            let Held::Cases(x) = h else { continue };
            if out.iter().any(|(y, ..)| *y == x) {
                continue;
            }
            let Some(inner) = self.held_by_cases(x) else {
                return false;
            };
            if !self.add_inner_cases(&inner, out) {
                return false;
            }
            out.push((x, Vec::new(), inner));
        }
        true
    }

    /// What each case of `<conditionalContent>` `n` holds; None where one
    /// holds several components, or what is no value.
    fn held_by_cases(&self, n: NodeId) -> Option<Vec<Held>> {
        if self.copy_kind(n).is_some() {
            return None;
        }
        let mut out = Vec::new();
        for (_, kids) in self.cases_hold(n) {
            out.push(match kids[..] {
                [] => Held::Nothing,
                [k] if self.is_in(k, VALUES) => Held::Value,
                [k] if self.is_in(k, LISTS) => Held::List(match self.children(k) {
                    &[text] if self.kind(text) == NodeKind::Text => {
                        Some(crate::components::values::list::split_pieces(self.str(text)).len())
                    }
                    _ => None,
                }),
                [k] if self.is_in(k, &["conditionalContent"]) => Held::Cases(k),
                _ => return None,
            });
        }
        Some(out)
    }

    /// The conditionals among other items of a list, or of a tag that reads
    /// its children as one, written there or by name, which show as many
    /// values as the case shown has (CHOICES-1.8), and what each case of one
    /// holds, where a list of it makes the cases alike: each its parent,
    /// itself, what an error in its list is marked at, and what it is put in.
    fn shown_items(&self) -> Vec<(NodeId, NodeId, NodeId, Made)> {
        if !self.has_conditional() {
            return Vec::new();
        }
        let named = self.named_elements();
        let (mut out, mut made) = (Vec::new(), Vec::new());
        for n in self.elements().filter(|&n| self.is_in(n, READS_ITEMS)) {
            // A list of it alone is read as what it shows.
            let written = self.children(n).iter().filter(|&&k| !self.is_space(k));
            let alone = self.is_in(n, LISTS) && written.count() == 1;
            // What orders or pairs its items has those a repeat shows, a
            // list of them (#5955).
            let pairs = !self.is_in(n, LISTS) && !self.is_in(n, REDUCES);
            for &k in self.children(n) {
                let repeat = match self.kind(k) {
                    _ if !pairs => None,
                    NodeKind::Macro => self.one_named(k, &named),
                    _ => Some(k),
                };
                if repeat.is_some_and(|r| {
                    self.is_in(r, REPEATS)
                        && self
                            .children(r)
                            .iter()
                            .any(|&c| self.is_in(c, &["conditionalContent"]) && !self.always(c))
                }) {
                    out.push((n, k, k, Made::List(None)));
                    continue;
                }
                let choice = match self.kind(k) {
                    NodeKind::Element => k,
                    NodeKind::Macro => {
                        let Some(x) = self.item_named(k, &named) else {
                            continue;
                        };
                        if self.is_function_macro(k) {
                            continue;
                        }
                        x
                    }
                    _ => continue,
                };
                let choice = self.held_by_groups(choice, &named);
                if self.str(choice) != "conditionalContent" {
                    continue;
                }
                let typed = self.typed_list(n);
                // A list of points reads them itself, a sort or a shuffle those
                // of a list, but one by a property.
                let orders = self.is_in(n, COLLECTIONS);
                let tuples = match typed {
                    Some("math") => TUPLES,
                    None if orders && self.attr_peek(n, "sortByProp").is_none() => &TUPLES[..1],
                    None if !orders && !self.is_in(n, LISTS) => TUPLES,
                    _ => &[],
                };
                let (shows, held) = self.shows(choice, &named, typed.is_some(), tuples);
                if shows != Shows::Any {
                    continue;
                }
                // Points and vectors as the tuples they are there.
                let tuple = !orders && held.iter().any(|&(_, x)| self.is_in(x, TUPLES));
                // A case that is a reference to a value is an extend of it.
                let values: Vec<_> = held
                    .iter()
                    .filter_map(|&(case, x)| Some((case, x, self.value_named(x, &named)?)))
                    .collect();
                if values.len() == held.len()
                    || held.iter().all(|&(_, x)| {
                        self.value_named(x, &named).is_some() || self.is_in(x, VALUES)
                    })
                {
                    if !values.is_empty() && !made.contains(&choice) {
                        made.push(choice);
                        out.extend(
                            (values.into_iter())
                                .map(|(case, x, tag)| (case, x, x, Made::Extend(tag))),
                        );
                    }
                    // One value whatever is shown is an item as it is.
                    if !alone && !self.always(choice) {
                        out.push((n, k, k, Made::List(None)));
                    }
                    continue;
                }
                // Cases that are read alike only as lists: each made one,
                // where no name reads the conditional, or each is a list to
                // it already. Else it is refused where it is read.
                if self.differ(&held) {
                    // One by name whose every case is a list by name is
                    // read through them too (#4273).
                    if alone
                        && choice != k
                        && !matches!(held[..], [(_, x)] if self.is_a_list(x, &named))
                        && !held.iter().all(|&(_, x)| self.is_values_by_name(x, &named))
                    {
                        continue;
                    }
                    if self.named_somewhere(choice)
                        && !held.iter().all(|&(_, x)| self.is_values_by_name(x, &named))
                    {
                        continue;
                    }
                    if !made.contains(&choice) {
                        made.push(choice);
                        // A list of its own there is one as it is, which a
                        // write may give any count (ACTIONS-1.4).
                        let own = |x| self.is_in(x, LISTS) && self.extend_attr_count(x) == 0;
                        let held = held.into_iter().filter(|&(_, x)| !own(x));
                        out.extend(held.map(|(case, x)| {
                            // Text is an entry of the list's own type.
                            let text = self.kind(x) == NodeKind::Text;
                            (
                                case,
                                x,
                                x,
                                Made::List(text.then(|| self.typed_list(n)).flatten()),
                            )
                        }));
                    }
                }
                if !alone {
                    out.push((n, k, k, Made::List(tuple.then_some("math"))));
                }
            }
        }
        out
    }

    /// What element `n` stands for where it is a group of one component or
    /// one reference by name, and so on through those it holds (LISTS-2.4).
    pub(super) fn held_by_groups(&self, mut n: NodeId, named: &[(&str, NodeId)]) -> NodeId {
        for _ in 0..64 {
            if !self.is_in(n, &["group"])
                || self.copy_kind(n).is_some()
                || self.attr_peek(n, "hide").is_some()
            {
                break;
            }
            let mut held = (self.children(n).iter()).filter(|&&k| !self.is_space(k));
            let (Some(&k), None) = (held.next(), held.next()) else {
                break;
            };
            let at = match self.kind(k) {
                NodeKind::Element => Some(k),
                NodeKind::Macro if !self.is_function_macro(k) => self.one_named(k, named),
                _ => None,
            };
            let Some(at) = at else { break };
            n = at;
        }
        n
    }

    /// Whether what a conditional's cases hold, `held`, is read alike only as
    /// lists: a reference, a list made from another, or a value in one case
    /// and a list in another.
    fn differ(&self, held: &[(NodeId, NodeId)]) -> bool {
        let list = |x: NodeId| self.is_in(x, LISTS);
        held.iter().any(|&(_, x)| {
            matches!(self.kind(x), NodeKind::Macro | NodeKind::Text)
                || self.is_in(x, &["conditionalContent"])
                || list(x) != list(held[0].1)
                || self.extend_attr_count(x) > 0
        })
    }

    /// Whether each case of `<conditionalContent>` `n` holds one value
    /// written there, or nothing.
    fn holds_values(&self, n: NodeId) -> bool {
        self.held_by_cases(n)
            .is_some_and(|held| (held.iter()).all(|h| matches!(h, Held::Nothing | Held::Value)))
    }

    /// Whether `x` is one value written there, or a reference to one by its
    /// name.
    pub(super) fn is_value(&self, x: NodeId, named: &[(&str, NodeId)]) -> bool {
        self.is_in(x, VALUES) || self.value_named(x, named).is_some()
    }

    /// The tag of the value `x` is a reference to by its name, that of an
    /// input's among them.
    fn value_named(&self, x: NodeId, named: &[(&str, NodeId)]) -> Option<&'static str> {
        if self.kind(x) != NodeKind::Macro {
            return None;
        }
        let y = self.one_named(x, named)?;
        match self.str(y) {
            "mathInput" if self.says_list(y) != Some(true) => Some("math"),
            "textInput" => Some("text"),
            "booleanInput" => Some("boolean"),
            tag => VALUES[..4].iter().copied().find(|v| *v == tag),
        }
    }

    /// Whether `<conditionalContent>` `n` always shows a case: the parser
    /// writes an `<else>` as a case of no condition.
    pub(super) fn always(&self, n: NodeId) -> bool {
        self.children(n).iter().any(|&k| {
            self.kind(k) == NodeKind::Element
                && (self.str(k) == "else"
                    || self.str(k) == "case" && self.attr_peek(k, "condition").is_none())
        })
    }

    /// Whether `x` is a value list, or a reference to one, or to a list
    /// input, by its name.
    fn is_a_list(&self, x: NodeId, named: &[(&str, NodeId)]) -> bool {
        if self.kind(x) != NodeKind::Macro {
            return self.is_in(x, LISTS);
        }
        !self.macro_has_index(x)
            && self.those_named(x, named).is_some_and(|of| {
                !of.is_empty()
                    && of.iter().all(|&y| {
                        self.is_in(y, LISTS)
                            || self.is_in(y, &["mathInput"]) && self.says_list(y) == Some(true)
                    })
            })
    }

    /// Whether `x` is a list ([`Self::is_a_list`]), or a reference to a
    /// `<sequence>`, a list of values too.
    fn is_values_by_name(&self, x: NodeId, named: &[(&str, NodeId)]) -> bool {
        self.is_a_list(x, named)
            || self.kind(x) == NodeKind::Macro
                && !self.macro_has_index(x)
                && self.those_named(x, named).is_some_and(|of| {
                    !of.is_empty() && of.iter().all(|&y| self.is_in(y, &["sequence"]))
                })
    }

    /// Whether macro `m` may stand for a value or a list of values, by what
    /// its first name is.
    fn may_be_values(&self, m: NodeId, named: &[(&str, NodeId)]) -> bool {
        self.those_named(m, named).is_none_or(|of| {
            of.iter().all(|&x| {
                // Every list reads items.
                self.is_in(x, VALUES)
                    || self.is_in(x, READS_ITEMS)
                    || self.is_in(x, &["mathInput", "textInput", "booleanInput"])
                    // A list of values too (#4273).
                    || self.is_in(x, &["sequence"])
            })
        })
    }

    /// The type of the items of list element `n`, by its tag or its `type`.
    fn typed_list(&self, n: NodeId) -> Option<&'static str> {
        let ty = match self.str(n) {
            "list" => self.word(n, "type")?,
            "numberList" => "number",
            "mathList" => "math",
            "textList" => "text",
            "booleanList" => "boolean",
            _ => return None,
        };
        VALUES[..4].iter().copied().find(|v| *v == ty)
    }

    /// Whether element `n` has a name some reference mentions.
    fn named_somewhere(&self, n: NodeId) -> bool {
        self.attr_peek(n, "name").is_some()
            && (self.written_name(n)).is_none_or(|name| self.mentions_part(name))
    }

    /// The groups that hold nothing beside other items, each with its
    /// parent: none of a list's items (LISTS-2.4).
    fn empty_items(&self) -> Vec<(NodeId, NodeId)> {
        let mut out = Vec::new();
        for n in self.elements() {
            if !self.is_in(n, READS_ITEMS) {
                continue;
            }
            let empty = |&k: &NodeId| {
                self.is_in(k, &["group"])
                    && self.children(k).iter().all(|&k| self.is_space(k))
                    && self.copy_kind(k).is_none()
                    && !self.named_somewhere(k)
            };
            let kids = self.children(n);
            // Of several alone, one stays: the list has pieces, which show
            // nothing, and keeps its count of none (ACTIONS-1.4).
            let kept = usize::from(!kids.iter().any(|k| !self.is_space(*k) && !empty(k)));
            out.extend(kids.iter().filter(|k| empty(k)).skip(kept).map(|&k| (n, k)));
        }
        out
    }

    /// What `<conditionalContent>` `n` shows, with what each of its cases
    /// that holds something holds, and that one's parent.
    /// `typed` where text in a case is an entry of a list's type, and
    /// `tuples` the tags of a point that is one value there, a tuple.
    fn shows(
        &self,
        n: NodeId,
        named: &[(&str, NodeId)],
        typed: bool,
        tuples: &[&str],
    ) -> (Shows, Vec<(NodeId, NodeId)>) {
        let mut one = self.always(n);
        let cases = self.cases_hold(n);
        let mut each = Vec::with_capacity(cases.len());
        for (case, held) in cases {
            match held[..] {
                [] => one = false,
                [k] if self.is_in(k, VALUES) || self.is_in(k, LISTS) || self.is_in(k, tuples) => {
                    one &= !self.is_in(k, LISTS);
                    each.push((case, k));
                }
                [k] if self.kind(k) == NodeKind::Macro && self.may_be_values(k, named) => {
                    one = false;
                    each.push((case, k));
                }
                // A conditional of values, which may show none of them.
                [k] if self.is_in(k, &["conditionalContent"]) && self.holds_values(k) => {
                    one = false;
                    each.push((case, k));
                }
                [k] if self.kind(k) == NodeKind::Text
                    && typed
                    && crate::components::values::list::split_pieces(self.str(k).trim()).len()
                        == 1 =>
                {
                    one = false;
                    each.push((case, k));
                }
                _ => return (Shows::Other, Vec::new()),
            }
        }
        (if one { Shows::One } else { Shows::Any }, each)
    }

    /// The tree with each of [`Dast::shown_items`] in a `<list>` of its own,
    /// which its parent joins as one written there, and each of
    /// [`Dast::considered_lists`] in one, which is a response. None where there is none.
    pub(crate) fn with_shown_items(&self) -> Option<Dast> {
        if self.shown_lists().is_some() {
            return None;
        }
        let extends = self.extends_any_number();
        if extends.is_empty() {
            return self.items_in_lists();
        }
        let mut b = DastWriter::resume(self.clone());
        b.dast.mark_document();
        let space = b.intern(" ");
        for (n, a) in extends {
            let m = self.attr_children(a)[0];
            b.dast.move_past(n, a);
            // Apart from what is written after it.
            let kids = [&[m, b.leaf(NodeKind::Text, space)], self.children(n)].concat();
            b.set_children(n, &kids);
        }
        let made = b.dast;
        Some(made.items_in_lists().unwrap_or(made))
    }

    /// The lists of values or points made from a conditional that may show
    /// nothing, or a list (`<list extend="$cc"/>`, #4457), each with that attribute: read as
    /// `<list>$cc</list>`, before what is written in it (REFERENCES-2.2,
    /// REFERENCES-1.9), and empty while nothing is shown (VALUES-1.2).
    fn extends_any_number(&self) -> Vec<(NodeId, super::AttrId)> {
        if !self.has_conditional() {
            return Vec::new();
        }
        let named = self.named_elements();
        let made_from = |n: NodeId| {
            let a = self.attr_peek(n, "extend")?;
            let &[m] = self.attr_children(a) else {
                return None;
            };
            if self.copy_kind(n).is_none_or(|k| k.unlinked())
                || self.extend_attr_count(n) > 1
                || self.kind(m) != NodeKind::Macro
                || self.is_function_macro(m)
            {
                return None;
            }
            let mut of = self.one_named(m, &named)?;
            // A group of one stands for it (LISTS-2.4).
            while self.is_in(of, &["group"]) && self.copy_kind(of).is_none() {
                let mut held = self.children(of).iter().filter(|&&k| !self.is_space(k));
                let (Some(&x), None) = (held.next(), held.next()) else {
                    return None;
                };
                of = x;
            }
            if !self.is_in(of, &["conditionalContent"]) || self.copy_kind(of).is_some() {
                return None;
            }
            let cases = self.cases_hold(of);
            let one = |k: NodeId| {
                self.is_in(k, VALUES) || self.is_in(k, &["point"]) || self.is_in(k, LISTS)
            };
            let any = !self.always(of)
                || (cases.iter()).any(|(_, held)| held.iter().all(|&k| self.is_in(k, LISTS)));
            (any && cases.iter().any(|(_, held)| !held.is_empty())
                && (cases.iter()).all(|(_, held)| match held[..] {
                    [] => true,
                    [k] => one(k),
                    _ => false,
                }))
            .then_some((n, a))
        };
        self.elements()
            .filter(|&n| self.is_in(n, LISTS))
            .filter_map(made_from)
            .collect()
    }

    /// [`Self::with_shown_items`], of what is written in each list.
    fn items_in_lists(&self) -> Option<Dast> {
        let (mut items, empty) = (self.shown_items(), self.empty_items());
        let considered = self.considered_lists();
        items.extend((considered.into_iter()).map(|(n, k, ty)| (n, k, k, Made::List(ty))));
        if items.is_empty() && empty.is_empty() {
            return None;
        }
        let mut made = self.clone();
        made.mark_document();
        for (parent, item) in empty {
            made.remove_child(parent, item);
        }
        let mut b = DastWriter::resume(made);
        let list = b.intern("list");
        let lists: Vec<(NodeId, NodeId, NodeId, NodeId)> = items
            .into_iter()
            .map(|(parent, item, at, made)| {
                let l = match made {
                    Made::List(ty) => {
                        let attrs = ty.map_or_else(Vec::new, |ty| {
                            let (name, ty) = (b.intern("type"), b.intern(ty));
                            vec![(name, vec![b.leaf(NodeKind::Text, ty)])]
                        });
                        b.element(list, attrs, &[item])
                    }
                    Made::Extend(tag) => {
                        let (tag, name) = (b.intern(tag), b.intern("extend"));
                        b.element(tag, vec![(name, vec![item])], &[])
                    }
                };
                (parent, item, l, at)
            })
            .collect();
        let mut made = b.dast;
        for &(parent, item, l, _) in &lists {
            made.replace_child(parent, item, l);
        }
        made.rare_mut().shown_lists = lists.into_iter().map(|(_, _, l, at)| (l, at)).collect();
        Some(made)
    }

    /// The lists made around conditionals ([`Dast::with_shown_items`]), each
    /// with what it holds.
    fn shown_lists(&self) -> Option<&[(NodeId, NodeId)]> {
        let lists = &self.rare.as_ref()?.shown_lists[..];
        (!lists.is_empty()).then_some(lists)
    }

    /// The conditional, or the reference to one, that list node `n` was made
    /// around, if it was.
    pub(crate) fn shown_list_item(&self, n: NodeId) -> Option<NodeId> {
        self.shown_lists()?
            .iter()
            .find(|&&(l, _)| l == n)
            .map(|&(_, item)| item)
    }
}
