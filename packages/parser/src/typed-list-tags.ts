import { toXml } from "./dast-to-xml/dast-util-to-xml";
import type { DastNodes } from "./types";

export { TYPED_LIST_TAGS, isTypedListTag } from "./typed-list-tag-names";
import { TYPED_LIST_TAGS } from "./typed-list-tag-names";

/**
 * The deprecation warning for a typed list tag, `<tag>`, rewritten to a
 * `<list>`: with `type` the tag's own, or, for an extend, with none, since
 * an extend takes its type from its source (REFERENCES-1.9). `extendSource`
 * is the extend's target as written (`$g`), or `undefined` when the tag has
 * no `extend`. An extend of something that isn't a list doesn't make one, so
 * the warning for an extend also says how to make a list of the tag's type
 * from its target: `<list type="math">$g</list>`.
 */
export function typedListTagDeprecation(
    tag: string,
    extendSource: string | undefined,
) {
    const type = TYPED_LIST_TAGS[tag];
    const isExtend = extendSource !== undefined;
    const source = extendSource ?? "";
    return {
        code: "doenet-w0267" as const,
        message: isExtend
            ? `[deprecation] \`<${tag}>\` is deprecated; use \`<list>\` instead, which takes its type from the list it extends. To make a list from something that isn't a list, write \`<list type="${type}">${source}</list>\`.`
            : `[deprecation] \`<${tag}>\` is deprecated; use \`<list type="${type}">\` instead.`,
        args: {
            tag,
            type,
            extend: isExtend ? "true" : "false",
            ...(isExtend ? { source } : {}),
        },
    };
}

/**
 * The target of an `extend` attribute, as written: the text of its value,
 * trimmed (`$g`).
 */
export function extendSourceText(attribute: { children: unknown[] }): string {
    return toXml(attribute.children as DastNodes[]).trim();
}
