import type { DastElement } from "../../types";
import { wrapInElement } from "./utils/lists";

/**
 * For each type a `<list>`'s literal `type` names, the tags of another type
 * written in it that the typed list it is made would leave out, though the
 * type's own tag reads them (LISTS-2.8, LISTS-2.10): a `<point>` in a list
 * of vectors, as `<vector><point>…</point></vector>` reads it, its
 * displacement. Any other entry of another type is read when the document
 * loads, as are references, whose type the parser can't tell.
 */
const WRAPPED: Readonly<Record<string, readonly string[]>> = {
    vector: ["point"],
};

/**
 * Sugar for a `<list>` with a literal `type` (LISTS-2.8): an entry that
 * isn't of that type is read as the type's own tag reads it, as if wrapped in
 * it. The typed list each `<list>` is made when the document loads reads
 * most such entries so already (`<list type="point"><math>(1,2)</math></list>`,
 * `<list type="math">$t</list>`); a component it would leave out is wrapped
 * here in the type's tag (`WRAPPED`): `<list type="vector"><point>(1,2)</point></list>`
 * is `<list type="vector"><vector><point>(1,2)</point></vector></list>`. A
 * reference of that type, whose type the parser can't tell, each core
 * converts when the document loads.
 *
 * A component written in a list is an entry of its own (`splitListItems`),
 * so it is wrapped alone, and the text and references around it are kept as
 * written. The wrapper has the position of what it wraps, so a diagnostic
 * about it marks what the author wrote. A list with no such entry is left
 * exactly as written.
 */
export function listSugar(node: DastElement) {
    if (node.name !== "list") {
        // This should be unreachable
        throw Error("List sugar can only be applied to a `<list>`");
    }
    const typeAttribute = node.attributes.type;
    if (
        !typeAttribute ||
        typeAttribute.children.length !== 1 ||
        typeAttribute.children[0].type !== "text"
    ) {
        return;
    }
    // a type in another letter case is applied by the core, with a warning
    // (TYPES-2.5), so is read here too
    const type = typeAttribute.children[0].value.trim().toLowerCase();
    const wrapped = Object.hasOwn(WRAPPED, type) ? WRAPPED[type] : [];
    if (
        !node.children.some(
            (child) => child.type === "element" && wrapped.includes(child.name),
        )
    ) {
        return;
    }
    node.children = node.children.map((child) =>
        child.type === "element" && wrapped.includes(child.name)
            ? wrapInElement(type, [child], node.source_doc)
            : child,
    );
}
