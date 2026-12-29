/**
 * The flat DAST's types as the worker interface carries them
 * (`DoenetCoreWorker`, `HeadlessCore`), with no imports: the cells worker
 * (`./cells/flatDast`, which turns the core API's tree into them) and the
 * worker's main project (`CoreWorker`'s `ElementData`) both read them, and
 * `src/cells` is a project of its own that the main one doesn't see.
 */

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
