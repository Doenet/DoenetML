//! A value typed into an input bound to a text `<substitute>` goes to its
//! content, each replacement made the match again, unless a replacement
//! was in the content already or the value holds the match
//! (substitute.change, INTERACTION-1.2, #5360). The steps are
//! substitute.md's.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::set;

fn type_text(doc: &mut Document, name: &str, s: &str) {
    let id = doc.typed_text(s);
    set(doc, name, "value", id);
}

fn shows(doc: &Document) -> String {
    let t = |n: &str| doc.text_value(doc.cell(n, "value").unwrap());
    format!("{}|{}", t("o2"), t("s"))
}

#[test]
fn it_goes_back_unless_it_cant_be_told_apart() {
    let mut doc = load(
        r#"<textInput name="o" prefill="hello thereHello"/><setup><text name="o2">$o</text></setup><textInput name="m" prefill="hello"/><textInput name="r" prefill="bye"/>
        <setup><substitute type="text" name="s" match="$m" replacement="$r">$o2</substitute></setup><textInput name="i" bindValueTo="$s"/>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc), "hello thereHello|bye therebye");
    for (input, typed, want) in [
        (
            "i",
            "bye therebyeBye",
            "hello therehellohello|bye therebyebye",
        ),
        ("r", "There", "hello therehellohello|There thereThereThere"),
        (
            "i",
            "There thereThereThere extra",
            "hello therehellohello|There thereThereThere",
        ),
        (
            "o",
            "hello thenhellohello",
            "hello thenhellohello|There thenThereThere",
        ),
        (
            "i",
            "There thenThereThe",
            "hello thenhelloThe|There thenThereThe",
        ),
        (
            "i",
            "There thenThereTheHELLO",
            "hello thenhelloThe|There thenThereThe",
        ),
    ] {
        type_text(&mut doc, input, typed);
        assert_eq!(shows(&doc), want, "after {typed:?} in {input}");
    }
}

#[test]
fn whole_word_match_case_and_preserve_case_tell_them_apart() {
    let mut doc = load(
        r#"<textInput name="o" prefill="hello thenhelloThe"/><setup><text name="o2">$o</text></setup><textInput name="m" prefill="hello"/><booleanInput name="c"/><booleanInput name="k"/>
        <setup><substitute type="text" name="s" match="$m" replacement="Then" matchWholeWord matchCase="$c" preserveCase="$k">$o2</substitute></setup><textInput name="i" bindValueTo="$s"/>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc), "hello thenhelloThe|Then thenhelloThe");
    for (input, typed, want) in [
        (
            "i",
            "Then thenhelloThere",
            "hello thenhelloThere|Then thenhelloThere",
        ),
        (
            "i",
            "Then then hello There",
            "hello thenhelloThere|Then thenhelloThere",
        ),
        (
            "o",
            "hello then helloThere",
            "hello then helloThere|Then then helloThere",
        ),
        (
            "i",
            "Then then helloTherenothing",
            "hello then helloThere|Then then helloThere",
        ),
        ("c", "", "hello then helloThere|Then then helloThere"),
        (
            "i",
            "Then then helloThere Hello",
            "hello then helloThere Hello|Then then helloThere Hello",
        ),
        (
            "i",
            "Then then helloThere Hello hello",
            "hello then helloThere Hello|Then then helloThere Hello",
        ),
        (
            "i",
            "then Then helloThere Hello",
            "then hello helloThere Hello|then Then helloThere Hello",
        ),
        (
            "k",
            "",
            "then hello helloThere Hello|then then helloThere Hello",
        ),
        (
            "i",
            "then then helloThere Hello more",
            "then hello helloThere Hello|then then helloThere Hello",
        ),
        (
            "m",
            "Hello",
            "then hello helloThere Hello|then hello helloThere Then",
        ),
        (
            "i",
            "Then HELLO THEN helloThere Then",
            "Hello HELLO THEN helloThere Hello|Then HELLO THEN helloThere Then",
        ),
        (
            "m",
            "HELLO",
            "Hello HELLO THEN helloThere Hello|Hello THEN THEN helloThere Hello",
        ),
        (
            "i",
            "Hello THEN more",
            "Hello HELLO THEN helloThere Hello|Hello THEN THEN helloThere Hello",
        ),
    ] {
        if typed.is_empty() {
            set(&mut doc, input, "value", 1.0);
        } else {
            type_text(&mut doc, input, typed);
        }
        assert_eq!(shows(&doc), want, "after {typed:?} in {input}");
    }
}
