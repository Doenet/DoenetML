//! The functions a curve is made from, read of it: `$c.f`, and a
//! parametrized curve's `$c.fs[1]` and `$c.fs[2]` (curve.functions, #2999).
//! Where the source reads one, each is written as the `<function>` in the
//! curve that it is, with a name no author can write, and the path names
//! it: `<curve variable="t">(t+1,t^2)</curve>` as `<function
//! variables="t">t+1</function><function variables="t">t^2</function>`,
//! the same curve. Of a curve that holds references, `$c.f` is the function
//! referenced. A curve through points, or one that is not written so, is
//! left as it is, and a path that reads such a function of it is an error.

use super::{Dast, DastWriter, NodeId, NodeKind, PathPart, StrId, is_extend_attr};
use crate::fx::HashMap;

/// What one of a curve's functions is, as its content writes it.
enum Coordinate {
    /// A `<function>` in it, or another element that is one.
    Element(NodeId),
    /// The function of a name, `$f`.
    Named(StrId),
    /// A formula.
    Formula(Vec<Piece>),
}

/// A piece of a formula.
enum Piece {
    Text(String),
    Node(NodeId),
}

/// One reading of a curve's function: the macro, its path's part that says
/// `f` or `fs`, and which function, from 0.
struct Reading {
    of: NodeId,
    part: usize,
    which: usize,
}

/// A curve whose functions are read, what they are and by which paths.
pub(crate) struct Read {
    curve: NodeId,
    functions: Vec<Coordinate>,
    readings: Vec<Reading>,
}

impl Dast {
    /// The curves whose functions the source reads.
    pub(crate) fn curve_functions(&self) -> Vec<Read> {
        if !self.mentions_part("f") && !self.mentions_part("fs") {
            return Vec::new();
        }
        let mut by_curve: HashMap<&str, Vec<Reading>> = HashMap::default();
        for n in NodeId::below(self.len()) {
            if self.kind(n) == NodeKind::Macro
                && !self.is_site_node(n)
                && let Some((curve, reading)) = self.reading(n)
            {
                by_curve.entry(curve).or_default().push(reading);
            }
        }
        if by_curve.is_empty() {
            return Vec::new();
        }
        let named = self.named_elements();
        // The readings of a curve, and of each that is it again.
        let mut of_curve: Vec<(NodeId, Vec<Reading>)> = Vec::new();
        for &(name, n) in &named {
            // The one element of its name, so the path names it.
            let Some(readings) = by_curve.remove(name) else {
                continue;
            };
            if let Some(curve) = self.written_curve(n, &named)
                && named.iter().filter(|(other, _)| *other == name).count() == 1
            {
                match of_curve.iter_mut().find(|(c, _)| *c == curve) {
                    Some((_, all)) => all.extend(readings),
                    None => of_curve.push((curve, readings)),
                }
            }
        }
        let mut out = Vec::new();
        for (curve, readings) in of_curve {
            let Some(functions) = self.functions_of(curve) else {
                continue;
            };
            let readings: Vec<Reading> = (readings.into_iter())
                .filter(|r| match functions.get(r.which) {
                    // A name read from where the curve is, not in an
                    // iteration a longer path reaches.
                    Some(Coordinate::Named(_)) => r.part == 1,
                    Some(_) => true,
                    None => false,
                })
                .collect();
            if !readings.is_empty() {
                out.push(Read {
                    curve,
                    functions,
                    readings,
                });
            }
        }
        out
    }

    /// The curve element `n` is, or that it is again: one that extends or
    /// copies a curve by its name, with nothing in it, has that curve's
    /// functions.
    fn written_curve(&self, n: NodeId, named: &[(&str, NodeId)]) -> Option<NodeId> {
        let mut at = n;
        // A longer chain is a cycle.
        for _ in 0..16 {
            if !self.is_tag(at, "curve") {
                return None;
            }
            let Some(a) = self.attrs(at).find(|&a| is_extend_attr(self.attr_name(a))) else {
                return Some(at);
            };
            let &[m] = self.attr_children(a) else {
                return None;
            };
            let &[of] = self.macro_path(m) else {
                return None;
            };
            if self.macro_has_index(m) || !self.children(at).iter().all(|&k| self.is_layout(k)) {
                return None;
            }
            let of = self.strings.get(of).trim();
            let mut all = named.iter().filter(|(name, _)| *name == of);
            let (Some(&(_, next)), None) = (all.next(), all.next()) else {
                return None;
            };
            at = next;
        }
        None
    }

    /// What macro `n` reads, when it reads `f` or an entry of `fs` of
    /// something: that thing's name, and how.
    fn reading(&self, n: NodeId) -> Option<(&str, Reading)> {
        let parts: Vec<PathPart> = self.macro_parts(n).collect();
        let path = self.macro_path(n);
        for (part, &name) in path.iter().enumerate().skip(1) {
            let mut indices = self.part_indices(parts[part]);
            let which = match (self.strings.get(name), indices.next(), indices.next()) {
                ("f", None, _) => 0,
                ("fs", Some(nodes), None) => {
                    let k: usize = self.literal(nodes)?.trim().parse().ok()?;
                    k.checked_sub(1)?
                }
                _ => continue,
            };
            let of = self.strings.get(path[part - 1]).trim();
            return Some((of, Reading { of: n, part, which }));
        }
        None
    }

    /// The functions of curve `n` as its content writes them, where it is
    /// made from functions written in it, and from nothing else.
    fn functions_of(&self, n: NodeId) -> Option<Vec<Coordinate>> {
        let is_written = |name: &str| self.attr_peek(n, name).is_some();
        if is_written("through") || self.copy_kind(n).is_some() {
            return None;
        }
        // A variable a value gives is no name a function can write.
        if let Some(a) = self.attr_peek(n, "variable") {
            self.literal(self.attr_children(a))?;
        }
        let kids: Vec<NodeId> = (self.children(n).iter().copied())
            .filter(|&k| !self.is_layout(k))
            .filter(|&k| {
                !["label", "shortDescription"]
                    .iter()
                    .any(|t| self.is_tag(k, t))
            })
            .collect();
        let function = |&k: &NodeId| match self.kind(k) {
            NodeKind::Element => ["function", "piecewiseFunction"]
                .iter()
                .any(|t| self.is_tag(k, t))
                .then_some(Coordinate::Element(k)),
            NodeKind::Macro if !self.macro_has_index(k) => match *self.macro_path(k) {
                [name] => Some(Coordinate::Named(name)),
                _ => None,
            },
            _ => None,
        };
        if kids.is_empty() {
            return None;
        }
        if let Some(functions) = kids.iter().map(function).collect::<Option<Vec<_>>>() {
            // `$f` alone may be a formula's value, `$m`: named, it is one
            // only where it names a function.
            let named = self.named_elements();
            let all = functions.iter().all(|c| match c {
                Coordinate::Named(name) => named.iter().any(|&(other, e)| {
                    other == self.strings.get(*name).trim()
                        && (self.is_tag(e, "function") || self.is_tag(e, "piecewiseFunction"))
                }),
                _ => true,
            });
            return all.then_some(functions);
        }
        // A formula, of text and the values it reads.
        let formula = |&k: &NodeId| match self.kind(k) {
            NodeKind::Text | NodeKind::Macro => true,
            _ => self.is_from_function_macro(k),
        };
        (kids.iter().all(formula)).then(|| self.entries_of_formula(&kids))
    }

    /// The entries of the tuple that `kids` write, `(t+1, t^2)`, or the one
    /// formula they are.
    fn entries_of_formula(&self, kids: &[NodeId]) -> Vec<Coordinate> {
        let mut entries: Vec<Vec<Piece>> = vec![Vec::new()];
        // Whether the first bracket holds all there is.
        let (mut depth, mut closed, mut wraps) = (0i32, false, true);
        for &k in kids {
            if self.kind(k) != NodeKind::Text {
                wraps &= depth > 0;
                entries.last_mut().expect("one").push(Piece::Node(k));
                continue;
            }
            let mut run = String::new();
            for c in self.str(k).chars() {
                match c {
                    '(' | '[' | '{' => {
                        depth += 1;
                        if depth == 1 && c == '(' && !closed {
                            continue;
                        }
                    }
                    ')' | ']' | '}' => {
                        depth -= 1;
                        if depth == 0 && c == ')' && !closed {
                            closed = true;
                            continue;
                        }
                    }
                    ',' if depth == 1 => {
                        let last = entries.last_mut().expect("one");
                        last.push(Piece::Text(std::mem::take(&mut run)));
                        entries.push(Vec::new());
                        continue;
                    }
                    _ => {}
                }
                wraps &= depth > 0 || c.is_whitespace();
                run.push(c);
            }
            entries.last_mut().expect("one").push(Piece::Text(run));
        }
        if wraps && closed && entries.len() > 1 {
            return entries.into_iter().map(Coordinate::Formula).collect();
        }
        let whole = (kids.iter())
            .map(|&k| match self.kind(k) {
                NodeKind::Text => Piece::Text(self.str(k).to_string()),
                _ => Piece::Node(k),
            })
            .collect();
        vec![Coordinate::Formula(whole)]
    }

    /// The `parMin` and `parMax` written on `curve`, numbers, as the domain
    /// they are of its functions: none where neither is, or where another
    /// curve made from one writes its own, whose functions are these too.
    fn range_written(&self, curve: NodeId) -> Option<String> {
        let ends = ["parMin", "parMax"];
        let writes = |n: NodeId| ends.iter().any(|a| self.attr_peek(n, a).is_some());
        let other = NodeId::below(self.len()).any(|n| {
            self.kind(n) == NodeKind::Element
                && self.is_tag(n, "curve")
                && self.copy_kind(n).is_some()
                && writes(n)
        });
        if !writes(curve) || other {
            return None;
        }
        let number = |name: &str| match self.attr_peek(curve, name) {
            Some(a) => {
                let text = self.literal(self.attr_children(a))?;
                (text.trim().parse().ok())
                    .filter(|v: &f64| v.is_finite())
                    .map(Some)
            }
            None => Some(None),
        };
        let (min, max) = (number(ends[0])?, number(ends[1])?);
        if min.zip(max).is_some_and(|(min, max)| min >= max) {
            return None;
        }
        let low = min.map_or("(-infinity".into(), |v| format!("[{v}"));
        let high = max.map_or("infinity)".into(), |v| format!("{v}]"));
        Some(format!("{low}, {high}"))
    }

    /// Writes each curve [`Self::curve_functions`] finds with its functions
    /// by name, and each path as the name. The version hash stays the
    /// document's.
    pub(crate) fn write_curve_functions(&mut self) {
        let found = self.curve_functions();
        if found.is_empty() {
            return;
        }
        self.keep_hash();
        for read in found {
            self.write_functions(read);
        }
    }

    fn write_functions(&mut self, read: Read) {
        let Read {
            curve,
            functions,
            readings,
        } = read;
        let variable = (self.attr_peek(curve, "variable"))
            .and_then(|a| self.literal(self.attr_children(a)))
            .unwrap_or_else(|| "x".into());
        let range = self.range_written(curve);
        let mut b = DastWriter::resume(std::mem::take(self));
        let [tag, name, variables, domain] =
            ["function", "name", "variables", "domain"].map(|s| b.intern(s));
        let range = range.map(|text| b.intern(&text));
        // What the path names of each, and what to write of it.
        let mut names = Vec::new();
        let mut made = Vec::new();
        let mut add = Vec::new();
        for (k, function) in functions.into_iter().enumerate() {
            let own = b.intern(&format!("_f{}", k + 1));
            match function {
                Coordinate::Named(f) => names.push((f, true)),
                Coordinate::Element(e) => {
                    let d = &b.dast;
                    let written = d.attr_peek(e, "name").map(|a| d.attr_children(a));
                    let written = match written {
                        Some(&[t]) if d.kind(t) == NodeKind::Text => Some(d.str_id(t)),
                        _ => None,
                    };
                    let in_variable = d.is_tag(e, "function")
                        && d.copy_kind(e).is_none()
                        && ["variable", "variables"]
                            .iter()
                            .all(|a| d.attr_peek(e, a).is_none());
                    if in_variable {
                        let text = b.intern(&variable);
                        add.push((e, variables, b.leaf(NodeKind::Text, text)));
                    }
                    // One with no domain of its own has the range written.
                    if let Some(range) = range
                        && b.dast.is_tag(e, "function")
                        && b.dast.copy_kind(e).is_none()
                        && b.dast.attr_peek(e, "domain").is_none()
                    {
                        add.push((e, domain, b.leaf(NodeKind::Text, range)));
                    }
                    if written.is_none() {
                        add.push((e, name, b.leaf(NodeKind::Text, own)));
                    }
                    names.push((written.unwrap_or(own), false));
                }
                Coordinate::Formula(pieces) => {
                    let mut kids = Vec::with_capacity(pieces.len());
                    for piece in pieces {
                        kids.push(match piece {
                            Piece::Node(n) => n,
                            Piece::Text(t) => {
                                let t = b.intern(&t);
                                b.leaf(NodeKind::Text, t)
                            }
                        });
                    }
                    let text = b.intern(&variable);
                    let of = [b.leaf(NodeKind::Text, own), b.leaf(NodeKind::Text, text)];
                    let mut attrs = vec![(name, vec![of[0]]), (variables, vec![of[1]])];
                    if let Some(range) = range {
                        attrs.push((domain, vec![b.leaf(NodeKind::Text, range)]));
                    }
                    made.push(b.element(tag, attrs, &kids));
                    names.push((own, false));
                }
            }
        }
        *self = b.dast;
        for (e, name, child) in add {
            self.add_attr(e, name, child);
        }
        if !made.is_empty() {
            // Beside its label and description.
            let kept = (self.children(curve).iter().copied()).filter(|&k| {
                ["label", "shortDescription"]
                    .iter()
                    .any(|t| self.is_tag(k, t))
            });
            made.extend(kept.collect::<Vec<_>>());
            self.write_children(curve, made);
        }
        for r in readings {
            let (name, instead) = names[r.which];
            let start = self.a_start[r.of.index()] as usize;
            let at = start + r.part;
            if !instead {
                self.path[at] = name;
                self.path_i_count[at] = 0;
                continue;
            }
            // The function's own name, in place of the curve's and `f`.
            self.path[at - 1] = name;
            self.path_i_count[at - 1] = 0;
            let end = start + self.a_count[r.of.index()] as usize;
            for k in at..end - 1 {
                self.path[k] = self.path[k + 1];
                self.path_i_start[k] = self.path_i_start[k + 1];
                self.path_i_count[k] = self.path_i_count[k + 1];
            }
            self.a_count[r.of.index()] -= 1;
        }
    }
}
