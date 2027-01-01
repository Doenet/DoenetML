//! What a wrapper holds that is not counted among its components
//! (LISTS-2.4, #5009): what holds nothing (VALUES-1.7), told by the DoenetML
//! as written, and, beside another component, one in error, told by a
//! compile that found the error. A setup is told by its tag, where it is
//! counted.

use super::*;

/// How many names or wrappers are read through, for one that reads itself.
const DEPTH: u32 = 16;

/// Whether an element of tag `tag` is a wrapper of what is written in it.
fn is_wrapper(tag: &str) -> bool {
    matches!(
        tag,
        "group"
            | "module"
            | "conditionalContent"
            | "case"
            | "else"
            | "option"
            | "repeat"
            | "repeatForSequence"
    )
}

/// What a compile is told of the wrappers of a document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(in crate::compile) struct Uncounted {
    /// The nodes a wrapper holds that aren't counted among its components.
    pub(in crate::compile) nodes: HashSet<NodeId>,
    /// The nodes in error that are all their wrapper holds: a branch of one
    /// decides nothing about what the others are.
    pub(in crate::compile) alone_in_error: HashSet<NodeId>,
    /// All of these told by an error, not by what is written.
    by_error: HashSet<NodeId>,
}

impl Uncounted {
    /// The nodes told by an error that are not among `in_error`, what a
    /// compile told of them found: in error only where they are counted (a
    /// component made from the wrapper it is in, a cycle), so they are.
    pub(super) fn not_in_error(
        &self,
        dast: &Dast,
        in_error: &HashSet<NodeId>,
    ) -> impl Iterator<Item = NodeId> {
        (self.by_error.iter().copied())
            .filter(|&n| !is_in_error(dast, in_error, n))
            .collect::<Vec<_>>()
            .into_iter()
    }
}

/// The nodes written in a wrapper that hold nothing, and those of `in_error`
/// written beside a component that is not, but for those of `counted`.
pub(super) fn uncounted(
    dast: &Dast,
    in_error: &HashSet<NodeId>,
    counted: &HashSet<NodeId>,
) -> Uncounted {
    let names = Names::default();
    let mut out = Uncounted::default();
    let read = (!in_error.is_empty()).then(|| WrappersRead::of(dast));
    // The empty list that is all a wrapper holds is its component, a list.
    let mut only_lists: Vec<NodeId> = Vec::new();
    for n in NodeId::below(dast.len()) {
        if dast.kind(n) != NodeKind::Element {
            continue;
        }
        // Wherever it is written: a reference to it in a wrapper
        // (`<group>$e</group>`) may be made it again there.
        if holds_nothing(dast, &names, n, DEPTH) {
            out.nodes.insert(n);
        }
        if dast.children(n).is_empty() || !is_wrapper(dast.str(n)) {
            continue;
        }
        let counts_matter = read.as_ref().is_some_and(|read| read.reads(dast, n));
        let mut errors: Vec<NodeId> = Vec::new();
        let mut others = 0;
        let mut empty: Vec<NodeId> = Vec::new();
        for &k in dast.children(n) {
            match dast.kind(k) {
                NodeKind::Text if dast.str(k).trim().is_empty() => {}
                NodeKind::Element if dast.str(k) == "setup" => {}
                _ if counts_matter && !counted.contains(&k) && is_in_error(dast, in_error, k) => {
                    errors.push(k);
                }
                _ if holds_nothing(dast, &names, k, DEPTH) => empty.push(k),
                NodeKind::Other if !dast.is_parse_error(k) => {}
                _ => others += 1,
            }
        }
        if others == 0
            && errors.is_empty()
            && let [k] = empty[..]
            && dast.kind(k) == NodeKind::Element
            && dast.str(k) == "list"
        {
            only_lists.push(k);
        }
        out.nodes.extend(empty);
        // With nothing else, the wrapper is what the first one is: a blank,
        // the error at its cause the only one.
        out.by_error.extend(&errors);
        let mut errors = errors.into_iter();
        if others == 0 {
            out.alone_in_error.extend(errors.next());
        }
        out.nodes.extend(errors);
    }
    for k in only_lists {
        out.nodes.remove(&k);
    }
    out
}

/// Which wrappers of a document something may read as what they hold, so
/// that how many components they hold matters: those one around which a
/// reference names, and those in what reads its content (a list, a math).
/// One of no such is only shown, and an error in it changes nothing else.
struct WrappersRead {
    /// Each name and property written in a reference.
    named: HashSet<String>,
    parents: HashMap<NodeId, NodeId>,
}

impl WrappersRead {
    fn of(dast: &Dast) -> Self {
        let mut read = WrappersRead {
            named: HashSet::default(),
            parents: HashMap::default(),
        };
        for n in NodeId::below(dast.len()) {
            match dast.kind(n) {
                NodeKind::Macro => {
                    let written = dast.macro_written(n);
                    let part = |c: char| !(c.is_alphanumeric() || c == '_' || c == '-');
                    read.named.extend(written.split(part).map(str::to_string));
                }
                NodeKind::Element => {
                    (read.parents).extend(dast.children(n).iter().map(|&k| (k, n)));
                }
                _ => {}
            }
        }
        read
    }

    fn reads(&self, dast: &Dast, wrapper: NodeId) -> bool {
        let mut at = wrapper;
        loop {
            if literal(dast, at, "name").is_some_and(|name| self.named.contains(name)) {
                return true;
            }
            let Some(&parent) = self.parents.get(&at) else {
                return false;
            };
            let tag = dast.str(parent);
            if !is_wrapper(tag) {
                return !ComponentType::from_tag(tag)
                    .is_some_and(|ty| ty.container() || ty.plays(Role::Root));
            }
            at = parent;
        }
    }
}

/// Whether `n` is one of `in_error`, or an element made from a reference
/// that is.
fn is_in_error(dast: &Dast, in_error: &HashSet<NodeId>, n: NodeId) -> bool {
    in_error.contains(&n)
        || branch_copies(dast, in_error, n)
        || !in_error.is_empty()
            && dast.copy_kind(n).is_some()
            && (dast.attrs(n))
                .filter(|&a| crate::dast::is_extend_attr(dast.attr_name(a)))
                .any(|a| (dast.attr_children(a).iter()).any(|m| in_error.contains(m)))
}

/// Whether `n` is a choice whose branch is written with a `copy` of one of
/// `marks`: where a branch copies the one it is in, the cycle is told at
/// that reference, and the choice is the error.
pub(super) fn branch_copies(dast: &Dast, marks: &HashSet<NodeId>, n: NodeId) -> bool {
    !marks.is_empty()
        && dast.kind(n) == NodeKind::Element
        && matches!(dast.str(n), "select" | "conditionalContent")
        && (dast.children(n).iter())
            .filter_map(|&b| dast.attr_peek(b, "copy"))
            .any(|a| dast.attr_children(a).iter().any(|m| marks.contains(m)))
}

/// The one text attribute `name` of `n` is written with.
fn literal<'a>(dast: &'a Dast, n: NodeId, name: &str) -> Option<&'a str> {
    match *dast.attr_children(dast.attr_peek(n, name)?) {
        [t] if dast.kind(t) == NodeKind::Text => Some(dast.str(t).trim()),
        _ => None,
    }
}

/// Whether `n` holds nothing in any state, as written: an empty group or
/// list, a repeat with no iterations, or a reference to one of these
/// (VALUES-1.7). A conditional is counted, even one whose conditions are all
/// written `false`: the spec's cases disagree there (#5009).
fn holds_nothing(dast: &Dast, names: &Names, n: NodeId, depth: u32) -> bool {
    let Some(depth) = depth.checked_sub(1) else {
        return false;
    };
    if dast.kind(n) == NodeKind::Macro {
        return names_nothing(dast, names, n, depth);
    }
    if dast.kind(n) != NodeKind::Element {
        return false;
    }
    let made_from_another = dast.copy_kind(n).is_some();
    let empty = |n: NodeId| {
        (dast.children(n).iter()).all(|&k| match dast.kind(k) {
            NodeKind::Text => dast.str(k).trim().is_empty(),
            NodeKind::Element if dast.str(k) == "setup" => true,
            NodeKind::Other => !dast.is_parse_error(k),
            _ => holds_nothing(dast, names, k, depth),
        })
    };
    match dast.str(n) {
        "group" => !made_from_another && empty(n),
        "list" => {
            !made_from_another
                && (dast.children(n).iter())
                    .all(|&k| dast.kind(k) == NodeKind::Text && dast.str(k).trim().is_empty())
        }
        "repeat" if !made_from_another => match dast.attr_peek(n, "for") {
            Some(a) if dast.attr_is_blank(a) => true,
            Some(a) => match *dast.attr_children(a) {
                [m] => dast.kind(m) == NodeKind::Macro && names_nothing(dast, names, m, depth),
                _ => false,
            },
            // One written empty is taken out of what is written.
            None => (dast.emptied().iter())
                .any(|&(e, a)| e == n && dast.attr_name(a).eq_ignore_ascii_case("for")),
        },
        "repeatForSequence" if !made_from_another => {
            literal(dast, n, "length").is_some_and(|v| v.parse::<f64>() == Ok(0.0))
        }
        _ => false,
    }
}

/// Whether reference `m` is a name alone, that of an element that holds
/// nothing.
fn names_nothing(dast: &Dast, names: &Names, m: NodeId, depth: u32) -> bool {
    let &[to] = dast.macro_path(m) else {
        return false;
    };
    !dast.macro_has_index(m)
        && names
            .only(dast, dast.strings.get(to))
            .is_some_and(|e| holds_nothing(dast, names, e, depth))
}
