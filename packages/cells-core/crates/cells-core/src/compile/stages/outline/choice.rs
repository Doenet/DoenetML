//! A choice's branches made when outlining: one template per case or
//! option, its content outlined like any other.

use super::Outlining;
use crate::compile::*;
use crate::components::parts::Wrapper;

/// Outlining, choices: one template per case or option, its content outlined
/// like any other. Plans nothing (ADR 0030).
impl Outlining<'_> {
    /// The element whose math text reads select `el` by a bare `$name`,
    /// when every option of it is text alone (`<option>1, 2</option>`):
    /// each option is then a math of its own, read as that element reads
    /// its text, as in a select written in it (#3668). An `<answer>`'s and
    /// an `<award>`'s content are math text so read.
    fn math_reader_of(
        &self,
        el: NodeId,
        branches: &[(Option<AttrId>, Vec<NodeId>, f64)],
    ) -> Option<NodeId> {
        let d = self.dast;
        if d.str(el) != "select" || branches.is_empty() {
            return None;
        }
        let text_alone = branches.iter().all(|(_, nodes, _)| {
            nodes.iter().all(|&n| d.kind(n) == NodeKind::Text)
                && nodes.iter().any(|&n| !d.str(n).trim().is_empty())
        });
        if !text_alone {
            return None;
        }
        let name = self.rd().attr_name_str(el, "name")?;
        let name = d.strings.get(name).trim();
        let reads_math = |owner: NodeId| {
            d.kind(owner) == NodeKind::Element
                && (matches!(d.str(owner), "answer" | "award")
                    || ComponentType::from_tag(d.str(owner))
                        .is_some_and(|ty| matches!(ty.def().settle, Some(Settle::FromMathText(_)))))
        };
        NodeId::below(d.len()).find(|&owner| {
            reads_math(owner)
                && d.children(owner).iter().any(|&m| {
                    d.kind(m) == NodeKind::Macro
                        && !d.macro_has_index(m)
                        && matches!(d.macro_path(m), [part] if d.strings.get(*part) == name)
                })
        })
    }

    /// Whether select `el`, every option of it text alone, is named whole
    /// by a bare `$name` somewhere: each option is then a `<text>` of its
    /// own, so the pick is one component, shown where it is named
    /// (CHOICES-1.8).
    fn text_options_named_whole(
        &self,
        el: NodeId,
        branches: &[(Option<AttrId>, Vec<NodeId>, f64)],
    ) -> bool {
        let d = self.dast;
        if d.str(el) != "select" || branches.is_empty() {
            return false;
        }
        let text_alone = branches.iter().all(|(_, nodes, _)| {
            nodes.iter().all(|&n| d.kind(n) == NodeKind::Text)
                && nodes.iter().any(|&n| !d.str(n).trim().is_empty())
        });
        text_alone && self.named_whole(el)
    }

    /// Whether conditional `el` is named whole by a reference somewhere
    /// (`$g`, `$m.g`): each case of it that is text alone is then a `<text>`
    /// of its own, so what reads the reference reads the case shown
    /// (CHOICES-1.8, #5628).
    fn conditional_named_whole(&self, el: NodeId) -> bool {
        let d = self.dast;
        d.str(el) == "conditionalContent" && self.named_whole(el)
    }

    /// Whether a reference somewhere names `el` whole: by its own name last
    /// in a path (`$x`, `$m.x`, `$r[2].x`), or by that of a wrapper `el` is
    /// all of, which stands for it (`$g`, `$r[2]`; LISTS-2.4).
    fn named_whole(&self, el: NodeId) -> bool {
        let d = self.dast;
        let wrapper = |n: NodeId| Wrapper::of(d.str(n));
        let mut at = el;
        loop {
            // An index after a repeat's own name is one iteration.
            let repeats = at != el && wrapper(at) == Some(Wrapper::Repeat);
            if let Some(name) = self.rd().attr_name_str(at, "name") {
                let name = d.strings.get(name).trim();
                if NodeId::below(d.len()).any(|m| {
                    d.kind(m) == NodeKind::Macro
                        && (repeats || !d.macro_ends_in_index(m))
                        && (d.macro_path(m).last())
                            .is_some_and(|&part| d.strings.get(part).trim() == name)
                }) {
                    return true;
                }
            }
            let shown = |&&k: &&NodeId| match d.kind(k) {
                NodeKind::Text => !d.str(k).trim().is_empty(),
                NodeKind::Element => !ComponentType::from_tag(d.str(k))
                    .is_some_and(ComponentType::is_defined_not_shown),
                _ => true,
            };
            let holds_it = |&n: &NodeId| {
                d.kind(n) == NodeKind::Element
                    && d.children(n).contains(&at)
                    && d.children(n).iter().filter(shown).count() == 1
                    && matches!(wrapper(n), Some(Wrapper::Group | Wrapper::Repeat))
            };
            match NodeId::below(d.len()).find(holds_it) {
                Some(n) => at = n,
                None => return false,
            }
        }
    }

    /// Settle whether each select picks with replacement, where its
    /// `withReplacement` is no literal, now that every element is made: a
    /// constant, or one other selection's pick (CHOICES-2.6, #5347). One
    /// that is neither is an error where the select is planned.
    pub(super) fn settle_replacements(&mut self) {
        let mut looping = Vec::new();
        for i in 0..self.settled.choices.len() {
            let Some((a, (t, e))) = self.settled.choices[i].replacement_at else {
                continue;
            };
            let scope = self.outlined(t).elems[e.index()].name_scope;
            let says = self
                .rd()
                .flag_param(&self.ar, t, scope, self.dast.attr_children(a));
            let def = &mut self.settled.choices[i];
            match says {
                FlagParam::Known(b) => def.with_replacement = b,
                FlagParam::Picked(at, options) => def.replacement_by = Some((at, options)),
                _ => {}
            }
        }
        // A pick that a chain of these leads back to itself is a cycle, an
        // error where the first of it is, and no pick is made of it.
        for i in 0..self.settled.choices.len() {
            let mut seen = vec![self.settled.choices[i].at];
            let mut next = self.settled.choices[i].replacement_by.as_ref().map(|r| r.0);
            while let Some((t, e)) = next.filter(|at| !seen.contains(at)) {
                seen.push((t, e));
                next = match self.outlined(t).elems[e.index()].body {
                    Body::Choice(cid) => {
                        let def = &self.settled.choices[cid.index()];
                        def.replacement_by.as_ref().map(|r| r.0)
                    }
                    _ => None,
                };
            }
            if next == Some(seen[0]) {
                looping.push(i);
            }
        }
        for i in looping {
            let (t, e) = self.settled.choices[i].at;
            self.settled.choices[i].replacement_by = None;
            let at = self.rd().elem_label(t, e);
            self.boxes.box_in_place(
                &self.settled.templates,
                &mut self.tables,
                t,
                e,
                Error::Cycle(at),
            );
        }
    }

    /// Give a choice element its branch templates.
    pub(super) fn add_choice(&mut self, t: TemplateId, e: ElemId, el: NodeId) -> Result<()> {
        let d = self.dast;
        // A choice a prop picks among is reactive; one with none is made at
        // load.
        let reactive = self.outlined(t).elems[e.index()]
            .component_type
            .choice_prop()
            .is_some();
        let tag = d.str(el).to_string();
        // Of this choice alone: a choice it holds is outlined as written.
        let made = self.choice_made.take();
        let extends = d.extend_attr_count(el) > 0 && made.is_none();
        if d.attr(el, "copySource").is_some() {
            return Err(Error::BannedFor {
                reason: "names",
                message: format!("extend on a <{tag}>: reference its interface names instead"),
            });
        }
        // An extend or a copy of a reactive choice is its referent's
        // DoenetML outlined again, once names resolve (#3767); so is one
        // of a select, which an extend shows with its referent's picks
        // (ADR 0140).
        if extends {
            self.choice_extends.push((t, e));
            return Ok(());
        }
        let as_written = made.is_none();
        let made = made.unwrap_or_default();
        // A `condition` written beside cases is ignored
        // (conditionalContent.condition-with-cases).
        if reactive
            && as_written
            && d.children(el)
                .iter()
                .any(|&n| d.kind(n) == NodeKind::Element && matches!(d.str(n), "case" | "else"))
            && d.attr(el, "condition").is_some()
        {
            self.warn_condition_ignored(el);
        }
        // (condition attribute, body nodes, weight) per branch, and its key.
        let mut branches: Vec<(Option<AttrId>, Vec<NodeId>, f64)> = Vec::new();
        let mut branch_keys: Vec<Box<str>> = Vec::new();
        let mut weights_at: Vec<(usize, NodeId, AttrId)> = Vec::new();
        // Whether each branch keeps the whitespace-only text it holds: a
        // group's, a case's, an else's and an option's do where what they
        // reach keeps it; a conditionalContent's own body does not (ADR
        // 0096).
        let mut keeps_blank: Vec<bool> = Vec::new();
        // Each option's `selectForVariants` (ADR 0085).
        let mut for_variants: Vec<Vec<String>> = Vec::new();
        // The `<case>` or `<else>` each branch is written in, if any.
        let mut written_in: Vec<Option<NodeId>> = Vec::new();
        // The children of a select that do nothing.
        let mut no_options: Vec<NodeId> = Vec::new();
        // Options whose `selectForVariants` is written with a reference.
        let mut variants_by_reference: Vec<NodeId> = Vec::new();
        // Options written with `extend`, which are no options.
        let mut extended_options: Vec<NodeId> = Vec::new();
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
        let want = if reactive {
            "<case> or <else>"
        } else {
            "<option>"
        };
        // Its own condition and content, the one branch; with no
        // condition, always shown (#3765). A copy of it takes the
        // condition it writes itself, the children it writes after its
        // referent's (#3767), and then the cases it writes.
        let one_case = reactive && self.is_one_case(el);
        let whole_body = one_case && !d.children(el).iter().any(|&n| is_branch(n));
        if whole_body {
            let condition = made.condition.or_else(|| d.attr(el, "condition"));
            let mut body = d.children(el).to_vec();
            body.extend(made.body.iter().flat_map(|&n| self.branch_body(n)));
            branches.push((condition, body, 1.0));
            branch_keys.push("body".into());
            keeps_blank.push(super::blank_text::keeps_blank_text(&self.author_tag(el)));
            written_in.push(None);
        }
        let written = if whole_body { &[] } else { d.children(el) };
        for &n in written.iter().chain(&made.branches) {
            match d.kind(n) {
                NodeKind::Text if d.str(n).trim().is_empty() => {}
                NodeKind::Other => {}
                // The content a copy of a conditional written with cases
                // writes, with no case of its own: one more case, always
                // shown when reached, its condition ignored.
                NodeKind::Element
                    if reactive
                        && made.branches.contains(&n)
                        && (d.str(n) == "conditionalContent" || self.made_by_sugar(n)) =>
                {
                    branches.push((None, self.branch_body(n), 1.0));
                    branch_keys.push(branch_key(n));
                    keeps_blank.push(self.blank_receiver);
                    written_in.push(None);
                }
                NodeKind::Element if reactive && matches!(d.str(n), "case" | "else") => {
                    // The one case a `condition` is written as takes the
                    // condition and the content a copy writes (#3767).
                    let of_copy = one_case && self.made_by_sugar(n);
                    let own_condition = made.condition.filter(|_| of_copy);
                    // A case or an else written with `copy` is the one it
                    // names, less what it writes itself (#3836).
                    let source = self.copied_branch(n, d.str(n))?;
                    let condition = own_condition
                        .or_else(|| d.attr(n, "condition"))
                        .or_else(|| source.and_then(|s| d.attr(s, "condition")));
                    let mut body = source.map(|s| self.branch_body(s)).unwrap_or_default();
                    body.extend(self.branch_body(n));
                    if of_copy {
                        body.extend(made.body.iter().flat_map(|&n| self.branch_body(n)));
                    }
                    branches.push((condition, body, 1.0));
                    branch_keys.push(branch_key(n));
                    keeps_blank.push(self.blank_receiver);
                    written_in.push(Some(n));
                }
                // An option means something only in its select: one
                // written with `extend` is no option, an error at it
                // (REFERENCES-1.9, #5087). A copy of one is one.
                NodeKind::Element
                    if !reactive
                        && d.str(n) == "option"
                        && !made.branches.contains(&n)
                        && d.attr(n, "extend").is_some()
                        && d.attr(n, "copy").is_none() =>
                {
                    extended_options.push(n);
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
                        // One that reads the select is a cycle, an
                        // error at the reference (#5129).
                        Some(a)
                            if let Some(m) = self.rd().single_macro(a)
                                && let Some(cycle) = self.rd().cycle_through_holder(t, e, m) =>
                        {
                            return Err(cycle);
                        }
                        // One written with a reference: the check's.
                        Some(a) if self.rd().attr_text(a).is_none() => {
                            let own = d.attr(n, "selectWeight").is_some();
                            let by = source.filter(|_| !own).unwrap_or(n);
                            weights_at.push((branches.len(), by, a));
                            1.0
                        }
                        Some(a) => self.rd().literal_attr(a, "selectWeight")?,
                        None => 1.0,
                    };
                    let mut body = source.map(|s| self.branch_body(s)).unwrap_or_default();
                    body.extend(self.branch_body(n));
                    branches.push((None, body, weight));
                    branch_keys.push(branch_key(n));
                    keeps_blank.push(self.blank_receiver);
                    // Variants are chosen at load, before references:
                    // one written with a reference is an error at it,
                    // read as not written (DIAGNOSTICS-2.8, #5234).
                    let for_attr = written("selectForVariants");
                    if let Some(a) = for_attr
                        && self.rd().attr_text(a).is_none()
                        && d.attr(n, "selectForVariants").is_some()
                    {
                        variants_by_reference.push(n);
                    }
                    let names = for_attr.map(|a| {
                        self.rd()
                            .attr_text(a)
                            .unwrap_or_default()
                            .split_whitespace()
                            .map(str::to_lowercase)
                            .collect()
                    });
                    for_variants.push(names.unwrap_or_default());
                }
                // Made beside the choice (`add_children`, #3899).
                _ if self.beside_branches(n, reactive) => {}
                // Any other child of a select does nothing, with a
                // warning at it (DIAGNOSTICS-2.1, #3899).
                _ if !reactive => {
                    super::mark_read(d, n);
                    if as_written {
                        no_options.push(n);
                    }
                }
                _ => {
                    return Err(Error::Unsupported(format!(
                        "the children of <{tag}> must be {want} elements"
                    )));
                }
            }
        }
        // An `<else>` (a case with no condition, once read) that holds
        // nothing is a conditional with none: what a
        // tag is made of is missing while it is chosen (VALUES-1.2, #4457).
        if reactive
            && branches.len() > 1
            && let Some((None, body, _)) = branches.last()
            && body
                .iter()
                .all(|&n| d.kind(n) == NodeKind::Text && d.str(n).trim().is_empty())
            && written_in
                .last()
                .is_some_and(|n| n.is_some_and(|n| d.attrs(n).len() == 0))
        {
            branches.pop();
            branch_keys.pop();
            keeps_blank.pop();
            written_in.pop();
        }
        for n in extended_options {
            let mut diagnostic = crate::diagnostics::Diagnostic::warning(
                "doenet-e0061",
                Some(n),
                "`<option>` is part of a `<select>`, and means something only there, so it can't be extended.".into(),
            );
            diagnostic.kind = crate::diagnostics::Kind::Error;
            diagnostic.args = crate::diagnostics::texts(vec![
                ("componentType", "option".to_string()),
                ("parentType", "select".to_string()),
            ]);
            self.ar.report(diagnostic);
        }
        for n in variants_by_reference {
            let tag = d.str(n).to_string();
            crate::compile::diagnostics::error_at_attr_with(
                &mut self.ar,
                n,
                "selectForVariants",
                "doenet-w0106",
                "`selectForVariants` can't be written with a reference: variants are chosen when the document loads, before references are read. Write the variants' names as text.",
                vec![
                    ("attribute", "selectForVariants".to_string()),
                    ("componentType", tag),
                ],
            );
        }
        for n in no_options {
            self.warn_no_option(n);
        }
        // A select whose `numToSelect` is 0 or below picks nothing,
        // silently, with no options too (CHOICES-2.5, #5475): it is given
        // one empty option it never picks.
        if !reactive
            && branches.is_empty()
            && d.attr(el, "numToSelect").is_some_and(|a| {
                self.rd()
                    .attr_text(a)
                    .and_then(|t| t.trim().parse::<f64>().ok())
                    .is_some_and(|n| n <= 0.0)
            })
        {
            branches.push((None, Vec::new(), 1.0));
            branch_keys.push("option#0".into());
            keeps_blank.push(self.blank_receiver);
            for_variants.push(Vec::new());
        }
        if branches.is_empty() {
            return Err(if reactive {
                Error::Unsupported(format!("<{tag}> with no branches"))
            } else {
                // Its error alone is reported: what reads it is missing
                // (#3903).
                Error::UnsupportedFor {
                    reason: "noOptions",
                    message: format!("<{tag}> with no options: it has nothing to pick"),
                }
            });
        }
        // A case is no element of its own, so what its condition evaluates
        // (`$$f(1) = 2`) is the choice's.
        for condition in branches.iter().filter_map(|b| b.0) {
            self.add_evaluations_in(t, d.attr_children(condition).to_vec(), e);
        }
        // What a named case tells about its condition, where something
        // reads it (#3835). An `<else>` has none to tell
        // (conditionalContent.else-no-condition): the parser writes one as
        // a case with no condition, so a case with none tells nothing.
        for (k, n) in written_in.iter().enumerate() {
            if let Some(n) = *n
                && branches[k].0.is_some()
                && let Some(name) = self.rd().attr_name_str(n, "name")
                // One name of two branches is neither's (NAMES-1.2).
                && branch_keys.iter().filter(|key| ***key == *d.strings.get(name).trim()).count() == 1
                && self.condition_told(name)
            {
                let ty = Role::CaseCondition.ty();
                let x = self.push_elem(t, NodeId::NONE, ty, name, e)?;
                let told = &mut self.outlined_mut(t).elems[x.index()];
                told.mark_value();
                told.set_source(n);
                self.work.to_plan.push((t, x));
            }
        }
        // A case is made by its choice, not an element a name reaches: its
        // name keys its saved state (ADR 0017) and names no component. A
        // reference to it is the error, where it is written
        // (`doenet-e0061`); the name alone says nothing.
        // A literal `numToSelect` is known here, for a reference to the
        // one option a select picks (`$s.x`); any other is planned with
        // the choice and evaluated by the check, which also checks the
        // select can draw its picks (ADR 0037).
        let (num_to_select, count_at, with_replacement, replacement_at) = if reactive {
            (Some(1), None, false, None)
        } else {
            // A select's `type` is the type the parser's normalizer wrapped
            // each piece of its bare text in, one option a piece
            // (`<select type="number">1 5 7</select>`, `selectSugar`): its
            // options say it, so the select itself reads nothing more of
            // it (ADR 0074). One that names no type is an error at it
            // (DIAGNOSTICS-2.8, #3072): the parser reports it where it
            // read text as options; here, where the options are written.
            if let Some(a) = d.attr(el, "type")
                && let Some(text) = self.rd().attr_text(a)
            {
                let text = text.trim().to_string();
                let known = ["math", "text", "number", "boolean"]
                    .iter()
                    .any(|k| k.eq_ignore_ascii_case(&text));
                let reported = d.parse_errors().iter().any(|e| {
                    e.code.as_deref() == Some("doenet-e0099")
                        && e.args.iter().any(|(k, v)| k == "type" && *v == text)
                });
                if !known && !reported {
                    self.ar.error_at(
                        el,
                        &Error::BadKeyword {
                            attr: "type".into(),
                            text,
                            allowed: "math, text, number, boolean".into(),
                        },
                    );
                }
            }
            // A copy or an extend that writes its own count (`<select
            // copy="$s" numToSelect="2"/>`) picks as many; else the
            // source's (#3893).
            let own_count = |name: &str| {
                made.own
                    .filter(|&o| {
                        o != NodeId::NONE
                            && d.kind(o) == NodeKind::Element
                            && d.attr_peek(o, name).is_some()
                    })
                    .unwrap_or(el)
            };
            let count_node = own_count("numToSelect");
            let replacement_node = own_count("withReplacement");
            let count_at = d.attr(count_node, "numToSelect");
            let num = match count_at {
                // One only as `1` is written: `01` is a count that happens
                // to be 1, so a collection (CHOICES-1.8, #3860).
                Some(a) if let Some(text) = self.rd().attr_text(a) => {
                    // Constant math is its value, read here too (`1+2`,
                    // ATTRIBUTES-1.1, #5085).
                    let num = match self.rd().literal_attr(a, "numToSelect") {
                        Ok(num) => num,
                        Err(error) => crate::compile::constant_math(text.trim())
                            .filter(|n| !n.is_nan())
                            .ok_or(error)?,
                    };
                    (num != 1.0 || text.trim() == "1").then_some(num)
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
            if let Some(num) = num.filter(|&n| n > crate::limits::MAX_PICKS as f64) {
                return Err(crate::limits::too_many_picks(num));
            }
            // One that is no literal is settled once every name is made
            // (`settle_replacements`).
            let written = d.attr(replacement_node, "withReplacement");
            let text = written.map(|a| self.rd().attr_text(a));
            let replacement_at = written.filter(|_| text == Some(None)).map(|a| (a, (t, e)));
            // A comparison of numbers is a constant too (`1>0`).
            let said = text.flatten().and_then(|s| constant_condition(&s));
            let with_replacement = replacement_at.is_none()
                && said.map_or_else(
                    || self.rd().attr_flag(replacement_node, "withReplacement"),
                    |v| v.holds,
                );
            (
                num.map(|n| n as u32),
                count_at,
                with_replacement,
                replacement_at,
            )
        };
        let mut templates = Vec::with_capacity(branches.len());
        written_in.resize(branches.len(), None);
        // In an element whose content is math text, a branch of text and
        // references is a math of its own, as that element reads it: the
        // choice is then one of one math per branch, which the math reads
        // as the branch chosen (ADR 0076 §5, CORE-REQUESTS row 14).
        let math_owner = self
            .math_choices
            .get(&el)
            .copied()
            .or_else(|| self.math_reader_of(el, &branches));
        // The options, in order, where each branch is one.
        let options: Vec<NodeId> = d
            .children(el)
            .iter()
            .chain(&made.branches)
            .copied()
            .filter(|&n| d.kind(n) == NodeKind::Element && d.str(n) == "option")
            .collect();
        let text_whole = math_owner.is_none()
            && options.len() == branches.len()
            && self.text_options_named_whole(el, &branches);
        // Whether a branch is text alone, and not blank.
        let words_alone = |nodes: &[NodeId]| {
            nodes.iter().all(|&n| d.kind(n) == NodeKind::Text)
                && nodes.iter().any(|&n| !d.str(n).trim().is_empty())
        };
        let cases_whole = reactive
            && math_owner.is_none()
            && !self.boolean_choices.contains(&el)
            && branches.iter().any(|(_, nodes, _)| words_alone(nodes))
            && self.conditional_named_whole(el);
        let mut words_only = cases_whole;
        // Cases that write only `true` and `false` are booleans.
        let truths = cases_whole
            && branches.iter().all(|(_, nodes, _)| {
                let words: String = nodes.iter().map(|&n| d.str(n)).collect();
                words_alone(nodes) && matches!(words.trim(), "true" | "false")
            });
        for (k, (((_, nodes, _), &keep), &case)) in branches
            .iter()
            .zip(&keeps_blank)
            .zip(&written_in)
            .enumerate()
        {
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
            let math = ComponentType::from_tag("math").expect("a tag");
            if let Some(owner) = math_owner
                && (text_only || self.rd().is_math_of_its_own(math, nodes))
                // An empty case is the blank math.
                && (nodes.is_empty() || nodes.iter().any(|&n| d.kind(n) != NodeKind::Other))
                && let Some(Settle::FromMathText(settled)) = ComponentType::from_tag(d.str(owner))
                    .and_then(|ty| ty.def().settle)
                    .filter(|s| matches!(s, Settle::FromMathText(_)))
                    .or_else(|| ComponentType::from_tag("math").and_then(|ty| ty.def().settle))
            {
                let read = self.math_read(owner);
                let mt = self.rd().own_math_text(nodes, read);
                let ty = match &mt {
                    Ok(mt) => settled(mt.tokens()),
                    Err(_) => ComponentType::from_tag(d.str(owner))
                        .filter(|ty| matches!(ty.def().settle, Some(Settle::FromMathText(_))))
                        .or_else(|| ComponentType::from_tag("math"))
                        .expect("a tag"),
                };
                let x = self.add_synthetic(sub, ty, StrId::NONE);
                // Read as the math it is written in reads its text: that
                // element's attributes (`format`, `simplify`).
                self.outlined_mut(sub).elems[x.index()].set_source(owner);
                // The elements among its text, as a `<math>`'s own (#5626).
                if !text_only {
                    let written: Vec<NodeId> = (nodes.iter().copied())
                        .filter(|&n| {
                            self.rd().is_value_element(math, n)
                                || self.rd().is_spliced_element(math, n)
                                || (d.kind(n) == NodeKind::Element
                                    && d.str(n) == "conditionalContent")
                        })
                        .collect();
                    let kids = self.add_children(sub, Some(x), ROOT_SCOPE, &written, false);
                    // A group's are its own content there (PLACEMENT-1.1).
                    let mut values = self.value_kids(sub, math, NodeId::NONE, &kids);
                    values.extend(
                        kids.iter()
                            .filter(|k| {
                                matches!(k, Child::Elem(y) if matches!(
                                    self.outlined(sub).elems[y.index()].body,
                                    Body::Choice(_)
                                ))
                            })
                            .cloned(),
                    );
                    self.mark_values(sub, &values);
                    self.outlined_mut(sub).elems[x.index()].children = kids;
                }
                self.work.math_texts.push(((sub, x), mt));
                self.work.to_plan.push((sub, x));
                self.outlined_mut(sub).children = vec![Child::Elem(x)];
                templates.push(sub);
                continue;
            }
            // In a boolean, such a case is a boolean of its own, read as
            // its content: a condition reads the case shown, and nothing
            // while none is (CHOICES-1.8, #5217).
            if text_only
                && self.boolean_choices.contains(&el)
                && nodes.iter().any(|&n| match d.kind(n) {
                    NodeKind::Text => !d.str(n).trim().is_empty(),
                    k => k == NodeKind::Macro,
                })
            {
                let ty = ComponentType::from_tag("boolean").expect("a tag");
                let x = self.add_synthetic(sub, ty, StrId::NONE);
                let kids = self.add_children(sub, Some(x), ROOT_SCOPE, nodes, keep);
                {
                    let el_x = &mut self.outlined_mut(sub).elems[x.index()];
                    el_x.children = kids;
                    el_x.set_source(case.unwrap_or(el));
                }
                self.work.to_plan.push((sub, x));
                self.outlined_mut(sub).children = vec![Child::Elem(x)];
                templates.push(sub);
                continue;
            }
            // Its text is read from what holds it, so only a case that holds
            // no more than that (none a copy adds to): the case, or the
            // group the parser wraps its content in.
            let written = case.unwrap_or(el);
            let holder = [written]
                .into_iter()
                .chain(d.children(written).iter().copied());
            let case_text = holder
                .filter(|_| cases_whole && words_alone(nodes))
                .find(|&n| d.kind(n) == NodeKind::Element && d.children(n) == nodes);
            words_only &= case_text.is_some();
            if text_whole || case_text.is_some() {
                let tag = if truths { "boolean" } else { "text" };
                let ty = ComponentType::from_tag(tag).expect("a tag");
                let x = self.add_synthetic(sub, ty, StrId::NONE);
                let kids = self.add_children(sub, Some(x), ROOT_SCOPE, nodes, keep);
                {
                    let el = &mut self.outlined_mut(sub).elems[x.index()];
                    el.children = kids;
                    el.set_source(case_text.unwrap_or_else(|| options[k]));
                }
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
        if (reactive || num_to_select == Some(1)) && !self.no_branch_names {
            self.register_branch_names(t, e, &templates, ROOT_SCOPE);
        }
        let id = self.settled.choices.len();
        if words_only && !truths {
            self.settled.word_cases.insert(ChoiceId::from_index(id));
        }
        self.settled.choices.push(ChoiceDef {
            at: (t, e),
            reactive,
            branches: templates,
            branch_keys,
            conditions: branches.iter().map(|b| b.0).collect(),
            num_to_select,
            count_at,
            with_replacement,
            replacement_at,
            replacement_by: None,
            weights: branches.iter().map(|b| b.2).collect(),
            weights_at,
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
            follow_held: false,
            by_iteration: false,
            in_order: None,
            by_index: None,
        });
        self.set_choice(t, e, ChoiceId::from_index(id));
        Ok(())
    }

    /// Whether a reference reads `conditionSatisfied` after `name`.
    fn condition_told(&self, name: StrId) -> bool {
        let d = self.dast;
        if !d.mentions_part("conditionSatisfied") {
            return false;
        }
        let name = d.strings.get(name).trim();
        (0..d.len()).map(NodeId::from_index).any(|m| {
            d.kind(m) == NodeKind::Macro
                && d.macro_path(m).windows(2).any(|w| {
                    d.strings
                        .get(w[1])
                        .trim()
                        .eq_ignore_ascii_case("conditionSatisfied")
                        && d.strings.get(w[0]).trim() == name
                })
        })
    }

    /// Whether child `n` of a choice is no branch of it, but made where the
    /// choice stands, in the choice's names: a `<setup>` (PLACEMENT-1.4);
    /// and, among a select's options, what is an error where it is written,
    /// a tag no type has or a reference to an `<option>`, which is no
    /// component (REFERENCES-1.9). None of them is a branch (#3899).
    fn beside_branches(&self, n: NodeId, reactive: bool) -> bool {
        let d = self.dast;
        match d.kind(n) {
            NodeKind::Element if d.str(n) == "setup" => true,
            NodeKind::Element => !reactive && ComponentType::from_tag(d.str(n)).is_none(),
            NodeKind::Macro if !reactive && !d.macro_has_index(n) => self
                .named_by_path(d.macro_path(n))
                .is_ok_and(|o| d.str(o) == "option"),
            _ => false,
        }
    }

    /// The children of choice element `el` [`Self::beside_branches`].
    pub(super) fn children_beside_branches(&self, el: NodeId) -> Vec<NodeId> {
        let reactive = match self.dast.str(el) {
            "select" => false,
            "conditionalContent" => true,
            _ => return Vec::new(),
        };
        // A conditional with no `<case>` or `<else>` is its content.
        if reactive && self.is_one_case(el) {
            return Vec::new();
        }
        (self.dast.children(el).iter().copied())
            .filter(|&n| self.beside_branches(n, reactive))
            .collect()
    }

    /// Whether a `<setup>` among the branches of choice element `el` holds
    /// anything but plain values.
    fn setup_makes_state(&self, el: NodeId) -> bool {
        let d = self.dast;
        let mut stack: Vec<NodeId> = (d.children(el).iter().copied())
            .filter(|&n| d.kind(n) == NodeKind::Element && d.str(n) == "setup")
            .flat_map(|n| d.children(n))
            .copied()
            .collect();
        while let Some(n) = stack.pop() {
            if d.kind(n) == NodeKind::Element {
                if !matches!(d.str(n), "math" | "number" | "text" | "boolean") {
                    return true;
                }
                stack.extend(d.children(n));
            }
        }
        false
    }

    /// The warning at child `n` of a `<select>`, which is no option.
    fn warn_no_option(&mut self, n: NodeId) {
        let d = self.dast;
        let child = match d.kind(n) {
            NodeKind::Element => format!("`<{}>`", d.str(n)),
            NodeKind::Macro => format!("`{}`", crate::compile::spell_math(d, &[n])),
            _ => "string".to_string(),
        };
        self.ar.warn_with(
            n,
            "doenet-w0107",
            &format!("Invalid children for `<select>`: Found invalid children: {child}"),
            Vec::from([
                ("componentType", "select".to_string()),
                ("children", child.clone()),
                ("rowOfTabular", "false".to_string()),
            ]),
        );
    }

    /// The names of the elements of template `b`, and of those inside a
    /// choice there that shows its names (CHOICES-1.5), each once.
    pub(super) fn names_shown_in(&self, b: TemplateId) -> Vec<NameId> {
        let mut ids = Vec::new();
        let mut within = vec![b];
        while let Some(t) = within.pop() {
            for el in &self.outlined(t).elems {
                if let Body::Choice(c) = el.body {
                    let def = &self.settled.choices[c.index()];
                    if def.reactive || def.num_to_select == Some(1) {
                        within.extend(&def.branches);
                    }
                }
                if el.name != StrId::NONE {
                    ids.extend(self.settled.names.id_of(self.dast, el.name));
                }
            }
        }
        ids.order();
        ids.dedup();
        ids
    }

    /// Make the names inside `r`, the one element of branch `b`, made for a
    /// copy, the branch's, as the interface of its choice reads them.
    pub(super) fn lift_names(&mut self, b: TemplateId, r: ElemId) {
        for id in self.names_shown_in(b) {
            let names = &mut self.settled.names;
            if let Some(x) = names.entry(b, r, id) {
                names
                    .by_scope
                    .entry((b, ROOT_SCOPE, id))
                    .and_modify(|o| {
                        if *o != x {
                            *o = AMBIGUOUS;
                        }
                    })
                    .or_insert(x);
            }
        }
    }

    /// Register the names choice `e` of template `t` shows from its
    /// branches at `e`'s ancestors, up to `stop`: each name an element of
    /// one of `branches`, or of a choice in it, carries and the branch
    /// reaches from its root, so a bare `$x` finds the choice and is read
    /// as `$cc.x` (CHOICES-1.5). Whether every branch declares it, with one
    /// type, is the interface's to check. A name beside the choice and one
    /// inside it are ambiguous (NAMES-1.2).
    pub(super) fn register_branch_names(
        &mut self,
        t: TemplateId,
        e: ElemId,
        branches: &[TemplateId],
        stop: ElemId,
    ) {
        let mut ids: Vec<NameId> = Vec::new();
        for &b in branches {
            let shown = self.names_shown_in(b);
            let names = &self.settled.names;
            ids.extend(
                shown
                    .into_iter()
                    .filter(|&id| names.entry(b, ROOT_SCOPE, id).is_some()),
            );
        }
        ids.order();
        ids.dedup();
        let names = &mut self.settled.names;
        let tpl = &self.settled.templates[t.index()];
        let scope = tpl.elems[e.index()].name_scope;
        let doc = elem_doc(self.dast, tpl, e);
        for id in ids {
            for (a, edge) in scopes_outward(self.dast, tpl, scope, doc) {
                names
                    .table(edge)
                    .entry((t, a, id))
                    .and_modify(|o| *o = AMBIGUOUS)
                    .or_insert(e);
                if a == stop {
                    break;
                }
            }
        }
    }

    /// Register the names choice `own`, element `e` of template `t`, shows
    /// again at the ancestors it is in (`$g.x` of `<group name="g">$s</group>`,
    /// CHOICES-1.5, #3893): not in the template itself, where the bare
    /// name is its source's, and not where an ancestor holds a component of
    /// that name already, the source among them. Two shown in one ancestor
    /// are ambiguous there (NAMES-1.2).
    fn register_shown_names(&mut self, t: TemplateId, e: ElemId, own: ChoiceId) {
        let def = &self.settled.choices[own.index()];
        if !def.reactive && def.num_to_select != Some(1) {
            return;
        }
        let branches = def.branches.clone();
        let Settled {
            names, templates, ..
        } = &mut self.settled;
        let mut ids: Vec<NameId> = branches
            .iter()
            .flat_map(|&b| {
                templates[b.index()]
                    .elems
                    .iter()
                    .map(move |el| (b, el.name))
            })
            .filter(|&(_, name)| name != StrId::NONE)
            .filter_map(|(b, name)| {
                let id = names.id_of(self.dast, name)?;
                names.entry(b, ROOT_SCOPE, id).is_some().then_some(id)
            })
            .collect();
        ids.order();
        ids.dedup();
        let tpl = &templates[t.index()];
        let scope = tpl.elems[e.index()].name_scope;
        let doc = elem_doc(self.dast, tpl, e);
        for id in ids {
            for (a, edge) in scopes_outward(self.dast, tpl, scope, doc) {
                if a == ROOT_SCOPE {
                    break;
                }
                let table = names.table(edge);
                match table.get(&(t, a, id)).copied() {
                    None => {
                        table.insert((t, a, id), e);
                        self.shown_names.insert((t, a, id));
                    }
                    Some(x) if x != e && self.shown_names.contains(&(t, a, id)) => {
                        table.insert((t, a, id), AMBIGUOUS);
                    }
                    Some(_) => {}
                }
            }
        }
    }

    /// The `<option>` an `<option copy="$o">` copies, by its path of names
    /// (`$o1`, `$s1.a`): the one element of the first name in the
    /// document, then the one of each next name inside it. None for an
    /// option written without copy; an error for one whose path names no
    /// one `<option>` this way.
    fn copied_option(&self, n: NodeId) -> Result<Option<NodeId>> {
        self.copied_branch(n, "option")
    }

    /// The `<tag>` branch `n` names with `extend` or `copy` (an option's,
    /// a case's or an else's, #3836), by its names; None when it names
    /// none.
    fn copied_branch(&self, n: NodeId, tag: &str) -> Result<Option<NodeId>> {
        let d = self.dast;
        let Some(a) = d.attr(n, "extend").or_else(|| d.attr(n, "copy")) else {
            return Ok(None);
        };
        self.named_by(n, a, tag)
    }

    /// The `<tag>` that `n`'s attribute `a` names by its names; an error
    /// when it names no one such element.
    pub(super) fn named_by(&self, n: NodeId, a: AttrId, tag: &str) -> Result<Option<NodeId>> {
        let d = self.dast;
        let refused = || {
            Error::Unsupported(format!(
                "<{tag} {}=\"{}\"> that names no one <{tag}> by its names",
                d.attr_name(a),
                self.rd().attr_text(a).unwrap_or_default()
            ))
        };
        let path = match d.attr_children(a) {
            [m] if d.kind(*m) == NodeKind::Macro && !d.macro_has_index(*m) => d.macro_path(*m),
            _ => return Err(refused()),
        };
        let at = self.named_by_path(path).map_err(|()| refused())?;
        match at {
            // One that copies the branch it is in, through a choice inside
            // it, is a cycle (DIAGNOSTICS-2.4, NAMES-1.7, #4595): its body
            // would hold itself.
            o if o != n && d.str(o) == tag && within(d, o, n) => Err(Error::CycleAt {
                label: d.strings.get(path[0]).to_string(),
                marks: d.attr_children(a).to_vec(),
                boxes: Vec::new(),
            }),
            o if o != n && d.str(o) == tag => Ok(Some(o)),
            _ => Err(refused()),
        }
    }

    /// The element `path` names: the one of its first name in the
    /// document, then the one of each next name inside it.
    fn named_by_path(&self, path: &[StrId]) -> std::result::Result<NodeId, ()> {
        let d = self.dast;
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
            at = Some(named(at, name).ok_or(())?);
        }
        at.ok_or(())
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

/// What the copies a choice is made through write on it, over what its
/// source's DoenetML says (COPIES-1.10, COPIES-1.12).
#[derive(Debug, Clone, Default)]
pub(super) struct ChoiceMade {
    /// The last of them, whose `numToSelect` and `withReplacement` count;
    /// writing none, it takes its referent's.
    own: Option<NodeId>,
    /// The condition of its one case, the last written.
    condition: Option<AttrId>,
    /// What holds content written to join that case, in order.
    body: Vec<NodeId>,
    /// The cases or options written after its source's.
    branches: Vec<NodeId>,
}

/// What an option holds, for a bare reference to its pick.
enum Copied {
    /// One component, of this type.
    Type(ComponentType),
    /// What outlining can't tell: a `$ref` through an index, a property or
    /// a branch, or to nothing.
    Unknown,
    /// Nothing, several components, or text.
    Several,
}

/// Outlining, extends and copies of a reactive choice (#3767).
impl Outlining<'_> {
    /// Rebuild each extend or copy of a reactive choice from its referent's
    /// DoenetML: its cases outlined again, its own, registering no names
    /// (its referent's are). Its referent first, where that is one too. One
    /// whose referent is no reactive choice is refused, as before. Then a
    /// bare `$ref` child naming a reactive choice, written or rebuilt, is
    /// an extend of it there, rebuilt the same way.
    pub(super) fn rebuild_choice_extends(&mut self) {
        self.groups_of_conditionals(0);
        let templates = self.settled.templates.len();
        let pending = std::mem::take(&mut self.choice_extends);
        let mut done: HashSet<(TemplateId, ElemId)> = HashSet::default();
        for &(t, e) in &pending {
            if !self.extend_awaits(t, e) {
                self.rebuild_choice_extend(t, e, None, &pending, &mut done, 0);
            }
        }
        // One in a branch so rebuilt is met in the next round (a case that
        // names another conditional, #3015).
        let mut kept = Vec::new();
        loop {
            let round = std::mem::take(&mut self.work.macros);
            if round.is_empty() {
                break;
            }
            for (t, id) in round {
                match self.choice_ref(t, id, false) {
                    Some((e, p)) => {
                        self.replace_ref_child(t, id, e);
                        self.rebuild_choice_extend(t, e, Some(p), &pending, &mut done, 0);
                    }
                    // One naming a repeat, in a branch outlined here: made
                    // as those written were.
                    None if t.index() >= templates
                        && let Some(e) = self.repeat_ref(t, id) =>
                    {
                        self.replace_ref_child(t, id, e);
                        if !self.outlined(t).elems[e.index()].cloned {
                            self.rebuild_repeat_or_box(t, e);
                        }
                    }
                    None => kept.push((t, id)),
                }
            }
        }
        self.work.macros = kept;
    }

    /// Each `<group>` copy, from the `from`th on, that adds nothing to the
    /// conditional it names: an extend of that conditional, as
    /// `<conditionalContent extend="$cc"/>` is, not a container copy
    /// (REFERENCES-2.2, #3811). One whose path outlining can't follow yet
    /// is met when its copy is made.
    fn groups_of_conditionals(&mut self, from: usize) {
        let mut copies = self.container_copies.split_off(from);
        loop {
            let left = copies.len();
            for (t, e) in std::mem::take(&mut copies) {
                match self.conditional_grouped(t, e) {
                    Some(ty) => {
                        let el = &mut self.outlined_mut(t).elems[e.index()];
                        el.component_type = ty;
                        el.planned_as = ty;
                        el.clones_pending = false;
                        self.choice_extends.push((t, e));
                    }
                    None => copies.push((t, e)),
                }
            }
            // A group of a group so made is one too.
            if copies.len() == left {
                break;
            }
        }
        self.container_copies.extend(copies);
    }

    /// The type of the conditional that `<group>` copy `e` of template `t`
    /// names and adds nothing to.
    fn conditional_grouped(&mut self, t: TemplateId, e: ElemId) -> Option<ComponentType> {
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        if !el.component_type.plays(Role::Group)
            || el.extend.is_some()
            || el.node == NodeId::NONE
            || d.extend_attr_count(el.node) != 1
            || !self.only_links(el.node)
        {
            return None;
        }
        let scope = el.name_scope;
        let m = d
            .attr_peek(el.node, "extend")
            .and_then(|a| self.rd().single_macro(a))?;
        let n = self.ar.refs.len();
        let ty = Reader::new(d, &self.settled)
            .plan_ref_naming(&mut self.ar, t, scope, m)
            .ok()
            .filter(|p| self.ar.refs[p.index()].prop.is_none())
            .and_then(|p| self.rd().static_target(&self.ar, t, p))
            .map(|(rt, re)| self.outlined(rt).elems[re.index()].component_type)
            .filter(|ty| ty.choice_prop().is_some());
        self.ar.truncate_refs(n);
        ty
    }

    /// Whether copy `node` is an `extend` with no content of its own: one
    /// that is its referent again. A `copy` of a conditional is not: it
    /// holds the case shown when it was made (#3841).
    pub(super) fn only_links(&self, node: NodeId) -> bool {
        self.dast.copy_kind(node).is_some_and(|k| !k.unlinked())
            && self
                .dast
                .children(node)
                .iter()
                .all(|&c| match self.dast.kind(c) {
                    NodeKind::Text => self.dast.str(c).trim().is_empty(),
                    NodeKind::Other => true,
                    _ => false,
                })
    }

    /// Each bare `$ref` child that waited for the container copies it
    /// reads through (`$g.s`, `g` a group made from a pick, or an extend of
    /// a section holding it), once they are made: an extend of the
    /// conditional or the select of several it names, rebuilt as
    /// `rebuild_choice_extends` rebuilds one (ADR 0140, #3894). A select
    /// of one so named stays as it was.
    ///
    /// Then those in the templates from the `from`th on, the bodies of the
    /// repeats and choices the container copies outlined again (`$s.c` in
    /// a repeat of a section that is extended), which came after
    /// `rebuild_choice_extends` too.
    pub(super) fn rebuild_awaiting_choice_refs(&mut self, from: usize) {
        while let Some(&(t, e)) = self.awaiting_extends.first() {
            // Made or boxed: the one error is a cycle, its reader's.
            if self.expand_container_copy(t, e).is_err() {
                break;
            }
            self.awaiting_extends.retain(|&k| k != (t, e));
        }
        for (t, id) in std::mem::take(&mut self.awaiting_choice_refs) {
            self.make_awaited_ref(t, id);
        }
        // One so made may hold others, in templates of its own.
        let mut seen = HashSet::default();
        loop {
            let made: Vec<_> = self
                .work
                .macros
                .iter()
                .copied()
                .filter(|&(t, id)| t.index() >= from && seen.insert((t, id)))
                .collect();
            if made.is_empty() {
                break;
            }
            for (t, id) in made {
                self.make_awaited_ref(t, id);
            }
        }
    }

    /// The conditional, select or repeat that bare `$ref` child `id`, which
    /// waited for container copies, names, made where it stands, those
    /// copies first. None where it names no such, or one a copy being made
    /// holds.
    fn make_awaited_ref(&mut self, t: TemplateId, id: RefChildId) -> Option<ElemId> {
        if !self.work.macros.contains(&(t, id)) {
            return None;
        }
        let RefChild { node, owner, .. } = self.outlined(t).ref_children[id.index()];
        let scope = owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
        self.await_clones_of(t, scope, node).ok()?;
        let e = match self.choice_ref(t, id, true) {
            Some((e, p)) => {
                self.replace_ref_child(t, id, e);
                self.rebuild_choice_extend(t, e, Some(p), &[], &mut HashSet::default(), 0);
                e
            }
            None => {
                let e = self.repeat_ref(t, id)?;
                self.replace_ref_child(t, id, e);
                if !self.outlined(t).elems[e.index()].cloned {
                    self.rebuild_repeat_or_box(t, e);
                }
                e
            }
        };
        self.work.macros.retain(|&k| k != (t, id));
        Some(e)
    }

    /// [`Self::make_awaited_ref`] of a child about to be cloned, where it
    /// is one that waits.
    pub(super) fn awaited_ref_made(&mut self, t: TemplateId, id: RefChildId) -> Option<ElemId> {
        self.awaiting_choice_refs
            .contains(&(t, id))
            .then(|| self.make_awaited_ref(t, id))
            .flatten()
    }

    /// Give the container copies reference `m`, read from `scope` of
    /// template `t`, goes through their clones. An error is a copy that is
    /// being made, or one that has its clones later: an answer's, once the
    /// answers' own children are made, or one of a spreadsheet's place.
    fn await_clones_of(&mut self, t: TemplateId, scope: ElemId, m: NodeId) -> Result<()> {
        loop {
            let n = self.ar.refs.len();
            self.ar.whole_select = true;
            let r =
                Reader::new(self.dast, &self.settled).plan_ref_naming(&mut self.ar, t, scope, m);
            self.ar.whole_select = false;
            self.ar.truncate_refs(n);
            let Err(awaits @ Error::AwaitsClones { template, elem }) = r else {
                return Ok(());
            };
            let (at, e) = (TemplateId::new(template), ElemId::new(elem));
            let ty = self.outlined(at).elems[e.index()].component_type;
            if ty.def().machinery == Some(crate::components::Machinery::Answer) {
                return Err(awaits);
            }
            self.expand_container_copy(at, e)?;
            // A copy of a spreadsheet's place still waits, for the grids.
            if self.outlined(at).elems[e.index()].clones_pending {
                return Err(awaits);
            }
        }
    }

    /// Whether the referent of `e` of template `t`, an extend or a copy of
    /// a choice or a repeat, is reached through container copies not made
    /// yet. It then waits for them ([`Self::make_awaiting_extend`]).
    pub(super) fn extend_awaits(&mut self, t: TemplateId, e: ElemId) -> bool {
        let Some((scope, m)) = self.extend_written(t, e) else {
            return false;
        };
        let n = self.ar.refs.len();
        self.ar.whole_select = true;
        let r = Reader::new(self.dast, &self.settled).plan_ref_naming(&mut self.ar, t, scope, m);
        self.ar.whole_select = false;
        self.ar.truncate_refs(n);
        let awaits = matches!(r, Err(Error::AwaitsClones { .. }));
        if awaits {
            self.awaiting_extends.push((t, e));
            self.outlined_mut(t).elems[e.index()].clones_pending = true;
        }
        awaits
    }

    /// The one reference element `e` of template `t` writes as its extend,
    /// not planned yet, and the scope it is read from.
    pub(super) fn extend_written(&self, t: TemplateId, e: ElemId) -> Option<(ElemId, NodeId)> {
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        if el.extend.is_some() || el.node == NodeId::NONE || d.kind(el.node) != NodeKind::Element {
            return None;
        }
        let m = d
            .attr_peek(el.node, "extend")
            .and_then(|a| self.rd().single_macro(a))?;
        Some((el.name_scope, m))
    }

    /// Make `e` of template `t`, which waited ([`Self::extend_awaits`]).
    pub(super) fn make_awaiting_extend(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        if let Some((scope, m)) = self.extend_written(t, e) {
            self.await_clones_of(t, scope, m)?;
        }
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.clones_pending = false;
        if el.component_type.choice_prop().is_some() || el.component_type.chooses_at_load() {
            self.rebuild_choice_extend(t, e, None, &[], &mut HashSet::default(), 0);
            Ok(())
        } else {
            self.rebuild_repeat(t, e)
        }
    }

    /// Whether bare `$ref` child `id` names a choice shown again whole
    /// where it stands, which is made there.
    pub(super) fn choice_ref_made(&mut self, t: TemplateId, id: RefChildId) -> bool {
        let made = self.choice_ref(t, id, false);
        if let Some((e, p)) = made {
            self.replace_ref_child(t, id, e);
            self.rebuild_choice_extend(t, e, Some(p), &[], &mut HashSet::default(), 0);
        }
        made.is_some()
    }

    /// The extend a bare `$ref` child `id` makes when it names a reactive
    /// choice, or a select whose pick no one component stands for (no prop,
    /// no index): an element of
    /// the choice's type where
    /// the reference stands, its node the reference's, with the plan.
    /// `late`, once the container copies are made.
    fn choice_ref(&mut self, t: TemplateId, id: RefChildId, late: bool) -> Option<(ElemId, RefId)> {
        let site = self
            .outlined(t)
            .sites
            .iter()
            .any(|s| matches!(s.child, Child::Macro(k) if k == id));
        let RefChild {
            node: m,
            owner,
            has_index,
        } = self.outlined(t).ref_children[id.index()];
        if site || self.boxes.prior.contains(&m) {
            return None;
        }
        let scope = owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
        let n = self.ar.refs.len();
        // A select of several named bare is shown again whole (ADR 0140).
        self.ar.whole_select = true;
        let p = Reader::new(self.dast, &self.settled).plan_ref_naming(&mut self.ar, t, scope, m);
        self.ar.whole_select = false;
        if !late && matches!(p, Err(Error::AwaitsClones { .. })) {
            self.awaiting_choice_refs.push((t, id));
        }
        let p = p.ok();
        let target = p.and_then(|p| {
            let plan = &self.ar.refs[p.index()];
            if plan.prop.is_some() || !plan.entries.is_empty() || plan.names_nothing() {
                return None;
            }
            // With an index, only one in a repeat's iteration (`$r[2].c`).
            let (rt, re) = if has_index {
                self.repeat_in_iteration(t, p)?
            } else {
                self.rd().static_target(&self.ar, t, p)?
            };
            // An extend of a value made case by case is read as the
            // component it shows (`through_case_extend`).
            if self.settled.case_extends.contains(&(rt, re)) {
                return None;
            }
            let el = &self.outlined(rt).elems[re.index()];
            let Body::Choice(cid) = el.body else {
                return None;
            };
            // A `<group>` is looked through, never rebuilt. A select of
            // several is shown again with its picks (ADR 0140); one of one
            // stands in as its pick, where one component can.
            let component_type = el.component_type;
            let reactive = self.settled.choices[cid.index()].reactive;
            // A select in an iteration is shown again where that iteration
            // is made in every build.
            let kind = reactive
                || !self.pick_stands_in(cid)
                    && (!has_index || self.in_made_iteration(t, p).is_some());
            (kind && !component_type.plays(Role::Group) && !self.within_choice(t, rt, re))
                .then_some((p, component_type))
        });
        let Some((p, component_type)) = target else {
            self.ar.truncate_refs(n);
            return None;
        };
        let e = self
            .push_elem(t, m, component_type, StrId::NONE, scope)
            .expect("an element with no name is no duplicate");
        self.outlined_mut(t).elems[e.index()].extend = Some(p);
        self.work.to_plan.push((t, e));
        Some((e, p))
    }

    /// Whether template `t` is under choice `re` of template `rt`, or under
    /// one made from the same DoenetML: shown again there, it would hold
    /// itself without end.
    fn within_choice(&self, mut t: TemplateId, rt: TemplateId, re: ElemId) -> bool {
        let source = self.source_node(rt, re);
        while let Some((pt, pe)) = self.outlined(t).parent {
            if (pt, pe) == (rt, re)
                || (source != NodeId::NONE && self.source_node(pt, pe) == source)
            {
                return true;
            }
            t = pt;
        }
        false
    }

    /// Whether one component stands for the pick of select `cid`, named
    /// bare: it picks one, and each option holds one component that can be
    /// copied, all of one type as far as outlining tells, and no text
    /// beside it, or text alone. Of any other, a part would be lost or
    /// nothing shown, so it is shown again whole (#3015).
    fn pick_stands_in(&mut self, cid: ChoiceId) -> bool {
        let def = &self.settled.choices[cid.index()];
        if def.num_to_select != Some(1) || def.branches.is_empty() {
            return false;
        }
        let branches = def.branches.clone();
        let words = |c: &Child| matches!(c, Child::Text(_));
        if branches
            .iter()
            .all(|&b| self.outlined(b).children.iter().all(words))
        {
            return true;
        }
        let mut first = None;
        branches.into_iter().all(|b| {
            let children = self.outlined(b).children.clone();
            match self.one_copied(b, &children, 0) {
                Copied::Type(ty) => ty.copyable() && *first.get_or_insert(ty) == ty,
                Copied::Unknown => true,
                Copied::Several => false,
            }
        })
    }

    /// What `children`, of template `t`, hold, looking through a group, a
    /// pick or a case of one, and through a `$ref`.
    fn one_copied(&mut self, t: TemplateId, children: &[Child], depth: u32) -> Copied {
        let d = self.dast;
        let mut kept = children
            .iter()
            .filter(|c| !matches!(c, Child::Text(s) if d.strings.get(*s).trim().is_empty()));
        let (Some(one), None) = (kept.next(), kept.next()) else {
            return Copied::Several;
        };
        let (et, e) = match *one {
            Child::Text(_) => return Copied::Several,
            Child::Elem(e) => (t, e),
            Child::Macro(id) => {
                let RefChild { node, owner, .. } = self.outlined(t).ref_children[id.index()];
                let scope = owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
                let n = self.ar.refs.len();
                let target = Reader::new(self.dast, &self.settled)
                    .plan_ref_naming(&mut self.ar, t, scope, node)
                    .ok()
                    .filter(|p| self.ar.refs[p.index()].prop.is_none())
                    .and_then(|p| self.rd().static_target(&self.ar, t, p));
                self.ar.truncate_refs(n);
                match target {
                    Some(at) => at,
                    None => return Copied::Unknown,
                }
            }
        };
        let row = &self.outlined(et).elems[e.index()];
        let ty = row.component_type;
        if !ty.plays(Role::Group) || depth > 16 {
            return Copied::Type(ty);
        }
        if row.extend.is_some() {
            return Copied::Unknown;
        }
        // What is written inside an extend comes after what the group it
        // extends holds (REFERENCES-1.6): no one component (#5513).
        if row.node != NodeId::NONE
            && ["extend", "copy", "copyWithState"]
                .iter()
                .any(|k| d.attr_peek(row.node, k).is_some())
        {
            return Copied::Several;
        }
        // A group's own `hide` is kept by showing it whole.
        if row.node != NodeId::NONE && d.attr_peek(row.node, "hide").is_some() {
            return Copied::Several;
        }
        let held = row.children.clone();
        self.one_copied(et, &held, depth + 1)
    }

    /// Choice `e` of template `t` extending prop `p` (`<feedback
    /// extend="$aw.feedback"/>`): one case with no condition, holding a
    /// text that extends the prop, so it shows what the prop holds.
    pub(super) fn add_prop_choice(&mut self, t: TemplateId, e: ElemId, p: RefId) -> Result<()> {
        let el = &self.outlined(t).elems[e.index()];
        // A clone's (in a container shown again) is its original's.
        let own = if el.node == NodeId::NONE {
            el.source()
        } else {
            el.node
        };
        let sub = self.push_template(Some((t, e)));
        let x = self.add_synthetic(sub, Role::TextValue.ty(), StrId::NONE);
        // The text is a template down from where the extend is written.
        let mut plan = self.ar.refs[p.index()].clone();
        plan.hops += 1;
        let q = self.ar.push_ref(plan);
        {
            let el = &mut self.outlined_mut(sub).elems[x.index()];
            el.extend = Some(q);
            el.set_source(own);
        }
        self.work.to_plan.push((sub, x));
        self.outlined_mut(sub).children = vec![Child::Elem(x)];
        {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.set_source(own);
            el.extend = Some(p);
        }
        let id = self.settled.choices.len();
        self.settled.choices.push(ChoiceDef {
            at: (t, e),
            reactive: true,
            branches: vec![sub],
            branch_keys: vec!["body".into()],
            conditions: vec![None],
            num_to_select: Some(1),
            count_at: None,
            with_replacement: false,
            replacement_at: None,
            replacement_by: None,
            weights: vec![1.0],
            weights_at: Vec::new(),
            for_variants: Vec::new(),
            iface: HashMap::default(),
            used: Vec::new(),
            used_at: HashMap::default(),
            follows: None,
            follow_pick: None,
            follow_held: false,
            by_iteration: false,
            in_order: None,
            by_index: None,
        });
        self.set_choice(t, e, ChoiceId::from_index(id));
        Ok(())
    }

    pub(super) fn rebuild_choice_extend(
        &mut self,
        t: TemplateId,
        e: ElemId,
        given: Option<RefId>,
        pending: &[(TemplateId, ElemId)],
        done: &mut HashSet<(TemplateId, ElemId)>,
        depth: u32,
    ) {
        if !done.insert((t, e)) || self.tables[t.index()].is_box(e) {
            return;
        }
        let tag = self.outlined(t).elems[e.index()].component_type.tag();
        let refused = || Error::BannedFor {
            reason: "names",
            message: format!("extend on a <{tag}>: reference its interface names instead"),
        };
        let r = (|| -> Result<()> {
            let p = match given {
                Some(p) => p,
                None => self.plan_extend(t, e)?.ok_or_else(refused)?,
            };
            // What names nothing is an error at the reference, and that
            // alone (DIAGNOSTICS-2.7, #5060).
            if self.ar.refs[p.index()].names_nothing() {
                let shown = self.ar.ref_display(self.dast, p).to_string();
                return Err(Error::BoxedReferent(shown));
            }
            // An extend of a prop (`$aw.feedback`, an award's feedback
            // text): one case, always, showing that text.
            // Only an award's one `feedback`: what may be several (an
            // answer's `feedbacks`) is refused.
            if let Some(prop) = self.ar.refs[p.index()].prop {
                if RefProp::named(prop.of, "feedback") != Some(prop) {
                    return Err(refused());
                }
                return self.add_prop_choice(t, e, p);
            }
            // An extend of a select that picks one reads as its pick; made
            // again, it is of the select itself (ADR 0140).
            let p = match self.ar.refs[p.index()].steps.last() {
                Some(Step::Item(crate::components::Collection::Picks, _)) => {
                    let mut whole = self.ar.refs[p.index()].clone();
                    whole.steps.pop();
                    let q = self.ar.push_ref(whole);
                    match self.rd().static_target(&self.ar, t, q) {
                        Some((qt, qe))
                            if matches!(
                                self.outlined(qt).elems[qe.index()].body,
                                Body::Choice(_)
                            ) =>
                        {
                            q
                        }
                        _ => p,
                    }
                }
                _ => p,
            };
            let known = self.choice_extend_target.take();
            let (rt, re) = known
                .or_else(|| self.rd().static_target(&self.ar, t, p))
                .or_else(|| self.repeat_in_iteration(t, p))
                .ok_or_else(refused)?;
            if pending.contains(&(rt, re)) && depth < 16 {
                self.rebuild_choice_extend(rt, re, None, pending, done, depth + 1);
            }
            let referent = &self.outlined(rt).elems[re.index()];
            // A copy of a select that can't be made, as it asks for more
            // than its options, writes its own count and can be (#5079).
            let own = self.outlined(t).elems[e.index()].node;
            let recounted = self.tables[rt.index()].is_box(re)
                && self.outlined(t).elems[e.index()].copy == CopyKind::Copy
                && own != NodeId::NONE
                && self.dast.kind(own) == NodeKind::Element
                && self.dast.str(own) == "select"
                && self.dast.attr_peek(own, "numToSelect").is_some();
            let cid = match referent.body {
                Body::Choice(cid) => Some(cid),
                _ if recounted => None,
                _ => {
                    // One in error is reported where it is written: a copy of
                    // it is a box too, and says nothing more (DIAGNOSTICS-2.4,
                    // #5079).
                    let d = self.dast;
                    if self.tables[rt.index()].is_box(re)
                        && own != NodeId::NONE
                        && (d.attrs(own).map(|a| d.attr_name(a))).all(|a| {
                            a.eq_ignore_ascii_case("name") || crate::dast::is_extend_attr(a)
                        })
                    {
                        return Err(Error::BoxedReferent(self.ar.ref_display(d, p).to_string()));
                    }
                    return Err(refused());
                }
            };
            // One made again inside what it names holds itself (NAMES-1.7).
            if self.within_choice(t, rt, re) {
                return Err(Error::Cycle(self.rd().elem_label(rt, re)));
            }
            let reactive = cid.is_some_and(|c| self.settled.choices[c.index()].reactive);
            if let Some(cid) = cid {
                self.refuse_draws_by_index(p, &Body::Choice(cid))?;
            }
            // A copy with state keeps the draw: options of its own would
            // draw again (COPIES-1.3).
            if !reactive && self.outlined(t).elems[e.index()].copy == CopyKind::CopyWithState {
                let d = self.dast;
                let own = self.outlined(t).elems[e.index()].node;
                if own != NodeId::NONE
                    && d.children(own).iter().any(|&k| match d.kind(k) {
                        NodeKind::Text => !d.str(k).trim().is_empty(),
                        NodeKind::Other => false,
                        _ => true,
                    })
                {
                    return Err(crate::compile::stages::plan::with_choices_by_reference(
                        d,
                        own,
                        Error::CopyWithStateAddsOptions {
                            referent: self.ar.ref_display(d, p).to_string(),
                        },
                    ));
                }
            }
            // An extend of a feedback extending a prop (`$f1` of `<feedback
            // name="f1" extend="$aw.feedback"/>`): an extend of that prop.
            if let Some(q) = self.outlined(rt).elems[re.index()].extend
                && self.ar.refs[q.index()].prop.is_some()
            {
                let q = if rt == t {
                    q
                } else if given.is_some() && self.ar.refs[p.index()].prop.is_none() {
                    // A case made for an index (`$sh[1]`, #3767) reads it
                    // from there.
                    let source = self.source_node(rt, re);
                    self.outlined_mut(t).elems[e.index()].set_source(source);
                    let rd = Reader::new(self.dast, &self.settled);
                    rd.rebase_ref_through(&mut self.ar, p, q)
                } else {
                    return Err(refused());
                };
                return self.add_prop_choice(t, e, q);
            }
            self.refuse_choice_changed_by_extend(t, e, p)?;
            let own = self.outlined(t).elems[e.index()].node;
            let source = self.source_node(rt, re);
            self.has_source(source, p)?;
            // A copy's branches read what is in its source's `<setup>`,
            // which is not made again: refused where a copy's would differ,
            // in what is drawn at random or a reader changes.
            if self.outlined(t).elems[e.index()].copy.unlinked() && self.setup_makes_state(source) {
                return Err(Error::Unsupported(format!(
                    "a copy of a <{tag}> whose <setup> holds more than maths, numbers, texts and booleans"
                )));
            }
            self.outlined_mut(t).elems[e.index()].set_source(source);
            self.outlined_mut(t).elems[e.index()].extend = Some(p);
            self.outlined_again(t, e, (rt, re));
            let was = std::mem::replace(&mut self.no_branch_names, true);
            // A choice extending another in a branch of the referent is made
            // before what links to it.
            if let Some(cid) = cid.filter(|_| depth < 16) {
                for &(pt, pe) in pending {
                    if self.settled.choices[cid.index()].branches.contains(&pt) {
                        self.rebuild_choice_extend(pt, pe, None, pending, done, depth + 1);
                    }
                }
            }
            let made = self.made_through(own, source, reactive, (rt, re));
            self.choices_made.insert((t, e), made.clone());
            let was_made = self.choice_made.replace(made);
            let copies = self.repeat_copies.len();
            let extends = self.choice_extends.len();
            let groups = self.container_copies.len();
            let mut r = self.add_choice(t, e, source);
            if r.is_err() && cid.is_none() {
                r = Err(Error::BoxedReferent(
                    self.ar.ref_display(self.dast, p).to_string(),
                ));
            }
            self.read_from_iteration(t, e, p);
            self.no_branch_names = was;
            self.choice_made = was_made;
            // A copy of a repeat in a branch outlined here is built with it:
            // the pass over those written has run.
            for (bt, be) in self.repeat_copies.split_off(copies) {
                self.rebuild_repeat_or_box(bt, be);
            }
            self.groups_of_conditionals(groups);
            // So is one that extends a choice (`<conditionalContent
            // extend="$cc"/>`), and those in it.
            for (bt, be) in self.choice_extends.split_off(extends) {
                if depth < 16 {
                    self.rebuild_choice_extend(bt, be, None, pending, done, depth + 1);
                } else {
                    let at = self.rd().elem_label(bt, be);
                    self.boxes.box_in_place(
                        &self.settled.templates,
                        &mut self.tables,
                        bt,
                        be,
                        Error::Cycle(at),
                    );
                }
            }
            // Writing no count of its own, it picks as many as its referent
            // (a copy of a copy, `<select copy="$s2"/>` of `<select
            // copy="$s" numToSelect="2"/>`, #3893).
            if r.is_ok()
                && !reactive
                && let Some(cid) = cid
                && let Body::Choice(mine) = self.outlined(t).elems[e.index()].body
            {
                let d = self.dast;
                let writes = |name: &str| {
                    own != NodeId::NONE
                        && d.kind(own) == NodeKind::Element
                        && d.attr_peek(own, name).is_some()
                };
                let theirs = self.settled.choices[cid.index()].clone();
                if !writes("numToSelect") {
                    self.settled.choices[mine.index()].num_to_select = theirs.num_to_select;
                    self.settled.choices[mine.index()].count_at = theirs.count_at;
                }
                if !writes("withReplacement") {
                    let mine = &mut self.settled.choices[mine.index()];
                    mine.with_replacement = theirs.with_replacement;
                    mine.replacement_at = theirs.replacement_at;
                }
            }
            // A select made again takes its referent's picks, as one in an
            // extended container does (ADR 0140); a `copy` draws its own
            // (COPIES-1.1).
            if r.is_ok()
                && !reactive
                && self.outlined(t).elems[e.index()].copy != CopyKind::Copy
                && let Body::Choice(own) = self.outlined(t).elems[e.index()].body
            {
                self.settled.choices[own.index()].follows = Some(p);
            }
            // An extend of a conditional that writes no condition or case
            // shows its case: the conditions name what they name where the
            // conditional is written (REFERENCES-1.9), not where the extend
            // stands.
            if r.is_ok()
                && reactive
                && !self.outlined(t).elems[e.index()].copy.unlinked()
                && (own == NodeId::NONE
                    || self.dast.kind(own) != NodeKind::Element
                    || self.only_links(own)
                        && ["condition", "updateWith"]
                            .iter()
                            .all(|name| self.dast.attr_peek(own, name).is_none()))
                && let Body::Choice(mine) = self.outlined(t).elems[e.index()].body
            {
                self.settled.choices[mine.index()].follows = Some(p);
            }
            if r.is_ok()
                && let Some(cid) = cid
            {
                let source = self.settled.choices[cid.index()].at;
                self.add_additions_again((t, e), source);
            }
            // Shown again, not made anew: each branch's components are
            // their counterparts in the source's branch of the same
            // position (ADR 0140 decision 3, #3868).
            if r.is_ok()
                && !self.outlined(t).elems[e.index()].copy.unlinked()
                && let Some(cid) = cid
                && let Body::Choice(own) = self.outlined(t).elems[e.index()].body
            {
                self.link_rebuilt_branches(p, own, cid);
                self.register_shown_names(t, e, own);
            }
            r
        })();
        if let Err(error) = r {
            self.boxes
                .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
        }
    }
}

impl Outlining<'_> {
    /// Element `e` of template `t` is outlined again from the DoenetML of
    /// `of`: a name in that DoenetML is read where `of` is
    /// ([`Settled::outlined_from`]). In a copied container it is a clone of
    /// `of`, whose names are the copy's, so only where `of` was itself
    /// outlined again are they read elsewhere: where its source is, or that
    /// source's clone where the container holds it too.
    pub(super) fn outlined_again(&mut self, t: TemplateId, e: ElemId, of: (TemplateId, ElemId)) {
        let at = match self.work.clones.rebuilt.get(&(t, e)) {
            None => of,
            Some(&root) => {
                let Some(&at) = self.settled.outlined_from.get(&of) else {
                    return;
                };
                self.clones_outlined.push((t, e, of));
                let map = &self.work.clones.maps[&(t, root)];
                match map.elems.get(&at.1) {
                    Some(&clone) if at.0 == map.from => (t, clone),
                    _ => at,
                }
            }
        };
        self.settled.outlined_from.insert((t, e), at);
        let el = &self.outlined(t).elems[e.index()];
        let key = (t, el.name_scope, el.source());
        self.settled.attrs_outlined_from.insert(key, at);
    }

    /// Choice `e` of template `t`, outlined again from the one its extend
    /// `p` names in a repeat's iteration (`$r[2].c`): what its DoenetML
    /// names of that iteration, its value and its components, is read
    /// through `p`; so is it of one made again from such a one.
    fn read_from_iteration(&mut self, t: TemplateId, e: ElemId, p: RefId) {
        let plan = &self.ar.refs[p.index()];
        let of_one = match self.rd().static_target(&self.ar, t, p) {
            Some((rt, re)) => match self.outlined(rt).elems[re.index()].body {
                Body::Choice(cid) => self.settled.choices[cid.index()]
                    .branches
                    .iter()
                    .any(|b| self.settled.bodies_from_iterations.contains_key(b)),
                _ => false,
            },
            None => false,
        };
        if of_one || plan.steps.iter().any(|s| matches!(s, Step::Iter(_))) {
            self.read_through(t, e, p, false);
        }
    }

    /// What the DoenetML of choice or repeat `e` of template `t` names of
    /// an iteration is read through `p`, in place of what it was where
    /// `anew`.
    fn read_through(&mut self, t: TemplateId, e: ElemId, p: RefId, anew: bool) {
        let plan = &self.ar.refs[p.index()];
        let el = &self.outlined(t).elems[e.index()];
        let (scope, source) = (el.name_scope, el.source());
        let bodies = match el.body {
            Body::Choice(cid) => self.settled.choices[cid.index()].branches.clone(),
            Body::Repeat { template } => vec![template],
            _ => return,
        };
        for b in bodies {
            self.settled.bodies_from_iterations.insert(b, p);
        }
        // Another reference of the same path reads the same.
        let same: Vec<RefId> = self
            .settled
            .attrs_from_iterations
            .values()
            .flatten()
            .copied()
            .filter(|q| {
                let q = &self.ar.refs[q.index()];
                q.hops == plan.hops && q.steps == plan.steps
            })
            .collect();
        let d = self.dast;
        let cases = d.children(source).iter().copied();
        for owner in std::iter::once(source).chain(cases) {
            if d.kind(owner) != NodeKind::Element {
                continue;
            }
            // Its attributes are read from the scope it stands in, its
            // conditions from itself.
            for scope in [scope, e] {
                let key = (t, scope, owner);
                if anew {
                    self.settled.attrs_from_iterations.insert(key, Some(p));
                    continue;
                }
                self.settled
                    .attrs_from_iterations
                    .entry(key)
                    .and_modify(|q| *q = q.filter(|q| same.contains(q)))
                    .or_insert(Some(p));
            }
        }
    }

    /// [`Self::outlined_again`] of the clones made before the clone of what
    /// they are outlined from, now that every clone is made.
    pub(super) fn settle_clones_outlined(&mut self) {
        for (t, e, of) in std::mem::take(&mut self.clones_outlined) {
            self.outlined_again(t, e, of);
            self.read_from_copied_iteration(t, e, of);
        }
        self.clones_outlined.clear();
    }

    /// Clone `e` of template `t`, in an unlinked copy, of `of`, which shows
    /// again what is in an iteration (`$r[2].c`): where the copy holds that
    /// repeat too, the clone reads the copy's.
    fn read_from_copied_iteration(&mut self, t: TemplateId, e: ElemId, of: (TemplateId, ElemId)) {
        let Some(&root) = self.work.clones.rebuilt.get(&(t, e)) else {
            return;
        };
        let map = &self.work.clones.maps[&(t, root)];
        let el = &self.outlined(of.0).elems[of.1.index()];
        let Some(p) = el.extend.filter(|_| map.unlinked) else {
            return;
        };
        let plan = &self.ar.refs[p.index()];
        let copied = matches!(plan.steps.first(), Some(Step::Elem(x)) if map.elems.contains_key(x))
            && self.rd().template_up(of.0, plan.hops) == map.from
            && plan.steps.iter().any(|s| matches!(s, Step::Iter(_)));
        let d = self.dast;
        let m = match (el.node != NodeId::NONE).then(|| d.kind(el.node)) {
            Some(NodeKind::Macro) => Some(el.node),
            Some(NodeKind::Element) => d
                .attr_peek(el.node, "extend")
                .and_then(|a| self.rd().single_macro(a)),
            _ => None,
        };
        let Some(m) = m.filter(|_| copied) else {
            return;
        };
        let scope = self.outlined(t).elems[e.index()].name_scope;
        self.ar.whole_select = true;
        let own = Reader::new(d, &self.settled).plan_ref_naming(&mut self.ar, t, scope, m);
        self.ar.whole_select = false;
        if let Ok(own) = own
            && self.repeat_in_iteration(t, own).is_some()
        {
            self.read_through(t, e, own, true);
        }
    }

    /// Fails where the choice `p` names has no `source`: one made for what
    /// each case or option holds has no DoenetML to make it from again.
    fn has_source(&self, source: NodeId, p: RefId) -> Result<()> {
        if source != NodeId::NONE {
            return Ok(());
        }
        Err(Error::Unsupported(format!(
            "a copy of '{}', which is itself made from what each case or option holds: name what the case or option holds",
            self.ar.ref_display(self.dast, p)
        )))
    }

    /// [`Self::add_choice`] of a container copy's clone `e` of choice `of`,
    /// whose DoenetML is `source`: with what a copy that made `of` wrote,
    /// its condition or count and the branches it added. `named` is the
    /// reference to `of`, which a clone of a held case reads.
    pub(super) fn add_choice_again(
        &mut self,
        t: TemplateId,
        e: ElemId,
        source: NodeId,
        of: (TemplateId, ElemId),
        named: RefId,
    ) -> Result<()> {
        self.has_source(source, named)?;
        self.outlined_again(t, e, of);
        let body = self.outlined(of.0).elems[of.1.index()].body.clone();
        if let Some(made) = self.choices_made.get(&of).cloned() {
            self.choices_made.insert((t, e), made.clone());
            self.choice_made = Some(made);
        }
        self.add_choice(t, e, source)?;
        self.add_additions_again((t, e), of);
        self.read_from_iteration(t, e, named);
        // As many picks as its original's, which a copy of a copy takes
        // from its own source.
        if let Body::Choice(theirs) = body
            && let Body::Choice(mine) = self.outlined(t).elems[e.index()].body
            && !self.settled.choices[mine.index()].reactive
        {
            let theirs = &self.settled.choices[theirs.index()];
            let (count, at) = (theirs.num_to_select, theirs.count_at);
            let again = theirs.with_replacement;
            let again_at = theirs.replacement_at;
            let mine = &mut self.settled.choices[mine.index()];
            mine.num_to_select = count;
            mine.count_at = at;
            mine.with_replacement = again;
            // The same attribute is read where the clone is.
            if again_at.map(|(a, _)| a) != mine.replacement_at.map(|(a, _)| a) {
                mine.replacement_at = again_at;
            }
        }
        // The case a copy holds since it was made is the clone's too, not
        // the one its conditions choose now (COPIES-1.1).
        if let Body::Choice(theirs) = self.outlined(of.0).elems[of.1.index()].body
            && self.settled.choices[theirs.index()].follow_held
            && let Body::Choice(mine) = self.outlined(t).elems[e.index()].body
        {
            self.settled.choices[mine.index()].follows = Some(named);
        }
        Ok(())
    }

    /// What makes a choice from choice `of`, whose DoenetML is `source`:
    /// what `own`, the copy naming it, writes, with what the copies that
    /// made `of` wrote.
    fn made_through(
        &mut self,
        own: NodeId,
        source: NodeId,
        reactive: bool,
        of: (TemplateId, ElemId),
    ) -> ChoiceMade {
        let d = self.dast;
        let mut made = self.choices_made.get(&of).cloned().unwrap_or_default();
        made.own = None;
        if own == NodeId::NONE
            || d.kind(own) != NodeKind::Element
            || !matches!(d.str(own), "select" | "conditionalContent" | "feedback")
        {
            return made;
        }
        made.own = Some(own);
        if !reactive {
            // Its `type` is what its own bare text is read as.
            d.attr(own, "type");
            made.branches.extend(
                d.children(own)
                    .iter()
                    .copied()
                    .filter(|&n| d.kind(n) == NodeKind::Element && d.str(n) == "option"),
            );
            return made;
        }
        // On a copy of one case, the condition and the content written are
        // that case's (COPIES-1.12); on one of several, or of one written
        // as a `<case>`, a condition is ignored.
        let one = self.is_one_case(source) && made.branches.is_empty();
        let cases: Vec<NodeId> = d
            .children(own)
            .iter()
            .copied()
            .filter(|&n| d.kind(n) == NodeKind::Element && matches!(d.str(n), "case" | "else"))
            .collect();
        // Content with no case: the case the parser put it in, or the
        // copy's own children.
        let content = match cases.as_slice() {
            [] => d
                .children(own)
                .iter()
                .any(|&n| !self.rd().is_blank(n))
                .then_some(own),
            [n] if self.made_by_sugar(*n) => Some(*n),
            _ => None,
        };
        for at in [Some(own), content.filter(|&n| n != own)]
            .into_iter()
            .flatten()
        {
            match d.attr(at, "condition") {
                Some(a) if one => made.condition = Some(a),
                Some(_) => self.warn_condition_ignored(at),
                None => {}
            }
        }
        match content {
            Some(n) if one => made.body.push(n),
            Some(n) => made.branches.push(n),
            None => made.branches.extend(cases),
        }
        made
    }

    /// Whether conditional `el` is one case, its `condition` and its
    /// content: written with no `<case>` or `<else>`, or in the case the
    /// parser puts such content in.
    fn is_one_case(&self, el: NodeId) -> bool {
        let d = self.dast;
        let mut cases = d
            .children(el)
            .iter()
            .filter(|&&n| d.kind(n) == NodeKind::Element && matches!(d.str(n), "case" | "else"));
        match (cases.next(), cases.next()) {
            (None, _) => true,
            (Some(&n), None) => self.made_by_sugar(n),
            _ => false,
        }
    }

    /// Whether case `n` is the one the parser puts a conditional's content
    /// in, not one the author wrote.
    fn made_by_sugar(&self, n: NodeId) -> bool {
        self.dast.attr_peek(n, "_madeBySugar").is_some()
    }

    fn warn_condition_ignored(&mut self, at: NodeId) {
        self.ar.warn_at_attr(
            at,
            "condition",
            "doenet-w0079",
            "Attribute `condition` is ignored on a `<conditionalContent>` component with case or else children.",
        );
    }

    /// An `extend` written as the tag of the choice `p` names is that
    /// choice again (REFERENCES-1.9): what would choose otherwise, an
    /// attribute that decides it or content of its own, is an error at it.
    fn refuse_choice_changed_by_extend(&self, t: TemplateId, e: ElemId, p: RefId) -> Result<()> {
        let d = self.dast;
        let row = &self.outlined(t).elems[e.index()];
        let own = row.node;
        if row.cloned
            || row.copy != CopyKind::Extend
            || own == NodeId::NONE
            || d.kind(own) != NodeKind::Element
            || d.attr_peek(own, "extend").is_none()
        {
            return Ok(());
        }
        let deciding: &[&str] = match d.str(own) {
            "select" => &["numToSelect", "withReplacement", "type"],
            "conditionalContent" => &["condition"],
            _ => return Ok(()),
        };
        let referent = format!("${}", self.ar.ref_display(d, p));
        let tag = d.str(own).to_string();
        super::repeat_copies::extend_changes_content(d, own, deciding, referent, tag)
    }

    /// The branches of choice `own`, rebuilt from choice `src`, which
    /// reference `p` names, shown again (an extend, a bare reference, a
    /// clone in a container so shown; not a copy of either kind): each
    /// plain component of branch `k`, written in the same DoenetML,
    /// extends its counterpart in `src`'s branch `k` (ADR 0140 decision 3,
    /// as ADR 0128 decision 1 links a repeat's iterations), so the two are
    /// one: one state, and a write to either is the source's.
    pub(super) fn link_rebuilt_branches(&mut self, p: RefId, own: ChoiceId, src: ChoiceId) {
        let base = self.ar.refs[p.index()].clone();
        self.link_branches(&base, own, src);
    }

    /// [`Self::link_rebuilt_branches`], the source choice named by `base`
    /// from the template `own` stands in. A conditional links each case to
    /// the source's; a select each of its picks to the source's pick of
    /// the same position, which is the same option.
    fn link_branches(&mut self, base: &RefPlan, own: ChoiceId, src: ChoiceId) {
        let def = &self.settled.choices[src.index()];
        let (reactive, one) = (def.reactive, def.num_to_select == Some(1));
        let theirs = def.branches.clone();
        let mine = self.settled.choices[own.index()].branches.clone();
        if mine.len() != theirs.len() {
            return;
        }
        for (k, (&ys, &xs)) in mine.iter().zip(&theirs).enumerate() {
            let pick = if reactive {
                IndexPlan::constant(k as i64 + 1)
            } else if one {
                IndexPlan::constant(1)
            } else {
                IndexPlan {
                    terms: vec![IndexTerm::Iter(0)],
                }
            };
            let mut at = self.ar.one_down(base);
            at.steps
                .push(Step::Item(crate::components::Collection::Picks, pick));
            at.steps.push(Step::InOption(xs));
            self.link_body(&at, ys, xs, "(the choice's branch)", false);
        }
    }

    /// Refuses an extend, planned as `p`, by an index a value gives of what
    /// picks as the document loads, or holds what does in its `body`: only
    /// the picks of what it names then would be made.
    pub(super) fn refuse_draws_by_index(&self, p: RefId, body: &Body) -> Result<()> {
        if !dynamic_path(&self.ar.refs[p.index()]) || !self.draws(body) {
            return Ok(());
        }
        let written = self.ar.ref_display(self.dast, p);
        Err(Error::Unsupported(format!(
            "a <select>, or what holds one, extended by an index that changes ('${written}')"
        )))
    }

    /// Whether `body` is a select's, or holds one in a repeat or a case of
    /// its own.
    fn draws(&self, body: &Body) -> bool {
        let held = |&t: &TemplateId| self.outlined(t).elems.iter().any(|el| self.draws(&el.body));
        match body {
            Body::Plain | Body::Collect { .. } => false,
            Body::Repeat { template } => held(template),
            Body::Choice(c) => {
                let def = &self.settled.choices[c.index()];
                !def.reactive || def.branches.iter().any(held)
            }
        }
    }

    /// Links body `ys`, shown again from body `xs`, which `at` names from
    /// `ys`: each plain component to its counterpart, and what a repeat or
    /// a choice in it holds the same way, one level down. With `seed` (the
    /// iterations of a repeat rebuilt in a `copyWithState`), each stays
    /// planned as written and is seeded from its counterpart after
    /// planning (`Clones::seeded`, #4433).
    pub(super) fn link_body(
        &mut self,
        at: &RefPlan,
        ys: TemplateId,
        xs: TemplateId,
        label: &'static str,
        seed: bool,
    ) {
        let by_node: HashMap<NodeId, ElemId> = self
            .outlined(xs)
            .elems
            .iter()
            .enumerate()
            .filter(|(_, x)| x.node != NodeId::NONE)
            .map(|(i, x)| (x.node, ElemId::from_index(i)))
            .collect();
        // Seeded, what is planned as written stays so: its `$ref`
        // children name what they name where it stands.
        if !seed {
            self.link_ref_children(at, ys, xs, label);
        }
        for y in ElemId::below(self.outlined(ys).elems.len()) {
            let row = &self.outlined(ys).elems[y.index()];
            if row.cloned {
                continue;
            }
            // What several adders add has no node, and the same place in each
            // (`add_added_bodies`).
            let again = self.added_again.get(&(ys, y)).map(|&(_, x)| x);
            let gate = self.settled.added_parts.contains_key(&(ys, y))
                && self.settled.added_parts.contains_key(&(xs, y));
            let Some(x) = by_node
                .get(&row.node)
                .copied()
                .or_else(|| gate.then_some(y))
                .or(again)
            else {
                continue;
            };
            let mut steps = at.steps.clone();
            steps.push(Step::Elem(x));
            let plan = RefPlan::made(at.hops, steps, None, RefDisplay::Spelled(label.into()));
            match (&row.body, &self.outlined(xs).elems[x.index()].body) {
                (Body::Plain, Body::Plain) => {}
                (&Body::Repeat { template: yb }, &Body::Repeat { template: xb }) => {
                    // What is added to it is counted where it is added.
                    if again.is_some() {
                        let link = self.ar.push_ref(plan.clone());
                        let row = &mut self.outlined_mut(ys).elems[y.index()];
                        if seed {
                            row.copy = CopyKind::CopyWithState;
                            self.work.clones.seeded.insert((ys, y), link);
                        } else {
                            row.extend = Some(link);
                            row.cloned = true;
                            row.copy = CopyKind::Extend;
                        }
                        crate::compile::read::record_read(&mut self.work.reads, ys, y, link);
                    }
                    let mut inner = self.ar.one_down(&plan);
                    inner.steps.push(Step::Iter(IndexPlan {
                        terms: vec![IndexTerm::Iter(0)],
                    }));
                    self.link_body(&inner, yb, xb, label, seed);
                    continue;
                }
                // A choice in a seeded iteration is made anew, as before.
                (Body::Choice(_), Body::Choice(_)) if seed => continue,
                (&Body::Choice(yc), &Body::Choice(xc)) => {
                    self.link_branches(&plan, yc, xc);
                    continue;
                }
                _ => continue,
            }
            if seed && row.component_type != self.outlined(xs).elems[x.index()].component_type {
                continue;
            }
            // An extend of a neighbour in the iteration has no state of its
            // own to be seeded: it goes on being that one, which has
            // (`<boolean extend="$bi"/>` in an award's `<when>`).
            if seed && self.extends_a_neighbour(ys, y) {
                continue;
            }
            let link = self.ar.push_ref(plan);
            if seed {
                // Made again when first shown, as a copy with state is.
                self.outlined_mut(ys).elems[y.index()].copy = CopyKind::CopyWithState;
                self.work.clones.seeded.insert((ys, y), link);
                crate::compile::read::record_read(&mut self.work.reads, ys, y, link);
                continue;
            }
            let row = &mut self.outlined_mut(ys).elems[y.index()];
            row.extend = Some(link);
            row.cloned = true;
            row.copy = CopyKind::Extend;
            self.work.clones.linked.insert((ys, y), (xs, x));
            self.work.clones.seeded.remove(&(ys, y));
            crate::compile::read::record_read(&mut self.work.reads, ys, y, link);
        }
    }

    /// Whether element `y` of body `ys` is written as an `extend` of
    /// another element of that body, named alone.
    fn extends_a_neighbour(&mut self, ys: TemplateId, y: ElemId) -> bool {
        let row = &self.outlined(ys).elems[y.index()];
        let (node, scope) = (row.node, row.name_scope);
        if node == NodeId::NONE || self.dast.copy_kind(node) != Some(CopyKind::Extend) {
            return false;
        }
        let Some(a) = self.dast.attr_peek(node, "extend") else {
            return false;
        };
        let &[m] = self.dast.attr_children(a) else {
            return false;
        };
        self.dast.kind(m) == NodeKind::Macro
            && self.dast.macro_path(m).len() == 1
            && Reader::new(self.dast, &self.settled)
                .plan_ref(&mut self.ar, ys, scope, m)
                .ok()
                .and_then(|p| self.rd().static_target(&self.ar, ys, p))
                .is_some_and(|(t, _)| t == ys)
    }

    /// Each `$ref` child of body `ys`, shown again from body `xs`, which
    /// `at` names from `ys`, is its counterpart in `xs`: it names what that
    /// one names where it is written, not where `ys` stands (NAMES-1.1,
    /// REFERENCES-1.9).
    fn link_ref_children(
        &mut self,
        at: &RefPlan,
        ys: TemplateId,
        xs: TemplateId,
        label: &'static str,
    ) {
        let by_node: HashMap<NodeId, RefChildId> = self
            .outlined(xs)
            .ref_children
            .iter()
            .enumerate()
            .map(|(i, x)| (x.node, RefChildId::from_index(i)))
            .collect();
        let pairs: Vec<(RefChildId, RefChildId)> = self
            .outlined(ys)
            .ref_children
            .iter()
            .enumerate()
            .filter_map(|(i, y)| Some((RefChildId::from_index(i), *by_node.get(&y.node)?)))
            .filter(|&(y, _)| !self.work.clones.ref_children.contains_key(&(ys, y)))
            .collect();
        if pairs.is_empty() {
            return;
        }
        let plan = RefPlan::made(
            at.hops,
            at.steps.clone(),
            None,
            RefDisplay::Spelled(label.into()),
        );
        let path = self.ar.push_ref(plan);
        self.work.clones.maps.insert(
            (ys, ROOT_SCOPE),
            CopyMap {
                from: xs,
                to: ys,
                path: Some(path),
                unlinked: false,
                elems: HashMap::default(),
                around: None,
            },
        );
        for (y, x) in pairs {
            self.work
                .clones
                .ref_children
                .insert((ys, y), ((xs, x), ROOT_SCOPE));
        }
    }
}

impl Outlining<'_> {
    /// Make `cid` the choice of element `e`, and note a select's name, by
    /// which a reference is found to name a select.
    pub(super) fn set_choice(&mut self, t: TemplateId, e: ElemId, cid: ChoiceId) {
        self.outlined_mut(t).elems[e.index()].body = Body::Choice(cid);
        let name = self.outlined(t).elems[e.index()].name;
        if !self.settled.choices[cid.index()].reactive && name != StrId::NONE {
            let name = self.dast.strings.get(name).trim();
            self.settled.select_names.insert(name.into());
        }
    }

    /// Make beside each `<select>` whose count only the check knows, its
    /// options each one component of one type, the repeat over its picks,
    /// which a list or an operator that names the select, or holds it,
    /// reads for it (LISTS-2.5, #4531). Nothing shows the repeat.
    pub(super) fn repeat_computed_picks(&mut self) {
        let mut made = Vec::new();
        for (ti, tpl) in self.settled.templates.iter().enumerate() {
            let t = TemplateId::from_index(ti);
            for (ei, el) in tpl.elems.iter().enumerate() {
                let e = ElemId::from_index(ei);
                let Body::Choice(cid) = el.body else { continue };
                let def = &self.settled.choices[cid.index()];
                if def.reactive
                    || def.num_to_select.is_some()
                    || self.settled.pick_repeats.contains_key(&(t, e))
                    || self.tables[ti].is_box(e)
                {
                    continue;
                }
                let types = self.rd().option_types(cid);
                if let [Some(ty), ..] = types[..]
                    && types.iter().all(|&it| it == Some(ty))
                    && ty
                        .typing()
                        .is_some_and(|k| k.kind != crate::components::types::TypeKind::Content)
                {
                    made.push((t, e, ty));
                }
            }
        }
        for (t, e, ty) in made {
            let r = self.add_synthetic(t, ComponentType::repeat_over_picks(), StrId::NONE);
            let sub = self.push_template(Some((t, r)));
            let it = self.add_synthetic(sub, ty, StrId::NONE);
            self.outlined_mut(sub).children = vec![Child::Elem(it)];
            self.outlined_mut(t).elems[r.index()].body = Body::Repeat { template: sub };
            self.settled.pick_repeats.insert((t, e), r);
            self.work.to_plan.push((t, r));
        }
    }
}

/// Whether path `p` has an index a value gives, which names no one
/// component to link to.
fn dynamic_path(p: &RefPlan) -> bool {
    p.steps.iter().any(|s| match s {
        Step::Iter(ix) | Step::Item(_, ix) => {
            ix.terms.iter().any(|t| matches!(t, IndexTerm::Cell(..)))
        }
        _ => false,
    })
}

/// Whether node `n` is inside element `o`.
pub(super) fn within(d: &crate::dast::Dast, o: NodeId, n: NodeId) -> bool {
    let mut stack: Vec<NodeId> = d.children(o).to_vec();
    while let Some(m) = stack.pop() {
        if m == n {
            return true;
        }
        if d.kind(m) == NodeKind::Element {
            stack.extend(d.children(m));
        }
    }
    false
}
