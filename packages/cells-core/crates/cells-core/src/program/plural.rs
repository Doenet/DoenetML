//! The plural of a noun in English text beside a number, as `<pluralize>`
//! makes it: by the spelling rules and a small table of nouns no rule gives.
//!
//! The current core finds the nouns with a part-of-speech model. Here the
//! noun is where a number says it is: after a number, the last word before a
//! word that ends the phrase (`in`, `and`, `is`) or a punctuation mark, with
//! at most one word that describes it before it (`3 big dog`). A longer
//! phrase (`3 dog run fast`) can't be told without the model.

/// Words that end the phrase a number begins.
const ENDS: &str = "a an and are as at away by for from had has have if in is left of on or \
    out per remaining than that the to was were when which who with without";

/// Words of number and degree, not counted as describing the noun.
const DEGREE: &str = "different extra more other very";

/// Common words that are no nouns, besides [`ENDS`], each left as it is
/// where it stands for the noun (`pluralize.noun`, #5248).
const NOT_NOUNS: &str = "about above across after again against all almost along already also \
    although always am among another any apart approximately around back bad \
    be beautiful because been before behind being below beside best better \
    between beyond big both busy but can careful carefully certain cheap \
    clean clear closed cold correct could dangerous deep did different \
    difficult dirty do does done down dry during each early easy empty \
    enough equal even ever every exactly expensive extra false famous fast \
    few free friendly full funny good great happy hard having he healthy \
    heavy her here hers high him his hot how hungry i important impossible \
    incorrect inside instead into it its just large late later least less \
    light little long loud low many may maybe me might mine more most much \
    must my narrow near nearly negative never new nice no none nor not now \
    odd off often old once only onto open other our ours outside over own \
    perfect perhaps poor positive possible pretty proud quick quickly quiet \
    quite rather ready really rich right sad safe same serious several shall \
    sharp she short should similar simple since slow slowly small smooth so \
    soft some sometimes soon still strange strong such sure sweet tall their \
    theirs them then there these they thick thin those though through tired \
    today together tomorrow too true twice under unless until up us useful \
    usually very warm we weak well wet what where whether while whom whose \
    why wide will wonderful worse worst would wrong yes yesterday yet you \
    young your yours";

/// Nouns whose plural no rule gives, lowercase, each before its plural.
const IRREGULAR: &str = "alumnus alumni analysis analyses atlas atlases axis axes \
    bacterium bacteria basis bases bias biases cactus cacti \
    calf calves canvas canvases child children crisis crises \
    criterion criteria datum data die dice echo echoes elf elves \
    foot feet fungus fungi gas gases goose geese half halves \
    hero heroes hypothesis hypotheses knife knives leaf leaves \
    lens lenses life lives loaf loaves louse lice man men \
    matrix matrices medium media mouse mice nucleus nuclei ox oxen \
    parenthesis parentheses person people phenomenon phenomena \
    potato potatoes radius radii self selves shelf shelves \
    stimulus stimuli thesis theses thief thieves tomato tomatoes \
    tooth teeth vertex vertices wife wives wolf wolves woman women";

/// Nouns that are their own plural, lowercase.
const INVARIANT: &str = "aircraft bison deer fish moose news offspring salmon series sheep \
    species swine trout";

/// Whether `word`, in any case, is one of `list`.
fn among(list: &str, word: &str) -> bool {
    list.split(' ').any(|w| w.eq_ignore_ascii_case(word))
}

/// `text` with each noun a number is before made plural, unless the number is
/// 1; `given`, when there is one, decides in place of the numbers written.
/// One word is the noun, plural unless `given` is 1, and with `given` so is
/// the last of two. `form` is the plural, if written. Text with no number is
/// as it is. `None` where which word is the noun can't be told.
pub(crate) fn pluralized(text: &str, form: Option<&str>, given: Option<f64>) -> Option<String> {
    let ranges = word_ranges(text);
    let word = |k: usize| &text[noun_in(text, &ranges[k])];
    let no_noun = |k: usize| among(NOT_NOUNS, word(k)) || among(ENDS, word(k));
    // One word that is no noun is as it is (`only`), or the form written
    // for it (`pluralize.plural-form`).
    if ranges.len() == 1 && no_noun(0) {
        return Some(match form.filter(|_| given != Some(1.0)) {
            Some(form) => {
                let at = noun_in(text, &ranges[0]);
                format!("{}{form}{}", &text[..at.start], &text[at.end..])
            }
            None => text.to_string(),
        });
    }
    // The noun of the phrase from word `from`, and where the phrase ends.
    let phrase = |from: usize| -> (Option<Option<usize>>, usize) {
        let (mut described, mut noun, mut k) = (0, None, from);
        while k < ranges.len() && !among(ENDS, word(k)) && number_at(text, &ranges, k).is_none() {
            described += usize::from(!among(DEGREE, word(k)));
            noun = Some(k);
            k += 1;
            if text[..ranges[k - 1].end].ends_with([',', '.', ';', ':', '!', '?', ')']) {
                break;
            }
        }
        ((described <= 2).then_some(noun), k)
    };
    let mut out = String::with_capacity(text.len() + 4);
    let mut done = 0;
    let mut make_plural = |k: usize, n: f64| {
        if n != 1.0 {
            let at = noun_in(text, &ranges[k]);
            out.push_str(&text[done..at.start]);
            match form {
                Some(form) => out.push_str(form),
                None => out.push_str(&plural_of(&text[at.clone()])),
            }
            done = at.end;
        }
    };
    let mut k = 0;
    let mut numbers = false;
    while k < ranges.len() {
        let Some((n, after)) = number_at(text, &ranges, k) else {
            k += 1;
            continue;
        };
        numbers = true;
        let (noun, end) = phrase(after);
        match noun? {
            // The phrase ends in no noun: a number and that word alone are as
            // they are (`2 only`), and of more the noun can't be told.
            Some(noun) if no_noun(noun) => {
                if noun > after {
                    return None;
                }
            }
            Some(noun) => make_plural(noun, given.unwrap_or(n)),
            None if after < ranges.len() && word(after).eq_ignore_ascii_case("of") => return None,
            None => {}
        }
        k = end.max(after);
    }
    if !numbers && (given.is_some() || ranges.len() == 1) {
        match phrase(0) {
            (Some(Some(noun)), end) if end == ranges.len() && !no_noun(noun) => {
                make_plural(noun, given.unwrap_or(2.0))
            }
            _ if ranges.is_empty() => {}
            _ => return None,
        }
    }
    out.push_str(&text[done..]);
    Some(out)
}

/// The number the most words of `text` from the word `from` spell, and the
/// word after them.
fn number_at(text: &str, ranges: &[std::ops::Range<usize>], from: usize) -> Option<(f64, usize)> {
    let mut words = Vec::new();
    let mut found = None;
    for (k, r) in ranges.iter().enumerate().skip(from) {
        words.push(text[r.clone()].trim_start_matches('('));
        match number_of(&words) {
            Some(n) if words.last() != Some(&"and") => found = Some((n, k + 1)),
            Some(_) => {}
            None => break,
        }
    }
    found
}

// The byte ranges of the words of `text`, split at whitespace.
fn word_ranges(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, ch) in text.char_indices() {
        match (ch.is_whitespace(), start) {
            (true, Some(s)) => {
                out.push(s..i);
                start = None;
            }
            (false, None) => start = Some(i),
            _ => {}
        }
    }
    if let Some(s) = start {
        out.push(s..text.len());
    }
    out
}

/// The number the words spell: one numeral (`2`, `-1`, `0.5`, `1,000`) or
/// English number words (`one thousand`, `twenty-one`); none for anything
/// else.
fn number_of(words: &[&str]) -> Option<f64> {
    if let [word] = words
        && word.contains(|c: char| c.is_ascii_digit())
    {
        let read = |s: &str| s.replace(',', "").parse::<f64>().ok();
        return match word.split_once('/') {
            Some((a, b)) => Some(read(a)? / read(b)?),
            None => read(word),
        };
    }
    let (mut total, mut current) = (0.0, 0.0);
    for word in words.iter().flat_map(|w| w.split('-')) {
        let word = word.to_lowercase();
        if word == "and" && total + current > 0.0 {
            continue;
        }
        let units = [
            "zero",
            "one",
            "two",
            "three",
            "four",
            "five",
            "six",
            "seven",
            "eight",
            "nine",
            "ten",
            "eleven",
            "twelve",
            "thirteen",
            "fourteen",
            "fifteen",
            "sixteen",
            "seventeen",
            "eighteen",
            "nineteen",
        ];
        let tens = [
            "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
        ];
        let scales = [
            ("thousand", 1e3),
            ("million", 1e6),
            ("billion", 1e9),
            ("trillion", 1e12),
        ];
        if let Some(k) = units.iter().position(|&u| u == word) {
            current += k as f64;
        } else if let Some(k) = tens.iter().position(|&t| t == word) {
            current += 10.0 * (k as f64 + 2.0);
        } else if word == "hundred" {
            current = current.max(1.0) * 100.0;
        } else if let Some(&(_, scale)) = scales.iter().find(|(s, _)| *s == word) {
            total += current.max(1.0) * scale;
            current = 0.0;
        } else {
            return None;
        }
    }
    Some(total + current)
}

/// The noun the word at `word` of `text` is: the word without the
/// punctuation around it (`mouse.`), or as it is when it is nothing else.
fn noun_in(text: &str, word: &std::ops::Range<usize>) -> std::ops::Range<usize> {
    let around = |c: char| !c.is_alphanumeric();
    let (whole, end) = (&text[word.clone()], word.end);
    let from_start = whole.trim_start_matches(around);
    if from_start.is_empty() {
        return word.clone();
    }
    let start = end - from_start.len();
    start..start + from_start.trim_end_matches(around).len()
}

/// The English plural of `noun`: from the tables, else by the spelling
/// rules (`bus` → `buses`, `pony` → `ponies`, `dog` → `dogs`), in the
/// noun's case (`Mouse` → `Mice`, `DOG` → `DOGS`). A plural is itself
/// (`mice`, `dogs`).
fn plural_of(noun: &str) -> String {
    let lower = noun.to_lowercase();
    let mut irregular = IRREGULAR.split(' ');
    let known = loop {
        match (irregular.next(), irregular.next()) {
            (Some(one), Some(many)) if one == lower || many == lower => break Some(many),
            (Some(_), Some(_)) => {}
            _ => break None,
        }
    };
    let ends = |all: &[&str]| all.iter().any(|e| lower.ends_with(e));
    let plural = if let Some(many) = known {
        many.to_string()
    } else if among(INVARIANT, &lower) || (ends(&["s"]) && !ends(&["ss", "us", "is"])) {
        return noun.to_string();
    } else if ends(&["s", "x", "z", "ch", "sh"]) {
        format!("{lower}es")
    } else if let Some(stem) = lower.strip_suffix('y')
        && stem.ends_with(|c: char| c.is_alphabetic() && !"aeiou".contains(c))
    {
        format!("{stem}ies")
    } else {
        format!("{lower}s")
    };
    let mut chars = noun.chars();
    if noun.chars().count() > 1 && noun.chars().all(|c| !c.is_lowercase()) {
        plural.to_uppercase()
    } else if chars.next().is_some_and(char::is_uppercase) {
        let mut out = String::new();
        let mut p = plural.chars();
        out.extend(p.next().map(|c| c.to_ascii_uppercase()));
        out.extend(p);
        out
    } else {
        plural
    }
}

#[cfg(test)]
#[path = "plural.spec.rs"]
mod spec;
