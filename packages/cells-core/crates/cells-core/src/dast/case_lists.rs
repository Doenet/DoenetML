//! The lists that read a collection every case of a conditional names
//! (`<list extend="$cc.x"/>` of a `<repeat>` or a `<select>` in each case,
//! LISTS-1.8, #3840): `<list extend="$x"/>` written after the document's
//! nodes, which outlining makes in each case to read the case's collection
//! as a list of its own.

use super::{AttrId, Dast, DastWriter, DocumentPart, NodeId, NodeKind, PathPart, StrId};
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
    /// The lists written for collections named in cases, if any.
    pub(crate) fn case_lists(&self) -> Option<&CaseLists> {
        self.rare.as_ref()?.case_lists.as_deref()
    }

    /// Whether `n` is a node of a list written for a collection named in
    /// cases: of no source.
    pub(crate) fn is_case_list_node(&self, n: NodeId) -> bool {
        self.case_lists().is_some_and(|c| {
            // Each is its reference, then the list.
            c.lists
                .iter()
                .any(|&(_, l)| n == l || n.index() + 1 == l.index())
        })
    }

    /// The reference written in the document that list node `n`
    /// ([`Dast::is_case_list_node`]) was written for: where what is wrong
    /// with it is told.
    pub(crate) fn case_list_read(&self, n: NodeId) -> Option<NodeId> {
        let made = self.case_lists()?;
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
            .filter_map(|n| self.attr_peek(n, "name"))
            .filter_map(|a| match self.attr_children(a) {
                &[k] if self.kind(k) == NodeKind::Text => Some(self.str(k).trim()),
                _ => None,
            })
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
        let Some((reads, paths)) = self.case_list_reads() else {
            return;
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
        if self.document.is_none() {
            self.document = Some(DocumentPart {
                nodes: self.len(),
                path: self.path.len(),
                hash: self.hash_all(),
            });
        }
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
        *self = b.dast;
        self.rare_mut().case_lists = Some(Box::new(CaseLists {
            reads,
            lists,
            copied,
            operands,
        }));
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
            .filter_map(|n| self.attr_peek(n, "name").map(|a| (n, a)))
            .filter_map(|(n, a)| match self.attr_children(a) {
                &[k] if self.kind(k) == NodeKind::Text => Some((self.str(k).trim(), n)),
                _ => None,
            })
            .collect();
        let (mut out, mut made) = (Vec::new(), Vec::new());
        for n in nodes().filter(|&n| READS_ITEMS.contains(&self.str(n))) {
            let written =
                |k: &NodeId| self.kind(*k) != NodeKind::Text || !self.str(*k).trim().is_empty();
            // A list of it alone is read as what it shows.
            let alone = LISTS.contains(&self.str(n))
                && self.children(n).iter().filter(|k| written(k)).count() == 1;
            for &k in self.children(n) {
                let choice = match self.kind(k) {
                    NodeKind::Element => k,
                    NodeKind::Macro => {
                        let [name] = self.macro_path(k) else { continue };
                        if self.macro_has_index(k) || self.is_function_macro(k) {
                            continue;
                        }
                        let name = self.strings.get(*name).trim();
                        let mut found = named.iter().filter(|(x, _)| *x == name);
                        let (Some(&(_, x)), None) = (found.next(), found.next()) else {
                            continue;
                        };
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
                        self.value_named(x, &named).is_some()
                            || self.kind(x) == NodeKind::Element && VALUES.contains(&self.str(x))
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
        let list = |x: NodeId| LISTS.contains(&self.str(x));
        held.iter().any(|&(_, x)| {
            matches!(self.kind(x), NodeKind::Macro | NodeKind::Text)
                || list(x) != list(held[0].1)
                || self.extend_attr_count(x) > 0
        })
    }

    /// The tag of the value `x` is a reference to by its name.
    fn value_named(&self, x: NodeId, named: &[(&str, NodeId)]) -> Option<&'static str> {
        if self.kind(x) != NodeKind::Macro || self.macro_has_index(x) {
            return None;
        }
        let [name] = self.macro_path(x) else {
            return None;
        };
        let name = self.strings.get(*name).trim();
        let mut found = named.iter().filter(|(y, _)| *y == name);
        let (Some(&(_, y)), None) = (found.next(), found.next()) else {
            return None;
        };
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
            return LISTS.contains(&self.str(x));
        }
        let [name] = self.macro_path(x) else {
            return false;
        };
        let name = self.strings.get(*name).trim();
        !self.macro_has_index(x)
            && named.iter().any(|(y, _)| *y == name)
            && (named.iter().filter(|(y, _)| *y == name))
                .all(|&(_, y)| LISTS.contains(&self.str(y)))
    }

    /// Whether macro `m` may stand for a value or a list of values, by what
    /// its first name is.
    fn may_be_values(&self, m: NodeId, named: &[(&str, NodeId)]) -> bool {
        let [name] = self.macro_path(m) else {
            return true;
        };
        let name = self.strings.get(*name).trim();
        named.iter().filter(|(x, _)| *x == name).all(|&(_, x)| {
            let tag = self.str(x);
            VALUES.contains(&tag)
                || LISTS.contains(&tag)
                || READS_ITEMS.contains(&tag)
                || matches!(tag, "mathInput" | "textInput" | "booleanInput")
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
            if self.kind(n) != NodeKind::Element || !READS_ITEMS.contains(&self.str(n)) {
                continue;
            }
            let blank =
                |&k: &NodeId| self.kind(k) == NodeKind::Text && self.str(k).trim().is_empty();
            let empty = |&k: &NodeId| {
                self.kind(k) == NodeKind::Element
                    && self.str(k) == "group"
                    && self.children(k).iter().all(&blank)
                    && self.copy_kind(k).is_none()
                    && !self.named_somewhere(k)
            };
            let kids = self.children(n);
            // Of several alone, one stays: the list has pieces, which show
            // nothing, and keeps its count of none (ACTIONS-1.4).
            let kept = usize::from(!kids.iter().any(|k| !blank(k) && !empty(k)));
            out.extend(kids.iter().filter(|k| empty(k)).skip(kept).map(|&k| (n, k)));
        }
        out
    }

    /// The lists written as an extend alone of one thing by an index only
    /// the run knows (`<list extend="$c[$i]"/>`), each with that attribute:
    /// a list of what the index names now, as `<list>$c[$i]</list>` is
    /// (LISTS-1.7). A `copy`, which holds what is named when it is made,
    /// is none.
    fn lists_by_index(&self) -> Vec<(NodeId, AttrId)> {
        let elements = || NodeId::below(self.len()).filter(|&n| self.kind(n) == NodeKind::Element);
        let mut out = Vec::new();
        for n in elements().filter(|&n| LISTS.contains(&self.str(n))) {
            let Some(a) = self.attr_peek(n, "extend") else {
                continue;
            };
            let &[m] = self.attr_children(a) else {
                continue;
            };
            let blank =
                |&k: &NodeId| self.kind(k) == NodeKind::Text && self.str(k).trim().is_empty();
            if self.kind(m) != NodeKind::Macro
                || self.extend_attr_count(n) != 1
                || self.copy_kind(n).is_none_or(|k| k.unlinked())
                || !self.children(n).iter().all(blank)
            {
                continue;
            }
            let (&[name], Some(part)) = (self.macro_path(m), self.macro_parts(m).next()) else {
                continue;
            };
            let mut indices = self.part_indices(part);
            let (Some(index), None) = (indices.next(), indices.next()) else {
                continue;
            };
            if !index.iter().any(|&k| self.kind(k) == NodeKind::Macro) {
                continue;
            }
            let name = self.strings.get(name).trim();
            let mut found = elements().filter(|&x| {
                self.attr_peek(x, "name").is_some_and(|a| {
                    matches!(self.attr_children(a), &[k] if self.kind(k) == NodeKind::Text
                        && self.str(k).trim() == name)
                })
            });
            if let (Some(x), None) = (found.next(), found.next())
                && matches!(self.str(x), "collect" | "repeat" | "repeatForSequence")
            {
                out.push((n, a));
            }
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
        let is = |k: NodeId, tag: &str| self.kind(k) == NodeKind::Element && self.str(k) == tag;
        let kids = self.children(n);
        let cases: Vec<NodeId> = kids
            .iter()
            .copied()
            .filter(|&k| is(k, "case") || is(k, "else"))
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
                &[k] if is(k, "group") && self.attrs(k).next().is_none() => k,
                _ => case,
            };
            let held: Vec<NodeId> = self
                .children(case)
                .iter()
                .copied()
                .filter(|&k| match self.kind(k) {
                    NodeKind::Text => !self.str(k).trim().is_empty(),
                    NodeKind::Element => self.str(k) != "setup",
                    _ => true,
                })
                .collect();
            match held[..] {
                [] => one = false,
                [k] if self.kind(k) == NodeKind::Element
                    && (VALUES.contains(&self.str(k)) || LISTS.contains(&self.str(k))) =>
                {
                    one &= VALUES.contains(&self.str(k));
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
        let named = self.lists_by_index();
        if items.is_empty() && empty.is_empty() && named.is_empty() || self.shown_lists().is_some()
        {
            return None;
        }
        let mut made = self.clone();
        if made.document.is_none() {
            made.document = Some(DocumentPart {
                nodes: made.len(),
                path: made.path.len(),
                hash: made.hash_all(),
            });
        }
        for (parent, item) in empty {
            made.remove_child(parent, item);
        }
        for (n, a) in named {
            made.attribute_as_children(n, a);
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
