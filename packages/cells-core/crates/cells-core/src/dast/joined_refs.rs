//! References written side by side in a list of texts or of booleans, or in
//! an operator over them (`<list type="text">$a$b c</list>`): one entry
//! (LISTS-1.6, #4885, #5718), so they are written as the one component they
//! are together, `<text>$a$b</text>`. Text beside a reference in a list of
//! texts joins it likewise. In maths and numbers they are a product, which
//! the list's own reading makes, but for one with a call in it
//! (`$$f(1)$x`), an element, which is written as one here.

use super::{Dast, DastWriter, NodeId, NodeKind};
use crate::components::ComponentType;
use crate::components::values::list::{brackets_balance, is_list, joined_as};
use crate::fx::HashSet;

/// A list's children, entries of them joined.
pub(crate) struct JoinedRefs {
    list: NodeId,
    /// The tag an entry of several is written as.
    tag: &'static str,
    /// Whether that is written with `simplify`: the operand of an operator,
    /// which shows a sum of numbers as one.
    simplify: bool,
    kids: Vec<Kid>,
}

/// One child of a list written again.
enum Kid {
    /// One it has.
    Kept(NodeId),
    /// Text, a run between entries or a part of one.
    Text(String),
    /// An entry of several, made one component.
    Joined(Vec<Kid>),
}

impl Dast {
    /// The lists with an entry to join.
    pub(crate) fn joined_refs(&self) -> Vec<JoinedRefs> {
        let mut texts = None;
        self.elements()
            .filter_map(|n| self.joined_in(n, &mut texts))
            .collect()
    }

    /// The names that only `<text>`s have.
    fn names_of_texts(&self) -> HashSet<&str> {
        let (mut texts, mut others) = (HashSet::default(), HashSet::default());
        for n in self.elements() {
            if let Some(a) = self.attr_peek(n, "name")
                && let &[t] = self.attr_children(a)
                && self.kind(t) == NodeKind::Text
            {
                let of = if self.str(n) == "text" {
                    &mut texts
                } else {
                    &mut others
                };
                of.insert(self.str(t).trim());
            }
        }
        texts.retain(|name| !others.contains(name));
        texts
    }

    fn joined_in<'a>(
        &'a self,
        list: NodeId,
        texts: &mut Option<HashSet<&'a str>>,
    ) -> Option<JoinedRefs> {
        let kids = self.children(list);
        // A reference with something written against it, a cheap test.
        let refs = |&k: &NodeId| self.kind(k) == NodeKind::Macro || self.is_from_function_macro(k);
        if kids.len() < 2 || !kids.iter().any(refs) {
            return None;
        }
        let written = (self.attr_peek(list, "type")).and_then(|a| match self.attr_children(a) {
            &[t] if self.kind(t) == NodeKind::Text => Some(self.str(t)),
            _ => None,
        });
        let mut tag = joined_as(self.str(list), written)?;
        // One of no written type is of texts where all it names are.
        let untyped = tag == "math" && written.is_none() && self.str(list) != "mathList";
        if untyped {
            let texts = texts.get_or_insert_with(|| self.names_of_texts());
            let mut named = kids.iter().filter(|k| refs(k));
            if named.all(|&k| {
                self.kind(k) == NodeKind::Macro
                    && !self.macro_has_index(k)
                    && matches!(self.macro_path(k), &[name] if texts.contains(self.strings.get(name).trim()))
            }) {
                tag = "text";
            }
        }
        let made = self.joined_entries(kids, tag)?;
        (made.iter().any(|k| matches!(k, Kid::Joined(_)))).then_some(JoinedRefs {
            list,
            tag,
            simplify: tag == "math"
                && !ComponentType::from_tag(self.str(list)).is_some_and(is_list),
            kids: made,
        })
    }

    /// `kids` split as a list's are (LISTS-1.6), each entry of a reference
    /// and more joined: of two references or more, or, in texts, of one
    /// with text, or, in maths and numbers, of a call with either. `None` where an element is inside brackets.
    fn joined_entries(&self, kids: &[NodeId], tag: &str) -> Option<Vec<Kid>> {
        let text = || {
            (kids.iter())
                .filter(|&&k| self.kind(k) == NodeKind::Text)
                .flat_map(|&k| self.str(k).chars())
        };
        let balanced = brackets_balance(text());
        let bracket = |c: char| match c {
            '(' | '[' | '{' | '⟨' if balanced => 1,
            ')' | ']' | '}' | '⟩' if balanced => -1,
            _ => 0,
        };
        let commas = {
            let mut depth = 0i32;
            text().any(|c| {
                depth += bracket(c);
                c == ',' && depth <= 0
            })
        };
        let refs = |&k: &NodeId| self.kind(k) == NodeKind::Macro || self.is_from_function_macro(k);
        let mut out = Vec::new();
        let mut entry: Vec<Kid> = Vec::new();
        let mut depth = 0i32;
        let end = |entry: &mut Vec<Kid>, out: &mut Vec<Kid>| {
            let refs = entry.iter().filter(|k| matches!(k, Kid::Kept(_))).count();
            let words = (entry.iter()).any(|k| matches!(k, Kid::Text(t) if !t.trim().is_empty()));
            let call = (entry.iter())
                .any(|k| matches!(k, Kid::Kept(n) if self.is_from_function_macro(*n)));
            let joined = match tag {
                "text" => refs > 1 || refs > 0 && words,
                "boolean" => refs > 1 && !words,
                _ => call && (refs > 1 || words),
            };
            if !joined {
                out.append(entry);
                return;
            }
            // The spaces around it are no part of it.
            if let Some(Kid::Text(t)) = entry.first_mut() {
                *t = t.trim_start().to_string();
            }
            if let Some(Kid::Text(t)) = entry.last_mut() {
                *t = t.trim_end().to_string();
            }
            entry.retain(|k| !matches!(k, Kid::Text(t) if t.is_empty()));
            out.push(Kid::Joined(std::mem::take(entry)));
        };
        for &k in kids {
            match self.kind(k) {
                NodeKind::Text => {
                    let mut run = String::new();
                    for c in self.str(k).chars() {
                        depth += bracket(c);
                        let splits = if commas { c == ',' } else { c.is_whitespace() };
                        if depth > 0 || !splits {
                            run.push(c);
                            continue;
                        }
                        if !run.is_empty() {
                            entry.push(Kid::Text(std::mem::take(&mut run)));
                        }
                        end(&mut entry, &mut out);
                        out.push(Kid::Text(c.into()));
                    }
                    if !run.is_empty() {
                        entry.push(Kid::Text(run));
                    }
                }
                _ if refs(&k) => entry.push(Kid::Kept(k)),
                _ if depth > 0 => return None,
                _ => {
                    end(&mut entry, &mut out);
                    out.push(Kid::Kept(k));
                }
            }
        }
        end(&mut entry, &mut out);
        Some(out)
    }

    /// Writes each entry [`Self::joined_refs`] finds as one component. The
    /// version hash stays the document's.
    pub(crate) fn write_joined_refs(&mut self) {
        let found = self.joined_refs();
        if found.is_empty() {
            return;
        }
        self.keep_hash();
        let mut b = DastWriter::resume(std::mem::take(self));
        let mut lists = Vec::with_capacity(found.len());
        for JoinedRefs {
            list,
            tag,
            simplify,
            kids,
        } in found
        {
            lists.push((list, b.written_kids(kids, tag, simplify)));
        }
        *self = b.dast;
        for (list, kids) in lists {
            self.write_children(list, kids);
        }
    }
}

impl DastWriter {
    /// The nodes of `kids`, runs of text each one node.
    fn written_kids(&mut self, kids: Vec<Kid>, tag: &str, simplify: bool) -> Vec<NodeId> {
        let mut out = Vec::with_capacity(kids.len());
        let mut run = String::new();
        for kid in kids {
            if let Kid::Text(t) = &kid {
                run.push_str(t);
                continue;
            }
            self.written_text(&mut run, &mut out);
            out.push(match kid {
                Kid::Joined(held) => {
                    let held = self.written_kids(held, tag, simplify);
                    let tag = self.intern(tag);
                    let attrs = match simplify {
                        true => vec![(self.intern("simplify"), Vec::new())],
                        false => Vec::new(),
                    };
                    self.element(tag, attrs, &held)
                }
                Kid::Kept(n) => n,
                Kid::Text(_) => continue,
            });
        }
        self.written_text(&mut run, &mut out);
        out
    }

    fn written_text(&mut self, run: &mut String, out: &mut Vec<NodeId>) {
        if !run.is_empty() {
            let text = self.intern(&std::mem::take(run));
            out.push(self.leaf(NodeKind::Text, text));
        }
    }
}
