/**
 * The words of the document's language (#2945).
 *
 * The cells core holds no translated text (its ADR 0001, amended). The
 * words it makes into the document, a section's name in its automatic
 * title, it takes at load as `words`: `@doenet/i18n`'s messages rendered
 * here, keyed by message id. A message that composes other text comes as
 * a template per variant, rendered with private-use placeholders for its
 * arguments, which the core fills in (`cells_core::words`).
 *
 * The bridge's own words, the ones no prop of the core holds (a
 * division's cross-reference label, a solution's toggle), are rendered
 * here too, from the same catalog.
 *
 * The language is the root `<document lang>`, else the host's locale
 * (`initialize`'s `localeData`), as the JavaScript core resolves it. A
 * nested `<document lang>` has the words of its own (`NestedWords`, #5574),
 * rendered only where the document writes one. A locale change is a new
 * load.
 */

import {
    FluentBundle,
    FluentResource,
    formatDecimalString,
    intlLocale,
    negotiateLocales,
    resolveDocumentLocale,
    type LocaleData,
    type Translator,
} from "@doenet/i18n/worker";
import type { DastElement, DastRoot } from "@doenet/parser";

import { styleDescriber, type StyleDescriber } from "./styleWords";

/** Stands for the name in a template (`cells_core::words::NAME`). */
export const NAME = "";
/** Stands for the number in a template (`cells_core::words::NUMBER`). */
export const NUMBER = "";

/** The section words the core takes, by the tag they name. Written out one
 * call per word, so `lint:i18n` sees each key. */
const SECTION_NAMES: Record<string, (t: Translator) => string> = {
    aside: (t) => t("section-name.aside", undefined, "Aside"),
    activity: (t) => t("section-name.activity", undefined, "Activity"),
    definition: (t) => t("section-name.definition", undefined, "Definition"),
    example: (t) => t("section-name.example", undefined, "Example"),
    exercise: (t) => t("section-name.exercise", undefined, "Exercise"),
    exercises: (t) => t("section-name.exercises", undefined, "Exercises"),
    note: (t) => t("section-name.note", undefined, "Note"),
    objectives: (t) => t("section-name.objectives", undefined, "Objectives"),
    paragraphs: (t) => t("section-name.paragraphs", undefined, "Paragraphs"),
    part: (t) => t("section-name.part", undefined, "Part"),
    problem: (t) => t("section-name.problem", undefined, "Problem"),
    problems: (t) => t("section-name.problems", undefined, "Problems"),
    question: (t) => t("section-name.question", undefined, "Question"),
    section: (t) => t("section-name.section", undefined, "Section"),
    task: (t) => t("section-name.task", undefined, "Task"),
    theorem: (t) => t("section-name.theorem", undefined, "Theorem"),
};

/** The bridge's words for the divisions the core does not title, and a
 * feedback's heading, by tag. */
const BRIDGE_NAMES: Record<string, (t: Translator) => string> = {
    feedback: (t) => t("feedback-heading", undefined, "Feedback"),
    proof: (t) => t("section-name.proof", undefined, "Proof"),
};

/** The core's own words that are not a division's name, by message id: an
 * answer's resting button labels (CORE-REQUESTS 216), and a table's and a
 * figure's name (CORE-REQUESTS 217, #4027), which the core numbers itself.
 * Each goes to the core's words and, under the same id, to the view's.
 * Written out one call per word, so `lint:i18n` sees each key. */
const CORE_WORDS: Record<string, (t: Translator) => string> = {
    "answer-submit-label": (t) =>
        t("answer-submit-label", undefined, "Check Work"),
    "answer-submit-label-no-correctness": (t) =>
        t("answer-submit-label-no-correctness", undefined, "Submit Response"),
    "table-name": (t) => t("table-name", { parts: "unnumbered" }, "Table"),
    "figure-name": (t) => t("figure-name", { parts: "unnumbered" }, "Figure"),
    // A boolean's `text` (boolean.text, #3537).
    "boolean-true": (t) => t("boolean-true", undefined, "true"),
    "boolean-false": (t) => t("boolean-false", undefined, "false"),
    // A pagination's controls, a hint's title and a piecewise function's
    // cases (#5573).
    "paginator-previous": (t) => t("paginator-previous", undefined, "Previous"),
    "paginator-next": (t) => t("paginator-next", undefined, "Next"),
    "paginator-page": (t) => t("paginator-page", undefined, "Page"),
    "hint-title": (t) => t("hint-title", undefined, "Hint"),
    // What a solution is headed by where it has no title (solution.title).
    "section-name.solution": (t) =>
        t("section-name.solution", undefined, "Solution"),
    "section-name.given-answer": (t) =>
        t("section-name.given-answer", undefined, "Answer"),
    "piecewise-condition-if": (t) =>
        t("piecewise-condition-if", undefined, "if"),
    "piecewise-condition-or": (t) =>
        t("piecewise-condition-or", undefined, "or"),
    "piecewise-condition-otherwise": (t) =>
        t("piecewise-condition-otherwise", undefined, "otherwise"),
    // What an atom, an ion or an ionic compound of no element shows.
    "chemistry-invalid-symbol": (t) =>
        t("chemistry-invalid-symbol", undefined, "Invalid Chemical Symbol"),
    "chemistry-invalid-ionic-compound": (t) =>
        t(
            "chemistry-invalid-ionic-compound",
            undefined,
            "Invalid Ionic Compound",
        ),
};

/** The symbols, lower case, of the elements whose names the core takes
 * (`element-name.<symbol>`), and of those with an anion name of their own
 * (`element-anion-name.<symbol>`), for an atom's and an ion's `name`
 * (#5573). Each key is spelled out in the JavaScript core's
 * `chemistryWords.js`, where `lint:i18n` sees it. */
const ELEMENT_SYMBOLS = [
    "h",
    "he",
    "li",
    "be",
    "b",
    "c",
    "n",
    "o",
    "f",
    "ne",
    "na",
    "mg",
    "al",
    "si",
    "p",
    "s",
    "cl",
    "ar",
    "k",
    "ca",
    "sc",
    "ti",
    "v",
    "cr",
    "mn",
    "fe",
    "co",
    "ni",
    "cu",
    "zn",
    "ga",
    "ge",
    "as",
    "se",
    "br",
    "kr",
    "rb",
    "sr",
    "y",
    "zr",
    "nb",
    "mo",
    "tc",
    "ru",
    "rh",
    "pd",
    "ag",
    "cd",
    "in",
    "sn",
    "sb",
    "te",
    "i",
    "xe",
    "cs",
    "ba",
    "la",
    "ce",
    "pr",
    "nd",
    "pm",
    "sm",
    "eu",
    "gd",
    "tb",
    "dy",
    "ho",
    "er",
    "tm",
    "yb",
    "lu",
    "hf",
    "ta",
    "w",
    "re",
    "os",
    "ir",
    "pt",
    "au",
    "hg",
    "tl",
    "pb",
    "bi",
    "po",
    "at",
    "rn",
    "fr",
    "ra",
    "ac",
    "th",
    "pa",
    "u",
    "np",
    "pu",
    "am",
    "cm",
    "bk",
    "cf",
    "es",
    "fm",
    "md",
    "no",
    "lr",
    "rf",
    "db",
    "sg",
    "bh",
    "hs",
    "mt",
    "ds",
    "rg",
    "cn",
    "nh",
    "fl",
    "mc",
    "lv",
    "ts",
    "og",
];
const ANION_SYMBOLS = [
    "h",
    "c",
    "n",
    "o",
    "f",
    "p",
    "s",
    "cl",
    "br",
    "i",
    "at",
    "ts",
];

/** How `locale` writes a number, for the core's `<intComma>` (#3005): one of
 * ones, long enough to show each group's length, then the same negative
 * (`cells_core`'s `group_leading_number` reads them). */
function numberSamples(locale: string): string {
    return ["1111111.1", "-1111111.1"]
        .map((n) => formatDecimalString(locale, n))
        .join("\n");
}

/** English's, which the core has. */
const ENGLISH_NUMBERS = "1,111,111.1\n-1,111,111.1";

/** The parts of an automatic title the core asks a template for. */
const TITLE_PARTS = ["name", "number", "name-number"] as const;

/** The words of one load: the core's, by message id, and the bridge's, by
 * tag. In English, the core's are only `locale`, and how it writes numbers
 * where not as the core does, and the bridge's empty. */
export type CellsWords = {
    /** The language they are in. */
    locale: string;
    /** For the core's `words`: message id to rendered message. */
    core: Record<string, string>;
    /** For the bridge: a division's tag to its word, `feedback` to a
     * feedback's heading, and the core's own words by message id. */
    bridge: Record<string, string>;
    /** What renders a style's descriptions; none in English. */
    describe?: StyleDescriber;
};

/** The words of each language a nested `<document lang>` writes, by its
 * `lang` as written, in lower case (`cells_core`'s `nested_words`). */
export type NestedWords = Record<
    string,
    Pick<CellsWords, "core" | "bridge"> & { describe?: StyleDescriber }
>;

/** The root `<document>`'s `lang`. */
export function documentLang(dast: DastRoot): string | undefined {
    const document = dast.children.find(
        (child) => child.type === "element" && child.name === "document",
    );
    return document?.type === "element" ? langOf(document) : undefined;
}

/** A `<document>`'s `lang`, read as the core reads a primitive attribute:
 * one text child, its name in any case. */
function langOf(document: DastElement): string | undefined {
    const attributes = document.attributes ?? {};
    const name = Object.keys(attributes).find(
        (n) => n.toLowerCase() === "lang",
    );
    const children = name === undefined ? [] : attributes[name].children;
    if (children.length !== 1 || children[0].type !== "text") {
        return undefined;
    }
    return children[0].value.trim() || undefined;
}

/** Whether a template renders each placeholder at most once and holds no
 * other private-use character the core reserves; the core refuses one
 * that does not, and this keeps such a word from reaching it. */
function readable(text: string, template: boolean): boolean {
    const counts = new Map<string, number>();
    for (const c of text) {
        const code = c.codePointAt(0)!;
        if (code < 0xe000 || code > 0xe0ff) continue;
        if (!template || (c !== NAME && c !== NUMBER)) return false;
        counts.set(c, (counts.get(c) ?? 0) + 1);
    }
    return [...counts.values()].every((n) => n === 1);
}

/**
 * A translator over the catalogs the host sent, for `locale`'s chain, with
 * no English of its own: each word above carries its English. Built on
 * `@fluent/bundle` directly rather than `createTranslatorFromLocaleData`,
 * which bundles every English catalog (300 kB of diagnostics), as it looks
 * up a message: a key `id.attribute` names a message's attribute, and the
 * bundle formats under the locale with its numbering system pinned
 * (`intlLocale`).
 */
function catalogTranslator(
    locale: string,
    resources: Record<string, string>,
): Translator {
    const bundles: FluentBundle[] = [];
    for (const tag of negotiateLocales([locale], Object.keys(resources))) {
        const source = resources[tag];
        if (source === undefined) continue;
        const bundle = new FluentBundle(intlLocale(tag), {
            useIsolating: false,
        });
        bundle.addResource(new FluentResource(source));
        bundles.push(bundle);
    }
    return (key, args, fallback) => {
        const dot = key.indexOf(".");
        const id = dot === -1 ? key : key.slice(0, dot);
        const attribute = dot === -1 ? null : key.slice(dot + 1);
        for (const bundle of bundles) {
            const message = bundle.getMessage(id);
            const pattern =
                message === undefined
                    ? null
                    : attribute === null
                      ? message.value
                      : (message.attributes[attribute] ?? null);
            if (pattern !== null) return bundle.formatPattern(pattern, args);
        }
        return fallback ?? key;
    };
}

/**
 * The words for a document in `dast`'s language, from the catalogs in
 * `localeData`; in English, only the language, as the core and the bridge
 * hold English.
 */
export function cellsWords(
    dast: DastRoot,
    localeData: LocaleData | undefined,
): CellsWords {
    const locale = resolveDocumentLocale(
        documentLang(dast),
        localeData?.locale,
    );
    return wordsIn(locale, localeData);
}

/**
 * The words of each language a `<document lang>` inside another writes, by
 * that `lang`; none where there is no such document. Read off the DAST, which
 * holds the content of external references too.
 */
export function nestedWords(
    dast: DastRoot,
    localeData: LocaleData | undefined,
): NestedWords | undefined {
    let words: NestedWords | undefined;
    const visit = (node: DastRoot | DastElement, nested: boolean) => {
        for (const child of node.children) {
            if (child.type !== "element") continue;
            const isDocument = child.name === "document";
            const lang = isDocument && nested ? langOf(child) : undefined;
            if (lang !== undefined) {
                words ??= {};
                words[lang.toLowerCase()] ??= wordsIn(
                    resolveDocumentLocale(lang, localeData?.locale),
                    localeData,
                );
            }
            visit(child, nested || isDocument);
        }
    };
    visit(dast, false);
    return words;
}

/** The words of `locale`. */
function wordsIn(
    locale: string,
    localeData: LocaleData | undefined,
): CellsWords {
    // The language itself, which the core gives as the document's
    // `locale` (`$doc.locale`), in every language.
    const words: CellsWords = { locale, core: { locale }, bridge: {} };
    // Before English returns: Indian English groups in twos.
    const samples = numberSamples(locale);
    if (samples !== ENGLISH_NUMBERS) words.core["number-samples"] = samples;
    if (locale.split("-")[0].toLowerCase() === "en") return words;
    const t = catalogTranslator(locale, localeData?.resources ?? {});
    words.describe = styleDescriber(t);
    for (const [tag, word] of Object.entries(SECTION_NAMES)) {
        const text = word(t);
        if (readable(text, false)) {
            words.core[`section-name.${tag}`] = text;
            words.bridge[tag] = text;
        }
    }
    // A subsection is called a section, at every depth, as in the core.
    if (words.bridge.section !== undefined) {
        words.bridge.subsection = words.bridge.section;
        words.bridge.subsubsection = words.bridge.section;
    }
    for (const parts of TITLE_PARTS) {
        const template = t(
            "section-title-prefix",
            { parts, sectionName: NAME, sectionNumber: NUMBER },
            "",
        );
        if (template !== "" && readable(template, true)) {
            words.core[`section-title-prefix[${parts}]`] = template;
        }
    }
    for (const [id, word] of Object.entries(CORE_WORDS)) {
        const text = word(t);
        if (text !== "" && readable(text, false)) {
            words.core[id] = text;
            words.bridge[id] = text;
        }
    }
    // The chemistry tags' names, and the template of a metal's ion named
    // with its oxidation state (`cells_core`'s `chemistry`).
    for (const [prefix, symbols] of [
        ["element-name", ELEMENT_SYMBOLS],
        ["element-anion-name", ANION_SYMBOLS],
    ] as const) {
        for (const symbol of symbols) {
            const id = `${prefix}.${symbol}`;
            const text = t(id, undefined, "");
            if (text !== "" && readable(text, false)) words.core[id] = text;
        }
    }
    const oxidation = t(
        "ion-name-oxidation-state",
        { name: NAME, numeral: NUMBER },
        "",
    );
    if (oxidation !== "" && readable(oxidation, true)) {
        words.core["ion-name-oxidation-state[name-numeral]"] = oxidation;
    }
    for (const [tag, word] of Object.entries(BRIDGE_NAMES)) {
        words.bridge[tag] = word(t);
    }
    return words;
}
