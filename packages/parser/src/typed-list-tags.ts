/**
 * The typed list tags, each with the `type` of the `<list>` it is rewritten
 * to (LISTS-1.8: `<list>` is the tag for every list). `<tupleList>` has no
 * type of its own: it is a list of maths whose text is split by the rule for
 * lists, as a list of maths is, so it becomes `type="math"`.
 *
 * The parser's normalization rewrites each of them, with a deprecation
 * warning (`dast-normalize/deprecations.ts`), and the language server reports
 * the same warning and offers the same rewrite as a quick fix.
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

/**
 * The deprecation warning for a typed list tag, `<tag>`, rewritten to a
 * `<list>`: with `type` the tag's own, or with none for an extend, which
 * takes its type from its source (REFERENCES-1.9).
 */
export function typedListTagDeprecation(tag: string, isExtend: boolean) {
    const type = TYPED_LIST_TAGS[tag];
    return {
        code: "doenet-w0267" as const,
        message: isExtend
            ? `[deprecation] \`<${tag}>\` is deprecated; use \`<list>\` instead, which takes its type from the list it extends.`
            : `[deprecation] \`<${tag}>\` is deprecated; use \`<list type="${type}">\` instead.`,
        args: { tag, type, extend: isExtend ? "true" : "false" },
    };
}
