/**
 * `showReference` on the JavaScript core (`HeadlessCore.showReference`): what
 * a reference such as `$P.x` shows and is, written where the document
 * doesn't have it, read from the live document without changing it.
 *
 * The JavaScript core resolves a reference by making a component for it (a
 * `_copy`, which makes what the reference names as its replacements), so the
 * reference is made in a scratch scope and torn down after the read:
 *
 * 1. A `<span>` is added to the resolver as the last child of the
 *    component `at` names, and the reference's path resolved from it, as
 *    the resolver resolves a reference written there at load. The rest of
 *    the path, past a composite or to a property, is left to the `_copy`,
 *    as it is for an author's.
 * 2. What the load does to a reference written there is done to it: a
 *    property its component can never have is the error the load makes it
 *    (`doenet-e0106`, `typeChangeAtLoad.ts`); a repeat's value or index
 *    that the repeat holds as one list for all its iterations is read at
 *    the entry of the iteration `at` is in, as the repeat points the
 *    references in its template at it (`$v` as `$v[2]`); and one that the
 *    document never reads, which the repeat makes nowhere, is made as the
 *    repeat makes one for a name it is read by.
 * 3. The span, holding a `_copy` with that resolution, is made with `at` as
 *    its parent, so it is in `at`'s scope and iteration (`$r[2]`), but it is
 *    not one of `at`'s children: `at` is not changed, even a component made
 *    from its content (a `<math>`, a `<text>`, a self-closing `<point>`).
 *    The span is what the runner's `<setup>` holds (`referenceChecks.ts`),
 *    so what the reference shows and makes is read the same way.
 * 4. The span is rendered, as the document's components are
 *    (`initializeRenderedComponentInstruction`), its renderer instructions
 *    turned into flat DAST, and what it holds read as the runner reads a
 *    reference check (`readReference`).
 * 5. The span is deleted, and everything that recorded it is put back as it
 *    was: the diagnostics (those made meanwhile are the reference's, and are
 *    returned), the renderer state and the update queues. The resolver loses
 *    the span's nodes as any deleted component's.
 *
 * A reference that names nothing gets what an author's gets at load: the
 * error (`doenet-e0104`, `doenet-e0105`), drawn as its box, or, when the
 * load can't tell that it names nothing, a blank with its warning. Every
 * diagnostic made meanwhile is returned, accessibility ones too, as the
 * document would report them if it had the reference. While the scratch
 * scope is made, the document counts as loading, so an error the reference
 * makes is an error, as it would be in a document that has it, not the
 * warning an error first made after load is in production.
 *
 * Not put back: what the read made of the document itself, as reading
 * through `resolvePath` makes it, such as a composite on the reference's
 * path that had not been expanded; and the component indices the scratch
 * scope used, which are not used again.
 */
import { lezerToDast } from "@doenet/parser";
import type {
    DiagnosticRecord,
    HeadlessFlatDast,
    HeadlessReferenceDiagnostic,
    HeadlessReferenceShown,
    HeadlessReferenceValue,
} from "@doenet/utils";
import type {
    FlatIndex,
    FlatPathPart,
    PublicDoenetMLCore as PublicDoenetMLCoreRust,
    RefResolution,
} from "lib-doenetml-worker";
import type Core from "../Core";
import { createIsolatedComponents } from "../core/ComponentBuilder";
import { expandAllComposites } from "../core/CompositeExpander";
import { deleteComponents } from "../core/DeletionEngine";
import {
    addComponentsToResolver,
    removeComponentsFromResolver,
} from "../core/ResolverAdapter";
import {
    mayNameSomething,
    unresolvedReferenceError,
    unresolvedReferenceWarning,
} from "../utils/dast/convertNormalizedDast";
import { flatDastFromJS } from "../flatDast/flatDastFromJS";
import { removeFunctionsMathExpressionClass } from "../utils/math";
import { codedDiagnostic } from "../utils/diagnostics";
import {
    suggestionArgs,
    referenceWithPropertyCase,
} from "../utils/dast/nameCase";
import { typeHasProperty } from "../utils/dast/typeChangeAtLoad";
import { doenetMLReferenceAsWritten } from "../utils/sourceLocation";
import { isProperty, propertyValue, publicComponentType } from "./publicValues";
import { resolvePathFromRoot } from "./resolvePath";

/** The prefix of the state ids of a scratch scope's components, which no
 * document component's starts with. */
const SCRATCH_STATE_ID = "#showReference";

let nScratchScopes = 0;

/**
 * The path of `ref`, a reference as an author writes it (`$P.x`,
 * `$m.x[3].y`, `$r[2].v`), as the resolver takes it, each part placed
 * where it is in `ref`, written at offset `start` of the document's source. Throws if `ref` is not one
 * reference with literal indices.
 */
export function referencePath(ref: string, start: number): FlatPathPart[] {
    const children = lezerToDast(ref).children.filter(
        (child: any) => !(child.type === "text" && child.value.trim() === ""),
    );
    const macro: any = children[0];
    if (children.length !== 1 || macro.type !== "macro") {
        throw Error(
            `"${ref}" is not a reference: write one reference such as "$P.x" or "$l[2]".`,
        );
    }
    return macro.path.map((part: any): FlatPathPart => {
        const index = part.index.map((ind: any): FlatIndex => {
            const value = ind.value.map((v: any) => {
                if (v.type !== "text") {
                    throw Error(
                        `"${ref}": showReference takes only literal indices, such as "$l[2]".`,
                    );
                }
                return v.value as string;
            });
            return { value, position: shifted(ind.position, start) };
        });
        return {
            type: "flatPathPart",
            name: part.name,
            index,
            position: shifted(part.position, start),
        };
    });
}

/** `position`, of a reference, as placed at `start` of the document's
 * source. */
function shifted(position: any, start: number) {
    return placeIn(position.start.offset, position.end.offset, start);
}

/**
 * Everything under `holder` (an object, a `Map` or a `Set`, or a field of
 * one of those that is) that was not there when the snapshot was taken:
 * returns a function that removes it.
 */
function keysAddedAfter(holder: Record<string, any>) {
    const before = new Map<string, Set<unknown>>();
    for (const [field, value] of Object.entries(holder)) {
        if (value instanceof Map || value instanceof Set) {
            before.set(field, new Set(value.keys()));
        } else if (
            value !== null &&
            typeof value === "object" &&
            Object.getPrototypeOf(value) === Object.prototype
        ) {
            before.set(field, new Set(Object.keys(value)));
        }
    }
    return function removeAdded() {
        for (const [field, keys] of before) {
            const value = holder[field];
            if (value instanceof Map || value instanceof Set) {
                for (const key of [...value.keys()]) {
                    if (!keys.has(key)) value.delete(key);
                }
            } else if (value !== null && typeof value === "object") {
                for (const key of Object.keys(value)) {
                    if (!keys.has(key)) delete value[key];
                }
            }
        }
    };
}

/**
 * The diagnostics as they are now, to put back after the scratch scope
 * (`DiagnosticsManager`'s own fields), and what it reports now, to tell the
 * reference's apart.
 */
function snapshotDiagnostics(core: Core) {
    const manager: any = core.diagnosticsManager;
    const saved = {
        _queue: [...manager._queue],
        _queueSeq: [...manager._queueSeq],
        _seq: manager._seq,
        hasPendingDiagnostics: manager.hasPendingDiagnostics,
        _diagnosticKeys: new Set(manager._diagnosticKeys),
        _conditionDiagnostics: new Map(
            [...manager._conditionDiagnostics].map(([idx, byCondition]) => [
                idx,
                new Map(
                    [...byCondition].map(([condition, entries]) => [
                        condition,
                        [...entries],
                    ]),
                ),
            ]),
        ),
        _keptAuthored: new Map(manager._keptAuthored),
        _watchedConditions: new Map(
            [...manager._watchedConditions].map(([idx, byCondition]) => [
                idx,
                new Map(byCondition),
            ]),
        ),
        errorsReportedAfterLoad: [...manager.errorsReportedAfterLoad],
        loaded: manager.loaded,
    };
    const reported = new Set<DiagnosticRecord>(manager.diagnostics);
    return {
        /** What was reported meanwhile. */
        added(): DiagnosticRecord[] {
            return (manager.diagnostics as DiagnosticRecord[]).filter(
                (diagnostic) => !reported.has(diagnostic),
            );
        },
        restore() {
            Object.assign(manager, saved);
        },
    };
}

/**
 * What `span` holds, as the runner reads a reference check's span
 * (`readReference`): each component, with its `value` property, or its
 * `coords` (a point's) or `displacement` (a vector's) where it has no
 * `value`; one with none of them that holds others (a list) stands for
 * what it holds.
 */
async function valueOf(span: any): Promise<HeadlessReferenceValue[]> {
    const made: HeadlessReferenceValue[] = [];
    async function add(children: any[]) {
        for (const child of children) {
            if (typeof child !== "object" || !child) continue;
            let value: unknown = undefined;
            for (const name of ["value", "coords", "displacement"]) {
                if (isProperty(child, name)) {
                    value = await propertyValue(child, name);
                    if (value !== undefined) break;
                }
            }
            const inside =
                value === undefined
                    ? (child.activeChildren ?? []).filter(
                          (c: any) => typeof c === "object" && c,
                      )
                    : [];
            if (inside.length > 0) {
                await add(inside);
            } else {
                made.push({
                    componentType: publicComponentType(child),
                    ...(value === undefined ? {} : { value }),
                });
            }
        }
    }
    await add(span.activeChildren ?? []);
    return made;
}

/**
 * The rest of a path the resolver left (`unresolvedPath`), each part and
 * index placed where it is written in `path`, the whole path, of which it
 * is the end.
 */
function placed(
    unresolved: FlatPathPart[] | null,
    path: FlatPathPart[],
): FlatPathPart[] | null {
    if (!unresolved) return unresolved;
    const offset = path.length - unresolved.length;
    return unresolved.map((part, i) => {
        const written = path[offset + i];
        if (!written) return part;
        const skipped = written.index.length - part.index.length;
        return {
            ...part,
            position: written.position,
            index: part.index.map((ind, j) => ({
                ...ind,
                position: written.index[skipped + j]?.position,
            })),
        };
    });
}

/**
 * The serialized component a reference resolved to `resolution` is made
 * as: a `_copy` extending it, as `convertRefsToCopies` makes one for a
 * reference the core resolves when it runs.
 */
function copyOf({
    componentIdx,
    resolution,
    pathStartsWithProperty,
    path,
    position,
    stateId,
}: {
    componentIdx: number;
    resolution: RefResolution;
    pathStartsWithProperty: boolean;
    path: FlatPathPart[];
    position: any;
    stateId: string;
}) {
    return {
        type: "serialized",
        componentType: "_copy",
        componentIdx,
        attributes: {},
        doenetAttributes: pathStartsWithProperty
            ? { pathStartsWithProperty: true }
            : {},
        state: {},
        children: [],
        extending: {
            Ref: {
                nodeIdx: resolution.nodeIdx,
                unresolvedPath: placed(resolution.unresolvedPath, path),
                originalPath: path,
                nodesInResolvedPath: resolution.nodesInResolvedPath,
            },
        },
        position,
        stateId,
    };
}

/**
 * What `ref`, written as the last child of the component `at` names (a path
 * from the root; the document without it), shows and is now, read from
 * `core`, which is left as it was (`HeadlessCore.showReference`).
 */
export async function showReferenceInCore({
    core,
    rustCore,
    ref,
    at,
}: {
    core: Core;
    rustCore: PublicDoenetMLCoreRust;
    ref: string;
    at?: string;
}): Promise<HeadlessReferenceShown> {
    let origin = core._components[core.documentIdx];
    if (at !== undefined) {
        const resolved = await resolvePathFromRoot({
            path: at,
            rustCore,
            core,
        });
        if (resolved.status !== "resolved") {
            throw Error(
                `showReference: "${at}" names no one component of the document (${resolved.status}).`,
            );
        }
        origin = core._components[resolved.component.componentIdx];
    }

    // Anything waiting to be drawn is drawn first, so what is put back
    // after is the document as it stands.
    await core.flushPendingRenderers();

    // The reference is placed after the end of the document's source, which
    // holds it while the scratch scope stands: the resolver reads a path's
    // source document (`sourceDoc`) as the document it names things in, so
    // it is placed in the document's own, and a diagnostic marked from
    // `start` on is the reference's.
    const source = core.allDoenetMLs[0];
    const start = source.length + 1;
    const path = referencePath(ref, start);
    const position = placeIn(0, ref.length, start);

    const diagnostics = snapshotDiagnostics(core);
    const removeRendererKeys = keysAddedAfter(core.rendererInstructionBuilder);
    const removeUpdateKeys = keysAddedAfter(core.updateInfo);
    const stateVariablesToEvaluate = [
        ...(core.updateInfo.stateVariablesToEvaluate ?? []),
    ];
    const manager: any = core.diagnosticsManager;

    const spanStateId = `${SCRATCH_STATE_ID}${++nScratchScopes}`;
    const spanIdx = core._components.length;
    const childIdx = spanIdx + 1;
    // Reserve both indices, so what is made meanwhile is numbered after.
    core._components[childIdx] = undefined;
    const span = {
        type: "serialized",
        componentType: "span",
        componentIdx: spanIdx,
        attributes: {},
        doenetAttributes: {},
        state: {},
        children: [] as any[],
        stateId: spanStateId,
    };

    core.allDoenetMLs[0] = `${source}\n${ref}`;
    let made: any = undefined;
    try {
        // The span is the last child of `at` for the resolver, so the
        // reference is resolved from inside `at`, as one written there.
        addComponentsToResolver({
            core,
            components: [span],
            parentIdx: origin.componentIdx,
        });
        let child: any;
        try {
            // The resolver resolves a path as written, without its places.
            const resolution: RefResolution = rustCore.resolve_path(
                {
                    path: path.map((part) => ({
                        type: "flatPathPart",
                        name: part.name,
                        index: part.index.map((ind) => ({ value: ind.value })),
                    })),
                },
                spanIdx,
                false,
            );
            const scratchChild = {
                componentIdx: childIdx,
                stateId: `${spanStateId}/0`,
            };
            const placedIn = inIteration(core, resolution, path, origin);
            const atLoad = resolutionAsAtLoad({
                core,
                resolution: placedIn.resolution,
                path: placedIn.path,
            });
            child =
                (await unreadIterationValue({
                    core,
                    resolution,
                    path,
                    origin,
                    child: scratchChild,
                })) ??
                ("error" in atLoad
                    ? errorComponentOf(scratchChild, atLoad.error, position)
                    : copyOf({
                          ...scratchChild,
                          resolution: atLoad.resolution,
                          pathStartsWithProperty: atLoad.pathStartsWithProperty,
                          path: placedIn.path,
                          position,
                      }));
        } catch (err) {
            const message =
                typeof err === "string"
                    ? err
                    : err instanceof Error
                      ? err.message
                      : String(err);
            const nonUnique = message.includes("NonUniqueReferent");
            if (!nonUnique && !message.includes("NoReferent")) {
                throw err;
            }
            // as the resolver marks a reference it can't resolve at load
            child = errorOrBlankOf({
                core,
                node: {
                    code: nonUnique ? "doenet-w0105" : "doenet-w0104",
                    unresolvedPath: path,
                    position,
                },
                child: { componentIdx: childIdx, stateId: `${spanStateId}/0` },
            });
        }
        span.children = [child];
        addComponentsToResolver({
            core,
            components: [child],
            parentIdx: spanIdx,
        });

        // While the scope is made, the document counts as loading: an error
        // the reference makes is one, as in a document that has it.
        manager.loaded = false;
        core.parameterStack.push(origin.sharedParameters, false);
        try {
            const created = await createIsolatedComponents({
                core,
                serializedComponents: [span],
                ancestors: [
                    {
                        componentIdx: origin.componentIdx,
                        componentClass: origin.constructor,
                    },
                    ...origin.ancestors,
                ],
            });
            made = created.components[0];
        } finally {
            core.parameterStack.pop();
        }
        await expandAllComposites({ core, component: made });
        await expandAllComposites({ core, component: made, force: true });

        const rendered =
            await core.rendererInstructionBuilder.initializeRenderedComponentInstruction(
                made,
            );
        const value = await valueOf(made);

        // copied, as a viewer receives them, so the conversion's fixups
        // never touch the core's own
        const flatDast = flatDastFromJS(rendered.componentToRender, [
            {
                instructionType: "updateRendererStates",
                rendererStatesToUpdate: structuredClone(
                    rendered.rendererStatesToUpdate.map((state: any) => ({
                        ...state,
                        stateValues: removeFunctionsMathExpressionClass(
                            state.stateValues,
                        ),
                    })),
                ),
            },
        ]) as unknown as HeadlessFlatDast;
        // The span is the scope's, not the reference's: the reference is
        // what it holds.
        const spanElement: any = flatDast.elements[spanIdx];
        flatDast.children = spanElement?.children ?? [];
        flatDast.elements[spanIdx] = undefined;

        return {
            flatDast,
            value,
            diagnostics: diagnostics
                .added()
                .map((diagnostic) => inReferenceOrNot(diagnostic, start)),
        };
    } finally {
        try {
            if (made && core._components[made.componentIdx]) {
                await deleteComponents({
                    core,
                    components: [made],
                    skipProcessingChildrenOfParents: [origin.componentIdx],
                });
            } else {
                // made in the resolver only
                const nodes = [
                    {
                        componentType: "span",
                        componentIdx: spanIdx,
                        parentIdx: origin.componentIdx,
                        attributes: {},
                    },
                ];
                if (span.children.length > 0) {
                    nodes.push({
                        componentType: span.children[0].componentType,
                        componentIdx: childIdx,
                        parentIdx: spanIdx,
                        attributes: {},
                    });
                }
                removeComponentsFromResolver({
                    core,
                    componentsToRemove: nodes,
                });
            }
        } finally {
            core.allDoenetMLs[0] = source;
            diagnostics.restore();
            removeRendererKeys();
            removeUpdateKeys();
            core.updateInfo.stateVariablesToEvaluate = stateVariablesToEvaluate;
            // what the scope made that deleting the span left
            for (let idx = spanIdx; idx < core._components.length; idx++) {
                const left = core._components[idx];
                if (
                    typeof left?.stateId === "string" &&
                    left.stateId.startsWith(SCRATCH_STATE_ID)
                ) {
                    delete core._components[idx];
                }
            }
        }
    }
}

/** The position from `from` to `to` in a reference placed at `start` of
 * the document's source. A reference is one line. */
function placeIn(from: number, to: number, start: number) {
    return {
        start: { offset: start + from, line: 1, column: from + 1 },
        end: { offset: start + to, line: 1, column: to + 1 },
    };
}

/** `diagnostic` as `showReference` gives it: marked in the reference, when
 * it is marked from `start` on in the document's source, which held the
 * reference there, or in the document's source. */
function inReferenceOrNot(
    diagnostic: DiagnosticRecord,
    start: number,
): HeadlessReferenceDiagnostic {
    const offset = diagnostic.position?.start?.offset;
    if (
        (diagnostic.sourceDoc ?? 0) !== 0 ||
        typeof offset !== "number" ||
        offset < start
    ) {
        return { ...diagnostic, inReference: false };
    }
    const from = offset - start;
    const to = (diagnostic.position!.end?.offset ?? offset) - start;
    return {
        ...diagnostic,
        position: placeIn(from, to, 0),
        inReference: true,
    };
}

/**
 * The component made in place of a reference the resolver can't resolve,
 * as at load: the error an author's gets, shown as its box (`_error`), or,
 * when it may still name something, a blank (`_missing`) with its warning.
 */
function errorOrBlankOf({
    core,
    node,
    child,
}: {
    core: Core;
    node: {
        code: string;
        unresolvedPath: FlatPathPart[];
        position: any;
    };
    child: { componentIdx: number; stateId: string };
}) {
    const sources = core.allDoenetMLs;
    const names = () => namesInDocument(core);
    if (mayNameSomething(node, names)) {
        core.addDiagnostic(unresolvedReferenceWarning(node, sources));
        return {
            type: "serialized",
            componentType: "_missing",
            ...child,
            position: node.position,
            attributes: {},
            doenetAttributes: {},
            state: {},
            children: [],
        };
    }
    return errorComponentOf(
        child,
        unresolvedReferenceError(node, sources, names),
        node.position,
    );
}

/** The `_error` made in place of a reference, which shows `error`. */
function errorComponentOf(
    child: { componentIdx: number; stateId: string },
    error: any,
    position: any,
) {
    return {
        type: "serialized",
        componentType: "_error",
        ...child,
        position,
        attributes: {},
        doenetAttributes: {},
        state: { message: error.message, code: error.code, args: error.args },
        children: [],
    };
}

/** The lists of a repeat's values and indices that its iterations read
 * their entries of (`ITERATION_LIST_TYPES` in `Repeat.js`). */
const ITERATION_LISTS = ["_repeatValues", "_repeatIndices"];

/**
 * `resolution`, of `path`, as a reference written inside `origin` has
 * them: one that
 * names a repeat's value or index, which a repeat may hold for all its
 * iterations as one list (`_repeatValues`, `_repeatIndices`), reads the
 * entry of the iteration `origin` is in, as the repeat points a reference
 * in its template at it (`remapRefResolutionForIteration` in `Repeat.js`):
 * `$v` is read as `$v[2]` in the second iteration.
 */
function inIteration(
    core: Core,
    resolution: RefResolution,
    path: FlatPathPart[],
    origin: any,
): { resolution: RefResolution; path: FlatPathPart[] } {
    const list = core._components[resolution.nodeIdx];
    if (!list || !ITERATION_LISTS.includes(list.componentType)) {
        return { resolution, path };
    }
    const iteration = iterationOf(
        core._components[list.parentIdx],
        enclosing(core, origin),
    );
    if (iteration !== undefined) {
        const entry = { value: [`${iteration + 1}`] };
        const [first, ...rest] = path;
        return {
            resolution: {
                ...resolution,
                unresolvedPath: [
                    { type: "flatPathPart", name: "", index: [entry] },
                    ...(resolution.unresolvedPath ?? []),
                ],
            },
            path: [{ ...first, index: [entry, ...first.index] }, ...rest],
        };
    }
    return { resolution, path };
}

/**
 * The indices of `origin` and of each component it is in, up to the
 * document: a component a composite made (a repeat's iteration, or what a
 * group in it holds) is in that composite, and any other in its parent.
 * Their `ancestors` list only the parents, which are the composite's own.
 */
function enclosing(core: Core, origin: any): number[] {
    const indices: number[] = [];
    for (
        let component = origin;
        component && !indices.includes(component.componentIdx);
        component =
            component.replacementOf ?? core._components[component.parentIdx]
    ) {
        indices.push(component.componentIdx);
    }
    return indices;
}

/** Which iteration of `repeat` the first of `indices` (`enclosing`) is in,
 * numbered from 0, or `undefined` if it is in none. */
function iterationOf(repeat: any, indices: number[]): number | undefined {
    const replacements: any[] = repeat?.replacements ?? [];
    for (const idx of indices) {
        const iteration = replacements.findIndex(
            (replacement) => replacement?.componentIdx === idx,
        );
        if (iteration !== -1) return iteration;
    }
    return undefined;
}

/**
 * The component made for a repeat's value or index that the document never
 * reads, which the repeat makes nowhere (`unreadIterationNames`): `ref`
 * reads it as the iteration `origin` is in would have it, as the repeat
 * makes one for a name it is read by (`createReplacementForIter`): fixed,
 * with the value now. `undefined` when `resolution` names a component, or
 * names more than the value or index.
 */
async function unreadIterationValue({
    core,
    resolution,
    path,
    origin,
    child,
}: {
    core: Core;
    resolution: RefResolution;
    path: FlatPathPart[];
    origin: any;
    child: { componentIdx: number; stateId: string };
}) {
    if (
        core._components[resolution.nodeIdx] ||
        (resolution.unresolvedPath?.length ?? 0) > 0 ||
        path.length !== 1 ||
        path[0].index.length > 0
    ) {
        return undefined;
    }
    const indices = enclosing(core, origin);
    for (const idx of indices) {
        const repeat = core._components[idx]?.replacementOf;
        if (
            repeat?.componentType !== "repeat" &&
            repeat?.componentType !== "repeatForSequence"
        ) {
            continue;
        }
        const iteration = iterationOf(repeat, indices);
        if (iteration === undefined) continue;
        const name = path[0].name;
        let componentType: string | undefined;
        let value: unknown;
        if (name === (await repeat.stateValues.indexName)) {
            componentType = "integer";
            value = iteration + 1;
        } else if (
            repeat.componentType === "repeatForSequence" &&
            name === (await repeat.stateValues.valueName)
        ) {
            const type = await repeat.stateValues.type;
            componentType = type === "letters" ? "text" : type;
            value = (await repeat.stateValues.forValues)[iteration];
        }
        // not this repeat's: perhaps a repeat this one is in
        if (componentType === undefined) continue;
        return {
            type: "serialized",
            componentType,
            ...child,
            attributes: {},
            doenetAttributes: {},
            state: { fixed: true, value },
            children: [],
        };
    }
    return undefined;
}

/**
 * What the load makes of a reference resolved to `resolution`
 * (`typeChangeAtLoad.ts`), from the document as it is now: the error of a
 * property the component it names can never have (`doenet-e0106`, as
 * `propertyNotOnComponent` decides it), or the resolution, with whether
 * what is left of it starts with a property, one no component of the
 * document is named (`pathStartsWithProperty`), which the `_copy` reports
 * when nothing it reaches has it.
 */
function resolutionAsAtLoad({
    core,
    resolution,
    path,
}: {
    core: Core;
    resolution: RefResolution;
    path: FlatPathPart[];
}):
    | { error: any }
    | { resolution: RefResolution; pathStartsWithProperty: boolean } {
    const propName = resolution.unresolvedPath?.[0]?.name;
    if (typeof propName !== "string" || propName === "") {
        return { resolution, pathStartsWithProperty: false };
    }
    if (namesInDocument(core).has(propName)) {
        return { resolution, pathStartsWithProperty: false };
    }
    const referent = core._components[resolution.nodeIdx];
    const componentType: string | undefined = referent?.componentType;
    const componentInfoObjects = core.componentInfoObjects as any;
    const componentClass =
        componentType === undefined
            ? undefined
            : componentInfoObjects.allComponentClasses[componentType];
    if (
        !componentClass ||
        componentType!.startsWith("_") ||
        componentType === "variantControl" ||
        componentInfoObjects.isCompositeComponent({
            componentType,
            includeNonStandard: true,
        }) ||
        componentClass.listEntryComponentType !== undefined ||
        componentClass.classForSerializedComponent !==
            componentInfoObjects.allComponentClasses._base
                ?.classForSerializedComponent ||
        typeHasProperty({
            componentType: componentType!,
            propName,
            componentInfoObjects,
        }) ||
        Object.prototype.hasOwnProperty.call(
            componentInfoObjects.publicStateVariableInfo[componentType!]
                ?.aliases ?? {},
            propName,
        )
    ) {
        return { resolution, pathStartsWithProperty: true };
    }
    const reference = doenetMLReferenceAsWritten(path, core.allDoenetMLs);
    return {
        error: codedDiagnostic({
            type: "error",
            code: "doenet-e0106",
            args: {
                reference,
                componentType: componentType!,
                property: propName,
                ...suggestionArgs(
                    referenceWithPropertyCase({
                        reference,
                        propName,
                        componentTypes: [componentType!],
                        componentInfoObjects,
                    }),
                ),
            },
        }),
    };
}

/** The names given in the document, for the suggestion of a name that
 * differs only in case (`unresolvedReferenceError`). */
function namesInDocument(core: Core): Set<string> {
    const names = new Set<string>();
    for (const component of core._components) {
        const name = component?.attributes?.name?.primitive?.value;
        if (typeof name === "string") names.add(name);
    }
    return names;
}
