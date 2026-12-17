/**
 * The typed list tags, each with the `type` of the `<list>` it is rewritten
 * to (LISTS-1.8: `<list>` is the tag for every list). `<tupleList>` has no
 * type of its own: it is a list of maths whose text is split by the rule for
 * lists, as a list of maths is, so it becomes `type="math"`.
 *
 * The parser's normalization rewrites each of them, with a deprecation
 * warning (`dast-normalize/deprecations.ts`), and the language server reports
 * the same warning and offers the same rewrite as a quick fix.
 *
 * They are here on their own, with `isTypedListTag`, as the parser's
 * `typed-list-tags` entry: the cells worker reads them, and the main entry
 * would bring the whole parser into its bundle (`./typed-list-tags.ts`
 * re-exports them).
 */
export const TYPED_LIST_TAGS: Readonly<Record<string, string>> = {
    mathList: "math",
    numberList: "number",
    textList: "text",
    booleanList: "boolean",
    pointList: "point",
    vectorList: "vector",
    intervalList: "interval",
    tupleList: "math",
};

/** Whether `name` is a typed list tag, rewritten to `<list type>`. */
export function isTypedListTag(name: string): boolean {
    return Object.hasOwn(TYPED_LIST_TAGS, name);
}
