//! Tests of `plural`.

use super::*;

#[test]
fn a_noun_takes_its_plural_by_the_rules_or_the_tables() {
    for (singular, plural) in [
        ("dog", "dogs"),
        ("bus", "buses"),
        ("box", "boxes"),
        ("church", "churches"),
        ("pony", "ponies"),
        ("day", "days"),
        ("mouse", "mice"),
        ("goose", "geese"),
        ("tooth", "teeth"),
        ("sheep", "sheep"),
        ("Mouse", "Mice"),
        ("DOG", "DOGS"),
        ("dogs", "dogs"),
        ("mice", "mice"),
        ("class", "classes"),
        ("lens", "lenses"),
    ] {
        assert_eq!(plural_of(singular), plural, "{singular}");
    }
}

#[test]
fn number_words_and_numerals_read_as_their_number() {
    let n = |s: &str| number_of(&s.split(' ').collect::<Vec<_>>());
    assert_eq!(n("one"), Some(1.0));
    assert_eq!(n("zero"), Some(0.0));
    assert_eq!(n("one thousand"), Some(1000.0));
    assert_eq!(n("one hundred and five"), Some(105.0));
    assert_eq!(n("twenty-one"), Some(21.0));
    assert_eq!(n("0.5"), Some(0.5));
    assert_eq!(n("1,000"), Some(1000.0));
    assert_eq!(n("green"), None);
    assert_eq!(n("1/2"), Some(0.5));
    assert_eq!(n("NaN"), None);
    assert_eq!(n("one big"), None);
}

#[test]
fn the_noun_is_told_by_the_number_before_it() {
    for (text, plural) in [
        ("dog", "dogs"),
        ("  ", "  "),
        ("two (dog).", "two (dogs)."),
        ("3 big dog", "3 big dogs"),
        ("3 very big dog", "3 very big dogs"),
        ("3 more point", "3 more points"),
        ("3 dog in the house", "3 dogs in the house"),
        ("there are 3 goose", "there are 3 geese"),
        ("I have 3 cat and one dog", "I have 3 cats and one dog"),
        ("3 new car, 1 old bus", "3 new cars, 1 old bus"),
        ("one hundred and five dog", "one hundred and five dogs"),
        ("3 out of 5 student", "3 out of 5 students"),
        ("3 meter per second", "3 meters per second"),
        ("2 dogs", "2 dogs"),
        ("the big dog", "the big dog"),
        ("only", "only"),
        ("2 only", "2 only"),
        ("The", "The"),
        ("2 more", "2 more"),
        ("3 cat and 2 only", "3 cats and 2 only"),
    ] {
        assert_eq!(pluralized(text, None, None).as_deref(), Some(plural));
    }
    for text in ["3 dog run fast", "3 big red dog", "3 of the apple"] {
        assert_eq!(pluralized(text, None, None), None, "{text}");
    }
}

#[test]
fn a_number_given_decides_and_a_form_written_is_the_plural() {
    let given = |text, n| pluralized(text, None, Some(n));
    assert_eq!(given("dog", 1.0).as_deref(), Some("dog"));
    assert_eq!(given("big dog", 3.0).as_deref(), Some("big dogs"));
    assert_eq!(given("one dog", 3.0).as_deref(), Some("one dogs"));
    assert_eq!(given("two dog", 1.0).as_deref(), Some("two dog"));
    assert_eq!(given("only", 2.0).as_deref(), Some("only"));
    assert_eq!(given("there is a dog", 3.0), None);
    let form = pluralized("2 mouse", Some("meece"), None);
    assert_eq!(form.as_deref(), Some("2 meece"));
    let form = |given| pluralized("only", Some("ones"), given);
    assert_eq!(form(None).as_deref(), Some("ones"));
    assert_eq!(form(Some(1.0)).as_deref(), Some("only"));
}
