import type {
    HeadlessComponent,
    HeadlessCore,
    HeadlessCoreOptions,
    HeadlessFlatDast,
    HeadlessFlatDastElement,
    HeadlessReferenceShown,
    HeadlessSavedState,
} from "./types";

/**
 * `HeadlessCore.showReference`, the same way on every core: what `ref`
 * shows when an author writes it at `at` is what a core shows for the
 * document with `ref` written there, in the state this one is in. So the
 * document is written again with the reference at its place, wrapped in a
 * `<span>` to find it by, and a second core is made from that source and
 * this core's saved state; the span's content in its flat DAST is the
 * answer, and the second core is released. This core is not changed.
 *
 * The reference is written as the last child of the element `at` names
 * (the document's end when there is no `at`). Saved state is keyed by where
 * an element is written (a name, or a position among its parent's
 * children), so the elements written before it keep their saved values.
 * What it reads is what a reload would restore, so an edit typed and not
 * entered reads as entered, even while the document itself doesn't show it
 * entered. One exception is known: with `at` in a repeat, the span is in
 * every iteration, and the JavaScript core's second core loses what was
 * done in the iterations after the first; the cells core keeps it.
 */

/** The name of the span the reference is written in. A document that
 * uses it can't be asked to show a reference. */
export const SHOW_REFERENCE_NAME = "showReference_";

/** The parts of a DAST this reads: elements, their names and children, and
 * where each is written. The parser's `lezerToDast` gives one. */
type DastNode = {
    type: string;
    name?: string;
    attributes?: Record<
        string,
        { children?: { type: string; value?: string }[] }
    >;
    children?: DastNode[];
    position?: { start: { offset?: number }; end: { offset?: number } };
};

/** The DAST elements with `name` as their `name` attribute, in document
 * order, under `node`. */
function elementsNamed(node: DastNode, name: string): DastNode[] {
    const found: DastNode[] = [];
    for (const child of node.children ?? []) {
        if (child.type !== "element") continue;
        const nameAttribute = child.attributes?.name?.children ?? [];
        if (
            nameAttribute.length === 1 &&
            nameAttribute[0].type === "text" &&
            nameAttribute[0].value?.trim() === name
        ) {
            found.push(child);
        }
        found.push(...elementsNamed(child, name));
    }
    return found;
}

/**
 * `doenetML` with `ref` written, in a span named `SHOW_REFERENCE_NAME`, as
 * the last child of the element `at` names, and the path from the root to
 * that span. `at` is a path from the root (`$sec`, `$g.p`, `$r[2]`): each
 * name is the first element of that name inside the one before, and an
 * index, which picks an iteration or a pick of what the element makes,
 * doesn't move where the span is written (it is written in the template,
 * and the path picks the copy of it in that iteration). Without `at`, the
 * span is written at the document's end. `dast` is `doenetML` parsed
 * (`lezerToDast`).
 *
 * Throws if the document already uses the span's name, or if `at` names
 * no element written in the document.
 */
export function writeReferenceInSource({
    doenetML,
    dast,
    ref,
    at,
}: {
    doenetML: string;
    dast: unknown;
    ref: string;
    at?: string;
}): { doenetML: string; path: string } {
    if (doenetML.includes(SHOW_REFERENCE_NAME)) {
        throw Error(
            `showReference: the document uses the name "${SHOW_REFERENCE_NAME}", which showReference writes its reference in.`,
        );
    }
    const span = `<span name="${SHOW_REFERENCE_NAME}">${ref}</span>`;
    const root = dast as DastNode;

    let target: DastNode | undefined;
    let path = SHOW_REFERENCE_NAME;
    if (at !== undefined) {
        const written = at.startsWith("$") ? at.slice(1) : at;
        let within: DastNode = root;
        for (const segment of written.split(".")) {
            const name = segment.replace(/\[[^\]]*\]/g, "");
            const next = elementsNamed(within, name)[0];
            if (!next) {
                throw Error(
                    `showReference: "${at}" names no element written in the document.`,
                );
            }
            within = next;
        }
        target = within;
        path = `${written}.${SHOW_REFERENCE_NAME}`;
    } else {
        // A document written in a `<document>` gets the span inside it.
        const elements = (root.children ?? []).filter(
            (child) => child.type === "element",
        );
        if (elements.length === 1 && elements[0].name === "document") {
            target = elements[0];
        }
    }

    if (!target) {
        return { doenetML: `${doenetML}\n${span}`, path };
    }
    const end = target.position?.end.offset;
    if (end === undefined) {
        throw Error(`showReference: "${at}" has no place in the source.`);
    }
    if (doenetML.slice(end - 2, end) === "/>") {
        // A self-closing element gets content and a closing tag.
        return {
            doenetML:
                doenetML.slice(0, end - 2) +
                `>${span}</${target.name}>` +
                doenetML.slice(end),
            path,
        };
    }
    const close = doenetML.lastIndexOf("</", end - 1);
    return {
        doenetML: doenetML.slice(0, close) + span + doenetML.slice(close),
        path,
    };
}

/**
 * What `ref` shows written at `at`, for `core`, a core of `doenetML`
 * (`dast` its parse): the content of the span `writeReferenceInSource`
 * writes it in, as flat DAST, from a core `create` makes from that source
 * and `core`'s saved state; and each component the span holds, with its
 * `value` property where it has one.
 */
export async function showReferenceInRewrittenSource({
    core,
    doenetML,
    dast,
    ref,
    at,
    create,
}: {
    core: HeadlessCore;
    doenetML: string;
    dast: unknown;
    ref: string;
    at?: string;
    create: (options: HeadlessCoreOptions) => Promise<HeadlessCore>;
}): Promise<HeadlessReferenceShown> {
    const written = writeReferenceInSource({ doenetML, dast, ref, at });
    const savedState: HeadlessSavedState = await core.serializeState();
    const other = await create({
        doenetML: written.doenetML,
        variantIndex: core.variantIndex,
        savedState,
    });
    try {
        const resolved = await other.resolvePath(written.path);
        if (resolved.status !== "resolved") {
            throw Error(
                `showReference: the reference written at ${at ?? "the document's end"} can't be found (${resolved.status}).`,
            );
        }
        const spanIdx = resolved.component.componentIdx;
        const flatDast: HeadlessFlatDast = await other.getFlatDast();
        const span = flatDast.elements.find(
            (element): element is HeadlessFlatDastElement =>
                element?.type === "element" && element.data?.id === spanIdx,
        );
        const components: HeadlessReferenceShown["components"] = [];
        async function add(children: HeadlessComponent[]) {
            for (const child of children) {
                // A point's value is its coordinates.
                const read = await other.readProperties(child.componentIdx, [
                    "value",
                    "coords",
                ]);
                const value = read.value ?? read.coords;
                const inside =
                    value === undefined
                        ? await other.getChildren(child.componentIdx)
                        : [];
                if (inside.length > 0) {
                    // A component with no value of its own, such as a list,
                    // stands for what it holds.
                    await add(inside);
                } else {
                    components.push({
                        ...child,
                        ...(value === undefined ? {} : { value }),
                    });
                }
            }
        }
        await add(await other.getChildren(spanIdx));
        return {
            type: "root",
            children: span?.children ?? [],
            elements: flatDast.elements,
            components,
        };
    } finally {
        await other.terminate();
    }
}
