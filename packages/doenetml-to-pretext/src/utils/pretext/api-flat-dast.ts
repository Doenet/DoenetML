import type { FlatDastRoot } from "@doenet/doenetml-worker";

/** The flat DAST the core API gives (`@doenet/doenetml-core`'s
 * `getFlatDast`, ADR 0120): its elements by id, each without
 * `attributes`, with its `writable` props. Declared here so this package
 * doesn't depend on the core. */
export type ApiFlatDast = {
    children: unknown[];
    elements: Record<
        number | string,
        | {
              type: "element";
              name: string;
              children: unknown[];
              data: {
                  id: number;
                  props: Record<string, unknown>;
                  [key: string]: unknown;
              };
          }
        | { type: "error"; message: string; data: { id: number } }
    >;
};

/**
 * The core API's flat DAST as the PreTeXt renderers read one: its elements
 * in an array by id, each with the (empty) `attributes` the current core's
 * elements carry, and without the API's `writable`, which nothing printed
 * reads. The renderers already read the element names and props the API
 * sends (the prototype viewer's).
 */
export function fromApiFlatDast(flat: ApiFlatDast): FlatDastRoot {
    const elements: unknown[] = [];
    for (const [id, element] of Object.entries(flat.elements)) {
        if (element.type === "element") {
            const { writable: _writable, ...data } = element.data;
            elements[Number(id)] = { ...element, attributes: {}, data };
        } else {
            elements[Number(id)] = element;
        }
    }
    return {
        type: "root",
        children: flat.children,
        elements,
    } as unknown as FlatDastRoot;
}
