//! An element written where a value is read (ADR 0113, PLACEMENT-1.1 of the
//! principles): inside math text, a `<number>`, a `<boolean>`, a `<when>`,
//! an operator, a point's coordinates. It is built as a component of the
//! element it is written in, and read there as a reference to it would be
//! (VALUES-1.1): it follows the element's value and takes a write as a
//! reference does. It is not drawn on its own.

use crate::compile::*;
use crate::components::{ChildrenDecl, ChildrenKind};

/// Reading the source, an element in a value position: which element
/// children outlining builds as values, and the reference that reads one.
impl SourceReader<'_> {
    /// Whether element child `n` of an element of type `owner` is an
    /// element in a value position, which outlining builds as a component
    /// of it and the owner reads as a reference (ADR 0113): the owner
    /// reads its children as a value or math text, and `n` is content,
    /// none of the groups the owner reads beside it. An input's is what
    /// it is bound to, as a reference child is. A type that joins its
    /// elements (a `<text>`, ADR 0053) reads them as they show in text.
    /// An evaluation is built where the owner shows it
    /// (`Flags::shows_evaluations`); elsewhere it is inlined (ADR 0088) when it names a plain function
    /// by syntax ([`Self::evaluation_inlines`]), else built as one whose
    /// value is read; a composite (a `<group>`, a repeat, a choice) or a
    /// type with no default prop has no value of its own.
    pub(in crate::compile) fn is_value_element(&self, owner: ComponentType, n: NodeId) -> bool {
        let def = owner.def();
        if !matches!(def.children.kind, ChildrenKind::Math | ChildrenKind::Value)
            || def.flags.joins_elements
        {
            return false;
        }
        // An extend of a group, written where a value is read, is its
        // content there (PLACEMENT-1.1), read through its clones.
        if self.dast.kind(n) == NodeKind::Element
            && self.dast.str(n) == "group"
            && self.dast.attr_peek(n, "extend").is_some()
        {
            return true;
        }
        // In a `<math>`, an `<m>` is the math its LaTeX writes (#3163).
        if def.children.kind == ChildrenKind::Math
            && !owner.plays(crate::components::Role::BooleanValue)
            && self.reads_as_its_math(n)
        {
            return true;
        }
        // In a `<math>`, an atom or an ion is its `math`, its symbol, as
        // one named whole is (`Flags::math_in_math`, #5526).
        if def.children.kind == ChildrenKind::Math
            && !owner.plays(crate::components::Role::BooleanValue)
            && self.dast.kind(n) == NodeKind::Element
            && ComponentType::from_tag(self.dast.str(n))
                .is_some_and(|ty| ty.def().flags.math_in_math)
        {
            return true;
        }
        // In a `<curve>`, a function with a name or an `extend` is built,
        // and read as a reference to it (#5263, #5539).
        if owner.draws_functions_written_in_it() && self.dast.is_function_apart(n) {
            return true;
        }
        // In a `<boolean>`, a `<list>` is the typed list outlining settles
        // it as, whose value is its entries, compared in the engine as a
        // reference to it is (#3536), as in a `<when>` (#3668).
        if owner.plays(crate::components::Role::BooleanValue) && self.is_list_element(n) {
            return true;
        }
        // In a `<math>`, a `<list>` is its value written there: a blank
        // outside brackets, its items in them (LISTS-1.7, LISTS-2.9, #4315).
        if def.children.kind == ChildrenKind::Math && self.is_list_element(n) {
            return true;
        }
        // In an operator over math of one value (an `<abs>`), a `<list>` is
        // the list it applies to each entry of, as a reference to one is
        // (LISTS-1.9, #4934).
        if def.children.kind == ChildrenKind::Value
            && crate::components::PropType::Is(owner).value_kind()
                == Some(crate::compile::api::ValueKind::Math)
            && self.is_list_element(n)
        {
            return true;
        }
        if (def.flags.shows_evaluations || owner.plays(crate::components::Role::BooleanValue))
            && self.dast.kind(n) == NodeKind::Element
            && self.dast.str(n) == "evaluate"
        {
            return true;
        }
        self.is_value_element_in(&def.children, n)
    }

    /// The members of `decl`'s groups that each case of element child `n`
    /// holds, when `n` is a reactive choice (a `<conditionalContent>`)
    /// whose cases hold members of one group and nothing else, and that
    /// group (`<point><conditionalContent><case condition="$b">
    /// <constrainToGrid/></case></conditionalContent></point>`, ADR 0135):
    /// built as a component of the owner, never drawn, whose `choice`
    /// picks the members applied. A choice with no case, or itself the
    /// one case (`condition` on it), as outlining reads its branches.
    pub(in crate::compile) fn case_member_nodes(
        &self,
        decl: &ChildrenDecl,
        n: NodeId,
    ) -> Option<(usize, Vec<Vec<NodeId>>)> {
        let d = self.dast;
        if decl.groups.is_empty()
            || d.kind(n) != NodeKind::Element
            || !ComponentType::from_tag(d.str(n)).is_some_and(|ty| {
                matches!(
                    ty.structure_kind(),
                    Some(crate::components::StructureKind::Transparent { choice: Some(_) })
                ) && ty.def().machinery == Some(crate::components::Machinery::Choice)
            })
        {
            return None;
        }
        let is_case =
            |m: NodeId| d.kind(m) == NodeKind::Element && matches!(d.str(m), "case" | "else");
        let bodies: Vec<&[NodeId]> = if d.children(n).iter().any(|&m| is_case(m)) {
            d.children(n)
                .iter()
                .filter(|&&m| is_case(m))
                .map(|&m| d.children(m))
                .collect()
        } else {
            vec![d.children(n)]
        };
        let mut group = None;
        let mut cases = Vec::with_capacity(bodies.len());
        for body in bodies {
            let mut members = Vec::new();
            let mut stack: Vec<NodeId> = body.iter().rev().copied().collect();
            while let Some(m) = stack.pop() {
                if self.is_not_content(m)
                    || (d.kind(m) == NodeKind::Text && d.str(m).trim().is_empty())
                {
                    continue;
                }
                if d.kind(m) != NodeKind::Element {
                    return None;
                }
                // A case's body, as the normalizer wraps it in a `<group>`.
                if d.str(m) == "group" && d.attrs(m).len() == 0 {
                    stack.extend(d.children(m).iter().rev().copied());
                    continue;
                }
                let tag = d.str(m);
                let g = decl
                    .groups
                    .iter()
                    .position(|g| g.types.iter().any(|k| k.def().tags.contains(&tag)))?;
                if group.is_some_and(|h| h != g) {
                    return None;
                }
                group = Some(g);
                members.push(m);
            }
            cases.push(members);
        }
        Some((group?, cases))
    }

    /// Whether element child `n` of an element of type `owner` is a
    /// reactive choice (a `<conditionalContent>`) that is the owner's whole
    /// content where it reads a value (`<integer><conditionalContent>…`):
    /// built as a component of the owner, never drawn, whose `choice` the
    /// owner's value follows, the value of the case shown (ADR 0113,
    /// amended).
    pub(in crate::compile) fn is_value_choice(
        &self,
        owner: ComponentType,
        owner_node: NodeId,
        n: NodeId,
    ) -> bool {
        let def = owner.def();
        let d = self.dast;
        if !matches!(def.children.kind, ChildrenKind::Math | ChildrenKind::Value)
            || def.flags.joins_elements
            || d.kind(n) != NodeKind::Element
            || !ComponentType::from_tag(d.str(n)).is_some_and(|ty| {
                matches!(
                    ty.structure_kind(),
                    Some(crate::components::StructureKind::Transparent { choice: Some(_) })
                ) && ty.def().machinery == Some(crate::components::Machinery::Choice)
            })
        {
            return false;
        }
        // In math text, anywhere, when each case is text and references:
        // each is a math of its own (`add_choice`, CORE-REQUESTS row 14),
        // its value read in place.
        let text = |c: NodeId| {
            matches!(
                d.kind(c),
                NodeKind::Text | NodeKind::Macro | NodeKind::Other
            )
        };
        // A case's body, as the normalizer wraps it in a `<group>`.
        let branch_text = |b: NodeId| {
            let kids = d.children(b);
            let body = match kids {
                [g] if d.kind(*g) == NodeKind::Element
                    && d.str(*g) == "group"
                    && d.attrs(*g).len() == 0 =>
                {
                    d.children(*g)
                }
                _ => kids,
            };
            body.iter().all(|&c| text(c))
                || def.children.kind == ChildrenKind::Math && self.is_math_content(owner, body)
        };
        let cases_text = d.children(n).iter().all(|&c| {
            text(c)
                || (d.kind(c) == NodeKind::Element
                    && matches!(d.str(c), "case" | "else" | "option")
                    && branch_text(c))
        });
        // Each case one math, of which one is always shown: a select, or a
        // conditional with an else (a case with no condition, as the
        // normalizer writes it), so the math always reads one.
        let branches: Vec<NodeId> = d
            .children(n)
            .iter()
            .copied()
            .filter(|&c| d.kind(c) == NodeKind::Element)
            .collect();
        let always_one = d.str(n) == "select"
            || (d.attr_peek(n, "condition").is_none()
                && branches
                    .last()
                    .is_some_and(|&b| d.attr_peek(b, "condition").is_none()));
        if def.children.kind == ChildrenKind::Math && cases_text && always_one {
            return owner_node != NodeId::NONE && d.children(owner_node).contains(&n);
        }
        // The owner's whole content: nothing but space around it.
        owner_node != NodeId::NONE
            && d.children(owner_node).contains(&n)
            && d.children(owner_node).iter().all(|&c| {
                c == n
                    || self.is_not_content(c)
                    || (d.kind(c) == NodeKind::Text && d.str(c).trim().is_empty())
                    || (d.kind(c) == NodeKind::Element && self.is_presentation_child(c))
            })
    }

    /// Whether `nodes`, a case's or an option's in math text of an element
    /// of type `owner`, are math text there too, elements among them: an
    /// evaluation (`$$f(2) - 1`), a value written in place, or another
    /// choice (#5626).
    pub(in crate::compile) fn is_math_content(
        &self,
        owner: ComponentType,
        nodes: &[NodeId],
    ) -> bool {
        let d = self.dast;
        nodes.iter().all(|&n| match d.kind(n) {
            NodeKind::Element => {
                d.str(n) == "evaluate"
                    || matches!(d.str(n), "conditionalContent" | "select")
                    || self.is_value_element(owner, n)
                    || self.is_spliced_element(owner, n)
            }
            _ => true,
        })
    }

    /// Whether `nodes`, [`Self::is_math_content`], are to be a math of
    /// their own: anything but one element alone, which stands for itself.
    /// A conditional alone is still a math, since a math reads it as the
    /// case it shows (CHOICES-1.8, #5626), and so is a group, read as its
    /// content.
    pub(in crate::compile) fn is_math_of_its_own(
        &self,
        owner: ComponentType,
        nodes: &[NodeId],
    ) -> bool {
        let d = self.dast;
        let mut said = nodes.iter().filter(|&&n| match d.kind(n) {
            NodeKind::Text => !d.str(n).trim().is_empty(),
            NodeKind::Other => false,
            _ => true,
        });
        let alone = match (said.next(), said.next()) {
            (Some(&n), None) if d.kind(n) == NodeKind::Element => {
                d.str(n) != "conditionalContent" && !self.is_spliced_element(owner, n)
            }
            _ => false,
        };
        !alone && self.is_math_content(owner, nodes)
    }

    /// Whether a case of choice `cid` holds an element written there and
    /// built as the case's own (a `<number>`, another conditional), which
    /// is read through the case, never from outside it (#5626). One with no
    /// value to read (a `<line>`) is an error at itself, not counted.
    pub(in crate::compile) fn cases_hold_elements(&self, cid: crate::compile::ChoiceId) -> bool {
        (self.choice(cid).branches.iter()).any(|&b| {
            self.outlined(b).elems.iter().any(|el| {
                el.node != NodeId::NONE
                    && (el.component_type.default_prop().is_some()
                        || matches!(el.body, crate::compile::ir::Body::Choice(_)))
            })
        })
    }

    /// Whether `n` is a `<list>` written as content.
    fn is_list_element(&self, n: NodeId) -> bool {
        let d = self.dast;
        d.kind(n) == NodeKind::Element
            && !self.is_not_content(n)
            && ComponentType::from_tag(d.str(n))
                .is_some_and(crate::components::values::list::is_list)
    }

    /// Whether element child `n` of an element of type `owner` is a
    /// `<group>` or a `<setup>` where the owner reads a value: built, but
    /// read as its content there, a group's, or nothing, a setup's
    /// (PLACEMENT-1.1).
    pub(in crate::compile) fn is_spliced_element(&self, owner: ComponentType, n: NodeId) -> bool {
        let def = owner.def();
        matches!(def.children.kind, ChildrenKind::Math | ChildrenKind::Value)
            && !def.flags.joins_elements
            && splices_in_math(self.dast, n)
    }

    /// Whether node `n` is a `<when>` element.
    pub(in crate::compile) fn is_when_node(&self, n: NodeId) -> bool {
        self.dast.kind(n) == NodeKind::Element && self.dast.str(n) == "when"
    }

    /// Whether `n`, a child of a `<when>`, is an element in a value
    /// position: its content is a condition (ADR 0113).
    pub(in crate::compile) fn is_when_value_element(&self, n: NodeId) -> bool {
        // A `<list>` is the typed list outlining settles it as, whose
        // value is its entries (#3668).
        if self.is_list_element(n) {
            return true;
        }
        // A `<group>` of one value element stands for it (LISTS-2.4):
        // `<award><group><collect …/></group></award>` (#3668).
        let d = self.dast;
        if d.kind(n) == NodeKind::Element && d.str(n) == "group" && d.attrs(n).next().is_none() {
            let mut kids = d
                .children(n)
                .iter()
                .copied()
                .filter(|&c| !(d.kind(c) == NodeKind::Text && d.str(c).trim().is_empty()));
            if let (Some(one), None) = (kids.next(), kids.next()) {
                return self.is_group_of_a_collection(one);
            }
        }
        // A conditional is the case shown, as `$cc` names it (#3715).
        d.kind(n) == NodeKind::Element && matches!(d.str(n), "evaluate" | "conditionalContent")
            || self.is_value_element_in(&ChildrenDecl::RENDERED, n)
    }

    /// Whether `n`, the one child of a `<group>` of one, is a collection
    /// (`<collect>`, `<repeat>`) or a list, or a group of one of those
    /// (#3668): what the group stands for as a value.
    fn is_group_of_a_collection(&self, n: NodeId) -> bool {
        let d = self.dast;
        if d.kind(n) != NodeKind::Element {
            return false;
        }
        if self.is_list_element(n) {
            return true;
        }
        if d.str(n) == "group" && d.attrs(n).next().is_none() {
            let mut kids = d
                .children(n)
                .iter()
                .copied()
                .filter(|&c| !(d.kind(c) == NodeKind::Text && d.str(c).trim().is_empty()));
            return match (kids.next(), kids.next()) {
                (Some(one), None) => self.is_group_of_a_collection(one),
                _ => false,
            };
        }
        // A select is its pick or picks (#3668).
        d.str(n) == "select"
            || ComponentType::from_tag(d.str(n))
                .is_some_and(|ty| ty.default_prop().is_none() && ty.value_sel().is_some())
    }

    /// Whether `n` is a content element no group of `decl` takes, with a
    /// value of its own. A written input is never its value (REFERENCES-1.11,
    /// REFERENCES-1.3): it is shown where it is written.
    fn is_value_element_in(&self, decl: &ChildrenDecl, n: NodeId) -> bool {
        let d = self.dast;
        if d.kind(n) != NodeKind::Element || self.is_not_content(n) {
            return false;
        }
        let tag = d.str(n);
        if decl
            .groups
            .iter()
            .any(|g| g.name == tag || g.types.iter().any(|k| k.def().tags.contains(&tag)))
        {
            return false;
        }
        // An input's `<description>` is accessibility text, no value.
        if tag == "description" {
            return false;
        }
        let Some(ty) = ComponentType::from_tag(tag) else {
            // A tag no type has is outlined, and reported, all the same.
            return true;
        };
        if tag == "evaluate" {
            return !self.evaluation_inlines(n);
        }
        // A select that picks one is its pick, read as a value
        // (PLACEMENT-1.1): `1 + <select>…</select>`; one that picks a
        // literal number of several, the list of its picks (#3668).
        if tag == "select"
            && self.dast.attr_peek(n, "numToSelect").is_none_or(|a| {
                self.attr_text(a)
                    .is_some_and(|s| s.trim().parse::<u32>().is_ok_and(|k| k >= 1))
            })
        {
            return true;
        }
        // A module is what it holds, as a group is (PLACEMENT-1.1, #5318).
        if tag == "module" {
            return true;
        }
        // A collection read as the list of its items' values (a repeat,
        // ADR 0041 decision 5, #3822): `(<repeat>…</repeat>)` is a tuple
        // of its items.
        if ty.default_prop().is_none() && ty.value_sel().is_some() {
            return true;
        }
        tag != "setup"
            && !ty.is_input()
            && ty.structure_kind().is_none()
            && ty.def().machinery.is_none()
            && ty.def().default_prop.is_some()
    }

    /// Whether evaluation `n` (an `<evaluate>`, as `$$f(x)` is read) names,
    /// by its syntax alone, a function an evaluation in math inlines (ADR
    /// 0088, amended): its attributes only `function` and `input`, its
    /// function one name with no prop or index, and every element of that
    /// name a `<function>` with none of the attributes that make one other
    /// than a plain formula, symbolic, its variables written out, none a
    /// module's attribute, and its formula reading no element that may hold
    /// more than a number ([`Self::reads_numbers`]); and is not all a
    /// point or a vector holds. Any other evaluation
    /// in a value position is
    /// built as an `<evaluate>`, its value read as a leaf: right for any
    /// function, so a plain one judged otherwise costs only a component.
    pub(in crate::compile) fn evaluation_inlines(&self, n: NodeId) -> bool {
        let d = self.dast;
        if d.attrs(n)
            .any(|a| !matches!(d.attr_name(a), "function" | "input"))
        {
            return false;
        }
        let Some(m) = d.attr(n, "function").and_then(|a| self.single_macro(a)) else {
            return false;
        };
        let &[name] = d.macro_path(m) else {
            return false;
        };
        if d.macro_has_index(m) {
            return false;
        }
        let name = d.strings.get(name);
        let mut found = false;
        for k in NodeId::below(d.len()) {
            if d.kind(k) != NodeKind::Element {
                continue;
            }
            // The whole content of a point or a vector is the pair the
            // evaluation gives, read as a reference to it is (#5958).
            if matches!(d.str(k), "point" | "vector")
                && d.children(k).contains(&n)
                && (d.children(k).iter())
                    .all(|&c| c == n || self.is_blank(c) || self.is_not_content(c))
            {
                return false;
            }
            // One written in a curve that gives its functions a variable is
            // in that one, which its tag doesn't tell (#5263).
            if ComponentType::from_tag(d.str(k))
                .is_some_and(ComponentType::draws_functions_written_in_it)
                && d.attr_peek(k, "variable").is_some()
                && d.children(k).iter().any(|&f| d.is_function_apart(f))
            {
                return false;
            }
            let Some(a) = d.attr_peek(k, "name") else {
                continue;
            };
            if self.attr_text(a).as_deref() != Some(name) {
                continue;
            }
            if d.str(k) != "function"
                || super::maths::NOT_PLAIN_ATTRS
                    .iter()
                    .any(|x| d.attr_peek(k, x).is_some())
            {
                return false;
            }
            // Symbolic, and its variables written out.
            let symbolic = d.attr_peek(k, "symbolic").is_none_or(|a| {
                self.attr_text(a)
                    .is_some_and(|s| matches!(s.trim().to_ascii_lowercase().as_str(), "" | "true"))
            });
            let literal_variables = ["variables", "variable"]
                .iter()
                .filter_map(|v| d.attr_peek(k, v))
                .all(|a| self.attr_text(a).is_some());
            if !symbolic || !literal_variables {
                return false;
            }
            if self.declared_by_module(k) || !self.reads_numbers(d.children(k)) {
                return false;
            }
            found = true;
        }
        found
    }

    /// Whether the elements written in the math text `nodes`, and those it
    /// names by one name, hold numbers, as far as their tags tell. Any
    /// other (a `<derivative>`, a math, an input of one, an evaluation) may
    /// hold the variable of the function whose formula it is in, or have
    /// no value but at a number. What its name does not tell (a prop, an
    /// entry) is taken for a number, and refused where it is none.
    fn reads_numbers(&self, nodes: &[NodeId]) -> bool {
        let d = self.dast;
        let holds = |k: NodeId| {
            ComponentType::from_tag(d.str(k)).is_none_or(|ty| {
                crate::components::PropType::Is(ty).value_kind()
                    == Some(crate::compile::api::ValueKind::Number)
                    && !matches!(d.str(k), "derivative" | "sign")
            })
        };
        nodes.iter().all(|&n| match d.kind(n) {
            NodeKind::Element => self.is_not_content(n) || holds(n),
            NodeKind::Macro => {
                let &[name] = d.macro_path(n) else {
                    return true;
                };
                let name = d.strings.get(name);
                d.macro_has_index(n)
                    || NodeId::below(d.len())
                        .filter(|&k| d.kind(k) == NodeKind::Element)
                        .filter(|&k| {
                            d.attr_peek(k, "name")
                                .is_some_and(|a| self.attr_text(a).as_deref() == Some(name))
                        })
                        .all(holds)
            }
            _ => true,
        })
    }

    /// Whether element node `k` is a child of a `<moduleAttributes>`: a
    /// module's attribute (ADR 0117), which a copy of the module may give
    /// other content, so a function's formula as written there is not its
    /// value and is never inlined (CORE-REQUESTS row 214).
    pub(in crate::compile) fn declared_by_module(&self, k: NodeId) -> bool {
        let d = self.dast;
        NodeId::below(d.len()).any(|p| {
            d.kind(p) == NodeKind::Element
                && d.str(p) == "moduleAttributes"
                && d.children(p).contains(&k)
        })
    }

    /// The element outlining built for node `n`, an element in a value
    /// position in template `t`; none when it built none, or for an input,
    /// which stands for no value there (REFERENCES-1.11).
    pub(in crate::compile) fn value_elem(&self, t: TemplateId, n: NodeId) -> Option<ElemId> {
        if self.dast.kind(n) != NodeKind::Element {
            return None;
        }
        self.outlined(t)
            .elems
            .iter()
            .position(|el| {
                el.node == n && !el.cloned && el.is_value() && !el.component_type.is_shown_input()
            })
            .map(ElemId::from_index)
    }

    /// The component outlining built for element `n` of template `t`, where
    /// it is no input.
    fn component_written_at(&self, t: TemplateId, n: NodeId) -> Option<ElemId> {
        let elems = &self.outlined(t).elems;
        let x = (elems.iter())
            .position(|el| el.node == n && !el.cloned && !el.component_type.is_shown_input())?;
        Some(ElemId::from_index(x))
    }

    /// The element of template `t` written at `n`, where it is one value a
    /// response keeps (answer.consider-as-responses): no list, structure or
    /// input.
    pub(in crate::compile) fn one_value_elem(&self, t: TemplateId, n: NodeId) -> Option<ElemId> {
        let elems = &self.outlined(t).elems;
        let x = elems.iter().position(|el| el.node == n && !el.cloned)?;
        let ty = elems[x].component_type;
        (ty.structure_kind().is_none()
            && ty.response().is_none()
            && ty.default_prop().is_some()
            && !matches!(ty.type_decl(), crate::components::TypeDecl::ListOf(_)))
        .then(|| ElemId::from_index(x))
    }

    /// Whether element `n` is notation whose LaTeX a `<math>` reads as math
    /// (an `<m>`, #3163): of a type with a `math` prop and no default one.
    /// So is a number grouped for its reader (an `<intComma>`), the number
    /// it groups and not its text with the commas in it (intComma.value).
    pub(in crate::compile) fn reads_as_its_math(&self, n: NodeId) -> bool {
        let d = self.dast;
        d.kind(n) == NodeKind::Element
            && ComponentType::from_tag(d.str(n)).is_some_and(|ty| {
                ty.def().flags.groups_a_number
                    || ty.def().default_prop.is_none()
                        && ty.def().encloses.is_some()
                        && ty.prop_index("math").is_some()
            })
    }

    /// A reference to element `x`, written at node `n` in a value position
    /// (ADR 0113): its default prop, as `$x` would read it; the `math` of
    /// notation a math reads ([`Self::reads_as_its_math`]).
    pub(in crate::compile) fn plan_value_elem(
        &self,
        ar: &mut Arenas,
        x: ElemId,
        n: NodeId,
    ) -> RefId {
        let prop = self
            .reads_as_its_math(n)
            .then(|| ComponentType::from_tag(self.dast.str(n)))
            .flatten()
            .and_then(|ty| RefProp::named(ty, "math"));
        // A select that picks one is read as its pick, as `$sel` is.
        let mut steps = vec![Step::Elem(x)];
        if self.dast.str(n) == "select" {
            steps.push(Step::Item(
                crate::components::Collection::Picks,
                IndexPlan::constant(1),
            ));
        }
        ar.push_ref(RefPlan {
            then: None,
            hops: 0,
            steps,
            prop,
            entries: Vec::new(),
            display: RefDisplay::Spelled(format!("<{}>", self.dast.str(n)).into()),
            node: n,
        })
    }

    /// The plan of reference `n`, read as a value: of a group of one, what
    /// that holds, or what the one reference in it names (LISTS-2.4), so
    /// that the value's kind is known.
    pub(in crate::compile) fn plan_read_ref(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        n: NodeId,
    ) -> Result<RefId> {
        let named = self.plan_ref(ar, t, scope, n)?;
        let p = self.through_groups_of_one(ar, t, named)?;
        let p = self.pick_of(ar, t, p).unwrap_or(p);
        if p == named {
            return Ok(p);
        }
        // Said of the group, which is what is written here.
        let of = &ar.refs[named.index()];
        let mut plan = ar.refs[p.index()].clone();
        (plan.node, plan.display) = (of.node, of.display.clone());
        Ok(ar.push_ref(plan))
    }

    /// The pick of the select of one that reference `p`, planned from
    /// template `t`, names whole by any path, as the select's own name
    /// has it (CHOICES-1.8).
    pub(in crate::compile) fn pick_of(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        p: RefId,
    ) -> Option<RefId> {
        let plan = &ar.refs[p.index()];
        let &Step::Elem(x) = plan.steps.last()? else {
            return None;
        };
        // Most documents have no choice to look for.
        if plan.prop.is_some() || !plan.entries.is_empty() || self.settled.choices.is_empty() {
            return None;
        }
        let (rt, _) = self.read_target(ar, t, p)?;
        let Body::Choice(cid) = self.outlined(rt).elems[x.index()].body else {
            return None;
        };
        let def = self.choice(cid);
        if def.reactive || def.num_to_select != Some(1) {
            return None;
        }
        let mut plan = plan.clone();
        let first = IndexPlan::constant(1);
        plan.steps.push(Step::Item(Collection::Picks, first));
        Some(ar.push_ref(plan))
    }

    /// The plan of node `n` read as a value: a `$ref`'s, or an element's
    /// in a value position (ADR 0113); an element outlining did not build
    /// is refused, naming `context`.
    pub(in crate::compile) fn plan_value_ref(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        n: NodeId,
        context: &str,
    ) -> Result<RefId> {
        if self.dast.kind(n) != NodeKind::Element {
            let p = self.plan_read_ref(ar, t, scope, n)?;
            self.name_chosen(ar, t, p);
            return Ok(p);
        }
        let tag = self.dast.str(n);
        match self.value_elem(t, n) {
            Some(x) => Ok(self.plan_value_elem(ar, x, n)),
            // An input stands for no value: an error at the input, and
            // what is read there is missing (REFERENCES-1.11, DIAGNOSTICS-2.5).
            None if self.report_input_in_value(ar, n) => Ok(ar.push_ref(RefPlan {
                then: None,
                hops: 0,
                steps: vec![Step::Nothing],
                prop: None,
                entries: Vec::new(),
                display: RefDisplay::Spelled(format!("<{tag}>").into()),
                node: n,
            })),
            None => Err(Error::Unsupported(format!("a <{tag}> inside {context}"))),
        }
    }

    /// When element `n`, written where a value is read, is an input, which
    /// stands for no value: `doenet-e0100` at it, naming the tag it is
    /// written in (REFERENCES-1.11), and true.
    pub(in crate::compile) fn report_input_in_value(&self, ar: &mut Arenas, n: NodeId) -> bool {
        let Some(error) = self.input_in_value(n) else {
            return false;
        };
        ar.error_at(n, &error);
        true
    }

    /// The error of an element whose content, `nodes`, is an input and
    /// nothing else (REFERENCES-1.11): it has no value of its own, and its
    /// error is at the input.
    pub(in crate::compile) fn only_an_input(&self, nodes: &[NodeId]) -> Option<Error> {
        let &[n] = nodes else {
            return None;
        };
        if self.dast.kind(n) != NodeKind::Element {
            return None;
        }
        Some(Error::AtNode {
            mark: n,
            error: Box::new(self.input_in_value(n)?),
        })
    }

    /// The error of element `n`, written where a value is read, when it is
    /// an input.
    pub(in crate::compile) fn input_in_value(&self, n: NodeId) -> Option<Error> {
        let d = self.dast;
        let input = ComponentType::from_tag(d.str(n)).filter(|c| c.is_shown_input())?;
        let parent = self
            .read_in(n)
            .map(|p| crate::compile::stages::lint::tag_written(d, p));
        Some(Error::InputNotShown {
            input: input.tag().into(),
            tag: parent.unwrap_or_default(),
        })
    }

    /// The element that reads the value of `n`, which is written in it: a
    /// `<group>` around `n` is read as what it holds. None for what is
    /// written in an attribute. A scan, for a message.
    pub(in crate::compile) fn read_in(&self, n: NodeId) -> Option<NodeId> {
        let d = self.dast;
        let holding = |n: NodeId| {
            NodeId::below(d.len())
                .find(|&p| d.kind(p) == NodeKind::Element && d.children(p).contains(&n))
        };
        let mut parent = holding(n);
        while let Some(p) = parent.filter(|&p| d.str(p) == "group") {
            parent = holding(p);
        }
        parent
    }

    /// Whether node `n` (a `$ref`, or an element in a value position)
    /// reads a text value.
    pub(in crate::compile) fn node_reads_text(
        &self,
        t: TemplateId,
        scope: ElemId,
        n: NodeId,
    ) -> bool {
        match self.dast.kind(n) {
            NodeKind::Macro => self.macro_reads_text(t, scope, n),
            NodeKind::Element => self.value_elem(t, n).is_some_and(|x| {
                super::values::prop_is_text(self.outlined(t).elems[x.index()].component_type, None)
                    || self.choice_is_text(t, x)
            }),
            _ => false,
        }
    }

    /// The content of element `el` of template `t` read as a value: its
    /// text and `$ref`s, as [`Self::content_nodes`], and each element in a
    /// value position outlining built for it (ADR 0113), in order.
    pub(in crate::compile) fn value_content_nodes(&self, t: TemplateId, el: NodeId) -> Vec<NodeId> {
        let d = self.dast;
        d.children(el)
            .iter()
            .copied()
            .filter(|&n| match d.kind(n) {
                NodeKind::Element => {
                    self.value_elem(t, n).is_some()
                        || self.is_inlined_evaluation(n)
                        // An input, whose error is made where it is read.
                        || ComponentType::from_tag(d.str(n)).is_some_and(ComponentType::is_input)
                }
                _ => !self.is_blank(n),
            })
            .collect()
    }

    /// Whether `n` is an evaluation (`$$f(2)`) of a plain function, which
    /// the math it is written in inlines (ADR 0088).
    fn is_inlined_evaluation(&self, n: NodeId) -> bool {
        self.dast.kind(n) == NodeKind::Element
            && self.dast.str(n) == "evaluate"
            && self.evaluation_inlines(n)
    }

    /// The references written in the arguments of evaluation `n`, those of
    /// one nested in them too, each read from `scope`.
    fn argument_macros(&self, n: NodeId, scope: ElemId, out: &mut Vec<(NodeId, ElemId)>) {
        let d = self.dast;
        let mut stack: Vec<NodeId> = d
            .attr_peek(n, "input")
            .map(|a| d.attr_children(a).iter().rev().copied().collect())
            .unwrap_or_default();
        while let Some(m) = stack.pop() {
            match d.kind(m) {
                NodeKind::Macro => out.push((m, scope)),
                NodeKind::Element if d.str(m) == "evaluate" => {
                    if let Some(a) = d.attr_peek(m, "input") {
                        stack.extend(d.attr_children(a).iter().rev());
                    }
                }
                NodeKind::Element => stack.extend(d.children(m).iter().rev()),
                _ => {}
            }
        }
    }

    /// Whether element `n`, written in an award's `<when>`, is marked as a
    /// response (`isResponse`, other than `false`).
    pub(in crate::compile) fn marked_response(&self, n: NodeId) -> bool {
        let d = self.dast;
        d.attr(n, "isResponse").is_some_and(|a| {
            let written: String = d
                .attr_children(a)
                .iter()
                .filter(|&&k| d.kind(k) == NodeKind::Text)
                .map(|&k| d.str(k))
                .collect();
            !written.trim().eq_ignore_ascii_case("false")
        })
    }

    /// Refuse an element inside `<when>` `w_el` that it reads no value of:
    /// one outlining built none for; and a conditional some of whose cases
    /// mark a response, whose count follows the case shown (#3715).
    pub(in crate::compile) fn refuse_when_elements(
        &self,
        t: TemplateId,
        w_el: NodeId,
    ) -> Result<()> {
        let d = self.dast;
        for &n in d.children(w_el) {
            if d.kind(n) != NodeKind::Element || self.is_not_content(n) {
                continue;
            }
            // An evaluation of a plain function is inlined (ADR 0088).
            if self.value_elem(t, n).is_none() && !self.is_inlined_evaluation(n) {
                // An input is an error at it where the condition is read,
                // and the answer stands, a question lost (#4818).
                if self.input_in_value(n).is_some() {
                    continue;
                }
                return Err(Error::Unsupported(format!(
                    "a <{}> inside a <when>",
                    d.str(n)
                )));
            }
            let mut below = vec![(n, false)];
            while let Some((k, in_case)) = below.pop() {
                if d.kind(k) != NodeKind::Element {
                    continue;
                }
                if in_case && self.marked_response(k) {
                    // Of several types: an error at the conditional
                    // (CHOICES-1.5, #3715).
                    if d.str(n) == "conditionalContent"
                        && let Some(x) = self.value_elem(t, n)
                        && let Some(kinds) = self.case_types(t, x)
                    {
                        return Err(Error::ResponseTypesInCases { kinds, mark: n });
                    }
                    return Err(Error::Unsupported(
                        "`isResponse` in a <conditionalContent> inside a <when> but on the one component of each case, all of one type, an <else> among them".into(),
                    ));
                }
                let cases = d.str(k) == "conditionalContent"
                    && !(self.value_elem(t, k)).is_some_and(|x| {
                        self.ones_of_choice(t, x).is_some_and(|ones| {
                            ones.iter().all(|&(b, y)| {
                                let node = self.outlined(b).elems[y.index()].written();
                                node != NodeId::NONE && self.marked_response(node)
                            })
                        })
                    });
                below.extend(d.children(k).iter().map(|&c| (c, in_case || cases)));
            }
        }
        Ok(())
    }

    /// Whether element child `k` of an `<answer>` is content written as a
    /// value (ADR 0113): `<answer><math>x</math>+1</answer>`, read as
    /// `$m+1` is. Not an input, an award, what it records, presentation,
    /// or a container holding inputs.
    pub(in crate::compile) fn is_answer_value_child(&self, t: TemplateId, k: ElemId) -> bool {
        let el = &self.outlined(t).elems[k.index()];
        let ty = el.component_type;
        el.node != NodeId::NONE
            && !el.cloned
            && ty.response().is_none()
            && !ty.records_on_submit()
            && !ty.plays(Role::Award)
            && !ty.plays(Role::ConsiderAsResponses)
            && !self.is_presentation_child(el.node)
            // A conditional holding awards is no value; one holding none
            // is the value of the case shown (CHOICES-1.8, #5218).
            && (self.dast.str(el.node) != "conditionalContent" || !self.holds_award(el.node))
            && (self.is_when_value_element(el.node)
                || shows_notation(ty)
                // An atom or an ion is its `math` (#5526).
                || ty.def().flags.math_in_math
                // A line, its equation (REFERENCES-2.2).
                || ty.shows_equation()
                // Built, of a plain function too: the value it is.
                || self.dast.str(el.node) == "evaluate")
            // A group with no input in it is a value as what it holds is;
            // so is notation, an `<m>` or an `<me>` (#3666).
            && self.inputs_inside(t, k).is_none_or(|inputs| {
                inputs.is_empty()
                    && ((ty.plays(Role::Group) && matches!(el.body, Body::Plain))
                        || shows_notation(ty))
            })
    }

    /// Whether `n` is a `<math>` with an element in its content: an
    /// evaluation, a value, a conditional.
    pub(in crate::compile) fn is_math_of_elements(&self, n: NodeId) -> bool {
        let d = self.dast;
        d.str(n) == "math"
            && d.children(n).iter().any(|&c| {
                d.kind(c) == NodeKind::Element
                    && !self.is_presentation_child(c)
                    && !self.is_not_content(c)
            })
    }

    /// Whether an `<award>` is written anywhere inside node `n`.
    fn holds_award(&self, n: NodeId) -> bool {
        let d = self.dast;
        d.children(n).iter().any(|&c| {
            d.kind(c) == NodeKind::Element && (d.str(c) == "award" || self.holds_award(c))
        })
    }

    /// The element children of answer `e` written as values in it
    /// ([`Self::is_answer_value_child`]), in order.
    pub(in crate::compile) fn answer_value_children(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Vec<ElemId> {
        self.elem_children(t, e)
            .into_iter()
            .filter(|&k| self.is_answer_value_child(t, k))
            .collect()
    }

    /// The content of answer `e` (at `el`): its text and `$ref`s and each
    /// element child written as a value in it, in order (ADR 0113).
    pub(in crate::compile) fn answer_content(
        &self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
    ) -> Vec<NodeId> {
        let values: Vec<NodeId> = self
            .answer_value_children(t, e)
            .into_iter()
            .map(|k| self.outlined(t).elems[k.index()].node)
            .collect();
        let d = self.dast;
        d.children(el)
            .iter()
            .copied()
            .filter(|&n| match d.kind(n) {
                NodeKind::Element => values.contains(&n),
                _ => !self.is_blank(n),
            })
            .collect()
    }

    /// What the elements written as values in answer `e` make it compare
    /// when it gives no `type`, as the current core infers it: math when
    /// one is a math or a number, else text when one is a text, else a
    /// boolean when one is; none with no such element.
    pub(in crate::compile) fn answer_value_kind(
        &self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
    ) -> Option<ValueKind> {
        if self.written_answer_type(el).is_some() {
            return None;
        }
        let kinds: Vec<ComponentType> = self
            .answer_value_children(t, e)
            .into_iter()
            .map(|k| self.outlined(t).elems[k.index()].component_type)
            .collect();
        if kinds.is_empty() {
            None
        } else if kinds.iter().any(|&k| {
            // Notation (an `<m>`, an `<me>`) is the math it writes (#3666).
            shows_notation(k) || (!k.plays(Role::TextValue) && !k.plays(Role::BooleanValue))
        }) {
            Some(ValueKind::Math)
        } else if kinds.iter().any(|k| k.plays(Role::TextValue)) {
            Some(ValueKind::Text)
        } else {
            Some(ValueKind::Boolean)
        }
    }

    /// The `$ref`s `<when>` `w` (at `w_el`) of template `t` reads, each
    /// with the element it is planned from: its own, and those inside each
    /// element written as a value in it, through theirs (ADR 0113), so a
    /// `$mi` in `<when><math>$mi</math> = x</when>` is a response as one
    /// written in the when is.
    /// Whether element `n`, written in a `<when>` an award copies, is read
    /// as its content there (ADR 0130): a `<math>` with no attribute but a
    /// `simplify` and an `extend` naming one reference and holding nothing
    /// else. Its references are then the copy's, as the when's own are;
    /// any other element is its source's, and refused in a copy.
    pub(in crate::compile) fn transparent_in_copied_when(&self, n: NodeId) -> bool {
        let d = self.dast;
        if d.kind(n) != NodeKind::Element || d.str(n) != "math" {
            return false;
        }
        if !d.attrs(n).all(|a| {
            let name = d.attr_name(a);
            name.eq_ignore_ascii_case("extend") || name.eq_ignore_ascii_case("simplify")
        }) {
            return false;
        }
        let Some(a) = d.attr(n, "extend") else {
            return true;
        };
        let macros = d
            .attr_children(a)
            .iter()
            .filter(|&&k| d.kind(k) == NodeKind::Macro);
        let blank = |k: NodeId| d.kind(k) == NodeKind::Text && d.str(k).trim().is_empty();
        macros.count() == 1
            && d.attr_children(a)
                .iter()
                .all(|&k| d.kind(k) == NodeKind::Macro || blank(k))
            && d.children(n).iter().all(|&k| blank(k))
    }

    /// The macro an `extend` on element `n` writes, for a `<math>` read as
    /// its content in a copied when ([`Self::transparent_in_copied_when`]).
    pub(in crate::compile) fn extend_macro(&self, n: NodeId) -> Option<NodeId> {
        let d = self.dast;
        let a = d.attr(n, "extend")?;
        d.attr_children(a)
            .iter()
            .copied()
            .find(|&k| d.kind(k) == NodeKind::Macro)
    }

    /// The references in the `<when>` `w_el` that an award copies, each
    /// read under the copy `copy` (ADR 0130): its own, and those in a
    /// `<math>` read as its content there. Any other element holding a
    /// value is its source's, refused.
    pub(in crate::compile) fn copied_when_macros(
        &self,
        t: TemplateId,
        w_el: NodeId,
        copy: ElemId,
    ) -> Result<Vec<(NodeId, ElemId)>> {
        let d = self.dast;
        let mut out = Vec::new();
        let mut stack = vec![w_el];
        while let Some(el) = stack.pop() {
            let mut inner = Vec::new();
            for &n in d.children(el) {
                match d.kind(n) {
                    NodeKind::Macro => out.push((n, copy)),
                    NodeKind::Element if self.is_inlined_evaluation(n) => {
                        self.argument_macros(n, copy, &mut out);
                    }
                    NodeKind::Element if self.transparent_in_copied_when(n) => {
                        out.extend(self.extend_macro(n).map(|m| (m, copy)));
                        inner.push(n);
                    }
                    NodeKind::Element
                        if self
                            .value_elem(t, n)
                            .is_some_and(|x| self.outlined(t).elems[x.index()].is_value()) =>
                    {
                        return Err(Error::Unsupported(
                            "a copy of an award whose <when> holds an element other than a plain <math>"
                                .into(),
                        ));
                    }
                    _ => {}
                }
            }
            // In document order: the first inner element read next.
            stack.extend(inner.into_iter().rev());
        }
        Ok(out)
    }

    pub(in crate::compile) fn when_macros(
        &self,
        t: TemplateId,
        w: ElemId,
        w_el: NodeId,
    ) -> Vec<(NodeId, ElemId)> {
        let mut out = Vec::new();
        self.add_value_macros(t, (w_el, w), true, &mut out);
        out
    }

    /// The references in the conditions and the contents of the cases of
    /// conditional `n`, or in an element in one, read in the scope of
    /// `scope`, in document order.
    fn add_case_macros(&self, n: NodeId, scope: ElemId, out: &mut Vec<(NodeId, ElemId)>) {
        let d = self.dast;
        if let Some(a) = d.attr_peek(n, "condition") {
            let held = d.attr_children(a).iter().copied();
            out.extend((held.filter(|&k| d.kind(k) == NodeKind::Macro)).map(|k| (k, scope)));
        }
        self.argument_macros(n, scope, out);
        for &k in d.children(n) {
            match d.kind(k) {
                NodeKind::Macro => out.push((k, scope)),
                NodeKind::Element => self.add_case_macros(k, scope, out),
                _ => {}
            }
        }
    }

    /// The references in `el`, a `<when>` (`own`) or a value element in
    /// one, read in the scope of `scope`, in document order.
    fn add_value_macros(
        &self,
        t: TemplateId,
        (el, scope): (NodeId, ElemId),
        own: bool,
        out: &mut Vec<(NodeId, ElemId)>,
    ) {
        let d = self.dast;
        for &n in d.children(el) {
            match d.kind(n) {
                NodeKind::Macro => out.push((n, scope)),
                // What an evaluation's arguments read is read by the
                // condition (`$$f($mi) = 9`).
                NodeKind::Element if d.str(n) == "evaluate" => {
                    let scope = self.value_elem(t, n).unwrap_or(scope);
                    self.argument_macros(n, scope, out);
                }
                // What decides which case shows, and what each shows
                // (ANSWERS-2.1).
                NodeKind::Element if d.is_conditional(n) => {
                    let scope = self.value_elem(t, n).unwrap_or(scope);
                    self.add_case_macros(n, scope, out);
                }
                NodeKind::Element => {
                    // A component in a value element (a `<boolean>` in an
                    // `<and>`, a `<number>` in a `<max>`) is read by it, a
                    // value itself or not.
                    let inner = || match own {
                        true => None,
                        false => self.component_written_at(t, n),
                    };
                    if let Some(x) = self.value_elem(t, n).or_else(inner) {
                        self.add_value_macros(t, (n, x), false, out);
                    }
                }
                _ => {}
            }
        }
    }
}

/// Whether `ty` is content that stands in as the value it shows, as an
/// `<m>` stands in as its math and an `<me>` as its text (#4267): written
/// as an answer's content it is read as that value (#3666). Labels and
/// titles, the other such content, are an answer's presentation.
pub(in crate::compile) fn shows_notation(ty: ComponentType) -> bool {
    ty.typing().is_some_and(|t| {
        t.kind == crate::components::types::TypeKind::Content
            && matches!(
                t.stands_in,
                Some(crate::components::types::StandsIn::Shows { .. })
            )
    })
}
