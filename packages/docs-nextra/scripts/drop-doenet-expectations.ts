import { Plugin } from "unified";
import { Root as MdastRoot } from "mdast";

/** The languages of the code blocks the docs render as DoenetML examples. */
const EXAMPLE_LANGUAGES = [
    "doenet-example",
    "doenet-editor",
    "doenet-editor-horiz",
    "doenet-viewer",
];

/**
 * Drops each docs example's expectation from the page: a code block whose
 * info string is `yaml expect`, right after its example, says what the page
 * says the example shows, for the docs-example runner to check
 * (`packages/doenetml-worker-javascript/src/test/docsExamples/`). It shows
 * readers nothing.
 *
 * Throws, naming the file and line, on an expectation that doesn't follow an
 * example: the block before it, among the same parent's children, must be an
 * example's code block (not another expectation, so an example has one). Run it before the plugins that wrap the examples, so
 * that the example is still a code block. The runner checks the
 * expectation's form when it finds the examples.
 *
 * Also drops the blocks from the page's source text (`file.value`), which
 * Nextra exports as the page's `sourceCode` for its "Copy page" button.
 * The nodes keep their positions in the file as written, so the lines and
 * columns of later errors stay right; an offset no longer indexes
 * `file.value` past a cut, so a later plugin must not slice it by offsets.
 */
export const dropDoenetExpectations: Plugin<void[], MdastRoot, MdastRoot> =
    function () {
        return (tree, file) => {
            const dropped: [number, number][] = [];
            const visit = (parent: { children?: any[] }) => {
                const children = parent.children;
                if (!Array.isArray(children)) return;
                // The sibling before `node` as written, a dropped block
                // included, so a second block after one example throws.
                let before: any = undefined;
                for (let i = 0; i < children.length; i++) {
                    const node = children[i];
                    const previous = before;
                    before = node;
                    if (isExpectation(node)) {
                        if (
                            previous?.type !== "code" ||
                            !EXAMPLE_LANGUAGES.includes(previous.lang)
                        ) {
                            const line = node.position?.start?.line ?? "?";
                            throw Error(
                                `${file?.path ?? "(a page)"}:${line}: an expectation (\`yaml expect\`) that doesn't follow an example: write it right after the example it is about`,
                            );
                        }
                        const start = node.position?.start?.offset;
                        const end = node.position?.end?.offset;
                        if (
                            typeof start === "number" &&
                            typeof end === "number"
                        ) {
                            dropped.push([start, end]);
                        }
                        children.splice(i, 1);
                        i--;
                        continue;
                    }
                    visit(node);
                }
            };
            visit(tree);
            if (dropped.length > 0 && typeof file?.value === "string") {
                file.value = withoutRanges(file.value, dropped);
            }
        };
    };

function isExpectation(node: any) {
    return (
        node?.type === "code" &&
        node.lang === "yaml" &&
        typeof node.meta === "string" &&
        node.meta.trim() === "expect"
    );
}

/** `text` without each range `[start, end)` of `ranges` (in order, not
 * overlapping), each with the blank lines and indentation before it, so the
 * example's closing fence is followed by what followed the block. */
function withoutRanges(text: string, ranges: [number, number][]) {
    let out = "";
    let kept = 0;
    for (const [start, end] of ranges) {
        let from = start;
        while (from > kept && /\s/.test(text[from - 1])) from--;
        out += text.slice(kept, from);
        kept = end;
    }
    return out + text.slice(kept);
}
