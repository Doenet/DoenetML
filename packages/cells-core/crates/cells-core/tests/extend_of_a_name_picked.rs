//! An extend of a name every option of a select holds, read whole through a
//! pick (`<problem extend="$s.problem"/>`), is a copy of that option's
//! component, following the pick (#3894, CHOICES-1.5, CHOICES-2.10).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::{load, load_with_seed};

fn shown(src: &str, seed: u64) -> (String, String, Vec<&'static str>) {
    let doc = load_with_seed(src, seed).unwrap();
    let text = |n: &str| doc.rendered_text(doc.resolve_path(n).unwrap());
    let errors = (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.code)
        .collect();
    (text("s"), text("c"), errors)
}

/// The copy shows what the option picked holds, for each seed.
#[test]
fn an_extend_of_a_name_each_option_holds_is_the_option_picked() {
    for (tag, inner) in [
        ("section", "<p>{}</p>"),
        ("p", "{}"),
        ("problem", "<p>{}</p>"),
    ] {
        let opt = |w: &str| {
            format!(
                r#"<option><{tag} name="x">{}</{tag}></option>"#,
                inner.replace("{}", w)
            )
        };
        let src = format!(
            r#"<select name="s">{}{}{}</select><{tag} extend="$s.x" name="c"/>"#,
            opt("one"),
            opt("two"),
            opt("three")
        );
        let mut seen = Vec::new();
        for seed in 1..=12 {
            let (s, c, errors) = shown(&src, seed);
            assert_eq!(errors, [""; 0], "{src}");
            assert!(
                s.contains(c.trim()) && !c.trim().is_empty(),
                "{src}: {s:?} {c:?}"
            );
            seen.push(c);
        }
        seen.sort();
        seen.dedup();
        assert!(seen.len() > 1, "{src}: always {seen:?}");
    }
}

/// With one option, the copy is that option's component.
#[test]
fn an_extend_of_a_name_the_one_option_holds_is_it() {
    let doc = load(r#"<select name="s"><option><section name="x"><p>a</p></section></option></select><section extend="$s.x" name="c"/>"#).unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("c").unwrap()), "a");
}

/// A group made from a repeat each option holds stays refused: a
/// collection is no component a copy is made of.
#[test]
fn a_group_made_from_a_repeat_each_option_holds_is_refused() {
    let doc = load(r#"<select name="s" numToSelect="2"><option><repeat name="r" for="1 2" valueName="j"><math>$j</math></repeat></option><option><repeat name="r" for="1 2" valueName="j"><math>$j</math></repeat></option></select><p><group extend="$s[1].r"/></p>"#).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.kind == DiagnosticKind::Error),
        "{:?}",
        doc.diagnostics()
    );
}

/// A path of two names to a select of one pick in each option
/// (`$s.p.word`) reads what that select shows, as one name does (#3840).
#[test]
fn a_path_to_a_select_in_each_option_reads_what_it_shows() {
    for word2 in [
        r#"<select type="text" name="word">green</select>"#,
        r#"<text name="word">green</text>"#,
    ] {
        let src = format!(
            r#"<select name="s"><option><p name="p">I like <select type="text" name="word">red</select></p></option><option><p name="p">You like {word2}</p></option></select><p name="c">$s.p.word</p>"#
        );
        let mut seen = Vec::new();
        for seed in 1..=12 {
            let doc = load_with_seed(&src, seed).unwrap();
            let errors: Vec<_> = (doc.diagnostics().iter())
                .filter(|d| d.kind == DiagnosticKind::Error)
                .map(|d| d.message.clone())
                .collect();
            assert_eq!(errors, [""; 0], "{src}");
            let s = doc.rendered_text(doc.resolve_path("s").unwrap());
            let c = doc.rendered_text(doc.resolve_path("c").unwrap());
            assert!(s.ends_with(&c), "{src}: {s:?} {c:?}");
            seen.push(c);
        }
        seen.sort();
        seen.dedup();
        assert_eq!(seen, ["green", "red"], "{src}");
    }
}
