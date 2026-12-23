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

/** What of the core API (`@doenet/doenetml-core`'s `DoenetCore`, ADR
 * 0120) the export uses, declared here so this package doesn't depend on
 * the core: a document loaded from source with the viewer flags, and its
 * flat DAST. */
export type ApiCore = {
    createDocument(): {
        load(input: {
            source: string;
            variantIndex?: number;
            flags?: Record<string, unknown>;
        }): { ok: boolean; diagnostics?: { message: string }[] };
        getFlatDast(): ApiFlatDast;
        dispose(): void;
    };
};

/**
 * An element's children, as the renderers read them. The API sends a
 * footnote's text as its `text` prop, with no children (the viewer shows
 * it as a tooltip); the current core sends it as its child too, which the
 * export prints inside `<fn>`.
 */
function childrenOf(element: {
    name: string;
    children: unknown[];
    data: { props: Record<string, unknown> };
}): unknown[] {
    const text = element.data.props.text;
    if (
        element.name === "footnote" &&
        element.children.length === 0 &&
        typeof text === "string"
    ) {
        return [text];
    }
    return element.children;
}

/**
 * An element's name, as the renderers read it. The API sends a spreadsheet
 * as the `tabular` the viewer draws, with the spreadsheet's grid in its
 * `cells` prop; the export prints a spreadsheet from that grid, so it gets
 * the current core's `spreadsheet` name back.
 */
function nameOf(element: {
    name: string;
    data: { props: Record<string, unknown> };
}): string {
    if (element.name === "tabular" && Array.isArray(element.data.props.cells)) {
        return "spreadsheet";
    }
    // A given answer, which the viewer draws as a solution named "Answer",
    // is exported as PreTeXt's `<answer>`.
    if (
        element.name === "solution" &&
        element.data.props.sectionName === "Answer"
    ) {
        return "givenAnswer";
    }
    return element.name;
}

/**
 * The core API's flat DAST as the PreTeXt renderers read one: its elements
 * in an array by id, each with the (empty) `attributes` the current core's
 * elements carry, and without the API's `writable`, which nothing printed
 * reads. The renderers already read the element names and props the API
 * sends (the prototype viewer's).
 *
 * An error box, which the API sends as an entry of type `error`, becomes
 * the `_error` element the current core sends in its place, which the
 * export prints where it stands (`<_error />`); an entry of type `error`
 * would stop the whole export.
 */
export function fromApiFlatDast(flat: ApiFlatDast): FlatDastRoot {
    const elements: unknown[] = [];
    for (const [id, element] of Object.entries(flat.elements)) {
        if (element.type === "element") {
            const { writable: _writable, ...data } = element.data;
            elements[Number(id)] = {
                ...element,
                name: nameOf(element),
                attributes: {},
                data,
                children: childrenOf(element),
            };
        } else {
            elements[Number(id)] = {
                type: "element",
                name: "_error",
                attributes: {},
                children: [],
                data: {
                    id: element.data.id,
                    props: { message: element.message },
                },
            };
        }
    }
    // A document's title, which the cells view sends as a prop and leaves
    // out of the children (as a section's, since 471f025e1), goes back to
    // the front of its children, where the export reads it as the current
    // core sends it.
    for (const element of elements as any[]) {
        const title =
            element?.name === "document" && element.data?.props?.title;
        if (typeof title !== "number") continue;
        const has = element.children.some(
            (c: unknown) => typeof c === "object" && (c as any)?.id === title,
        );
        if (!has) {
            element.children = [
                { id: title, annotation: "original" },
                ...element.children,
            ];
        }
    }
    // A list or a composite the viewer draws in text as a span of its own
    // says what it wraps (`wraps`, #4042): PreTeXt has no span, so its
    // children stand in its place, as the current core splices them. An
    // author's `<span>` says nothing of the kind and is kept.
    const splice = (children: unknown[]): unknown[] =>
        children.flatMap((c) => {
            const id =
                typeof c === "object" && c !== null
                    ? (c as { id?: unknown }).id
                    : undefined;
            const wrapper =
                typeof id === "number" ? (elements[id] as any) : undefined;
            if (wrapper?.data?.props?.wraps === undefined) {
                return [c];
            }
            return splice(wrapper.children);
        });
    for (const element of elements as any[]) {
        if (element && Array.isArray(element.children)) {
            element.children = splice(element.children);
        }
    }
    return {
        type: "root",
        children: splice(flat.children),
        elements,
    } as unknown as FlatDastRoot;
}
