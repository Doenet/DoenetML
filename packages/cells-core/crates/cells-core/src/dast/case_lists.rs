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

/// The tags of one value.
const VALUES: &[&str] = &["number", "math", "text", "boolean", "integer"];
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

impl Dast {
    /// Whether `n` is an element of one of `tags`.
    #[inline(never)]
    fn is_in(&self, n: NodeId, tags: &[&str]) -> bool {
        self.kind(n) == NodeKind::Element && tags.contains(&self.str(n))
    }

    /// Whether `n` is text that shows nothing.
    #[inline(never)]
    fn is_space(&self, n: NodeId) -> bool {
        self.kind(n) == NodeKind::Text && self.str(n).trim().is_empty()
    }

    /// The name element `n` writes, as text.
    #[inline(never)]
    pub(super) fn written_name(&self, n: NodeId) -> Option<&str> {
        match self.attr_children(self.attr_peek(n, "name")?) {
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
    fn one_named(&self, m: NodeId, named: &[(&str, NodeId)]) -> Option<NodeId> {
        match self.those_named(m, named)?[..] {
            [x] if !self.macro_has_index(m) => Some(x),
            _ => None,
        }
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
            // Each is its reference, then the list.
            let of = |l: NodeId| n == l || n.index() + 1 == l.index();
            c.lists.iter().any(|&(_, l)| of(l))
                || (c.wholes.iter()).any(|w| w.cases.iter().any(|&(l, _)| of(l)))
        })
    }

    /// The reference written in the document that list node `n`
    /// ([`Dast::is_case_list_node`]) was written for: where what is wrong
    /// with it is told.
    pub(crate) fn case_list_read(&self, n: NodeId) -> Option<NodeId> {
        let made = self.case_lists()?;
        let of = |l: NodeId| n == l || n.index() + 1 == l.index();
        let mut whole = made.wholes.iter();
        if let Some(mut w) = whole.find(|w| w.cases.iter().any(|&(l, _)| of(l))) {
            // One in a case of another is read by the list made there.
            while let Some(outer) = (made.wholes.iter())
                .find(|o| (o.cases.iter()).any(|&(l, _)| w.reads[0].index() + 1 == l.index()))
            {
                w = outer;
            }
            return Some(w.reads[0]);
        }
        let (path, _) = made
            .lists
            .iter()
            .find(|&&(_, l)| n == l || n.index() + 1 == l.index())?;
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
        let nodes = || NodeId::below(self.len()).filter(|&n| self.kind(n) == NodeKind::Element);
        if !nodes().any(|n| matches!(self.str(n), "conditionalContent" | "select")) {
            return None;
        }
        let collections: Vec<&str> = nodes()
            .filter(|&n| match self.str(n) {
                "repeat" | "repeatForSequence" | "select" | "collect" => true,
                // One whose count a value may give.
                "sequence" => ["length", "from", "to", "step"].iter().any(|name| {
                    self.attr_peek(n, name).is_some_and(|a| {
                        (self.attr_children(a).iter()).any(|&k| self.kind(k) != NodeKind::Text)
                    })
                }),
                _ => false,
            })
            .filter_map(|n| self.written_name(n))
            .collect();
        let mut paths = self.ordered_paths();
        if collections.is_empty() && paths.is_empty() {
            return None;
        }
        let mut reads = Vec::new();
        for n in nodes() {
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
        for n in NodeId::below(self.len()).filter(|&n| self.kind(n) == NodeKind::Element) {
            let tag = self.str(n);
            if !matches!(tag, "sort" | "shuffle" | "group") {
                continue;
            }
            let Some(&[k]) = self.attr_peek(n, "name").map(|a| self.attr_children(a)) else {
                continue;
            };
            if self.kind(k) != NodeKind::Text {
                continue;
            }
            let holds = match tag {
                "group" => match self.one_reference(n) {
                    Some(name) => Some(name),
                    None => continue,
                },
                _ => None,
            };
            named.push((self.str(k).trim(), holds));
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
        let mut held = (self.children(n).iter())
            .filter(|&&c| self.kind(c) != NodeKind::Text || !self.str(c).trim().is_empty());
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
        let copied = NodeId::below(self.len())
            .filter(|&n| self.kind(n) == NodeKind::Element)
            .filter_map(|n| self.attr_peek(n, "copy"))
            .flat_map(|a| self.attr_children(a).to_vec())
            .collect();
        let operands = NodeId::below(self.len())
            .filter(|&n| self.kind(n) == NodeKind::Element)
            .flat_map(|n| {
                let tag = self.str(n);
                let reads = READS_ITEMS.contains(&tag) || VALUES.contains(&tag);
                let children = reads.then(|| self.children(n));
                let extended = (LISTS.contains(&tag).then(|| self.attr_peek(n, "extend")))
                    .flatten()
                    .map(|a| self.attr_children(a));
                children.into_iter().chain(extended).flatten().copied()
            })
            .filter(|&n| self.kind(n) == NodeKind::Macro)
            .collect();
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

    /// Whether [`Dast::append_case_lists`] writes any.
    pub(crate) fn has_case_lists_to_write(&self) -> bool {
        self.case_list_reads().is_some() || !self.whole_cases().is_empty()
    }

    /// The conditionals read whole as lists ([`WholeCases`]), those in a
    /// case of one before it, each with the references that read it and what
    /// its cases hold.
    fn whole_cases(&self) -> Vec<(NodeId, Vec<NodeId>, Vec<Held>)> {
        let mut out = Vec::new();
        if self.case_lists().is_some() {
            return out;
        }
        let nodes = || NodeId::below(self.len()).filter(|&n| self.kind(n) == NodeKind::Element);
        if !nodes().any(|n| self.str(n) == "conditionalContent") {
            return out;
        }
        let named: Vec<(&str, NodeId)> = nodes()
            .filter_map(|n| Some((self.written_name(n)?, n)))
            .collect();
        for n in nodes() {
            let read = match self.str(n) {
                "evaluate" => self
                    .attr_peek(n, "input")
                    .map_or(&[][..], |a| self.attr_children(a)),
                _ if self.is_in(n, READS_ITEMS) => self.children(n),
                _ => continue,
            };
            for &m in read {
                if self.kind(m) != NodeKind::Macro {
                    continue;
                }
                let Some(x) = self.one_named(m, &named) else {
                    continue;
                };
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
                // Values, or lists of one length, are read as they are.
                if held.iter().all(|&h| h == Held::Value)
                    || matches!(held[0], Held::List(Some(_))) && held.iter().all(|h| *h == held[0])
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
            let kids: Vec<NodeId> = (self.children(case).iter().copied())
                .filter(|&k| !self.is_space(k) && !self.is_in(k, &["setup"]))
                .collect();
            Some(match kids[..] {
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
            })
        };
        cases.into_iter().map(held).collect()
    }

    /// The conditionals among other items of a list, or of a tag that reads
    /// its children as one, written there or by name, which show as many
    /// values as the case shown has (CHOICES-1.8), and what each case of one
    /// holds, where a list of it makes the cases alike: each its parent,
    /// itself, what an error in its list is marked at, and what it is put in.
    fn shown_items(&self) -> Vec<(NodeId, NodeId, NodeId, Made)> {
        let nodes = || NodeId::below(self.len()).filter(|&n| self.kind(n) == NodeKind::Element);
        if !nodes().any(|n| self.str(n) == "conditionalContent") {
            return Vec::new();
        }
        let named: Vec<(&str, NodeId)> = nodes()
            .filter_map(|n| Some((self.written_name(n)?, n)))
            .collect();
        let (mut out, mut made) = (Vec::new(), Vec::new());
        for n in nodes().filter(|&n| self.is_in(n, READS_ITEMS)) {
            // A list of it alone is read as what it shows.
            let written = self.children(n).iter().filter(|&&k| !self.is_space(k));
            let alone = self.is_in(n, LISTS) && written.count() == 1;
            for &k in self.children(n) {
                let choice = match self.kind(k) {
                    NodeKind::Element => k,
                    NodeKind::Macro => {
                        let Some(x) = self.one_named(k, &named) else {
                            continue;
                        };
                        if self.is_function_macro(k) {
                            continue;
                        }
                        x
                    }
                    _ => continue,
                };
                if self.str(choice) != "conditionalContent" {
                    continue;
                }
                let (shows, held) = self.shows(choice, &named, self.typed_list(n).is_some());
                if shows != Shows::Any {
                    continue;
                }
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
                    if alone && choice != k {
                        continue;
                    }
                    if self.named_somewhere(choice)
                        && !held.iter().all(|&(_, x)| self.is_a_list(x, &named))
                    {
                        continue;
                    }
                    if !made.contains(&choice) {
                        made.push(choice);
                        out.extend(held.into_iter().map(|(case, x)| {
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
                    out.push((n, k, k, Made::List(None)));
                }
            }
        }
        out
    }

    /// Whether what a conditional's cases hold, `held`, is read alike only as
    /// lists: a reference, a list made from another, or a value in one case
    /// and a list in another.
    fn differ(&self, held: &[(NodeId, NodeId)]) -> bool {
        let list = |x: NodeId| self.is_in(x, LISTS);
        held.iter().any(|&(_, x)| {
            matches!(self.kind(x), NodeKind::Macro | NodeKind::Text)
                || list(x) != list(held[0].1)
                || self.extend_attr_count(x) > 0
        })
    }

    /// The tag of the value `x` is a reference to by its name.
    fn value_named(&self, x: NodeId, named: &[(&str, NodeId)]) -> Option<&'static str> {
        if self.kind(x) != NodeKind::Macro {
            return None;
        }
        let y = self.one_named(x, named)?;
        VALUES[..4].iter().copied().find(|v| *v == self.str(y))
    }

    /// Whether `<conditionalContent>` `n` always shows a case: the parser
    /// writes an `<else>` as a case of no condition.
    fn always(&self, n: NodeId) -> bool {
        self.children(n).iter().any(|&k| {
            self.kind(k) == NodeKind::Element
                && (self.str(k) == "else"
                    || self.str(k) == "case" && self.attr_peek(k, "condition").is_none())
        })
    }

    /// Whether `x` is a value list, or a reference to one by its name.
    fn is_a_list(&self, x: NodeId, named: &[(&str, NodeId)]) -> bool {
        if self.kind(x) != NodeKind::Macro {
            return self.is_in(x, LISTS);
        }
        !self.macro_has_index(x)
            && self
                .those_named(x, named)
                .is_some_and(|of| !of.is_empty() && of.iter().all(|&y| self.is_in(y, LISTS)))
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
            })
        })
    }

    /// The type of the items of list element `n`, by its tag or its `type`.
    fn typed_list(&self, n: NodeId) -> Option<&'static str> {
        let ty = match self.str(n) {
            "list" => match self.attr_children(self.attr_peek(n, "type")?) {
                &[k] if self.kind(k) == NodeKind::Text => self.str(k).trim(),
                _ => return None,
            },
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
        self.attr_peek(n, "name")
            .is_some_and(|a| match self.attr_children(a) {
                &[k] if self.kind(k) == NodeKind::Text => self.mentions_part(self.str(k).trim()),
                _ => true,
            })
    }

    /// The groups that hold nothing beside other items, each with its
    /// parent: none of a list's items (LISTS-2.4).
    fn empty_items(&self) -> Vec<(NodeId, NodeId)> {
        let mut out = Vec::new();
        for n in NodeId::below(self.len()) {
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
    /// `typed` where text in a case is an entry of a list's type.
    fn shows(
        &self,
        n: NodeId,
        named: &[(&str, NodeId)],
        typed: bool,
    ) -> (Shows, Vec<(NodeId, NodeId)>) {
        let kids = self.children(n);
        let cases: Vec<NodeId> = kids
            .iter()
            .copied()
            .filter(|&k| self.is_in(k, &["case", "else"]))
            .collect();
        let always = self.always(n);
        let cases = match cases.is_empty() {
            true => vec![n],
            false => cases,
        };
        let mut one = always;
        let mut each = Vec::with_capacity(cases.len());
        for case in cases {
            // The parser puts what a case holds in a group.
            let case = match self.children(case) {
                &[k] if self.is_in(k, &["group"]) && self.attrs(k).next().is_none() => k,
                _ => case,
            };
            let held: Vec<NodeId> = self
                .children(case)
                .iter()
                .copied()
                .filter(|&k| match self.kind(k) {
                    NodeKind::Text => !self.is_space(k),
                    _ => !self.is_in(k, &["setup"]),
                })
                .collect();
            match held[..] {
                [] => one = false,
                [k] if self.is_in(k, VALUES) || self.is_in(k, LISTS) => {
                    one &= self.is_in(k, VALUES);
                    each.push((case, k));
                }
                [k] if self.kind(k) == NodeKind::Macro && self.may_be_values(k, named) => {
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
    /// which its parent joins as one written there. None where there is none.
    pub(crate) fn with_shown_items(&self) -> Option<Dast> {
        let (items, empty) = (self.shown_items(), self.empty_items());
        if items.is_empty() && empty.is_empty() || self.shown_lists().is_some() {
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
