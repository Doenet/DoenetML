import type { Diagnostic, TextEdit } from "vscode-languageserver/browser";
import {
    TYPED_LIST_TAGS,
    isTypedListTag,
    visit,
    type DastElement,
} from "@doenet/parser";
import type { AutoCompleter } from "..";

/** A quick fix for one typed list tag: its title and its edits. */
export type TypedListTagFix = {
    title: string;
    /** The written tag, `mathList`, … */
    tag: string;
    /** The whole element, where its deprecation warning (`doenet-w0267`) is. */
    range: Diagnostic["range"];
    edits: TextEdit[];
};

/**
 * Quick fixes that rewrite each typed list tag (`<mathList>`, `<pointList>`,
 * …) whose element overlaps the source offsets `start` to `end` to the
 * `<list>` the parser rewrites it to (`TYPED_LIST_TAGS`): `<mathList>` to
 * `<list type="math">`, with the closing tag renamed too. An extend takes its
 * type from its source, and `type` on it is an error (REFERENCES-1.9), so
 * `<mathList extend="$ml">` becomes `<list extend="$ml">`. A `type` written
 * on the typed tag, which it never took, gives way to the tag's own.
 */
export function getTypedListTagFixes(
    this: AutoCompleter,
    start = 0,
    end = Infinity,
): TypedListTagFix[] {
    const source = this.sourceObj.source;
    const fixes: TypedListTagFix[] = [];
    const range = (from: number, to: number) => ({
        start: this.sourceObj.offsetToLSPPosition(from),
        end: this.sourceObj.offsetToLSPPosition(to),
    });

    visit(this.sourceObj.dast, (node) => {
        if (node.type !== "element" || !isTypedListTag(node.name)) {
            return;
        }
        const element = node as DastElement;
        const elementStart = element.position?.start.offset;
        const elementEnd = element.position?.end.offset;
        if (
            elementStart == null ||
            elementEnd == null ||
            elementEnd < start ||
            elementStart > end ||
            source.slice(
                elementStart + 1,
                elementStart + 1 + node.name.length,
            ) !== node.name
        ) {
            return;
        }
        const tag = node.name;
        const type = TYPED_LIST_TAGS[tag];
        const attributeKeys = Object.keys(element.attributes);
        const isExtend = attributeKeys.some(
            (a) => a.toLowerCase() === "extend",
        );
        const typeKey = attributeKeys.find((a) => a.toLowerCase() === "type");
        const typeAttribute =
            typeKey === undefined ? undefined : element.attributes[typeKey];
        const newType = isExtend ? "" : ` type="${type}"`;

        const nameStart = elementStart + 1;
        const edits: TextEdit[] = [
            {
                range: range(nameStart, nameStart + tag.length),
                newText: "list",
            },
        ];
        const typeStart = typeAttribute?.position?.start.offset;
        const typeEnd = typeAttribute?.position?.end.offset;
        if (typeStart != null && typeEnd != null) {
            // replaced where it is written, with the blank before it if it
            // is removed
            const blankBefore = /\s/.test(source[typeStart - 1] ?? "") ? 1 : 0;
            edits.push({
                range: range(typeStart - blankBefore, typeEnd),
                newText: newType,
            });
        } else if (newType) {
            edits.push({
                range: range(nameStart + tag.length, nameStart + tag.length),
                newText: newType,
            });
        }
        // the closing tag, if it is written: after the last child, so that
        // an unclosed element's last child, closed with the same tag
        // (`<mathList>1 <mathList>2</mathList>`), keeps its own. An error
        // child doesn't count: a closing tag with no `>`
        // (`<mathList>1</mathList`) is one, and still closes the element.
        const afterChildren = Math.max(
            elementStart,
            ...element.children
                .filter((child) => child.type !== "error")
                .map((child) => child.position?.end.offset ?? elementStart),
        );
        const written = source.slice(afterChildren, elementEnd);
        const closeAt = written.lastIndexOf(`</${tag}`);
        if (!written.endsWith("/>") && closeAt >= 0) {
            const closeNameStart = afterChildren + closeAt + 2;
            edits.push({
                range: range(closeNameStart, closeNameStart + tag.length),
                newText: "list",
            });
        }

        fixes.push({
            title: isExtend
                ? `Rewrite \`<${tag}>\` as \`<list>\``
                : `Rewrite \`<${tag}>\` as \`<list type="${type}">\``,
            tag,
            range: range(elementStart, elementEnd),
            edits,
        });
    });
    return fixes;
}
