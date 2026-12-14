import { Plugin } from "unified";
import {
    DastRoot,
    TYPED_LIST_TAGS,
    isDastElement,
    isTypedListTag,
    visit,
} from "@doenet/parser";

/**
 * Write each typed list tag (`<mathList>`, `<pointList>`, …), whether the
 * author wrote it or an earlier pass made it, as the `<list>` of its type
 * (`TYPED_LIST_TAGS`), as the v0.7 parser reads it: `<mathList>` is
 * `<list type="math">`, and a `copy` of one `<list type="math" copy="…">`.
 * An extend takes its type from its source and can't be given one
 * (REFERENCES-1.9), so `<mathList extend="$l">` is `<list extend="$l">`.
 *
 * It runs last, so that every pass before it can still read the type a typed
 * tag names (`upgradeCollectElement` reads the list a `<collect>` is written
 * in).
 */
export const upgradeTypedListTags: Plugin<[], DastRoot, DastRoot> = () => {
    return (tree) => {
        visit(tree, (node) => {
            if (!isDastElement(node) || !isTypedListTag(node.name)) {
                return;
            }
            const type = TYPED_LIST_TAGS[node.name];
            const keys = Object.keys(node.attributes);
            const isExtend = keys.some((key) => key.toLowerCase() === "extend");
            const typeKey = keys.find((key) => key.toLowerCase() === "type");
            if (typeKey !== undefined) {
                delete node.attributes[typeKey];
            }
            node.name = "list";
            if (!isExtend) {
                node.attributes = {
                    type: {
                        type: "attribute",
                        name: "type",
                        children: [{ type: "text", value: type }],
                    },
                    ...node.attributes,
                };
            }
        });
    };
};
