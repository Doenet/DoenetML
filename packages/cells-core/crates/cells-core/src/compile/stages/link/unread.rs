//! The unread-attribute check, run when linking. An attribute nothing read
//! is an error at its tag, and the tag is made without it (DIAGNOSTICS-2.8,
//! DIAGNOSTICS-1.2): nothing read it, so the element planned is that tag. A layout
//! attribute written with a reference is refused, and its element boxed
//! in place, like any failure.

use super::Linking;
use crate::compile::*;

/// Linking, unread attributes: an error for each attribute nothing read
/// (ADR 0021, as amended by DIAGNOSTICS-2.8).
impl Linking<'_, '_> {
    /// The errors of every attribute, outside every box, nothing read
    /// while planning, returned for the document's list: each element is
    /// made without it. An element with a layout attribute written with a
    /// reference is boxed in place; a node the check names with no element
    /// made for it is boxed by compiling again. The root component cannot
    /// be boxed, since every other one is inside it: there the refusal is
    /// reported and the document goes on (DIAGNOSTICS-2.5).
    pub(super) fn box_unread_attributes(&mut self) -> Vec<Diagnostic> {
        let mut found = Vec::new();
        // An input written where a value is read is made as if not written,
        // with its error (`doenet-e0100`, REFERENCES-1.11): its attributes
        // are not read, and are not errors of their own.
        let mut skipped = self.boxes.all();
        skipped.extend(
            self.ar
                .warnings
                .iter()
                .filter(|d| d.code == "doenet-e0100")
                .filter_map(|d| d.node),
        );
        // What a button that adds nothing would add is not made either.
        let adders = (self.ar.warnings.iter())
            .filter(|d| d.code == "cells-action-unsupported")
            .filter_map(|d| d.node);
        skipped.extend(adders.flat_map(|n| self.rd.dast.children(n).iter().copied()));
        let mut unread = unread_attributes(self.rd.dast, &skipped, &mut found);
        unread.extend(self.digits_on_no_numbers(&skipped));
        if unread.is_empty() {
            return found;
        }
        let mut at: HashMap<NodeId, (TemplateId, ElemId)> = HashMap::default();
        for ti in 0..self.tables.len() {
            for (ei, el) in self
                .rd
                .outlined(TemplateId::from_index(ti))
                .elems
                .iter()
                .enumerate()
            {
                if el.node != NodeId::NONE && !el.cloned {
                    at.entry(el.node)
                        .or_insert((TemplateId::from_index(ti), ElemId::from_index(ei)));
                }
            }
        }
        for (node, error) in unread {
            // A module's, whose value what it declares can't take: the
            // module is made as if it weren't written (module.types).
            if let Error::UnsupportedAttribute { tag, attr } = &error
                && tag == "module"
                && let Some(&(t, e)) = at.get(&node)
                && !self.rd.is_extend_elem(t, e)
                && let Some(declared) = self.rd.module_declared(self.ar, t, e, attr)
                && let Some(a) = self.rd.dast.attr_peek(node, attr)
                && let Some(why) = self.rd.unfit_for_module(self.ar, t, declared, a)
            {
                found.push(crate::compile::stages::lint::rejected_value(
                    self.rd.dast,
                    node,
                    a,
                    why,
                ));
                continue;
            }
            let error = match error {
                Error::UnsupportedAttribute { tag, attr } if tag == "module" => {
                    self.module_attribute_error(&at, node, tag, attr)
                }
                Error::UnsupportedAttribute { tag, attr } => invalid_attribute(tag, attr),
                error => error,
            };
            // Marked at the reference that names the module's own
            // attribute, which the module is made without (NAMES-1.5).
            if let Error::ModuleAttributeReadsItself { attr } = &error {
                let d = self.rd.dast;
                let at = d
                    .attr_peek(node, attr)
                    .and_then(|a| self.rd.single_macro(a))
                    .unwrap_or(node);
                found.push(Diagnostic::error(Some(at), &error));
                continue;
            }
            if matches!(
                error,
                Error::UnsupportedAttribute { .. }
                    | Error::UndeclaredModuleAttribute { .. }
                    | Error::InvalidAttribute { .. }
            ) {
                found.push(Diagnostic::error(Some(node), &error));
                continue;
            }
            let Some(&(t, e)) = at.get(&node) else {
                self.boxes.fail(error, Some(node));
                continue;
            };
            if (t, e) == (TemplateId::new(0), ElemId::from_index(0)) {
                found.push(Diagnostic::error(Some(node), &error));
                continue;
            }
            self.boxes
                .box_in_place(&self.rd.settled().templates, self.tables, t, e, error);
        }
        found
    }

    /// The attributes for how a number shows (`displayDigits`) written on a
    /// `<list>` outside `skipped` that holds none, a list of texts, of
    /// booleans, or of objects or content: a list of its type doesn't take
    /// them (DIAGNOSTICS-2.8, #4532), though a list of numbers does.
    fn digits_on_no_numbers(&self, skipped: &HashSet<NodeId>) -> Vec<(NodeId, Error)> {
        const DIGITS: [&str; 6] = [
            "displayDigits",
            "displayDecimals",
            "displaySmallAsZero",
            "padZeros",
            "avoidScientificNotation",
            "displayBlanks",
        ];
        let d = self.rd.dast;
        let mut out = Vec::new();
        for ti in 0..self.tables.len() {
            let tpl = self.rd.outlined(TemplateId::from_index(ti));
            for el in &tpl.elems {
                let ty = el.component_type;
                // One with no `type` that holds a wrapper may hold numbers.
                let wraps = el.children.iter().any(|c| {
                    matches!(c, Child::Elem(k) if tpl.elems[k.index()]
                        .component_type
                        .structure_kind()
                        .is_some())
                });
                let typed = el.node != NodeId::NONE && d.attr_peek(el.node, "type").is_some();
                let no_numbers = ty.plays(Role::ItemList) && (typed || !wraps)
                    || matches!(ty.type_decl(), crate::components::TypeDecl::ListOf(x)
                        if matches!(x.tag(), "text" | "boolean"));
                if !no_numbers
                    || el.node == NodeId::NONE
                    || el.cloned
                    || skipped.contains(&el.node)
                    || !matches!(d.str(el.node), "list" | "textList" | "booleanList")
                {
                    continue;
                }
                for a in d.attrs(el.node) {
                    let attr = d.attr_name(a);
                    if DIGITS.iter().any(|x| crate::dast::same_attr(x, attr)) {
                        out.push((
                            el.node,
                            Error::UnsupportedAttribute {
                                tag: "list".into(),
                                attr: attr.to_string(),
                            },
                        ));
                    }
                }
            }
        }
        out
    }

    /// The error of attribute `attr`, which nothing read, on the `<module>`
    /// at `node` (ADR 0117): an `extend` writing one its module declares
    /// can't change it (`e0060`, REFERENCES-1.9), and boxes the extend;
    /// one the module doesn't declare is an attribute it doesn't have
    /// (`e0004`, DIAGNOSTICS-2.8). One it declares that nothing took (on
    /// a container, which reads more than its content) stays unsupported.
    fn module_attribute_error(
        &self,
        at: &HashMap<NodeId, (TemplateId, ElemId)>,
        node: NodeId,
        tag: String,
        attr: String,
    ) -> Error {
        let Some(&(t, e)) = at.get(&node) else {
            return Error::UnsupportedAttribute { tag, attr };
        };
        let Some(declared) = self.rd.module_declared(self.ar, t, e, &attr) else {
            return Error::UndeclaredModuleAttribute { attr };
        };
        if let Some(extend) = self.rd.outlined(t).elems[e.index()].extend
            && self.rd.is_extend_elem(t, e)
        {
            return Error::ExtendModuleAttribute {
                referent: self.ar.ref_display(self.rd.dast, extend),
                attr,
            };
        }
        // One whose reference names the component it would give content
        // to: by the attribute's own name, `e0055`, and the module keeps
        // its default (NAMES-1.5); by a longer path, a cycle (NAMES-1.7).
        let d = self.rd.dast;
        let written = d.attr_peek(node, &attr);
        let reads_itself = written.and_then(|a| self.rd.attr_reads_itself(self.ar, t, declared, a));
        match reads_itself {
            Some(true) => Error::ModuleAttributeReadsItself { attr },
            // Marked at the reference it is written with (NAMES-1.7).
            Some(false) => Error::CycleAt {
                label: format!(
                    "the `{attr}` attribute of this module reads the module's own `{attr}`"
                ),
                marks: written
                    .map(|a| {
                        d.attr_children(a)
                            .iter()
                            .copied()
                            .filter(|&n| d.kind(n) == crate::dast::NodeKind::Macro)
                            .collect()
                    })
                    .unwrap_or_default(),
                boxes: Vec::new(),
            },
            None => Error::UnsupportedAttribute { tag, attr },
        }
    }
}

/// The tag the author wrote element `n` with: a `<section>` is read as a
/// `<division type="section">`.
fn written_tag(d: &Dast, n: NodeId) -> String {
    let of_division = (d.attr_peek(n, "type"))
        .filter(|_| d.str(n) == "division")
        .and_then(|a| match *d.attr_children(a) {
            [t] if d.kind(t) == NodeKind::Text => Some(d.str(t)),
            _ => None,
        });
    of_division.unwrap_or_else(|| d.str(n)).to_string()
}

/// The elements, outside every boxed element, with an attribute nothing
/// read while the document was planned and checked, with the error for
/// each such attribute. Presentation attributes
/// (`PRESENTATION_ATTRS` and the type's `presentation`), the normalizer's own
/// marks (a name starting with `_`, as `_madeBySugar` on a `<case>` it made)
/// and anything in an element the normalizer made (a tag starting with `_`)
/// are accepted; a
/// layout attribute written with a reference is refused (ADR 0089).
fn unread_attributes(
    dast: &Dast,
    boxed: &HashSet<NodeId>,
    renamed: &mut Vec<Diagnostic>,
) -> Vec<(NodeId, Error)> {
    let presentation = |ty: Option<ComponentType>, name: &str| {
        let of_type = ty.map_or(&[][..], |k| k.def().presentation);
        let of_anchor = match ty.and_then(|k| k.anchor_props()) {
            Some(_) => crate::components::ANCHOR_PRESENTATION_ATTRS,
            None => &[],
        };
        // `fixed` and `fixLocation` on what only its owner reads (a point's
        // constraint, a curve's controls): accepted, holding nothing, as in
        // the current core, where every type takes them; nothing writes
        // through such an element. A point's constraint takes `hide` so
        // too, as nothing draws it (ADR 0133); a curve's controls do not,
        // whose `hide` hides them (`hiddenControls`).
        let of_owned: &[&str] = match ty.filter(|k| k.only_in_owner()) {
            Some(k) if k.def().flags.owner_reads_hide => &["fixed", "fixLocation"],
            Some(_) => &["fixed", "fixLocation", "hide"],
            None => &[],
        };
        // The compare attributes, on what compares nothing by them.
        let of_compare: &[&str] = match ty.filter(|k| k.def().flags.compares_nothing) {
            Some(_) => crate::components::COMPARE_ATTRS,
            None => &[],
        };
        // A graphical object's label is a `<label>` child: `label` is no
        // attribute of one, as in the current core (#4060).
        if ty.is_some_and(ComponentType::is_graphical) && crate::dast::same_attr("label", name) {
            return false;
        }
        // How a number shows, on what shows none and holds nothing that
        // does (INHERITANCE-1.8).
        let ignored = ty.is_some_and(|ty| crate::components::derived::ignores_setting(ty, name));
        let of_all = crate::components::PRESENTATION_ATTRS;
        (if ignored { &[] } else { of_all })
            .iter()
            .chain(of_compare)
            .chain(of_type)
            .chain(of_anchor)
            .chain(of_owned)
            .any(|p| crate::dast::same_attr(p, name))
    };
    let mut out = Vec::new();
    let mut stack = vec![Dast::ROOT];
    // How long the stack is while a spreadsheet's subtree is walked, at
    // least: shorter, the walk is past it.
    let mut sheet: Option<usize> = None;
    while let Some(n) = stack.pop() {
        sheet = sheet.filter(|&least| stack.len() >= least);
        let in_sheet = sheet.is_some();
        if boxed.contains(&n) {
            continue;
        }
        if dast.kind(n) == NodeKind::Element {
            let tag = dast.str(n);
            // The normalizer's own elements (`_repeatSetup`) and what they
            // hold are the sugar's, not the author's.
            if tag.starts_with('_') {
                continue;
            }
            let ty = ComponentType::from_tag(tag);
            if !in_sheet && ty.is_some_and(crate::components::containers::layout::places_its_cells)
            {
                sheet = Some(stack.len());
            }
            // Where a cell of a spreadsheet lands is read as written: a
            // reference in it would do nothing (ADR 0089, ADR 0134).
            let layout = ty.and_then(|ty| {
                dast.attrs(n).find(|&a| {
                    crate::components::containers::layout::places_in_a_sheet(ty, dast.attr_name(a))
                        && in_sheet
                        && dast
                            .attr_children(a)
                            .iter()
                            .any(|&c| matches!(dast.kind(c), NodeKind::Macro | NodeKind::Element))
                })
            });
            // An attribute outlining reads as written, before references
            // are (a select's `type`, a choice input's `inline`): a
            // reference in it is an error at it (ATTRIBUTES-1.2).
            let early = dast.attrs(n).find(|&a| {
                crate::components::read_as_written(tag, dast.attr_name(a))
                    && dast
                        .attr_children(a)
                        .iter()
                        .any(|&c| matches!(dast.kind(c), NodeKind::Macro | NodeKind::Element))
            });
            if let Some(a) = early {
                out.push((
                    n,
                    Error::AttributeWrittenAsReference {
                        attr: dast.attr_name(a).to_string(),
                    },
                ));
                continue;
            }
            if let Some(a) = layout {
                out.push((
                    n,
                    Error::Banned(format!(
                        "a reference in `{}` on <{tag}>: where a spreadsheet's cells land is presentation, which it reads as written",
                        dast.attr_name(a)
                    )),
                ));
                continue;
            }
            renamed_attributes(dast, n, tag, renamed);
            // A style the object sets on itself with a value its key
            // can't take: an error at it, and the style keeps its own
            // (DIAGNOSTICS-2.8, #3072).
            // A `<styleDefinition>`'s are checked where styles are settled.
            let defines_style = ty.is_some_and(|ty| ty.def().flags.style_definition);
            for a in dast
                .attrs(n)
                .filter(|&a| !defines_style && presentation(ty, dast.attr_name(a)))
            {
                if let Some(error) = crate::style::override_error(dast, a) {
                    renamed.push(Diagnostic::error(Some(n), &error));
                }
            }
            // A setting the renderer reads as written, with no value to
            // hold a reference in it: an error at it, and it is as if not
            // written (ATTRIBUTES-1.2, DIAGNOSTICS-2.8).
            for a in dast.attrs(n).filter(|&a| {
                // Whether it holds a reference first: few do, and the rest
                // compares the name with many.
                (dast.attr_children(a).iter()).any(|&c| dast.kind(c) == NodeKind::Macro)
                    && ty.is_some_and(|ty| {
                        crate::components::derived::drawn_as_written(ty, dast.attr_name(a))
                    })
            }) {
                let error = Error::AttributeWrittenAsReference {
                    attr: dast.attr_name(a).to_string(),
                };
                renamed.push(Diagnostic {
                    attribute: Some(dast.attr_name(a).to_string()),
                    ..Diagnostic::error(Some(n), &error)
                });
            }
            // How an answer's or an award's math is read: as if not written
            // where a reference gives it (TYPES-2.5, #2990).
            let reads_by_reference = |a: crate::dast::AttrId| {
                matches!(tag, "answer" | "award")
                    && (crate::compile::ir::record::READING_SETTINGS.iter())
                        .any(|r| crate::dast::same_attr(r, dast.attr_name(a)))
                    && (dast.attr_children(a).iter()).any(|&c| dast.kind(c) == NodeKind::Macro)
            };
            for a in dast.attrs(n).filter(|&a| reads_by_reference(a)) {
                let attr = dast.attr_name(a).to_string();
                renamed.push(Diagnostic {
                    attribute: Some(attr.clone()),
                    ..Diagnostic::error(Some(n), &Error::AttributeWrittenAsReference { attr })
                });
            }
            // `isResponse` designates only a component written in an
            // award, where an answer read it: anywhere else it is
            // ignored, with a warning at it (decided on #3792, #2982).
            for a in dast.attrs(n).filter(|&a| {
                !dast.attr_read(a) && crate::dast::same_attr("isResponse", dast.attr_name(a))
            }) {
                // On a copy of a module that declares the name, the warning
                // at the declaration says it (`doenet-w0075`).
                if tag == "module" && crate::compile::stages::lint::declares_is_response(dast) {
                    continue;
                }
                renamed.push(Diagnostic {
                    attribute: Some(dast.attr_name(a).to_string()),
                    args: crate::diagnostics::texts(vec![("componentType", tag.to_string())]),
                    ..Diagnostic::warning(
                        "cells-is-response-outside-award",
                        Some(n),
                        format!(
                            "`isResponse` on `<{tag}>` is ignored: it designates a response only on a component written in an award."
                        ),
                    )
                });
            }
            for a in dast.attrs(n).filter(|&a| {
                let name = dast.attr_name(a);
                // One 0.8 doesn't have is no attribute, whatever looked for it
                // in what holds an element.
                let unread = !dast.attr_read(a)
                    && !crate::dast::same_attr("isResponse", name)
                    && !name.starts_with('_')
                    && !reads_by_reference(a)
                    && !presentation(ty, name)
                    && !old_beside_new(dast, n, name)
                    // The digits its credit shows: read where a reference
                    // reads the credit (`credit_digits`).
                    && !(crate::dast::same_attr("displayDigitsForCreditAchieved", name)
                        && ty.is_some_and(|ty| {
                            ty.prop_index("displayDigitsForCreditAchieved").is_some()
                        }));
                unread || removed_in_0_8(tag, name)
            }) {
                out.push((
                    n,
                    Error::UnsupportedAttribute {
                        tag: written_tag(dast, n),
                        attr: dast.attr_name(a).to_string(),
                    },
                ));
            }
            // Content that is another document's source (a code editor's,
            // ADR 0118) is not this document's to check.
            if ty.is_some_and(|ty| ty.def().flags.source_content) {
                continue;
            }
        }
        // Source shown as text is never made: nothing reads its
        // attributes (ADR 0119).
        if dast.kind(n) == NodeKind::Element
            && ComponentType::from_tag(dast.str(n)).is_some_and(|t| t.def().flags.shows_source)
        {
            continue;
        }
        // A tag written between a reference's index brackets is made too
        // (`$l[<number>2</number>]`), so its attributes are checked as any
        // other's (NAMES-1.3).
        if dast.kind(n) == NodeKind::Macro {
            let indexed: Vec<NodeId> = (dast.macro_parts(n))
                .flat_map(|part| {
                    dast.part_indices(part)
                        .flatten()
                        .copied()
                        .collect::<Vec<_>>()
                })
                .collect();
            stack.extend(indexed.into_iter().rev());
            continue;
        }
        if dast.kind(n) == NodeKind::Element {
            for a in dast.attrs(n) {
                stack.extend(
                    (dast.attr_children(a).iter())
                        .filter(|&&c| dast.kind(c) == NodeKind::Macro)
                        .rev(),
                );
            }
        }
        stack.extend(dast.children(n).iter().rev().copied());
    }
    out
}

/// Whether `name` is the old spelling of a renamed attribute that element
/// `n` also writes by its new one: ignored, with its own warning
/// ([`renamed_attributes`]), not unsupported.
fn old_beside_new(dast: &Dast, n: NodeId, name: &str) -> bool {
    crate::dast::renamed(name).is_some_and(|&(new, old)| {
        name.eq_ignore_ascii_case(old)
            && dast
                .attrs(n)
                .any(|a| dast.attr_name(a).eq_ignore_ascii_case(new))
    })
}

/// The deprecation warnings of element `n` (`tag`) for each renamed
/// attribute it writes by its old name ([`RENAMED_ATTRS`], LISTS-1.1),
/// pushed to `out`: `doenet-w0108` where it is read as the new one, or
/// `doenet-w0109` where the element also writes the new one, which wins.
/// One no type reads is unsupported instead ([`unread_attributes`]).
///
/// [`RENAMED_ATTRS`]: crate::dast::RENAMED_ATTRS
fn renamed_attributes(dast: &Dast, n: NodeId, tag: &str, out: &mut Vec<Diagnostic>) {
    for a in dast.attrs(n) {
        let name = dast.attr_name(a);
        let Some(&(new, old)) = crate::dast::renamed(name) else {
            continue;
        };
        if !name.eq_ignore_ascii_case(old) {
            continue;
        }
        // A section's `asList` is its own attribute, laying its sections
        // out as a list, no old name of another (#4092).
        // A module's is its own too, as the current core's: no warning,
        // beside one declared there (`module.md`, #5076).
        if ComponentType::from_tag(tag).is_some_and(|ty| {
            ty.def().list_item == Some(crate::components::ListItemRole::Section)
                || ty.plays(crate::components::Role::Module)
        }) {
            continue;
        }
        let (code, message) = if old_beside_new(dast, n, name) {
            (
                "doenet-w0109",
                format!(
                    "Attribute `{old}` on `<{tag}>` is deprecated and ignored because `{new}` is also specified."
                ),
            )
        } else if dast.attr_read(a)
            || ComponentType::from_tag(tag).is_some_and(|ty| {
                ty.def()
                    .presentation
                    .iter()
                    .any(|p| crate::dast::same_attr(p, name))
            })
        {
            (
                "doenet-w0108",
                format!("Attribute `{old}` on `<{tag}>` is deprecated; use `{new}` instead."),
            )
        } else {
            continue;
        };
        let mut d = Diagnostic::warning(code, Some(n), message);
        // At the old attribute (DIAGNOSTICS-2.4).
        d.attribute = Some(name.to_string());
        d.args = crate::diagnostics::texts(vec![
            ("from", old.to_string()),
            ("to", new.to_string()),
            ("component", tag.to_string()),
        ]);
        out.push(d);
    }
}

/// The attribute names the language gives each tag: the schema's lists,
/// aliases included (`@doenet/static-assets`' `attribute-names.json`, as
/// the parser reads them for NAMES-1.1).
const ATTRIBUTE_NAMES: &str =
    include_str!("../../../../../../../static-assets/src/generated/attribute-names.json");

/// The attributes the language gives tag `tag`; None for a tag it doesn't
/// list.
pub(crate) fn language_attributes(tag: &str) -> Option<&'static [String]> {
    use std::sync::OnceLock;
    static TABLE: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(ATTRIBUTE_NAMES).unwrap_or_default();
        let names: Vec<String> = v["names"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|n| n.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        let mut out = HashMap::default();
        if let Some(tags) = v["tags"].as_object() {
            for (t, ids) in tags {
                let list = ids
                    .as_array()
                    .map(|a| {
                        a.iter()
                            .filter_map(|i| names.get(i.as_u64()? as usize).cloned())
                            .collect()
                    })
                    .unwrap_or_default();
                out.insert(t.clone(), list);
            }
        }
        out
    });
    table.get(tag).map(Vec::as_slice)
}

/// Whether `attr` is an attribute of `<tag>` in the JavaScript core that
/// 0.8 doesn't have (`removed-in-0.8.md`, #5898).
fn removed_in_0_8(tag: &str, attr: &str) -> bool {
    let of_tag: &[&str] = match tag {
        "periodicSet" => &[
            "simplify",
            "expand",
            "format",
            "unordered",
            "createIntervals",
            "createVectors",
            "assumptions",
        ],
        "wrapNumberPeriodic" => &["format", "assumptions", "functionSymbols"],
        "case" | "else" => &["styleNumber"],
        "piecewiseFunction" => &["throughSlopes"],
        "codeEditor" => &["renderedName", "staticName", "viewerRatio"],
        _ if ComponentType::from_tag(tag)
            .is_some_and(crate::components::operators::over_math::computes_with_maths) =>
        {
            &["assumptions", "functionSymbols"]
        }
        _ => &[],
    };
    of_tag.iter().any(|a| crate::dast::same_attr(a, attr))
}

/// The error of attribute `attr`, which nothing read, on a `<tag>`: one
/// the language doesn't give the tag is an attribute it doesn't have
/// (`e0004`, #3080), suggesting the one it has in another case; one it
/// gives that this core doesn't read stays unsupported.
fn invalid_attribute(tag: String, attr: String) -> Error {
    let Some(names) = language_attributes(&tag) else {
        return Error::UnsupportedAttribute { tag, attr };
    };
    // What a container passes down, which every tag has in the spec
    // though the schema doesn't list it yet (INHERITANCE-1.5, #3214).
    const PASSED_DOWN: [&str; 7] = [
        "displayDigits",
        "displayDecimals",
        "displaySmallAsZero",
        "padZeros",
        "avoidScientificNotation",
        "displayBlanks",
        "draggable",
    ];
    // What describes a tag that takes it as a child keeps its own message,
    // which says to write the child.
    let a_child = ["shortDescription", "title"].iter().any(|c| {
        crate::dast::same_attr(c, &attr)
            && crate::components::ComponentType::from_tag(&tag).is_some_and(|t| t.takes_child(c))
    });
    // One the JavaScript core's schema still lists, removed from the
    // language (PLACEMENT-1.2, #5406; `removed-in-0.8.md`, #5898).
    let removed =
        tag == "group" && attr.eq_ignore_ascii_case("rendered") || removed_in_0_8(&tag, &attr);
    if !removed && (names.contains(&attr) || PASSED_DOWN.contains(&attr.as_str()) || a_child) {
        return Error::UnsupportedAttribute { tag, attr };
    }
    let suggestion = names
        .iter()
        .find(|n| !removed && n.eq_ignore_ascii_case(&attr))
        .cloned();
    Error::InvalidAttribute {
        tag,
        attr,
        suggestion,
    }
}
