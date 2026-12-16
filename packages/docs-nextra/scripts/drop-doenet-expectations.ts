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
 * example's code block. Run it before the plugins that wrap the examples, so
 * that the example is still a code block. The runner checks the
 * expectation's form when it finds the examples.
 */
export const dropDoenetExpectations: Plugin<void[], MdastRoot, MdastRoot> =
    function () {
        return (tree, file) => {
            const visit = (parent: { children?: any[] }) => {
                const children = parent.children;
                if (!Array.isArray(children)) return;
                for (let i = 0; i < children.length; i++) {
                    const node = children[i];
                    if (isExpectation(node)) {
                        const before = children[i - 1];
                        if (
                            before?.type !== "code" ||
                            !EXAMPLE_LANGUAGES.includes(before.lang)
                        ) {
                            const line = node.position?.start?.line ?? "?";
                            throw Error(
                                `${file?.path ?? "(a page)"}:${line}: an expectation (\`yaml expect\`) that doesn't follow an example: write it right after the example it is about`,
                            );
                        }
                        children.splice(i, 1);
                        i--;
                        continue;
                    }
                    visit(node);
                }
            };
            visit(tree);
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
