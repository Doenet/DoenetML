/**
 * A `<conditionalContent>` and a `<select>` written to pick one are not
 * collections (CHOICES-1.8, LISTS-1.3, LISTS-2.4): each stands for what it shows, so an
 * index after one reaches into what its case or pick holds, as after a
 * `<group>` of one. `$cc[2]` of a case holding `<math>(1,2)</math>` is `2`,
 * and `$cc[1]` never names the case itself.
 *
 * The resolver passes an index after one to what it shows once it has
 * expanded (`branch_kind` in Rust's `resolve`). Before that, as the document
 * loads, it stops at the container with the index left unresolved, and the
 * load-time checks read what is left as a path from the container, where an
 * index selected the case or the pick (`$cc[1]`, `$s[1][2]`). So that they
 * read the index as the resolver will, an index right after one is read
 * here as one after its shown case or pick: `[k]` as `[1][k]`. The `[1]`
 * added is marked `shown`, has no position, and is never quoted: what is
 * reported quotes the reference as written (`originalPath`).
 *
 * Which `<select>` picks one is read by the one definition of a
 * one-shown-thing at load (`isOneShownThingAtLoad`, CHOICES-1.8):
 * `numToSelect` left out or written as `1`, and, on a copy that doesn't
 * write one, as the one it copies picks, through a chain of copies.
 *
 * Runs after sugar and before the type checks at load. The function it
 * returns puts each path back as the resolver left it, once those checks
 * have run, so that what runs with the document resolves the reference as
 * it was written.
 */
import type { SerializedComponent } from "./types";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import { unwrapSource } from "./convertNormalizedDast";
import { isOneShownThingAtLoad, literalText } from "./oneShownAtLoad";

/** The index added before an index after a one-shown-thing. */
export const SHOWN_INDEX = { value: ["1"], shown: true };

/** Whether `index`, an index of a path, is {@link SHOWN_INDEX}. */
export function isShownIndex(index: any): boolean {
    return index?.shown === true;
}

/**
 * Whether the component `node` (or the one a `_copy` makes) is a
 * one-shown-thing the resolver stops at with an index left unresolved: a
 * `<conditionalContent>` or a `<select>` that picks one, by the one
 * definition (`isOneShownThingAtLoad`, CHOICES-1.8), also written with
 * `copy` or `extend`. Another chooser that picks one makes a list of values,
 * whose index the worker reads into its one value as it runs
 * (`intoOnePickValue`).
 */
function showsOne(
    node: SerializedComponent,
    componentAt: (idx: number) => SerializedComponent | undefined,
    componentInfoObjects: ComponentInfoObjects,
): boolean {
    const type =
        node.componentType === "_copy"
            ? literalText(node.attributes?._createComponentOfType)
            : node.componentType;
    return (
        (type === "conditionalContent" || type === "select") &&
        isOneShownThingAtLoad(node, componentAt, componentInfoObjects)
    );
}

/**
 * Read an index right after a `<conditionalContent>` or a one-pick
 * `<select>`, in each reference of `serializedComponents`, as one after
 * its shown case or pick (see the file's comment). Returns the function
 * that puts each path back.
 */
export function readIndexIntoWhatIsShownAtLoad(
    serializedComponents: (SerializedComponent | string)[],
    componentInfoObjects: ComponentInfoObjects,
): () => void {
    const byIdx = new Map<number, SerializedComponent>();
    const references: SerializedComponent[] = [];

    function collect(components: (SerializedComponent | string)[]) {
        for (const component of components) {
            if (typeof component !== "object" || component === null) {
                continue;
            }
            byIdx.set(component.componentIdx, component);
            const created = (component.attributes?._createComponentIdx as any)
                ?.primitive?.value;
            if (typeof created === "number" && !byIdx.has(created)) {
                byIdx.set(created, component);
            }
            if (component.extending) {
                references.push(component);
                const extending: any = unwrapSource(component.extending as any);
                for (const part of extending?.originalPath ?? []) {
                    for (const index of part.index ?? []) {
                        collect(index.value ?? []);
                    }
                }
            }
            for (const attribute of Object.values(component.attributes ?? {})) {
                const attr: any = attribute;
                if (attr.type === "component" && attr.component) {
                    collect([attr.component]);
                } else if (Array.isArray(attr.children)) {
                    collect(attr.children);
                }
            }
            collect(component.children ?? []);
        }
    }
    collect(serializedComponents);

    const restore: (() => void)[] = [];
    for (const reference of references) {
        const ref: any = unwrapSource(reference.extending as any);
        if (!ref || ref.nodeIdx < 0) {
            continue;
        }
        const [first, ...rest] = ref.unresolvedPath ?? [];
        if (
            first?.name !== "" ||
            !(first.index?.length > 0) ||
            isShownIndex(first.index[0])
        ) {
            continue;
        }
        const target = byIdx.get(ref.nodeIdx);
        if (
            !target ||
            !showsOne(target, (idx) => byIdx.get(idx), componentInfoObjects)
        ) {
            continue;
        }
        const unresolvedPath = ref.unresolvedPath;
        ref.unresolvedPath = [
            { ...first, index: [SHOWN_INDEX, ...first.index] },
            ...rest,
        ];
        restore.push(() => {
            ref.unresolvedPath = unresolvedPath;
        });
    }
    return () => {
        for (const undo of restore) {
            undo();
        }
    };
}
