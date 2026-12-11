//! Placeholder text (`<lorem>`, ADR 0114): a word, a sentence or a
//! paragraph of lorem ipsum, made as the current core's `lorem-ipsum`
//! package makes them, from its 62 words.
//!
//! A sentence is a number of words from the least to the most a sentence
//! has, its first letter capitalized and a period after it; a paragraph is
//! a number of such sentences from the least to the most a paragraph has,
//! separated by spaces. Each number and each word is drawn as the package
//! draws them (`Math.floor(random() * (max - min + 1) + min)`), from a
//! generator seeded by the element's draw and the item's place, so an item
//! is the same text whenever its inputs are the same. The draws are the
//! cells core's own (splitmix64), so the text is not the current core's
//! text for the same variant, as no draw is (ADR 0037).

/// The words, the `lorem-ipsum` package's `WORDS`.
pub const WORDS: &[&str] = &[
    "ad",
    "adipisicing",
    "aliqua",
    "aliquip",
    "amet",
    "anim",
    "aute",
    "cillum",
    "commodo",
    "consectetur",
    "consequat",
    "culpa",
    "cupidatat",
    "deserunt",
    "do",
    "dolor",
    "dolore",
    "duis",
    "ea",
    "eiusmod",
    "elit",
    "enim",
    "esse",
    "est",
    "et",
    "eu",
    "ex",
    "excepteur",
    "exercitation",
    "fugiat",
    "id",
    "in",
    "incididunt",
    "ipsum",
    "irure",
    "labore",
    "laboris",
    "laborum",
    "Lorem",
    "magna",
    "minim",
    "mollit",
    "nisi",
    "non",
    "nostrud",
    "nulla",
    "occaecat",
    "officia",
    "pariatur",
    "proident",
    "qui",
    "quis",
    "reprehenderit",
    "sint",
    "sit",
    "sunt",
    "tempor",
    "ullamco",
    "ut",
    "velit",
    "veniam",
    "voluptate",
];

/// The most words a sentence, or sentences a paragraph, may have: a bound
/// on the text one item makes, past which the item is missing.
pub const MAX_PER_UNIT: f64 = 1000.0;

/// How long the units of a text are: the least and most sentences of a
/// paragraph, and the least and most words of a sentence.
#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    /// The least and the most sentences a paragraph has.
    pub sentences: (f64, f64),
    /// The least and the most words a sentence has.
    pub words: (f64, f64),
}

/// What an item of a `<lorem>` is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// One word (`generateWords`).
    Word,
    /// One sentence (`generateSentences`).
    Sentence,
    /// One paragraph (`generateParagraphs`).
    Paragraph,
}

impl Unit {
    /// The unit's code, as an instruction's input holds it.
    pub fn code(self) -> f64 {
        match self {
            Unit::Word => 0.0,
            Unit::Sentence => 1.0,
            Unit::Paragraph => 2.0,
        }
    }

    /// The unit `code` names, if any.
    pub fn of(code: f64) -> Option<Unit> {
        [Unit::Word, Unit::Sentence, Unit::Paragraph]
            .into_iter()
            .find(|u| u.code() == code)
    }
}

/// Item `item` (from 1) of unit `unit` (a [`Unit::code`]) drawn from
/// `seed`, as long as `bounds` says; none for an item that is no whole
/// number from 1, a unit that is none, or bounds that are no numbers, give
/// a least above the most, or pass [`MAX_PER_UNIT`].
pub fn text(seed: f64, item: f64, unit: f64, bounds: Bounds) -> Option<String> {
    if !(item >= 1.0 && item.fract() == 0.0 && item < 1e15) || seed.is_nan() {
        return None;
    }
    let unit = Unit::of(unit)?;
    let ok =
        |(lo, hi): (f64, f64)| lo.is_finite() && hi.is_finite() && lo <= hi && hi <= MAX_PER_UNIT;
    if (unit != Unit::Word && !ok(bounds.words))
        || (unit == Unit::Paragraph && !ok(bounds.sentences))
    {
        return None;
    }
    let mut g = Generator {
        state: seed.to_bits() ^ splitmix(item as u64),
        bounds,
    };
    Some(match unit {
        Unit::Word => g.word().to_string(),
        Unit::Sentence => g.sentence(),
        Unit::Paragraph => g.paragraph(),
    })
}

/// The `lorem-ipsum` package's generator over splitmix64.
struct Generator {
    state: u64,
    bounds: Bounds,
}

impl Generator {
    /// A number in `[0, 1)`.
    fn random(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        (splitmix(self.state) >> 11) as f64 / (1u64 << 53) as f64
    }

    /// `generateRandomInteger`: a number from `min` to `max`, as the
    /// package draws it.
    fn integer(&mut self, (min, max): (f64, f64)) -> usize {
        let v = (self.random() * (max - min + 1.0) + min).floor();
        if v > 0.0 { v as usize } else { 0 }
    }

    /// `pluckRandomWord`.
    fn word(&mut self) -> &'static str {
        let k = self.integer((0.0, (WORDS.len() - 1) as f64));
        WORDS[k.min(WORDS.len() - 1)]
    }

    /// `generateRandomSentence`: its words, the first capitalized, and a
    /// period.
    fn sentence(&mut self) -> String {
        let n = self.integer(self.bounds.words);
        let words: Vec<&str> = (0..n).map(|_| self.word()).collect();
        let joined = words.join(" ");
        let mut chars = joined.chars();
        let mut out: String = chars
            .next()
            .map(|c| c.to_uppercase().collect())
            .unwrap_or_default();
        out.push_str(chars.as_str());
        out.push('.');
        out
    }

    /// `generateRandomParagraph`: its sentences, separated by spaces.
    fn paragraph(&mut self) -> String {
        let n = self.integer(self.bounds.sentences);
        (0..n)
            .map(|_| self.sentence())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// splitmix64's finalizer.
fn splitmix(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAULT: Bounds = Bounds {
        sentences: (4.0, 8.0),
        words: (4.0, 8.0),
    };

    #[test]
    fn a_word_is_one_of_the_words() {
        for k in 1..50 {
            let w = text(0.25, k as f64, Unit::Word.code(), DEFAULT).unwrap();
            assert!(WORDS.contains(&w.as_str()), "{w}");
        }
    }

    #[test]
    fn a_sentence_is_capitalized_words_and_a_period() {
        for k in 1..50 {
            let s = text(0.5, k as f64, Unit::Sentence.code(), DEFAULT).unwrap();
            let body = s.strip_suffix('.').unwrap();
            let words: Vec<&str> = body.split(' ').collect();
            assert!((4..=8).contains(&words.len()), "{s}");
            assert!(body.chars().next().unwrap().is_uppercase(), "{s}");
            assert!(!body.contains('.'), "{s}");
        }
    }

    #[test]
    fn a_paragraph_is_sentences() {
        for k in 1..20 {
            let p = text(0.75, k as f64, Unit::Paragraph.code(), DEFAULT).unwrap();
            let n = p.matches('.').count();
            assert!((4..=8).contains(&n), "{p}");
        }
    }

    #[test]
    fn the_same_inputs_make_the_same_text_and_another_seed_another() {
        let a = text(0.1, 2.0, 2.0, DEFAULT);
        assert_eq!(a, text(0.1, 2.0, 2.0, DEFAULT));
        assert_ne!(a, text(0.2, 2.0, 2.0, DEFAULT));
        assert_ne!(a, text(0.1, 3.0, 2.0, DEFAULT));
    }

    #[test]
    fn what_makes_no_text_is_none() {
        assert_eq!(text(0.1, 0.0, 0.0, DEFAULT), None);
        assert_eq!(text(0.1, 1.5, 0.0, DEFAULT), None);
        assert_eq!(text(0.1, 1.0, 3.0, DEFAULT), None);
        let bad = Bounds {
            sentences: (4.0, 8.0),
            words: (9.0, 2.0),
        };
        assert_eq!(text(0.1, 1.0, 1.0, bad), None);
    }
}
