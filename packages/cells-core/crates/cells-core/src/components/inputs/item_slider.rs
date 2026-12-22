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
        labelIsName: echo("false"),
        width: echo("300px"),
        height: echo("100px"),
    }
    presentation { showTicks, showControls, showValue, width, height }
    drag { renames { value: preliminaryValue } }
    attributes {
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
    /// The type of a `<slider>` element whose children `holds` says it
    /// holds by tag: one holding `<number>`s takes them as its values.
    pub(crate) fn with_items(self, holds: impl Fn(&str) -> bool) -> ComponentType {
        if self == ComponentType::Slider && holds("number") {
            ComponentType::ItemSlider
        } else {
            self
        }
    }

    /// The type of an element of this type that extends one of type
    /// `referent`: a `<slider>` extending a slider holding numbers is one
    /// too.
    pub(crate) fn extending(self, referent: ComponentType) -> ComponentType {
        if self == ComponentType::Slider && referent == ComponentType::ItemSlider {
            referent
        } else {
            self
        }
    }

    /// The tag of the children whose count is the entries of this type's
    /// named sequences: a slider's `items`, one per `<number>` in it.
    pub(crate) fn items_by_children(self) -> Option<&'static str> {
        (self == ComponentType::ItemSlider).then_some("number")
    }
}

/// Its items, sorted, and the one nearest `preliminaryValue`. `from`,
/// `to` and `step` are each a warning at the attribute (DIAGNOSTICS-2.8).
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    for (name, written) in [
        ("from", &attrs.from),
        ("to", &attrs.to),
        ("step", &attrs.step),
    ] {
        if written.is_some() {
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
    let numbers: Vec<Source> = ctx
        .children_through(|_| false)
        .into_iter()
        .filter(|c| c.ty == ComponentType::Number)
        .map(|c| {
            c.inner
                .port(crate::components::values::number::Props::PORTS.value)
        })
        .collect();
    let n = numbers.len();
    if n == 0 || n >= crate::limits::MAX_VEC_IN {
        return Err(Error::Unsupported(format!(
            "<slider> of {n} numbers: at least 1 and fewer than {}",
            crate::limits::MAX_VEC_IN
        )));
    }
    let mut wiring = ElemWiring::with_list(ctx.component_type(), n);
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
        Some(p) => Source::reference(p).into(),
        None => match attrs.initialValue {
            Some(s) => s.into(),
            None => Wire::given_by(attr::initialValue, NO_VALUE),
        },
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
