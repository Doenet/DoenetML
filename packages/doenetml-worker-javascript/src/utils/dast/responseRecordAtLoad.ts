/**
 * An `<answer>`'s responses are a record, reached by name (ANSWERS-1.2;
 * Doenet/DoenetML#2721). Checked and resolved when the document loads, from
 * what is written:
 *
 * - **A field is the path that reaches the response's source**, resolved
 *   from the answer as a reference written in it would be (NAME):
 *   `$a.submittedResponses.mi`, `$a.submittedResponses.sec1.m` where `m`
 *   alone is ambiguous, `$a.submittedResponses.r[2].mi` for an input a
 *   `<repeat>` makes. The path is resolved here by the reference resolver,
 *   from the answer, to check it and to type the field (TYPES-1.1); a path that
 *   names nothing, names more than one component, or names a component that
 *   is not one of the answer's responses is an error at load
 *   (`doenet-e0101`, DIAGNOSTICS-2.7). Each field path the document writes after an
 *   answer is one of the answer's field slots
 *   (`doenetAttributes.responseFields`), and the reference is made one to
 *   that slot (`_currentResponseFields[k]`, `_submittedResponseFields[k]`).
 *   The run time resolves the slot's path again, from the answer as it is
 *   then (`componentAtPath`), so a `<repeat>`'s iteration, an answer made in
 *   an iteration, and a source in a case not shown are each found as the
 *   document runs, and reads the response whose source it reaches
 *   (`Answer.js`).
 * - **No index right after the record**: `$a.currentResponses[2]` is the
 *   error for an index into a group of several (`doenet-w0188`, as an error,
 *   DIAGNOSTICS-2.7, with `container: record`).
 * - **The singular** `submittedResponse` and `currentResponse` names the one
 *   response of an answer that has one; with several (the DoenetML gives at
 *   least two whatever it does), it is an error at load suggesting the
 *   record and a name (`doenet-e0102`). The positional
 *   `submittedResponse2`, `currentResponse1`, … are retired, with the same
 *   error.
 *
 * - **An index that is no position** (`ci[0]`, `ci[1.5]`) in a field is a
 *   field that names nothing (`doenet-e0101`, `reason: index`).
 *
 * An answer made with `extend` or `copy` and nothing of its own has its
 * source's names, so its fields are resolved from its source and its slots
 * are the source's (the run time resolves each from the answer itself). One
 * with content of its own, and a field with an index decided as the
 * document runs (`r[$i].mi`), are deferred: the names up to that index are
 * checked, and the reference is left as it was, naming nothing.
 */
import type { DiagnosticRecord } from "@doenet/utils";
import type { SerializedComponent } from "./types";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import { documentReferents } from "./valueReferences";
import { propertyTypeReader } from "./propertyTypesAtLoad";
import { unwrapSource } from "./convertNormalizedDast";
import { codedDiagnostic } from "../diagnostics";
import { errorComponentState } from "./errors";
import { doenetMLReferenceAsWritten } from "../sourceLocation";

/** The records of an `<answer>`'s responses, by the slots their fields read. */
const RECORDS: Record<string, string> = {
    currentResponses: "_currentResponseFields",
    submittedResponses: "_submittedResponseFields",
};

/** The singular names, by the record they name the one response of. */
const SINGULARS: Record<string, string> = {
    currentResponse: "currentResponses",
    submittedResponse: "submittedResponses",
};

/** A part of a path, as the resolver takes it. */
type FlatPathPart = {
    type: "flatPathPart";
    name: string;
    index: { value: string[] }[];
};

/**
 * A field slot of an answer: the path from the answer that reaches the
 * response's source, and the field's type, when the DoenetML decides it.
 */
export type ResponseField = {
    path: FlatPathPart[];
    /** the entry of a response holding a list (`ci[2]`), from 1 */
    entry?: number;
    type?: string;
};

/** The resolver's `resolve_path`, as the worker is given it. */
export type ResolvePath = (
    path: { path: FlatPathPart[] },
    origin: number,
    skipParentSearch: boolean,
) => {
    nodeIdx: number;
    unresolvedPath: FlatPathPart[] | null;
};

/** The resolver's error, as it crosses the WASM boundary. */
export function resolutionErrorName(err: unknown): string {
    if (typeof err === "string") {
        return err;
    }
    if (err instanceof Error) {
        return err.message;
    }
    return JSON.stringify(err) ?? "";
}

export function responseRecordAtLoad({
    serializedComponents,
    componentInfoObjects,
    resolvePath,
    sources,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
    resolvePath?: ResolvePath;
    sources: string[];
}): DiagnosticRecord[] {
    const diagnostics: DiagnosticRecord[] = [];
    const referents = documentReferents({
        serializedComponents,
        componentInfoObjects,
        typeRepeatValues: true,
    });
    const reader = propertyTypeReader({ componentInfoObjects, referents });
    const { componentsByIdx } = referents;

    function inherits(componentType: string, base: string) {
        return componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType: base,
        });
    }

    function isComposite(componentType: string) {
        return componentInfoObjects.isCompositeComponent({
            componentType,
            includeNonStandard: true,
        });
    }

    /** The name the author gave `node`, if any. */
    function nameOf(node: SerializedComponent | undefined) {
        const attribute: any = node?.attributes?.name;
        const value =
            attribute?.type === "primitive"
                ? attribute.primitive?.value
                : undefined;
        return typeof value === "string" &&
            value !== "" &&
            !value.startsWith("_")
            ? value
            : undefined;
    }

    /** Make `copy` an error in its place, with `diagnostic` (DIAGNOSTICS-2.5). */
    function makeError(
        copy: SerializedComponent,
        diagnostic: DiagnosticRecord,
    ) {
        diagnostics.push(diagnostic);
        const errorComponent = copy as any;
        errorComponent.componentType = "_error";
        errorComponent.state = errorComponentState(
            diagnostic.message,
            diagnostic,
        );
        errorComponent.attributes = {};
        errorComponent.children = [];
        errorComponent.doenetAttributes = {};
        delete errorComponent.extending;
    }

    /** The answer's responses, as read from what is written. */
    function infoOf(answer: SerializedComponent) {
        return reader.answerResponseInfo(answer, answer.children ?? []);
    }

    /**
     * The path an author writes for the field of the response at `place`
     * (0-based), for a suggestion: its source's name, else `x`.
     */
    function fieldNameAt(answer: SerializedComponent, place: number) {
        const response = infoOf(answer)?.responses[place];
        const source =
            response?.source === undefined
                ? undefined
                : componentsByIdx.get(response.source);
        return { name: nameOf(source), named: nameOf(source) !== undefined };
    }

    /** The name of the first response's source that has one, else `mi`. */
    function firstNamedField(answer: SerializedComponent) {
        for (const response of infoOf(answer)?.responses ?? []) {
            const name =
                response.source === undefined
                    ? undefined
                    : nameOf(componentsByIdx.get(response.source));
            if (name !== undefined) {
                return name;
            }
        }
        return "mi";
    }

    /**
     * The component the names `parts` (with no index) reach inside what
     * `template`, a composite, holds as written: the one descendant named
     * by each part in turn, or `undefined` when there is not exactly one.
     */
    function namedInTemplate(
        template: SerializedComponent,
        parts: { name: string; index: unknown[] }[],
    ): number | undefined {
        if (parts.length === 0 || parts.some((p) => p.index.length > 0)) {
            return undefined;
        }
        let within = template;
        for (const part of parts) {
            const found: SerializedComponent[] = [];
            const search = (pieces: (SerializedComponent | string)[]) => {
                for (const piece of pieces) {
                    if (typeof piece !== "object") {
                        continue;
                    }
                    if (nameOf(piece) === part.name) {
                        found.push(piece);
                    } else {
                        search(piece.children ?? []);
                    }
                }
            };
            search(within.children ?? []);
            if (found.length !== 1) {
                return undefined;
            }
            within = found[0];
        }
        return within.componentIdx;
    }

    /** `piece` of an index, when it is a literal integer (`2`). */
    function literalIndex(index: any): string | undefined {
        const value = index?.value;
        if (
            Array.isArray(value) &&
            value.length === 1 &&
            typeof value[0] === "string" &&
            /^\s*[1-9]\d*\s*$/.test(value[0])
        ) {
            return value[0].trim();
        }
        return undefined;
    }

    /**
     * The `<answer>` tag an answer made with `extend` or `copy` (`copy`) is
     * made again from, through any chain of them, when none adds content of
     * its own; else `undefined`.
     */
    function sourceAnswerOf(
        copy: SerializedComponent,
    ): SerializedComponent | undefined {
        let node: SerializedComponent | undefined = copy;
        const seen = new Set<number>();
        while (node?.componentType === "_copy") {
            if (seen.has(node.componentIdx) || !node.extending) {
                return undefined;
            }
            seen.add(node.componentIdx);
            const ownContent = (node.children ?? []).some(
                (child) => typeof child === "object" || child.trim() !== "",
            );
            const source: any = unwrapSource(node.extending as any);
            if (
                ownContent ||
                !source ||
                source.nodeIdx < 0 ||
                (source.unresolvedPath ?? []).length > 0
            ) {
                return undefined;
            }
            node =
                componentsByIdx.get(source.nodeIdx) ??
                madeByCopyOf.get(source.nodeIdx);
        }
        return node && inherits(node.componentType, "answer")
            ? node
            : undefined;
    }

    /** `index`, as written, when it is a number (`0`, `1.5`, `-1`). */
    function numberWritten(index: any): string | undefined {
        const value = index?.value;
        if (
            Array.isArray(value) &&
            value.length === 1 &&
            typeof value[0] === "string" &&
            /^\s*[-+]?(\d+\.?\d*|\.\d+)\s*$/.test(value[0])
        ) {
            return value[0].trim();
        }
        return undefined;
    }

    // the `_copy` that makes each component made with `extend` or `copy`
    // (`<answer name="a2" extend="$a"/>`), by the index of what it makes
    const madeByCopyOf = new Map<number, SerializedComponent>();
    for (const node of componentsByIdx.values()) {
        const made: any = node.attributes?._createComponentIdx;
        if (
            node.componentType === "_copy" &&
            made?.type === "primitive" &&
            typeof made.primitive?.value === "number"
        ) {
            madeByCopyOf.set(made.primitive.value, node);
        }
    }

    for (const copy of [...componentsByIdx.values()]) {
        if (copy.componentType !== "_copy" || !copy.extending) {
            continue;
        }
        const ref: any = unwrapSource(copy.extending as any);
        if (!ref || ref.nodeIdx < 0) {
            continue;
        }
        const path: any[] = ref.unresolvedPath ?? [];
        if (path.length === 0) {
            continue;
        }
        // the answer, or the `_copy` that makes it (`<answer extend="$a"/>`,
        // which makes the component the reference resolves to)
        const answer =
            componentsByIdx.get(ref.nodeIdx) ?? madeByCopyOf.get(ref.nodeIdx);
        const answerTag = answer
            ? answer.componentType === "_copy"
                ? reader.tagOfComponent(answer)
                : answer.componentType
            : undefined;
        if (!answer || !answerTag || !inherits(answerTag, "answer")) {
            continue;
        }
        // an `<answer>` made with `extend` or `copy`: its fields are its
        // source's, when it has no content of its own (below)
        const madeByCopy = answer.componentType === "_copy";
        const first = path[0];
        const reference = () =>
            doenetMLReferenceAsWritten(ref.originalPath, sources);
        const createdName: any = answer.attributes?._createComponentName;
        const answerName =
            nameOf(answer) ??
            (createdName?.type === "primitive" &&
            typeof createdName.primitive?.value === "string"
                ? createdName.primitive.value
                : undefined) ??
            "a";

        if (
            first.name in SINGULARS ||
            /^(current|submitted)Response\d+$/.test(first.name)
        ) {
            const record =
                SINGULARS[first.name] ??
                (first.name.startsWith("current")
                    ? "currentResponses"
                    : "submittedResponses");
            const positional = !(first.name in SINGULARS);
            const several = (infoOf(answer)?.minCount ?? 0) >= 2;
            if (positional || several) {
                makeError(
                    copy,
                    codedDiagnostic({
                        type: "error",
                        code: "doenet-e0102",
                        args: {
                            reason: positional ? "positional" : "several",
                            reference: reference(),
                            property: first.name,
                            record,
                            suggestion: `$${answerName}.${record}.${firstNamedField(answer)}`,
                        },
                        position: copy.position,
                        sourceDoc: copy.sourceDoc,
                    }),
                );
            }
            continue;
        }

        if (!(first.name in RECORDS)) {
            continue;
        }
        const record = first.name;

        if ((first.index ?? []).length > 0) {
            // An index right after the record, a group of several reached by
            // name (D46 part 2, DIAGNOSTICS-2.7): an error at load.
            const place = literalIndex(first.index[0]);
            const field =
                place === undefined
                    ? { name: undefined, named: false }
                    : fieldNameAt(answer, Number(place) - 1);
            makeError(
                copy,
                codedDiagnostic({
                    type: "error",
                    code: "doenet-w0188",
                    args: {
                        reference: reference(),
                        suggestion: `$${answerName}.${record}.${field.name ?? "x"}`,
                        child: field.named ? "named" : "unnamed",
                        container: "record",
                        component: "answer",
                        count: 0,
                    },
                    position: copy.position,
                    sourceDoc: copy.sourceDoc,
                }),
            );
            continue;
        }

        if (path.length < 2 || !resolvePath) {
            continue;
        }
        // The answer whose field slots these are: an answer made with
        // `extend` or `copy` and nothing of its own is its source again, with
        // the same names, so its fields are resolved from the source and its
        // slots are the source's, which it is made with; the run time
        // resolves each from the answer itself (`componentAtPath`).
        const holder = madeByCopy ? sourceAnswerOf(answer) : answer;
        if (!holder) {
            // one with content of its own (deferred): left as it was
            continue;
        }
        if (madeByCopy) {
            // the copy has its source's slots, typed as they are
            // (`propertyTypesAtLoad.ts`)
            answer.doenetAttributes ??= {};
            answer.doenetAttributes.responseFields =
                holder.doenetAttributes.responseFields ??= [];
        }

        const fieldPath = path.slice(1);
        // an index written as a number that is no position (`ci[0]`,
        // `ci[1.5]`): the DoenetML proves the field names nothing (DIAGNOSTICS-2.7)
        const noPosition = fieldPath
            .flatMap((part: any) => part.index ?? [])
            .map(numberWritten)
            .find(
                (written: string | undefined) =>
                    written !== undefined &&
                    literalIndex({ value: [written] }) === undefined,
            );
        // the first part with an index decided as the document runs
        // (`r[$i].mi`), which isn't a field path (deferred): only the names
        // up to it are checked, and the reference is left as it was, naming
        // nothing
        const runTimeAt = fieldPath.findIndex((part: any) =>
            (part.index ?? []).some(
                (index: any) => literalIndex(index) === undefined,
            ),
        );
        const flatPath: FlatPathPart[] = (
            runTimeAt === -1 ? fieldPath : fieldPath.slice(0, runTimeAt + 1)
        ).map((part: any, ind: number) => ({
            type: "flatPathPart",
            name: part.name,
            index:
                ind === runTimeAt
                    ? []
                    : (part.index ?? []).map((index: any) => ({
                          value: [literalIndex(index)!],
                      })),
        }));
        const fieldAsWritten = flatPath
            .map(
                (part) =>
                    part.name +
                    part.index.map((index) => `[${index.value[0]}]`).join(""),
            )
            .join(".");

        /**
         * For an ambiguous field, a path that reaches one of the responses
         * named by it: the name of the nearest named component holding one
         * whose source has that name, before the name (`sec1.m`).
         */
        const disambiguated = () => {
            const last = flatPath[flatPath.length - 1].name;
            for (const response of infoOf(holder)?.responses ?? []) {
                const node =
                    response.source === undefined
                        ? undefined
                        : componentsByIdx.get(response.source);
                if (!node || nameOf(node) !== last) {
                    continue;
                }
                let parent = referents.parentByIdx.get(node.componentIdx);
                while (parent && nameOf(parent) === undefined) {
                    parent = referents.parentByIdx.get(parent.componentIdx);
                }
                if (parent) {
                    return `${nameOf(parent)}.${fieldAsWritten}`;
                }
            }
            return `sec1.${fieldAsWritten}`;
        };

        const report = (
            reason:
                "noReferent" | "ambiguous" | "notResponse" | "index" | "entry",
            entryOf?: { source: string; entry: number },
        ) =>
            makeError(
                copy,
                codedDiagnostic({
                    type: "error",
                    code: "doenet-e0101",
                    args: {
                        reason,
                        reference: reference(),
                        field: fieldAsWritten,
                        record,
                        suggestion: entryOf
                            ? `$${answerName}.${record}.${entryOf.source}`
                            : `$${answerName}.${record}.${disambiguated()}`,
                        index: entryOf
                            ? String(entryOf.entry)
                            : (noPosition ?? ""),
                        source: entryOf?.source ?? "",
                    },
                    position: copy.position,
                    sourceDoc: copy.sourceDoc,
                }),
            );

        if (noPosition !== undefined) {
            report("index");
            continue;
        }

        let resolution: ReturnType<ResolvePath>;
        try {
            resolution = resolvePath(
                { path: flatPath },
                holder.componentIdx,
                false,
            );
        } catch (err) {
            const name = resolutionErrorName(err);
            if (name.includes("NonUniqueReferent")) {
                report("ambiguous");
            } else if (name.includes("NoReferent")) {
                report("noReferent");
            } else {
                throw err;
            }
            continue;
        }
        if (runTimeAt !== -1) {
            // the names up to an index decided as the document runs name
            // something; the field itself is deferred
            continue;
        }

        const info = infoOf(holder);
        const responses = info?.responses ?? [];
        const allSourcesKnown =
            info !== undefined &&
            responses.every((response) => response.source !== undefined);
        const responseOfSource = (idx: number) =>
            responses.find((response) => response.source === idx);

        // What the path reaches when the document loads: the source itself,
        // or, through a composite whose items are made as the document runs
        // (a `<repeat>`'s `r[2].mi`), what its template holds by the rest of
        // the path, which types the field.
        const unresolved = resolution.unresolvedPath ?? [];
        let source: number | undefined = resolution.nodeIdx;
        let throughComposite = false;
        let entry: number | undefined;
        if (unresolved.length > 0) {
            const reached = componentsByIdx.get(resolution.nodeIdx);
            const reachedType = reached
                ? (reader.tagOfComponent(reached) ?? reached.componentType)
                : referents.referentType(resolution.nodeIdx);
            if (reachedType !== undefined && isComposite(reachedType)) {
                throughComposite = true;
                source = undefined;
                // Not resolved until the composite makes its items (a
                // `<repeat>`'s iteration, a `<conditionalContent>`'s case): typed
                // by what its template holds by the rest of the path, read
                // here from what is written (the run time resolves the path
                // itself, `componentAtPath`).
                const template = componentsByIdx.get(resolution.nodeIdx);
                source = template
                    ? namedInTemplate(
                          template,
                          unresolved[0].name === ""
                              ? unresolved.slice(1)
                              : unresolved,
                      )
                    : undefined;
            } else if (
                unresolved.length === 1 &&
                unresolved[0].name === "" &&
                unresolved[0].index.length === 1
            ) {
                // an entry of a response holding a list (`ci[2]` of a
                // `<choiceInput selectMultiple>`, ANSWERS-1.2)
                entry = Number(unresolved[0].index[0].value[0]);
            } else {
                // a property after the source (`mi.value`): not a response's
                // source
                report("notResponse");
                continue;
            }
        }

        const response =
            source === undefined ? undefined : responseOfSource(source);
        // An answer holding a composite (a `<conditionalContent>`, a
        // `<repeat>`, a `<group>`) may have responses it makes that aren't
        // read here, so a source not among those read is not proved to be
        // no response (DIAGNOSTICS-2.7).
        const holdsComposite = (holder.children ?? []).some(
            (child) =>
                typeof child === "object" &&
                (child.componentType === "group" ||
                    isComposite(
                        reader.tagOfComponent(child) ?? child.componentType,
                    )),
        );
        if (
            !throughComposite &&
            response === undefined &&
            !holdsComposite &&
            (allSourcesKnown || entry !== undefined)
        ) {
            report("notResponse");
            continue;
        }
        // a source a composite makes as the document runs (`r[2].mi`): the
        // type of what its template holds
        const templateNode =
            source !== undefined ? componentsByIdx.get(source) : undefined;
        const types = new Set(responses.map((r) => r.type));
        let type =
            response?.type ??
            (templateNode
                ? reader.responseRead(templateNode, false).type
                : undefined) ??
            (types.size === 1 && !types.has(undefined)
                ? [...types][0]
                : undefined);
        if (entry !== undefined && type !== undefined) {
            // the entry's type, of a response holding a list
            const entryType =
                componentInfoObjects.allComponentClasses[type]
                    ?.listEntryComponentType;
            if (entryType === undefined) {
                // a response holding one value, which has no entries
                report("entry", {
                    source: fieldAsWritten.replace(/\[[^\]]*\]$/, ""),
                    entry,
                });
                continue;
            }
            type = entryType;
        }
        // the path to the source, without the entry
        const sourcePath =
            entry === undefined
                ? flatPath
                : [
                      ...flatPath.slice(0, -1),
                      { ...flatPath[flatPath.length - 1], index: [] },
                  ];

        const fields: ResponseField[] =
            (holder.doenetAttributes.responseFields ??= []);
        const keyOf = (f: ResponseField) =>
            JSON.stringify([f.path.map((p) => [p.name, p.index]), f.entry]);
        const field: ResponseField = {
            path: sourcePath,
            ...(entry === undefined ? {} : { entry }),
            ...(type ? { type } : {}),
        };
        let slot = fields.findIndex((f) => keyOf(f) === keyOf(field));
        if (slot === -1) {
            slot = fields.length;
            fields.push(field);
        }
        ref.responseSlot = {
            record,
            variable: RECORDS[record],
            slot: slot + 1,
        };
        ref.unresolvedPath = [
            {
                ...first,
                name: RECORDS[record],
                index: [{ value: [String(slot + 1)] }],
            },
        ];
    }

    return diagnostics;
}
