/**
 * The core API's tree (ADR 0120, amendment A1–A4) as the flat DAST the
 * worker interface carries (`DoenetCoreWorker`, `HeadlessCore`), which the
 * JavaScript and Rust cores share and the prototype renders. The API names
 * things from the consumer's side; the worker interface keeps the flat
 * DAST's names until its consumers move onto the API's types. This is the
 * one place the two meet.
 */
import type {
    Child,
    Element,
    ElementChange,
    Tree,
    EditableProperty,
} from "../../../doenetml-core/src/index";

/** A child as the flat DAST has it: text, or a reference to an element. */
export type FlatDastChild =
    string | { id: number; annotation: "original" | "duplicate" };

/** A writable property as the flat DAST names it. */
export type FlatDastWritable = {
    prop: string;
    items?: number[];
    whole?: false;
};

/** An element as the flat DAST has it. */
export type FlatDastNode =
    | {
          type: "element";
          name: string;
          children: FlatDastChild[];
          data: {
              id: number;
              htmlId?: string;
              node?: number;
              props: Record<string, unknown>;
              writable: FlatDastWritable[];
          };
      }
    | {
          type: "error";
          message: string;
          /** As the flat DAST has always named it, unlike its other
           * fields (the prototype's `error.tsx` reads it). */
          error_type?: "error" | "warning";
          children?: FlatDastChild[];
          code?: string;
          args?: Record<string, unknown>;
          data: {
              id: number;
              position?: unknown;
              node?: number;
              htmlId?: string;
          };
      };

/** A change to an element as the flat DAST has it. */
export type FlatDastUpdate = {
    newFlatDastElement?: FlatDastNode;
    newChildren?: FlatDastChild[];
    changedState?: Record<string, unknown>;
    writable?: FlatDastWritable[];
};

/** The whole flat DAST: the root's children and the elements by id. */
export type FlatDastTree = {
    children: FlatDastChild[];
    elements: Record<number, FlatDastNode>;
};

export function flatDastChild(child: Child): FlatDastChild {
    return typeof child === "string"
        ? child
        : { id: child, annotation: "original" };
}

function flatDastWritable(w: EditableProperty): FlatDastWritable {
    return {
        prop: w.property,
        ...(w.items !== undefined ? { items: w.items } : {}),
        ...(w.whole === false ? { whole: false as const } : {}),
    };
}

/** An element of the API's tree as the flat DAST has it. */
export function flatDastNode(e: Element): FlatDastNode {
    if (e.kind === "component") {
        return {
            type: "element",
            name: e.type,
            children: e.children.map(flatDastChild),
            data: {
                id: e.id,
                ...(e.htmlId !== undefined ? { htmlId: e.htmlId } : {}),
                ...(e.node !== undefined ? { node: e.node } : {}),
                props: e.properties,
                writable: e.editableProperties.map(flatDastWritable),
            },
        };
    }
    // The API's error box may carry its diagnostic's code and args
    // (`CellsDocument._positionErrors`), which go along.
    const { code, args } = e as {
        code?: string;
        args?: Record<string, unknown>;
    };
    return {
        type: "error",
        message: e.message,
        // The flat DAST names a warning; an error is its default.
        ...(e.severity === "warning" ? { error_type: "warning" as const } : {}),
        ...(e.children && e.children.length > 0
            ? { children: e.children.map(flatDastChild) }
            : {}),
        ...(code !== undefined ? { code } : {}),
        ...(args !== undefined ? { args } : {}),
        data: {
            id: e.id,
            ...(e.position !== undefined ? { position: e.position } : {}),
            ...(e.node !== undefined ? { node: e.node } : {}),
            ...(e.htmlId !== undefined ? { htmlId: e.htmlId } : {}),
        },
    };
}

/** A change of the API's as the flat DAST's update. */
export function flatDastUpdate(change: ElementChange): FlatDastUpdate {
    if ("element" in change) {
        return { newFlatDastElement: flatDastNode(change.element) };
    }
    return {
        ...(change.children !== undefined
            ? { newChildren: change.children.map(flatDastChild) }
            : {}),
        ...(change.properties !== undefined
            ? { changedState: change.properties }
            : {}),
        ...(change.editableProperties !== undefined
            ? { writable: change.editableProperties.map(flatDastWritable) }
            : {}),
    };
}

/** The API's tree as the flat DAST: the root's one child is the document
 * element. */
export function flatDastTree(tree: Tree): FlatDastTree {
    const elements: Record<number, FlatDastNode> = {};
    for (const e of Object.values(tree.elements)) {
        elements[e.id] = flatDastNode(e);
    }
    return {
        children:
            tree.elements[tree.root] !== undefined
                ? [flatDastChild(tree.root)]
                : [],
        elements,
    };
}

/** The API's changes as the flat DAST's updates, by element id. */
export function flatDastUpdates(
    changes: { elements: Record<number, ElementChange> } | undefined,
): Record<number, FlatDastUpdate> {
    const out: Record<number, FlatDastUpdate> = {};
    for (const [id, change] of Object.entries(changes?.elements ?? {})) {
        out[Number(id)] = flatDastUpdate(change);
    }
    return out;
}
