import type { FlatDastRoot } from "@doenet/doenetml-worker";

/** The tree the core API gives (`@doenet/doenetml-core`'s `getTree`, ADR
 * 0120): its root, the document element, and its elements by id, each
 * without `attributes`, with its `writable` properties. Declared here so
 * this package doesn't depend on the core. */
export type ApiTree = {
    root: number;
    elements: Record<
        number | string,
        | {
              kind: "component";
              id: number;
              type: string;
              properties: Record<string, unknown>;
              children: (string | number)[];
              [key: string]: unknown;
          }
        | { kind: "error"; id: number; message: string }
    >;
};

/** An element as the renderers read it (the flat DAST's). */
type RenderedElement = {
    type: "element";
    name: string;
    children: unknown[];
    data: {
        id: number;
        props: Record<string, unknown>;
        [key: string]: unknown;
    };
};

/** A child of the API's (text, or an element's id) as the renderers read
 * it. */
function renderedChild(c: string | number): unknown {
    return typeof c === "number" ? { id: c, annotation: "original" } : c;
}

/** What of the core API (`@doenet/doenetml-core`'s `DoenetCore`, ADR
 * 0120) the export uses, declared here so this package doesn't depend on
 * the core: a document loaded from source with the viewer flags, and its
 * tree. */
export type ApiCore = {
    createDocument(): {
        load(input: {
            source: string;
            variantIndex?: number;
            flags?: Record<string, unknown>;
        }): { ok: boolean; diagnostics?: { message: string }[] };
        getTree(): ApiTree;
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
 * The core API's tree as the PreTeXt renderers read a flat DAST: its
 * elements in an array by id, each named by its type and with the (empty)
 * `attributes` the current core's elements carry, its properties as its
 * `props`, and without the API's `writable`, which nothing printed reads.
 * The renderers already read the element names and props the API sends
 * (the prototype viewer's).
 *
 * An error box, which the API sends as an element of kind `error`, becomes
 * the `_error` element the current core sends in its place, which the
 * export prints where it stands (`<_error />`); an entry of type `error`
 * would stop the whole export.
 */
export function fromApiTree(tree: ApiTree): FlatDastRoot {
    const elements: unknown[] = [];
    for (const [id, element] of Object.entries(tree.elements)) {
        if (element.kind === "component") {
            const {
                kind: _kind,
                type,
                id: elementId,
                properties,
                children,
                writable: _writable,
                ...rest
            } = element;
            const rendered: RenderedElement = {
                type: "element",
                name: type,
                children: children.map(renderedChild),
                data: { id: elementId, ...rest, props: properties },
            };
            elements[Number(id)] = {
                ...rendered,
                name: nameOf(rendered),
                attributes: {},
                children: childrenOf(rendered),
            };
        } else {
            elements[Number(id)] = {
                type: "element",
                name: "_error",
                attributes: {},
                children: [],
                data: {
                    id: element.id,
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
        children: splice(
            tree.elements[tree.root] !== undefined
                ? [renderedChild(tree.root)]
                : [],
        ),
        elements,
    } as unknown as FlatDastRoot;
}
