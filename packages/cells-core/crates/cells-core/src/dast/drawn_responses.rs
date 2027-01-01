//! An answer's responses read whole in a graph, `<graph>$a.currentResponses
//! </graph>`, where each is a point, a vector or a list of them that the
//! answer's awards name as a response: those are drawn there
//! (ANSWERS-1.2, #5323). The reference is written as one to each of them,
//! before anything is planned. Of an answer with any other response it is
//! left as it is.

use super::{Dast, DastWriter, NodeId, NodeKind};

/// A graph's children: each as it is, or the names of the objects that
/// stand in its place.
type Kids<S> = Vec<Result<NodeId, Vec<S>>>;

impl Dast {
    /// Each graph that holds such a reference, with its children: what
    /// each is, or the names of what the responses there are.
    pub(crate) fn drawn_responses(&self) -> Vec<(NodeId, Kids<&str>)> {
        let read = ["currentResponses", "currentResponse"];
        if !read.iter().any(|name| self.mentions_part(name)) {
            return Vec::new();
        }
        let mut out = Vec::new();
        for g in self.elements().filter(|&n| self.str(n) == "graph") {
            let kids: Vec<_> = (self.children(g).iter())
                .map(|&k| self.objects_responding(k).map_or(Ok(k), Err))
                .collect();
            if kids.iter().any(Result::is_err) {
                out.push((g, kids));
            }
        }
        out
    }

    /// The names of the objects that are the responses `k` reads whole.
    fn objects_responding(&self, k: NodeId) -> Option<Vec<&str>> {
        if self.kind(k) != NodeKind::Macro || self.macro_has_index(k) {
            return None;
        }
        let &[of, prop] = self.macro_path(k) else {
            return None;
        };
        let one = match self.strings.get(prop) {
            "currentResponses" => false,
            "currentResponse" => true,
            _ => return None,
        };
        let named = self.named_elements();
        let answer = only(&named, self.strings.get(of))?;
        // An input elsewhere may be a response of it.
        if self.str(answer) != "answer"
            || self
                .attrs(answer)
                .any(|a| super::is_extend_attr(self.attr_name(a)))
            || (self.elements()).any(|n| self.attr_peek(n, "forAnswer").is_some())
        {
            return None;
        }
        let mut objects = Vec::new();
        self.objects_named(answer, &named, &mut objects)?;
        (!objects.is_empty() && (!one || objects.len() == 1)).then_some(objects)
    }

    /// Adds the objects the awards in `n` name as responses to `out`; none
    /// where something else there is one.
    fn objects_named<'a>(
        &'a self,
        n: NodeId,
        named: &[(&str, NodeId)],
        out: &mut Vec<&'a str>,
    ) -> Option<()> {
        for &k in self.children(n) {
            match self.kind(k) {
                NodeKind::Element => {
                    if self.str(k).ends_with("Input")
                        || self.str(k) == "considerAsResponses"
                        || self.attr_peek(k, "isResponse").is_some()
                    {
                        return None;
                    }
                    if let Some(a) = self.attr_peek(k, "referencesAreResponses") {
                        for &m in self.attr_children(a) {
                            if self.is_layout(m) {
                                continue;
                            }
                            let name = self.one_name(m)?;
                            if !self.is_drawn(only(named, name)?) {
                                return None;
                            }
                            if !out.contains(&name) {
                                out.push(name);
                            }
                        }
                    }
                    self.objects_named(k, named, out)?;
                }
                // So is what says so itself. An input only read is none
                // beside what the awards name.
                NodeKind::Macro => {
                    let first = self.strings.get(*self.macro_path(k).first()?);
                    if only(named, first)
                        .is_some_and(|of| self.attr_peek(of, "isResponse").is_some())
                    {
                        return None;
                    }
                }
                _ => {}
            }
        }
        Some(())
    }

    /// The name macro `m` is, alone.
    fn one_name(&self, m: NodeId) -> Option<&str> {
        if self.kind(m) != NodeKind::Macro || self.macro_has_index(m) {
            return None;
        }
        match *self.macro_path(m) {
            [name] => Some(self.strings.get(name).trim()),
            _ => None,
        }
    }

    /// Whether `n` is a point, a vector or a list of either.
    fn is_drawn(&self, n: NodeId) -> bool {
        match self.str(n) {
            "point" | "vector" => true,
            "list" => self
                .attr_peek(n, "type")
                .and_then(|a| self.literal(self.attr_children(a)))
                .is_some_and(|ty| matches!(ty.trim(), "point" | "vector")),
            _ => false,
        }
    }

    /// Writes those references. The version hash stays the document's.
    pub(crate) fn write_drawn_responses(&mut self) {
        let found: Vec<(NodeId, Kids<String>)> = (self.drawn_responses())
            .into_iter()
            .map(|(g, kids)| {
                let kids = (kids.into_iter())
                    .map(|k| k.map_err(|names| names.into_iter().map(String::from).collect()));
                (g, kids.collect())
            })
            .collect();
        if found.is_empty() {
            return;
        }
        self.keep_hash();
        let mut b = DastWriter::resume(std::mem::take(self));
        let mut written = Vec::new();
        for (g, kids) in found {
            let mut all = Vec::new();
            for k in kids {
                match k {
                    Ok(k) => all.push(k),
                    Err(names) => {
                        for name in names {
                            let name = b.intern(&name);
                            all.push(b.macro_(vec![(name, Vec::new())]));
                        }
                    }
                }
            }
            written.push((g, all));
        }
        *self = b.dast;
        for (g, kids) in written {
            self.write_children(g, kids);
        }
    }
}

/// The one element of `named` with the name `name`.
fn only(named: &[(&str, NodeId)], name: &str) -> Option<NodeId> {
    let mut all = named.iter().filter(|(n, _)| *n == name.trim());
    match (all.next(), all.next()) {
        (Some(&(_, n)), None) => Some(n),
        _ => None,
    }
}
