import { DastRoot, isDastElement, visit } from "@doenet/parser";
import { Plugin, unified } from "unified";

/** Mark every `<graph>` `renderer="prefigure"`. */
const addPrefigureRendererToGraphs: Plugin<[], DastRoot, DastRoot> = () => {
    return (tree) => {
        visit(tree, (node) => {
            if (!isDastElement(node) || node.name !== "graph") {
                return;
            }

            node.attributes.renderer = {
                type: "attribute",
                name: "renderer",
                children: [{ type: "text", value: "prefigure" }],
            };
        });
    };
};

/**
 * Add the `revealAll` attribute to all `cascade` elements so they render with everything visible.
 */
const addCascadeRevealAll: Plugin<[], DastRoot, DastRoot> = () => {
    return (tree) => {
        visit(tree, (node) => {
            if (!isDastElement(node) || node.name !== "cascade") {
                return;
            }

            node.attributes.revealAll = {
                type: "attribute",
                name: "revealAll",
                children: [{ type: "text", value: "true" }],
            };
        });
    };
};

/**
 * Prepare a document for PreTeXt export on the JavaScript core, which has no
 * flags for it: every `<graph>` is marked `renderer="prefigure"` and every
 * `<cascade>` `revealAll`. Only for the comparison with the cells core's
 * export: the package exports with the cells core alone.
 */
export function preprocessDastForPretext(dast: DastRoot): DastRoot {
    return unified()
        .use(addPrefigureRendererToGraphs)
        .use(addCascadeRevealAll)
        .runSync(dast) as DastRoot;
}
