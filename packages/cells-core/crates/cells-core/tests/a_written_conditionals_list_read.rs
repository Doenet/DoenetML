//! What reads the list a conditional shows, or a select picks, reads the
//! same whether or not something writes that list whole (#4273, LISTS-2.4,
//! LISTS-2.5, CHOICES-1.8): `<sum>$cc 5</sum>` was `(1, 2) + 5` and
//! `<count>$cc</count>` 1 where an `<updateValue>` wrote a list of `$cc`.

mod common;
use cells_core::testing::test_utils::load;

const READERS: &[&str] = &[
    "<sum>$X</sum>",
    "<sum>$X 5</sum>",
    "<count>$X</count>",
    "<count>$X 5</count>",
    "<max>$X</max>",
    "<max>$X 5</max>",
    "<min>$X</min>",
    "<mean>$X</mean>",
    "<median>$X</median>",
    "<variance>$X</variance>",
    "<product>$X</product>",
    "<gcd>$X</gcd>",
    "<math>($X)</math>",
    "<math>{$X}</math>",
    "<sort>$X</sort>",
    "<sort>$X 5</sort>",
    "<shuffle>$X</shuffle>",
    "<indexOf target=\"2\">$X</indexOf>",
    "<list>$X 9</list>",
    "<list type=\"text\">$X</list>",
    "<list type=\"number\">$X</list>",
    "<sum>$w</sum>,<count>$w</count>,<math>($w)</math>,<max>$w</max>",
    "$X",
];

/// What `p` shows with `n` at 1, 2, and 1 again.
fn shown(held: &str, writer: &str, reader: &str) -> Vec<String> {
    let mut doc = load(&format!(
        r#"<mathInput name="n" prefill="1"/>{held}{writer}<p name="p">{reader}</p>"#
    ))
    .unwrap();
    let p = doc.resolve_path("p").unwrap();
    let mut out = vec![doc.rendered_text(p)];
    for n in ["2", "1"] {
        common::type_into(&mut doc, "n", n);
        out.push(doc.rendered_text(p));
    }
    out
}

#[test]
fn a_reader_reads_the_same_list_written_or_not() {
    let list = |name: &str, items: &str| format!(r#"<list type="math"{name}>{items}</list>"#);
    let shapes = |name: &str| {
        let first = format!(r#"<case condition="$n=1">{}</case>"#, list(name, "1 2"));
        [
            format!("{first}<else>{}</else>", list(name, "3 4 5")),
            format!("{first}<else>{}</else>", list(name, "3 4")),
            first.clone(),
        ]
        .map(|cases| format!(r#"<conditionalContent name="cc">{cases}</conditionalContent>"#))
    };
    let mut held: Vec<(String, &str)> = Vec::new();
    held.extend(shapes("").map(|h| (h, "cc")));
    held.extend(shapes(r#" name="l""#).map(|h| (h, "cc.l")));
    held.push((
        format!(
            r#"<select name="s"><option>{}</option></select>"#,
            list("", "1 2")
        ),
        "s",
    ));
    held.push((list(r#" name="l""#, "1 2"), "l"));
    for (held, name) in held {
        let held = format!(r#"{held}<list name="w">${name}</list>"#);
        for reader in READERS {
            // A set of nothing is not read alike yet (`{}` and `{＿}`).
            if reader.contains("{$X}") && name.starts_with("cc") && !held.contains("<else>") {
                continue;
            }
            let reader = reader.replace("$X", &format!("${name}"));
            let writer = r#"<updateValue name="u" target="$w" newValue="5 6 7"/>"#;
            assert_eq!(
                shown(&held, writer, &reader),
                shown(&held, "", &reader),
                "{held}{reader}"
            );
        }
    }
}

/// With no else, and with lists of one length, the list still takes another
/// count; nothing is shown by the conditional, a blank by a name in it.
#[test]
fn a_list_of_one_case_takes_another_count() {
    for (name, of, none) in [("", "cc", "|0|0"), (r#" name="l""#, "cc.l", "＿|1|＿")] {
        let mut doc = load(&format!(
            r#"<mathInput name="n" prefill="1"/><conditionalContent name="cc">
<case condition="$n=1"><list type="math"{name}>1 2</list></case></conditionalContent>
<list name="w">${of}</list><mathInput list name="iw" bindValueTo="$w"/>
<p name="p">${of}|<count>${of}</count>|<sum>${of}</sum></p>"#
        ))
        .unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "1, 2|2|3", "{of}");
        common::type_into(&mut doc, "iw", "5, 6, 7");
        assert_eq!(doc.rendered_text(p), "5, 6, 7|3|18", "{of}");
        common::type_into(&mut doc, "n", "2");
        assert_eq!(doc.rendered_text(p), none, "{of}");
        common::type_into(&mut doc, "n", "1");
        assert_eq!(doc.rendered_text(p), "5, 6, 7|3|18", "{of}");
    }
}
