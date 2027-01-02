/**
 * Reference checks (`references` in a case's `expect`,
 * `docs/principles/README.md`, "Cases"): what a reference such as `$P.x` is,
 * written where the case's document doesn't have it.
 *
 * Before a case's document is loaded, the runner writes each of its
 * reference checks into the source, in a `<setup>`, so that it changes
 * neither what the document shows nor the scope of the parent's other
 * children:
 *
 * ```xml
 * <setup><span name="referenceCheck_1">$P.x</span></setup>
 * ```
 *
 * The setup is the last child of the element `at` names, or the
 * document's end without one (inside its `<document>` if it has one). One
 * core is loaded from that source, and a check reads the span's content
 * (`resolvePath`, `getChildren`) and the `value` of what it holds
 * (`readProperties`), after the load and after each step, live, as any
 * reference in the document is.
 *
 * The injected text is part of the source the core loads, so the runner
 * filters the diagnostics it causes and maps the positions of the others
 * back to the case's own source (`InjectedSource.toOriginal`).
 *
 * A setup leaves what its parent shows only where the parent's content
 * isn't its value. In a section, a `<p>`, a graph or a repeat it does. In
 * a component made from its content it may not, with no diagnostic: on
 * the cells core a `<text>`'s value takes in the setup's text (`ab`
 * becomes `ab5`), and on the JavaScript core a self-closing `<point>` given
 * a setup loses its coordinates (`(0,0)` becomes a blank). So `at` names a
 * container.
 *
 * A span, not a `<group>`: the JavaScript core gives no children of a
 * group in a setup.
 */
import type { HeadlessComponent, HeadlessCore } from "@doenet/utils";

/** The prefix of the names of the spans a reference is written in. A
 * document that uses it can't have reference checks. */
export const REFERENCE_CHECK_PREFIX = "referenceCheck_";

/** Where a reference check is written: `ref` at `at`. */
export type ReferenceSite = { ref: string; at?: string };

/** What a reference makes: a component, with its `value` property where it
 * has one (a point's `coords`), as `readProperties` reads it. */
export type MadeComponent = HeadlessComponent & { value?: unknown };

/** A case's source with its reference checks written in. */
export type InjectedSource = {
    /** The source the core loads. */
    doenetML: string;
    /** The path from the root to the span of each check (`siteKey`). */
    paths: Map<string, string>;
    /**
     * An offset into `doenetML` as an offset into the case's own source,
     * or `null` if it lies in injected text.
     */
    toOriginal(offset: number): number | null;
    /** The offset in the case's source where the injected text containing
     * `offset` starts, for an end that lies in it. */
    injectedStart(offset: number): number;
};

/** The key of a check's site in `InjectedSource.paths`. */
export function siteKey({ ref, at }: ReferenceSite): string {
    return `${at ?? ""}\u0000${ref}`;
}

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

/** An edit of the source: `[start, end)` replaced by `text`. */
type Edit = { start: number; end: number; text: string };

/**
 * `doenetML` with each reference of `sites` written in a span, in a
 * `<setup>` that is the last child of the element its `at` names (one setup
 * per element), or at the document's end without `at`. `at` is a path from
 * the root (`$sec`, `$g.p`, `$r[2]`): each name is the first element of
 * that name inside the one before, and an index, which picks an iteration
 * or a pick of what the element makes, doesn't move where the setup is
 * written (it is written in the template, and the path picks the copy of it
 * in that iteration). `dast` is `doenetML` parsed (`lezerToDast`).
 *
 * Throws if the document already uses the spans' name prefix, or if `at`
 * names no element written in the document.
 */
export function writeReferenceChecks({
    doenetML,
    dast,
    sites,
}: {
    doenetML: string;
    dast: unknown;
    sites: ReferenceSite[];
}): InjectedSource {
    const paths = new Map<string, string>();
    if (sites.length > 0 && doenetML.includes(REFERENCE_CHECK_PREFIX)) {
        throw Error(
            `reference checks: the document uses the name "${REFERENCE_CHECK_PREFIX}", which reference checks are written in.`,
        );
    }
    const root = dast as DastNode;

    // The spans to write, by the element they go in (`null`: the end).
    const byTarget = new Map<DastNode | null, string[]>();
    for (const site of sites) {
        const key = siteKey(site);
        if (paths.has(key)) continue;
        const name = `${REFERENCE_CHECK_PREFIX}${paths.size + 1}`;
        let target: DastNode | null = null;
        let path = name;
        if (site.at !== undefined) {
            const written = site.at.startsWith("$")
                ? site.at.slice(1)
                : site.at;
            let within: DastNode = root;
            for (const segment of written.split(".")) {
                const next = elementsNamed(
                    within,
                    segment.replace(/\[[^\]]*\]/g, ""),
                )[0];
                if (!next) {
                    throw Error(
                        `reference checks: "${site.at}" names no element written in the document.`,
                    );
                }
                within = next;
            }
            target = within;
            path = `${written}.${name}`;
        } else {
            // A document written in a `<document>` gets it inside.
            const elements = (root.children ?? []).filter(
                (child) => child.type === "element",
            );
            if (elements.length === 1 && elements[0].name === "document") {
                target = elements[0];
            }
        }
        paths.set(key, path);
        const spans = byTarget.get(target) ?? [];
        spans.push(`<span name="${name}">${site.ref}</span>`);
        byTarget.set(target, spans);
    }

    const edits: Edit[] = [];
    for (const [target, spans] of byTarget) {
        const setup = `<setup>${spans.join("")}</setup>`;
        if (target === null) {
            edits.push({
                start: doenetML.length,
                end: doenetML.length,
                text: `\n${setup}`,
            });
            continue;
        }
        const end = target.position?.end.offset;
        if (end === undefined) {
            throw Error(
                `reference checks: <${target.name}> has no place in the source.`,
            );
        }
        if (doenetML.slice(end - 2, end) === "/>") {
            // A self-closing element gets content and a closing tag.
            edits.push({
                start: end - 2,
                end,
                text: `>${setup}</${target.name}>`,
            });
        } else {
            const close = doenetML.lastIndexOf("</", end - 1);
            edits.push({ start: close, end: close, text: setup });
        }
    }
    edits.sort((a, b) => a.start - b.start);

    let written = "";
    let from = 0;
    for (const edit of edits) {
        written += doenetML.slice(from, edit.start) + edit.text;
        from = edit.end;
    }
    written += doenetML.slice(from);

    /** Where `offset` falls: before an edit (with the shift so far), or in
     * one's text. */
    function locate(offset: number): { shift: number; inEdit?: Edit } {
        let shift = 0;
        for (const edit of edits) {
            const start = edit.start + shift;
            if (offset < start) break;
            if (offset < start + edit.text.length)
                return { shift, inEdit: edit };
            shift += edit.text.length - (edit.end - edit.start);
        }
        return { shift };
    }

    return {
        doenetML: written,
        paths,
        toOriginal(offset) {
            const { shift, inEdit } = locate(offset);
            return inEdit ? null : offset - shift;
        },
        injectedStart(offset) {
            const { shift, inEdit } = locate(offset);
            return inEdit ? inEdit.start : offset - shift;
        },
    };
}

/**
 * What the reference written at `path` (`InjectedSource.paths`) makes now:
 * each component its span holds, with its `value` property where it has
 * one (a point's is its `coords`, a vector's its `displacement`). A component with no value that holds
 * others (a list) stands for what it holds. Throws if the span can't be
 * found.
 */
export async function readReference(
    core: HeadlessCore,
    path: string,
): Promise<MadeComponent[]> {
    const resolved = await core.resolvePath(path);
    if (resolved.status !== "resolved") {
        throw Error(
            `the reference check's span "${path}" can't be found (${resolved.status})`,
        );
    }
    const made: MadeComponent[] = [];
    async function add(children: HeadlessComponent[]) {
        for (const child of children) {
            const read = await core.readProperties(child.componentIdx, [
                "value",
                "coords",
                "displacement",
            ]);
            const value = read.value ?? read.coords ?? read.displacement;
            const inside =
                value === undefined
                    ? await core.getChildren(child.componentIdx)
                    : [];
            if (inside.length > 0) {
                await add(inside);
            } else {
                made.push({
                    componentIdx: child.componentIdx,
                    componentType: child.componentType,
                    ...(value === undefined ? {} : { value }),
                });
            }
        }
    }
    await add(await core.getChildren(resolved.component.componentIdx));
    return made;
}

/** The code of an error that the cells core reports at the element its own
 * build stopped at. It is the core's fault and never the author's, so no
 * case and no docs example can expect it. */
export const CORE_FAULT = "cells-unchecked";

export type ActualDiagnostic = {
    code: string;
    level: string;
    marks: string;
    message: string;
};

/** The diagnostics the document reports, each marked in the case's own
 * source, `doenetML`, which `injected` wrote the checks into: those whose
 * position starts in the injected text are left out, and those after it
 * are marked where they are in `doenetML`. Accessibility diagnostics are
 * left out too: a case checks them apart, only when it asks to
 * (`accessibilityInSource`). */
export async function diagnosticsInSource(
    core: HeadlessCore,
    doenetML: string,
    injected: InjectedSource,
): Promise<ActualDiagnostic[]> {
    return (await markedInSource(core, doenetML, injected))
        .filter(({ accessibility }) => !accessibility)
        .map(({ d, marks }) => ({
            code: d.code ?? "",
            level: d.type,
            marks,
            message: d.message ?? "",
        }));
}

export type ActualAccessibilityDiagnostic = {
    code: string;
    /** Its level as the core gives it: 1, a component a reader can't
     * use; 2, an advisory. */
    level: number;
    marks: string;
    message: string;
};

/** The accessibility diagnostics (`doenet-a…`) the document reports, each
 * marked in the case's own source as `diagnosticsInSource` marks the
 * others: those the injected text causes are left out. */
export async function accessibilityInSource(
    core: HeadlessCore,
    doenetML: string,
    injected: InjectedSource,
): Promise<ActualAccessibilityDiagnostic[]> {
    return (await markedInSource(core, doenetML, injected))
        .filter(({ accessibility }) => accessibility)
        .map(({ d, marks }) => ({
            code: d.code ?? "",
            level: Number((d as { level?: unknown }).level),
            marks,
            message: d.message ?? "",
        }));
}

/** Every diagnostic the document reports with the text it marks in
 * `doenetML`, and whether it is an accessibility diagnostic; those whose
 * position starts in the injected text are left out. */
async function markedInSource(
    core: HeadlessCore,
    doenetML: string,
    injected: InjectedSource,
) {
    const found = [];
    for (const d of await core.getDiagnostics()) {
        const accessibility =
            d.type === "accessibility" ||
            String(d.code ?? "").startsWith("doenet-a");
        let marks = "";
        if (d.position) {
            const start = injected.toOriginal(d.position.start.offset ?? 0);
            if (start === null) continue;
            const endOffset = d.position.end.offset ?? 0;
            const end =
                injected.toOriginal(endOffset) ??
                injected.injectedStart(endOffset);
            marks = doenetML.substring(start, end);
        }
        found.push({ d, marks, accessibility });
    }
    return found;
}
