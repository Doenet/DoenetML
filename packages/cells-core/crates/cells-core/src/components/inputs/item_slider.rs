//! `<slider>` holding `<number>`s (slider.items), as the outline types it:
//! the numbers written in it are its values.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::{Reduction, VecOp};

component! {
    /// `<slider><number>1</number><number>5</number></slider>`: its
    /// values are the numbers written in it, `items`, in increasing
    /// order whatever the order written, and `numItems` how many.
    /// `preliminaryValue` is its own essential cell, its `initialValue`
    /// (or what `bindValueTo` names); `index`, from 0, is the item
    /// nearest it (halfway between two, the larger; a non-number the
    /// first), and `value` that item. A request on `value` writes
    /// `preliminaryValue`, so the handle moves to the nearest item.
    tags: ["slider"],
    flags: [internal, copyable, worked],
    reads_as: Number,
    text: Number(value),
    needs: Label,
    default_prop: value,
    sequence: [items],
    props {
        // Shown or not, a display setting (ADR 0071).
        hide: display,
        preliminaryValue: by_planner { interactive },
        index: by_planner,
        value: by_planner { interactive, rendered },
        numItems: by_planner,
        // How the value beside it shows (ADR 0058), as a number's.
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        displayBlanks: display,
        // Attributes read back as the current core shows them (ADR 0124).
        showControls: echo("false"),
        showTicks: echo("true"),
        rotateTickLabels: echo("false"),
        showValue: echo("true"),
        // Its label as text (INHERITANCE-1.9; `plan_label`).
        label: display { text },
        labelIsName: echo("false"),
        width: echo("300px"),
        height: echo("100px"),
    }
    presentation { showTicks, showControls, showValue, rotateTickLabels, width, height }
    drag { renames { value: preliminaryValue } }
    attributes {
        // `number`, the current core's default: `text` makes a
        // `TextSlider` (`with_items`).
        r#type: Choice(&["number"]),
        initialValue: Value,
        bindValueTo: Ref,
        // Read only to warn that they do nothing (slider.items).
        from: Text,
        to: Text,
        step: Text,
    }
    planner: Plan(plan),
}

impl ComponentType {
    /// Whether what a group gives it is its own, though it shows no
    /// children: a piecewise function's functions, a slider's values.
    pub(crate) fn takes_from_groups(self) -> bool {
        self.plays(crate::components::Role::PiecewiseFunction)
            || matches!(self, ComponentType::ItemSlider | ComponentType::TextSlider)
    }

    /// The type of a `<slider>` element of literal `type` `written`,
    /// `holds` whether it holds anything but its label: one of texts takes
    /// the texts in it as its values, and one holding numbers (a
    /// `<number>`, a `<math>`, a reference) the numbers (slider.items).
    pub(crate) fn with_items(self, written: Option<&str>, holds: bool) -> ComponentType {
        if self != ComponentType::Slider {
            return self;
        }
        if written.is_some_and(|t| t.trim().eq_ignore_ascii_case("text")) {
            ComponentType::TextSlider
        } else if holds {
            ComponentType::ItemSlider
        } else {
            self
        }
    }

    /// The type of an element of this type that extends one of type
    /// `referent`: a `<slider>` extending a slider of values written in
    /// it is one too, and a choice input writing no children of its own
    /// one of the values its referent's choices settled (#3731).
    pub(crate) fn extending(self, referent: ComponentType, writes_children: bool) -> ComponentType {
        let slider = self == ComponentType::Slider
            && matches!(
                referent,
                ComponentType::ItemSlider | ComponentType::TextSlider
            );
        let choices = !writes_children
            && super::super::is_choice_input(self)
            && super::super::is_choice_input(referent);
        if slider || choices { referent } else { self }
    }

    /// Whether each child of type `child` in an element of this type is an
    /// entry of its named sequences: a slider's `items`, one per number or
    /// text in it; None for a type with no such sequences.
    pub(crate) fn item_child(self) -> Option<fn(ComponentType) -> bool> {
        match self {
            ComponentType::ItemSlider => {
                Some(|child| matches!(child, ComponentType::Number | ComponentType::Math))
            }
            ComponentType::TextSlider => Some(|child| child == ComponentType::Text),
            _ => None,
        }
    }

    /// Whether the named sequence of an element of this type is the values
    /// it takes, as many as are written: a slider's `items`.
    pub(crate) fn item_values(self) -> bool {
        self == ComponentType::Slider || self.item_child().is_some()
    }

    /// How many entries property `prop` of an element of this type has by
    /// what its attributes are `written` as: `Some(None)` where they give
    /// it none to list, the `items` of a slider whose range isn't written
    /// as numbers, whose values come and go; `None` for a property no
    /// attribute decides.
    pub(crate) fn entries_as_written(
        self,
        prop: &str,
        written: impl Fn(&str) -> Option<String>,
    ) -> Option<Option<usize>> {
        (self == ComponentType::Slider && self.canonical_prop(prop) == "items")
            .then(|| super::slider::range_items(written).map(|items| items.len()))
    }

    /// What a slider of this type takes, as its renderer reads its
    /// `type`: `text` for a slider of texts, else `number`.
    pub(crate) fn slider_kind(self) -> &'static str {
        if self == ComponentType::TextSlider {
            "text"
        } else {
            "number"
        }
    }
}

/// `from`, `to` and `step`, as written on a slider of values written in
/// it, each a warning at the attribute (DIAGNOSTICS-2.8).
fn warn_ignored(ctx: &mut PlanCtx<'_, '_>, written: [(&str, bool); 3]) {
    for (name, is) in written {
        if is {
            ctx.warn_at_attribute(
                name,
                "doenet-w0217",
                &format!(
                    "The `{name}` attribute is ignored: a `<slider>` with values written in it takes those values, so `from`, `to` and `step` do nothing"
                ),
                &[("attribute", name.into())],
            );
        }
    }
}

/// What is written in a slider besides its label. Text there is no value of
/// one: a warning (DIAGNOSTICS-2.1). A list written there is refused.
fn values(ctx: &mut PlanCtx<'_, '_>) -> Result<Vec<Written>> {
    let mut out = Vec::new();
    // Each child with, after one that is a group, what the group holds.
    let group = |ty: ComponentType| ty.plays(crate::components::Role::Group);
    let mut reached = ctx.children_through(group).into_iter().peekable();
    let written = ctx.content_written()?.into_iter().flat_map(|value| {
        let mut held = Vec::new();
        if matches!(value, Written::Elem(_)) {
            held.extend(reached.next());
            while let Some(c) = reached.next_if(|c| c.depth > 0) {
                held.push(c);
            }
            held.retain(|c| !group(c.ty));
        }
        match value {
            Written::Elem(_) => held.into_iter().map(Written::Elem).collect(),
            value => vec![value],
        }
    });
    for value in written.collect::<Vec<_>>() {
        match value {
            Written::Text => {}
            // One that is an error box says so itself.
            Written::Elem(c)
                if matches!(c.ty, ComponentType::Label | ComponentType::ShortDescription)
                    || c.ty.plays(crate::components::Role::Refused) => {}
            // A reference to a list: what it holds.
            Written::Ref(p) if let Some(entries) = ctx.reference_entries(p) => {
                for entry in entries {
                    match entry {
                        ListEntry::Ref(q) => out.push(Written::Ref(q)),
                        _ => return Err(several()),
                    }
                }
            }
            value => out.push(value),
        }
    }
    if (ctx.content_written()?.iter()).any(|w| matches!(w, Written::Text)) {
        warn_text(ctx);
    }
    Ok(out)
}

/// The refusal of what is not one value a slider takes.
fn several() -> Error {
    Error::Unsupported(
        "a list, a repeat or a component of another type among the values written in a <slider>"
            .into(),
    )
}

/// Text written in an input that doesn't take it (a slider, a matrix
/// input), a warning at the input, as the current core gives
/// (DIAGNOSTICS-2.1).
pub(super) fn warn_text(ctx: &mut PlanCtx<'_, '_>) {
    let tag = ctx.component_type().tag();
    ctx.warn_with(
        "doenet-w0107",
        &format!("Invalid children for `<{tag}>`: Found invalid children: string"),
        &[
            ("componentType", tag.into()),
            ("children", "string".into()),
            ("rowOfTabular", "false".into()),
        ],
    );
}

/// The number a slider is bound to by `p`: a text's is the one it writes,
/// and a move writes the number as its text (INTERACTION-1.1, #4262).
pub(super) fn bound(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, p: RefId) -> Source {
    if ctx.ref_kind(p) == Some(ValueKind::Text) {
        let text = wiring.hidden(Source::reference(p));
        let number = crate::program::SymKind::TextAsNumber {
            nan: false,
            latex: false,
        };
        Source::computed(OpSpec::Sym(number), vec![text])
    } else {
        ctx.entry_number(wiring, p)
    }
}

/// Its items, sorted, and the one nearest `preliminaryValue`. `from`,
/// `to` and `step` are each a warning at the attribute (DIAGNOSTICS-2.8).
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    warn_ignored(
        ctx,
        [
            ("from", attrs.from.is_some()),
            ("to", attrs.to.is_some()),
            ("step", attrs.step.is_some()),
        ],
    );
    let held = values(ctx)?;
    // A `<number>`, a `<math>` or a reference to one of either, read and
    // never written (#4271).
    for value in &held {
        if let Written::Ref(p) = *value
            && !matches!(
                ctx.entry_kind(&ListEntry::Ref(p)),
                Some(ValueKind::Number | ValueKind::Math)
            )
        {
            return Err(several());
        }
    }
    let n = held.len();
    if n == 0 || n >= crate::limits::MAX_VEC_IN {
        return Err(Error::Unsupported(format!(
            "<slider> of {n} numbers: at least 1 and fewer than {}",
            crate::limits::MAX_VEC_IN
        )));
    }
    let mut wiring = ElemWiring::with_list(ctx.component_type(), n);
    let mut numbers: Vec<Source> = Vec::with_capacity(n);
    for value in held {
        numbers.push(match value {
            Written::Elem(c) if c.ty == ComponentType::Number => c
                .inner
                .port(crate::components::values::number::Props::PORTS.value),
            Written::Elem(c) if c.ty == ComponentType::Math => c
                .inner
                .port(crate::components::values::math::Props::PORTS.value),
            Written::Ref(p) => ctx.entry_number(&mut wiring, p),
            _ => return Err(several()),
        });
    }
    let written: Vec<Port> = numbers.into_iter().map(|s| wiring.hidden(s)).collect();
    let sorted = if n > 1 {
        wiring.hidden_vector(
            VecOp::Sort {
                n: byte(n),
                decreasing: false,
            },
            written,
        )
    } else {
        written
    };
    // Where it starts: its own cell, given its `initialValue`, or the
    // value it is bound to.
    let preliminary: Wire = match attrs.bindValueTo {
        Some(p) => bound(ctx, &mut wiring, p).into(),
        None => {
            // One that reads the slider itself is a cycle (#5175).
            let initial = attrs.initialValue.filter(|s| !ctx.reads_itself(s, true));
            super::slider::starts_at(&mut wiring, attr::initialValue, initial)
        }
    };
    let at = Props::PORTS;
    let pre = at.preliminaryValue;
    // The index of the item nearest it: how many midpoints between
    // neighbors it is at or past.
    let index: Wire = if n == 1 {
        Wire::constant(0.0)
    } else {
        let past: Vec<Port> = sorted
            .windows(2)
            .map(|w| {
                let sum = wiring.hidden(Source::computed(OpSpec::Add, vec![w[0], w[1]]));
                let mid = wiring.hidden(Source::computed_k(OpSpec::Mul, sum, 0.5));
                wiring.hidden(Source::computed(OpSpec::Le, vec![mid, pre]))
            })
            .collect();
        Source::vector(
            VecOp::Reduce {
                op: Reduction::Sum,
                n: byte(n - 1),
            },
            past,
        )
        .into()
    };
    let place = wiring.hidden(Source::computed_k(OpSpec::Add, at.index, 1.0));
    let mut args = vec![place];
    args.extend(sorted.iter().copied());
    let value = Wire::computed(OpSpec::Vec(VecOp::Choose { n: byte(n) }), args);
    wiring.set_sequence("items", sorted.iter().map(|&p| Wire::own(p)).collect());
    wiring.set_planned(Planned {
        preliminaryValue: preliminary,
        index,
        value,
        numItems: Wire::constant(n as f64),
    });
    Ok(wiring)
}

/// `<slider type="text">`, as the outline types it.
pub(crate) mod text {
    use super::*;
    use crate::program::SymKind;

    component! {
        /// `<slider type="text"><text>a</text><text>b</text></slider>`:
        /// its values are the texts written in it, `items`, in the order
        /// written, and `numItems` how many. `preliminaryValue` is its own
        /// essential text, its `initialValue`; `index`, from 0, is the
        /// item that is that text (the last such), else the first, and
        /// `value` that item. A request on `value` writes
        /// `preliminaryValue`. An `initialValue` that is none of its
        /// texts is an error at the attribute, and it starts at its first.
        tags: ["slider"],
        flags: [internal, copyable, worked],
        reads_as: Text,
        needs: Label,
        default_prop: value,
        sequence: [items],
        props {
            // Shown or not, a display setting (ADR 0071).
            hide: display,
            preliminaryValue: by_planner { text, interactive },
            index: by_planner,
            value: by_planner { text, interactive, rendered },
            numItems: by_planner,
            // Attributes read back as the current core shows them (ADR 0124).
            showControls: echo("false"),
            showTicks: echo("true"),
            rotateTickLabels: echo("false"),
            showValue: echo("true"),
            // Its label as text (INHERITANCE-1.9; `plan_label`).
            label: display { text },
            labelIsName: echo("false"),
            width: echo("300px"),
            height: echo("100px"),
        }
        presentation { showTicks, showControls, showValue, rotateTickLabels, width, height }
        drag { renames { value: preliminaryValue } }
        attributes {
            r#type: Text,
            initialValue: Text,
            // Read only to warn that they do nothing (slider.items).
            from: Text,
            to: Text,
            step: Text,
        }
        planner: Plan(plan),
    }

    /// Its items, the texts in it, and the one `preliminaryValue` is.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let attrs = Attrs::of(ctx.record());
        warn_ignored(
            ctx,
            [
                ("from", attrs.from.is_some()),
                ("to", attrs.to.is_some()),
                ("step", attrs.step.is_some()),
            ],
        );
        let mut texts: Vec<(Source, Option<String>)> = Vec::new();
        for value in values(ctx)? {
            texts.push(match value {
                Written::Elem(c) if c.ty == ComponentType::Text => {
                    let written = c.record.as_ref().and_then(|r| match r.child_value().value {
                        ChildValue::Text { text, .. } => Some(text),
                        _ => None,
                    });
                    (
                        c.inner
                            .port(crate::components::values::text::Props::PORTS.value),
                        written,
                    )
                }
                Written::Ref(p) if ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Text) => {
                    (Source::reference(p), None)
                }
                _ => return Err(several()),
            });
        }
        let n = texts.len();
        if n == 0 || n >= crate::limits::MAX_VEC_IN {
            return Err(Error::Unsupported(format!(
                "<slider type=\"text\"> of {n} texts: at least 1 and fewer than {}",
                crate::limits::MAX_VEC_IN
            )));
        }
        // Its first value is an error unless it is one of the texts
        // written in it, when they are all written as text.
        let initial = attrs.initialValue.filter(|v| {
            let known: Option<Vec<&str>> = texts.iter().map(|(_, w)| w.as_deref()).collect();
            let found = known.is_none_or(|k| k.iter().any(|w| w == v));
            if !found {
                ctx.error_not_boxing(
                    &Error::BadValue {
                        attr: "initialValue".into(),
                        text: v.clone(),
                    }
                    .at_attr("initialValue"),
                );
            }
            found
        });
        let mut wiring = ElemWiring::with_list(ctx.component_type(), n);
        let items: Vec<Port> = texts.into_iter().map(|(s, _)| wiring.hidden(s)).collect();
        // Its own text, the empty text (none of its items) unless given.
        let id = ctx.intern(initial.as_deref().unwrap_or(""));
        let preliminary = Wire::given_text(GivenId::Attr(attr::initialValue, 0), id);
        let at = Props::PORTS;
        let pre = at.preliminaryValue;
        // The place, from 0, of the last item that is its text, 0 for none.
        let index: Wire = if n == 1 {
            Wire::constant(0.0)
        } else {
            let places: Vec<Port> = items
                .iter()
                .enumerate()
                .map(|(k, &item)| {
                    let same = wiring.hidden(Source::computed(
                        OpSpec::Sym(SymKind::TextEquals {
                            case_insensitive: false,
                            matching: crate::program::TextMatch::Whole,
                            blanks: true,
                        }),
                        vec![pre, item],
                    ));
                    wiring.hidden(Source::computed_k(OpSpec::Mul, same, k as f64))
                })
                .collect();
            Source::vector(
                VecOp::Reduce {
                    op: Reduction::Max,
                    n: byte(n),
                },
                places,
            )
            .into()
        };
        let place = wiring.hidden(Source::computed_k(OpSpec::Add, at.index, 1.0));
        let mut args = vec![place];
        args.extend(items.iter().copied());
        let value = Wire::computed(OpSpec::Vec(VecOp::Choose { n: byte(n) }), args);
        wiring.set_sequence("items", items.iter().map(|&p| Wire::own(p)).collect());
        wiring.set_planned(Planned {
            preliminaryValue: preliminary,
            index,
            value,
            numItems: Wire::constant(n as f64),
        });
        Ok(wiring)
    }
}
