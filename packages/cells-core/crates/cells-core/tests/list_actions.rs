//! A list's own actions (ACTIONS-1.5, #2690), each the `<updateValue>` write
//! it stands for, and the new value of a list of texts or booleans, read as
//! the list's own content is (ACTIONS-1.4).

use cells_core::testing::test_utils::load;

/// What `$p` shows at load and after each of `press`.
fn shown(src: &str, press: &[&str]) -> Vec<String> {
    let mut doc = load(src).unwrap();
    let show = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    let mut out = vec![show(&doc)];
    for name in press {
        let c = doc.resolve_path(name).unwrap();
        doc.act(c, "trigger", &[]);
        out.push(show(&doc));
    }
    out
}

fn call(name: &str, rest: &str) -> String {
    format!(r#"<callAction name="{name}" target="$l" {rest}/>"#)
}

#[test]
fn a_list_grows_shrinks_and_empties() {
    let calls = [
        call("a", r#"actionName="append" value="4 5""#),
        call("b", r#"actionName="prepend" value="7, 8""#),
        call("c", r#"actionName="removeFirst""#),
        call("d", r#"actionName="removelast""#),
        call("e", r#"actionName="clear""#),
        r#"<callAction name="f" copy="$a"/>"#.to_string(),
    ]
    .concat();
    let src = format!(r#"<list name="l">1 2 3</list>{calls}<p name="p">$l</p>"#);
    assert_eq!(
        shown(&src, &["a", "b", "c", "d", "e", "c", "f"]),
        [
            "1, 2, 3",
            "1, 2, 3, 4, 5",
            "7, 8, 1, 2, 3, 4, 5",
            "8, 1, 2, 3, 4, 5",
            "8, 1, 2, 3, 4",
            "",
            "",
            "4, 5"
        ]
    );
}

/// In a `<triggerSet>`, each sees what the one before it did; in an
/// iteration, each acts on its own list.
#[test]
fn in_a_trigger_set_and_in_a_repeat() {
    let src = r#"<repeat name="r" for="1 2" valueName="v"><list name="l">1 2 3</list>
        <triggerSet name="s"><callAction target="$l" actionName="append" value="$v"/><callAction target="$l" actionName="removeFirst"/></triggerSet></repeat>
        <p name="p">$r[1].l | $r[2].l</p>"#;
    assert_eq!(
        shown(src, &["r[2].s", "r[1].s"]),
        [
            "1, 2, 3 | 1, 2, 3",
            "1, 2, 3 | 2, 3, 2",
            "2, 3, 1 | 2, 3, 2"
        ]
    );
}

/// One that lacks its value, has one it doesn't take, or changes the count
/// of entries from elsewhere is an error at load.
#[test]
fn one_that_can_never_act_is_an_error() {
    let list = r#"<list name="l">1 2</list>"#;
    for (list, rest) in [
        (list, r#"actionName="append""#),
        (list, r#"actionName="clear" value="3""#),
        (
            r#"<number name="n">1</number><list name="l">$n 2</list>"#,
            r#"actionName="append" value="3""#,
        ),
    ] {
        let doc = load(&format!("{list}{}", call("a", rest))).unwrap();
        let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
        assert!(
            codes.contains(&"cells-action-never-acts"),
            "{rest}: {codes:?}"
        );
    }
}

/// `deleteChildren` takes its count as its `value` too.
#[test]
fn a_count_of_children_to_delete_is_its_value() {
    let src = r#"<group name="g"/><callAction name="a" target="$g" actionName="addChildren"><text>x</text></callAction>
        <callAction name="d" target="$g" actionName="deleteChildren" value="2"/><p name="p">$g</p>"#;
    let shown = shown(src, &["a", "a", "a", "d"]);
    assert_eq!(shown[3], "x, x, x");
    assert_eq!(shown[4], "x");
}

/// The new value of a list of texts or booleans is split at spaces, a list
/// in it its items.
#[test]
fn a_list_of_texts_takes_its_new_value_split() {
    let src = r#"<list name="l" type="text">a b</list><list name="k" type="text">x y</list><textInput name="ti" prefill="c"/>
        <updateValue name="a" target="$l" newValue="$l $ti"/><updateValue name="b" target="$l" newValue="d e"/>
        <updateValue name="c" target="$l" newValue="$k"/><updateValue name="d" target="$l" newValue=""/>
        <p name="p">$l | $l.numItems</p>"#;
    assert_eq!(
        shown(src, &["a", "b", "c", "d"]),
        ["a, b | 2", "a, b, c | 3", "d, e | 2", "x, y | 2", " | 0"]
    );
    let src = r#"<list name="l" type="boolean">true false</list>
        <updateValue name="a" target="$l" newValue="$l true"/><p name="p">$l</p>"#;
    assert_eq!(shown(src, &["a"]), ["true, false", "true, false, true"]);
}
