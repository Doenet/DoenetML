/**
 * The DAST's nodes by the cells core's ids: a module that imports nothing,
 * so a main thread (a viewer's click to the source, #3163) can map a
 * diagnostic's or an element's node to its place in the source without
 * the worker's code or the core's wasm (`@doenet/doenetml-core/dast-nodes`).
 */

/** The DAST's nodes, by the id the cells core's loader gives each
 * (`cells-core/src/dast/json.rs`): the root is 0, and every other node is
 * numbered after its contents, in the order the JSON lists them (a macro's
 * index expressions, an element's attributes' children, its children),
 * an element's attributes first, as the binary encoder writes them. */
export function dastNodes(root: any): any[] {
    const out: any[] = [root];
    const field = (o: any, key: string, f: (v: any) => void) => {
        if (o && typeof o === "object" && o[key] !== undefined) f(o[key]);
    };
    const nodes = (list: any) => {
        if (Array.isArray(list)) for (const n of list) node(n);
    };
    const node = (n: any) => {
        // An element's attributes before its children, whichever the
        // object lists first, as the binary encoder writes them
        // (`cdast-encode.mjs`): a `<case>` the normalizer makes lists its
        // children first (#4346).
        const entries = Object.entries(n).sort(
            ([a], [b]) =>
                Number(a !== "attributes") - Number(b !== "attributes"),
        );
        for (const [key, v] of entries) {
            if (v === undefined) continue;
            if (key === "path" && Array.isArray(v)) {
                for (const part of v)
                    field(part, "index", (index) => {
                        if (Array.isArray(index))
                            for (const i of index) field(i, "value", nodes);
                    });
            } else if (key === "attributes" && v && typeof v === "object") {
                for (const attr of Object.values(v))
                    field(attr, "children", nodes);
            } else if (key === "children") {
                nodes(v);
            } else if (key === "input" && n.type === "function") {
                if (Array.isArray(v)) for (const arg of v) nodes(arg);
            }
        }
        // A function macro, `$$f(a, b)`, is read as the `<evaluate>` it
        // stands for: a macro of its path, a comma between two arguments,
        // then the element, each at the function macro's position.
        if (n.type === "function") {
            const args = Array.isArray(n.input) ? n.input.length : 0;
            for (let k = 0; k < Math.max(args, 1); k++) out.push(n);
        }
        out.push(n);
    };
    field(root, "children", nodes);
    return out;
}
