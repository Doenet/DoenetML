//! A choice's branches made when outlining: one template per case or
//! option, its content outlined like any other.

use super::Outlining;
use crate::compile::*;

/// Outlining, choices: one template per case or option, its content outlined
/// like any other. Plans nothing (ADR 0030).
impl Outlining<'_> {
    /// Give a choice element its branch templates. `<group rendered="c">`
    /// is a conditional content with one case.
    pub(super) fn add_choice(&mut self, t: TemplateId, e: ElemId, el: NodeId) -> Result<()> {
        let d = self.dast;
        // A choice a prop picks among is reactive; one with none is made at
        // load.
        let reactive = self.outlined(t).elems[e.index()]
            .component_type
            .choice_prop()
            .is_some();
        let tag = d.str(el).to_string();
        if d.attr(el, "extend").is_some() || d.attr(el, "copySource").is_some() {
            return Err(Error::Banned(format!(
                "extend on a <{tag}>: reference its interface names instead"
            )));
        }
        // (condition attribute, body nodes, weight) per branch, and its key.
        let mut branches: Vec<(Option<AttrId>, Vec<NodeId>, f64)> = Vec::new();
        let mut branch_keys: Vec<Box<str>> = Vec::new();
        // Whether each branch keeps the whitespace-only text it holds: a
        // group's, a case's, an else's and an option's do where what they
        // reach keeps it; a conditionalContent's own body does not (ADR
        // 0096).
        let mut keeps_blank: Vec<bool> = Vec::new();
        // The cases and else that carry a name, which names nothing.
        let mut named_cases: Vec<NodeId> = Vec::new();
        // Each option's `selectForVariants` (ADR 0085).
        let mut for_variants: Vec<Vec<String>> = Vec::new();
        // A case's or option's key (ADR 0017): its name, else its tag and
        // its position among the branches with that tag.
        let mut tag_counts: HashMap<&str, u32> = HashMap::new();
        let mut branch_key = |n: NodeId| -> Box<str> {
            if let Some(name) = self.rd().attr_name_str(n, "name") {
                return d.strings.get(name).trim().into();
            }
            let k = tag_counts.entry(d.str(n)).or_insert(0);
            *k += 1;
            format!("{}#{k}", d.str(n)).into()
        };
        let is_branch = |n: NodeId| {
            d.kind(n) == NodeKind::Element && matches!(d.str(n), "case" | "else" | "option")
        };
        if tag == "group" {
            branches.push((d.attr(el, "rendered"), d.children(el).to_vec(), 1.0));
            branch_keys.push("body".into());
            keeps_blank.push(self.blank_receiver);
        } else if reactive
            && d.attr(el, "condition").is_some()
            && !d.children(el).iter().any(|&n| is_branch(n))
        {
            branches.push((d.attr(el, "condition"), d.children(el).to_vec(), 1.0));
            branch_keys.push("body".into());
            keeps_blank.push(super::blank_text::keeps_blank_text(&self.author_tag(el)));
        } else {
            let want = if reactive {
                "<case> or <else>"
            } else {
                "<option>"
            };
            for &n in d.children(el) {
                match d.kind(n) {
                    NodeKind::Text if d.str(n).trim().is_empty() => {}
                    NodeKind::Other => {}
                    NodeKind::Element if reactive && matches!(d.str(n), "case" | "else") => {
                        branches.push((d.attr(n, "condition"), self.branch_body(n), 1.0));
                        if d.attr(n, "name").is_some() {
                            named_cases.push(n);
                        }
                        branch_keys.push(branch_key(n));
                        keeps_blank.push(self.blank_receiver);
                    }
                    NodeKind::Element if !reactive && d.str(n) == "option" => {
                        let weight = match d.attr(n, "selectWeight") {
                            Some(a) => self.rd().literal_attr(a, "selectWeight")?,
                            None => 1.0,
                        };
                        branches.push((None, self.branch_body(n), weight));
                        branch_keys.push(branch_key(n));
                        keeps_blank.push(self.blank_receiver);
                        let names = d.attr(n, "selectForVariants").map(|a| {
                            self.rd()
                                .attr_text(a)
                                .unwrap_or_default()
                                .split_whitespace()
                                .map(str::to_lowercase)
                                .collect()
                        });
                        for_variants.push(names.unwrap_or_default());
                    }
                    _ => {
                        return Err(Error::Unsupported(format!(
                            "the children of <{tag}> must be {want} elements"
                        )));
                    }
                }
            }
        }
        if branches.is_empty() && reactive {
            return Err(Error::Unsupported(format!("<{tag}> with no branches")));
        }
        // A case is made by its choice, not an element a name reaches: its
        // name keys its saved state (ADR 0017) and names no component. The
        // current core names it (`$c.conditionSatisfied`, an extend of
        // it), so this core says it does not rather than ignore it.
        for n in named_cases {
            let what = d.str(n).to_string();
            self.ar.warn(
                n,
                "cells-unsupported",
                &format!(
                    "a reference to a <{what}> by its name is not supported in this core: the name keeps its saved state across edits but names no component; name what is inside it and reference that through the <{tag}>"
                ),
            );
        }
        // A literal `numToSelect` is known here, for a reference to the
        // one option a select picks (`$s.x`); any other is planned with
        // the choice and evaluated by the check, which also checks the
        // select can draw its picks (ADR 0037).
        let (num_to_select, with_replacement) = if reactive {
            (Some(1), false)
        } else {
            // A select's `type` is the type the parser's normalizer wrapped
            // each piece of its bare text in, one option a piece
            // (`<select type="number">1 5 7</select>`, `selectSugar`): its
            // options say it, so the select itself reads nothing more of
            // it (ADR 0074).
            d.attr(el, "type");
            let num = match d.attr(el, "numToSelect") {
                Some(a) if self.rd().attr_text(a).is_some() => {
                    Some(self.rd().literal_attr(a, "numToSelect")?)
                }
                Some(_) => None,
                None => Some(1.0),
            };
            if let Some(num) = num
                && (num < 0.0 || num.fract() != 0.0)
            {
                return Err(Error::BadValue {
                    attr: "numToSelect".into(),
                    text: num.to_string(),
                });
            }
            (
                num.map(|n| n as u32),
                self.rd().attr_flag(el, "withReplacement"),
            )
        };
        let mut templates = Vec::with_capacity(branches.len());
        for ((_, nodes, _), &keep) in branches.iter().zip(&keeps_blank) {
            let sub = self.push_template(Some((t, e)));
            let kids = self.add_children(sub, None, ROOT_SCOPE, nodes, keep);
            self.outlined_mut(sub).children = kids;
            templates.push(sub);
        }
        // A conditional content's names, and those of a select that picks
        // one, are visible outside it, as a group's are (CHOICES-1.5);
        // a select that picks several keeps them private, as a repeat
        // does.
        if reactive || num_to_select == Some(1) {
            self.register_branch_names(t, e, &templates);
        }
        let id = self.settled.choices.len();
        self.settled.choices.push(ChoiceDef {
            at: (t, e),
            reactive,
            branches: templates,
            branch_keys,
            conditions: branches.iter().map(|b| b.0).collect(),
            num_to_select,
            with_replacement,
            weights: branches.iter().map(|b| b.2).collect(),
            for_variants: if for_variants.iter().any(|v| !v.is_empty()) {
                for_variants
            } else {
                Vec::new()
            },
            iface: HashMap::new(),
            used: Vec::new(),
            used_at: HashMap::new(),
        });
        self.outlined_mut(t).elems[e.index()].body = Body::Choice(ChoiceId::from_index(id));
        Ok(())
    }

    /// Register the names choice `e` of template `t` shows from its
    /// branches at `e`'s ancestors: each name an element of one of
    /// `branches` carries and the branch reaches from its root, so a bare
    /// `$x` finds the choice and is read as `$cc.x` (CHOICES-1.5). Whether
    /// every branch declares it, with one type, is the interface's to
    /// check. A name beside the choice and one inside it are ambiguous
    /// (NAMES-1.2).
    fn register_branch_names(&mut self, t: TemplateId, e: ElemId, branches: &[TemplateId]) {
        let names = &mut self.settled.names;
        let templates = &self.settled.templates;
        let mut ids: Vec<NameId> = Vec::new();
        for &b in branches {
            for el in &templates[b.index()].elems {
                if el.name != StrId::NONE
                    && let Some(id) = names.id_of(self.dast, el.name)
                    && names.entry(b, ROOT_SCOPE, id).is_some()
                {
                    ids.push(id);
                }
            }
        }
        ids.sort_unstable();
        ids.dedup();
        let tpl = &templates[t.index()];
        for id in ids {
            let mut a = tpl.elems[e.index()].name_scope;
            loop {
                names
                    .by_scope
                    .entry((t, a, id))
                    .and_modify(|o| *o = AMBIGUOUS)
                    .or_insert(e);
                if a == ROOT_SCOPE {
                    break;
                }
                a = tpl.elems[a.index()].name_scope;
            }
        }
    }

    /// A case's or option's content. The normalizer wraps a case's children
    /// in a `<group>`; that group is the branch itself, not content.
    fn branch_body(&self, n: NodeId) -> Vec<NodeId> {
        let d = self.dast;
        let content: Vec<NodeId> = d
            .children(n)
            .iter()
            .copied()
            .filter(|&c| !self.rd().is_blank(c))
            .collect();
        match content.as_slice() {
            [g] if d.kind(*g) == NodeKind::Element
                && d.str(*g) == "group"
                && d.attrs(*g).len() == 0 =>
            {
                d.children(*g).to_vec()
            }
            _ => d.children(n).to_vec(),
        }
    }
}
