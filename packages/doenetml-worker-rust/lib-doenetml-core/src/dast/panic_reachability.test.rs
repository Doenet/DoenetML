//! Whether an author's markup can reach a `panic!` on the document-build path.
//!
//! A panic in wasm is a trap, so it takes the whole document down rather than
//! producing a diagnostic, and the instance is poisoned afterwards -- there is
//! no rendering the rest of the document and no reporting the error next to the
//! markup that caused it. A condition an author can cause therefore has to be a
//! `Result` that becomes a diagnostic; only a broken internal invariant may
//! panic (#1921).
//!
//! `ParentIterator` panicked on `<function name="f" variables="x">x^2</function>
//! <p>$$f(<math>3</math>)</p>` until #1912, for years, because nothing had ever
//! run that shape end to end -- the only test asserted the DAST. This file is
//! the standing answer to "are there more of those?": it runs documents through
//! `FlatRoot::from_dast`, `Expander::expand` and `calculate_root_names` -- the
//! three the viewer runs before any component exists -- and asserts what each
//! one does with them.
//!
//! The audit found one. `ref_expand.rs`'s "Expected an element" was reachable
//! from ordinary markup: an index into a `<group>` resolved to the group's
//! child, which could still be an unexpanded reference (#1942). An index after
//! a group whose whole content is one reference still passes to that reference
//! (NAMES-1.3), so the expander takes the tag of what such a reference names in
//! turn (`referent_tag`), and the site is an internal invariant again. The
//! shapes that reached it are in the corpus below. #1921's instruction, to
//! convert the reachable ones, then has nothing left to convert.

use std::panic;

use super::*;
use crate::dast::flat_dast::FlatRoot;
use crate::test_utils::*;

/// Run `source` through `FlatRoot::from_dast`, `Expander::expand` and
/// `calculate_root_names`, returning the panic message if it panics.
///
/// `calculate_root_names` is here because it is the only caller of
/// `breadth_first_traversal`, which holds the "Cycles detected in references"
/// panic. Without it the corpus would say nothing at all about that site, while
/// reading as though it did. The viewer calls it for every document
/// (`ResolverAdapter.ts`), so running it is what the corpus already claimed to
/// be doing.
///
/// The panic hook is deliberately left alone. Silencing it would print less on
/// a failing run, but `panic::set_hook` is process-global while `cargo test`
/// runs tests on several threads, so swapping it here would reach into every
/// test running alongside. libtest captures each test's output and discards it
/// on a pass, so a caught panic costs nothing on a green run either way.
fn panic_message_for(source: &str) -> Option<String> {
    let dast_root = dast_root_no_position(source);

    let result = panic::catch_unwind(panic::AssertUnwindSafe(|| {
        let mut flat_root = FlatRoot::from_dast(&dast_root);
        let resolver = Expander::expand(&mut flat_root);
        resolver.calculate_root_names();
    }));

    result.err().map(|payload| {
        payload
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "<non-string panic payload>".to_string())
    })
}

/// The harness has to be able to see a panic, or "nothing panicked" below means
/// only that nothing was looked at. Without this, a `catch_unwind` that stopped
/// working -- or a build with `panic = "abort"`, where it cannot work -- would
/// turn the corpus into a test that passes by doing nothing.
///
/// The panic it provokes goes to the hook, which prints -- but libtest captures
/// a test's output and discards it when the test passes, so a green run is
/// silent and only a failing one shows it. Measured: this test prints the
/// message once under `--nocapture` and not at all without it.
#[test]
fn the_probe_detects_a_panic() {
    let result = panic::catch_unwind(|| panic!("deliberate probe panic"));

    let message = result
        .err()
        .and_then(|payload| payload.downcast_ref::<&str>().map(|s| s.to_string()));

    assert_eq!(message.as_deref(), Some("deliberate probe panic"));
}

/// Documents aimed at each explicit `panic!` remaining under `dast/`:
///
/// - `ref_resolve/node_traversal.rs` "Cycles detected in references"
/// - `ref_expand.rs` (x2) "Expected an element"
/// - `flat_dast/untagged_flat_dast_merge.rs` (x3) `set_*` on the wrong node kind
///
/// The shapes that reached the first of the two `ref_expand.rs` sites until
/// the expander followed an unexpanded reference to its referent (#1942) are
/// included.
///
/// Every one is a shape the parser accepts, which is what makes running
/// documents the right way to probe them rather than reasoning per site.
#[test]
fn no_document_reaches_a_panic() {
    let sources = vec![
        // Reference cycles, for `node_traversal`'s cycle guard.
        r#"<math name="a" extend="$b" /><math name="b" extend="$a" />"#,
        r#"<math name="a" extend="$a" />"#,
        r#"<math name="a" extend="$b" /><math name="b" extend="$c" /><math name="c" extend="$a" />"#,
        r#"<group name="g">$g</group>"#,
        r#"<group name="g"><p>$g</p></group>"#,
        r#"<p name="p">$p</p>"#,
        r#"<section name="s">$s</section>"#,
        r#"<repeat name="r" for="1 2" valueName="v">$r</repeat>"#,
        r#"<module name="m"><p>$m</p></module>"#,
        r#"<a name="x">$y</a><a name="y">$x</a>"#,
        r#"<point name="p" /><point name="q" extend="$p.x" /><point name="p2" extend="$q" />"#,
        // A referent that is not an element, for `ref_expand`'s two sites.
        r#"$p"#,
        r#"<p name="p">x</p>$p.nonexistent"#,
        r#"<p name="p" bogus="1">x</p>$p"#,
        r#"<point name="p" />$p.x.y.z"#,
        r#"<point name="p" />$p[1][2][3]"#,
        r#"<point name="p" />$p[<point/>]"#,
        r#"<point name="p" />$p{link="false"}"#,
        // Function references, which build an `<ol>` of `<li>` per input.
        r#"<function name="f" variables="x y">x+y</function>$$f(1,2)"#,
        r#"<function name="f" variables="x y">x+y</function>$$f(<math>1</math>,<math>2</math>)"#,
        r#"<function name="f" variables="x">x</function>$$f()"#,
        r#"<function name="f" variables="x">x</function>$$f($$f(1))"#,
        r#"<function name="f" variables="x">x</function>$$f(<p>a</p>,<p>b</p>,<p>c</p>)"#,
        r#"<function name="f" variables="x">x</function>$$f[1](2,3)"#,
        r#"<function name="f" variables="x">x</function>$$f[<math>1</math>](2,3)"#,
        // A function reference with no function, and non-function referents,
        // for the `set_*`-on-the-wrong-node-kind sites.
        r#"$$f(1,2)"#,
        r#"<p>$$f(1,2)</p>"#,
        r#"<math name="m">1</math>$$m(2)"#,
        r#"<text name="t">a</text>$$t(1,2)"#,
        // The shape that panicked in `ParentIterator` until #1912: an element
        // written as a function reference's argument.
        r#"<function name="f" variables="x">x^2</function><p>$$f(<math>3</math>)</p>"#,
        // Half-typed markup, which is where the parser's own throws lived.
        r#"<p>$a[<n/>][</p>"#,
        r#"<p>$$g($$f(<n/>)</p>"#,
        // An index into a group whose child the expander had not reached yet,
        // which trapped in `ref_expand.rs` (#1942): written before the group,
        // or reaching a child that is the index itself, or one in another
        // group not yet expanded, or a chain of such groups that comes back
        // to itself.
        r#"$g[1]<group name="g">$x</group><p name="x">hello</p>"#,
        r#"$g[1]<group name="g">$nothere</group>"#,
        r#"$g[1]<group name="g">$$f(1)</group>"#,
        r#"$g[1].y<group name="g">$x</group><p name="x">hello</p>"#,
        r#"<group name="g">$g[1]$g[2]</group>"#,
        r#"<group name="a">$b[1]</group><group name="b">$a[1]</group>"#,
        r#"<p name="x">hello</p><group name="g">$x</group>$g[1]"#,
        r#"<group name="g">$g[1]</group>"#,
        r#"$g[1]<group name="g">$h</group><group name="h">$g</group>"#,
        r#"$g[1][1]<group name="g">$h[1]</group><group name="h">$g[1]</group>"#,
    ];

    let reached: Vec<String> = sources
        .iter()
        .filter_map(|source| {
            panic_message_for(source).map(|message| format!("{source}\n    -> {message}"))
        })
        .collect();

    assert!(
        reached.is_empty(),
        "documents reached a panic on the build path:\n  {}",
        reached.join("\n  ")
    );
}
