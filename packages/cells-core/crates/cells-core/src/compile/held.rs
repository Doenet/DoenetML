//! What a wrapper, an iteration or a branch holds, as the DoenetML counts it
//! (LISTS-2.4): blank text is nothing, and a `<setup>`, what holds nothing
//! and what is in error beside another are no components (`uncounted`, which
//! each stage reads from its own record). Every stage that asks what one of
//! these holds, or whether it holds one thing, asks here.

use crate::compile::*;

/// What is left of `children` without what `aside` says is no component and
/// blank text.
pub(in crate::compile) fn components<'c>(
    dast: &Dast,
    children: &'c [Child],
    aside: impl Fn(&Child) -> bool,
) -> impl Iterator<Item = &'c Child> {
    children.iter().filter(move |c| match c {
        Child::Text(s) => !dast.strings.get(*s).trim().is_empty(),
        c => !aside(c),
    })
}

/// The same, without any text: for what holds its components among prose,
/// where the text is not read.
pub(in crate::compile) fn beside_text(
    children: &[Child],
    aside: impl Fn(&Child) -> bool,
) -> impl Iterator<Item = &Child> {
    (children.iter()).filter(move |c| !matches!(c, Child::Text(_)) && !aside(c))
}

/// The one thing `held` has, where it has one.
pub(in crate::compile) fn lone<'c>(mut held: impl Iterator<Item = &'c Child>) -> Option<&'c Child> {
    let one = held.next()?;
    held.next().is_none().then_some(one)
}

/// The one thing `held` has, where that is an element.
pub(in crate::compile) fn lone_elem<'c>(held: impl Iterator<Item = &'c Child>) -> Option<ElemId> {
    match lone(held) {
        Some(&Child::Elem(x)) => Some(x),
        _ => None,
    }
}
