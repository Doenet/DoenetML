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
        // Each option's `selectForVariants` (ADR 0085).
        let mut for_variants: Vec<Vec<String>> = Vec::new();
        // The `<case>` or `<else>` each branch is written in, if any.
        let mut written_in: Vec<Option<NodeId>> = Vec::new();
        // A case's or option's key (ADR 0017): its name, else its tag and
        // its position among the branches with that tag.
        let mut tag_counts: HashMap<&str, u32> = HashMap::default();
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
                        branch_keys.push(branch_key(n));
                        keeps_blank.push(self.blank_receiver);
                        written_in.push(Some(n));
                    }
                    NodeKind::Element if !reactive && d.str(n) == "option" => {
                        // An option written with copy is the option it
                        // names, less what it writes itself (COPIES-1.1,
                        // #3900).
                        let source = self.copied_option(n)?;
                        let written = |name: &str| {
                            d.attr(n, name)
                                .or_else(|| source.and_then(|s| d.attr(s, name)))
                        };
                        let weight = match written("selectWeight") {
                            Some(a) => self.rd().literal_attr(a, "selectWeight")?,
                            None => 1.0,
                        };
                        let mut body = source.map(|s| self.branch_body(s)).unwrap_or_default();
                        body.extend(self.branch_body(n));
                        branches.push((None, body, weight));
                        branch_keys.push(branch_key(n));
                        keeps_blank.push(self.blank_receiver);
                        let names = written("selectForVariants").map(|a| {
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
        // name keys its saved state (ADR 0017) and names no component. A
        // reference to it is the error, where it is written
        // (`doenet-e0061`); the name alone says nothing.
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
        written_in.resize(branches.len(), None);
        // In an element whose content is math text, a branch of text and
        // references is a math of its own, as that element reads it: the
        // choice is then one of one math per branch, which the math reads
        // as the branch chosen (ADR 0076 §5, CORE-REQUESTS row 14).
        let math_owner = self.math_choices.get(&el).copied();
        for (((_, nodes, _), &keep), &case) in branches.iter().zip(&keeps_blank).zip(&written_in) {
            let sub = self.push_template(Some((t, e)));
            // A case's `fixed` and `fixLocation` hold what it holds, as
            // any container's do (INHERITANCE-1.1): read, even where its
            // content plans no hold.
            if let Some(case) = case {
                for name in &crate::components::HOLD_PROPS[..crate::components::DISABLED] {
                    d.attr(case, name);
                }
            }
            self.outlined_mut(sub).written_in = case;
            let text_only = nodes.iter().all(|&n| {
                matches!(
                    d.kind(n),
                    NodeKind::Text | NodeKind::Macro | NodeKind::Other
                )
            });
            if let Some(owner) = math_owner
                && text_only
                && nodes.iter().any(|&n| d.kind(n) != NodeKind::Other)
                && let Some(Settle::FromMathText(settled)) =
                    ComponentType::from_tag(d.str(owner)).and_then(|ty| ty.def().settle)
            {
                let read = self.math_read(owner);
                let mt = self.rd().own_math_text(nodes, read);
                let ty = match &mt {
                    Ok(mt) => settled(mt.tokens()),
                    Err(_) => ComponentType::from_tag(d.str(owner)).expect("a tag"),
                };
                let x = self.add_synthetic(sub, ty, StrId::NONE);
                // Read as the math it is written in reads its text: that
                // element's attributes (`format`, `simplify`).
                self.outlined_mut(sub).elems[x.index()].source = owner;
                self.work.math_texts.push(((sub, x), mt));
                self.work.to_plan.push((sub, x));
                self.outlined_mut(sub).children = vec![Child::Elem(x)];
                templates.push(sub);
                continue;
            }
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
            iface: HashMap::default(),
            used: Vec::new(),
            used_at: HashMap::default(),
            follows: None,
            follow_pick: None,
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
    pub(super) fn register_branch_names(
        &mut self,
        t: TemplateId,
        e: ElemId,
        branches: &[TemplateId],
    ) {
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

    /// The `<option>` an `<option copy="$o">` copies, by its path of names
    /// (`$o1`, `$s1.a`): the one element of the first name in the
    /// document, then the one of each next name inside it. None for an
    /// option written without copy; an error for one whose path names no
    /// one `<option>` this way.
    fn copied_option(&self, n: NodeId) -> Result<Option<NodeId>> {
        let d = self.dast;
        let Some(a) = d.attr(n, "extend") else {
            return Ok(None);
        };
        let refused = || {
            Error::Unsupported(format!(
                "<option {}=\"{}\"> that names no one <option> by its names",
                d.attr_name(a),
                self.rd().attr_text(a).unwrap_or_default()
            ))
        };
        let path = match d.attr_children(a) {
            [m] if d.kind(*m) == NodeKind::Macro && !d.macro_has_index(*m) => d.macro_path(*m),
            _ => return Err(refused()),
        };
        let named = |within: Option<NodeId>, name: StrId| -> Option<NodeId> {
            let want = d.strings.get(name);
            let mut found = None;
            let mut stack: Vec<NodeId> = match within {
                Some(w) => d.children(w).to_vec(),
                None => (0..d.len())
                    .map(NodeId::from_index)
                    .filter(|&m| d.kind(m) == NodeKind::Element)
                    .collect(),
            };
            let deep = within.is_some();
            while let Some(m) = stack.pop() {
                if d.kind(m) != NodeKind::Element {
                    continue;
                }
                if self
                    .rd()
                    .attr_name_str(m, "name")
                    .is_some_and(|s| d.strings.get(s).trim() == want)
                {
                    if found.is_some_and(|f| f != m) {
                        return None;
                    }
                    found = Some(m);
                }
                if deep {
                    stack.extend(d.children(m));
                }
            }
            found
        };
        let mut at = None;
        for &name in path {
            at = Some(named(at, name).ok_or_else(refused)?);
        }
        match at {
            Some(o) if o != n && d.str(o) == "option" => Ok(Some(o)),
            _ => Err(refused()),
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
