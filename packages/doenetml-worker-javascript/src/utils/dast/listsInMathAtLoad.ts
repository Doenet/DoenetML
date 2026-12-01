/**
 * A math is one value; several values are a `<list>` (D81). So a list in a
 * `<math>` is a type mismatch (D47, D81 item 5), the blank with
 * `doenet-w0203` (VAL-5), unless it stands as an item of brackets or is given
 * to a function:
 *
 * - `<math>$l + 1</math>`, `<math>2$l</math>` and a bare `<math>$l</math>`
 *   are each the mismatch, for every count of items (0, 1 and more): a list
 *   of one is still many things (COLL-1), and a count is a value, not a type
 *   (TYPE-1), so this is decided from the tag, when the document loads;
 * - so is a list written in the math (`<math><sequence length="1"/> +
 *   1</math>`, a `<list>` inside a `<math>`);
 * - a list that is an item of brackets is its items written there (D82):
 *   `($l)`, `[$l]`, `{$l, 7}`, `⟨$l⟩` (D82, amended), also inside an
 *   operator (`($l) + 1`); between
 *   the bracket (or a comma inside it) before it and the bracket (or a
 *   comma) after it, nothing but white space;
 * - a list given to a function (`$$f($l)`) spreads its items into the
 *   arguments (D81 item 5); that is an `<evaluate>`, not a child of the
 *   math, so it is not judged here (`listArgumentsAtLoad.ts`).
 *
 * A list here is what `listReferenceReader` calls one (`namesList`): a
 * collection (a `<list>` or typed list, a `<sequence>`, a `<collect>`, a
 * `<sort>`, a `<shuffle>`, a `<repeat>`, a chooser of several), a property
 * holding several values (`$P.xs`), or the value of a `<mathInput list>`; or
 * a collection written as a tag. An index into one (`$l[1]`) is one value,
 * and a one-shown-thing (a `<conditionalContent>`) is not judged.
 *
 * A plain `<mathInput>` holds one math, so one bound to a list
 * (`<mathInput>$l</mathInput>`, `bindValueTo="$l"`) is bound to a blank, and
 * the warning suggests `<mathInput list>`. The math a `<mathInput list>` is
 * bound with holds the list, and is not judged.
 *
 * A list of booleans is a mismatch already, as booleans
 * (`booleanNumberMixAtLoad.ts`), which runs first and leaves its blank.
 *
 * Runs after sugar (which wraps an input's content in a `<math>`) and after
 * `booleanNumberMixAtLoad.ts`, before the list forms and the value
 * references, while each reference is still a `_copy`.
 */
import type { SerializedComponent } from "./types";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import type { DiagnosticRecord } from "@doenet/utils";
import { codedDiagnostic } from "../diagnostics";
import { documentReferents } from "./valueReferences";
import { unwrapSource } from "./convertNormalizedDast";
import { attributeOf, literalText } from "./choiceErrorsAtLoad";
import { doenetMLReferenceAsWritten } from "../sourceLocation";
import { collectionTagAsWritten } from "./namesAfterCollectionsAtLoad";
import { listReferenceReader } from "./listArgumentsAtLoad";
import { writtenComponentType } from "../listTypes";
import { LIST_INPUT } from "./listInputsAtLoad";

/** The text an attribute is written as, or `undefined`. */
function textOf(attribute: unknown): string | undefined {
    return attribute === undefined ? undefined : literalText(attribute as any);
}

/** The tags of a list input, whose bound math holds a list. */
const LIST_INPUT_TYPES = new Set([LIST_INPUT]);

/**
 * A character that opens brackets, or closes them; angle brackets too
 * (D82, amended December 2026), written `⟨ ⟩` or `\langle \rangle`.
 */
const OPENING = new Set(["(", "[", "{", "⟨"]);
const CLOSING = new Set([")", "]", "}", "⟩"]);

/**
 * Whether `content`, the children of a math or of an award as written, has
 * a comma outside every bracket (`1, 2`, `x=1, y=2`, `(1,2), 3`; not
 * `(1, 2)`, `[1, 2)` or `f(1, 2)`): what reads as several values, a list
 * (D81). A component counts as one piece; `latex` reads the text as LaTeX
 * (`piecesOf`).
 */
export function hasCommaOutsideBrackets(
    content: readonly (SerializedComponent | string)[],
    latex = false,
): boolean {
    let depth = 0;
    for (const child of content) {
        if (typeof child !== "string") {
            continue;
        }
        for (const piece of piecesOf(child, latex)) {
            if (OPENING.has(piece)) {
                depth++;
            } else if (CLOSING.has(piece)) {
                depth = Math.max(0, depth - 1);
            } else if (piece === "," && depth === 0) {
                return true;
            }
        }
    }
    return false;
}

/**
 * Find each list in a `<math>` among `serializedComponents` outside brackets
 * (see above), warn, and make it a blank.
 */
export function checkListsInMathAtLoad({
    serializedComponents,
    componentInfoObjects,
    sources,
    nComponents,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
    sources: readonly string[];
    nComponents: number;
}): { diagnostics: DiagnosticRecord[]; nComponents: number } {
    const diagnostics: DiagnosticRecord[] = [];

    /** A `<math>`, the component it is a child or attribute of, and how. */
    type Found = {
        math: SerializedComponent;
        owner: SerializedComponent | undefined;
        attributeName: string | undefined;
    };
    const maths: Found[] = [];
    /** Each `<constrainToAngles>` or `<attractToAngles>`. */
    const angleComponents: SerializedComponent[] = [];

    function visit(
        component: SerializedComponent,
        owner: SerializedComponent | undefined,
        attributeName: string | undefined,
    ) {
        if (
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: component.componentType,
                baseComponentType: "constrainToAngles",
            })
        ) {
            angleComponents.push(component);
        }
        if (
            component.componentType === "math" &&
            !(owner && LIST_INPUT_TYPES.has(owner.componentType)) &&
            (component.children ?? []).some(
                (child) => typeof child === "object",
            )
        ) {
            maths.push({ math: component, owner, attributeName });
        }
        for (const child of component.children ?? []) {
            if (typeof child === "object") {
                visit(child, component, undefined);
            }
        }
        for (const [name, attribute] of Object.entries(
            component.attributes ?? {},
        )) {
            if (attribute.type === "component") {
                visit(attribute.component, component, name);
            }
        }
    }
    for (const component of serializedComponents) {
        if (typeof component === "object") {
            visit(component, undefined, undefined);
        }
    }
    if (maths.length === 0 && angleComponents.length === 0) {
        return { diagnostics, nComponents };
    }

    const referents = documentReferents({
        serializedComponents,
        componentInfoObjects,
        typeRepeatValues: true,
    });
    const { componentsByIdx, copiesByCreatedIdx } = referents;
    const componentAt = (idx: number) =>
        componentsByIdx.get(idx) ?? copiesByCreatedIdx.get(idx);
    const { namesList } = listReferenceReader({
        componentInfoObjects,
        referents,
    });

    /** Whether `child`, a child of a math, is a list (see above). */
    function isList(child: SerializedComponent) {
        if (child.doenetAttributes?.typeMixAtLoad) {
            return false;
        }
        if (child.componentType === "_copy") {
            // what an index reaches (an entry, `$l[1]`, or a row of a
            // matrix, `$m.matrix[1]`) is not judged here: a row is the
            // entries of one value (D80), not a list
            const ref: any = child.extending
                ? unwrapSource(child.extending as any)
                : undefined;
            if (
                (ref?.unresolvedPath ?? []).some(
                    (part: any) => (part.index?.length ?? 0) > 0,
                )
            ) {
                return false;
            }
            const literal = textOf(child.attributes?._createComponentOfType);
            // a bare reference, or one written as a tag (`<sequence
            // extend="$s"/>`), which is a collection as its tag says
            return literal === undefined
                ? namesList(child, false)
                : collectionTagAsWritten(
                      child,
                      componentAt,
                      componentInfoObjects,
                  ) !== undefined;
        }
        return (
            !holdsError(child) &&
            collectionTagAsWritten(child, componentAt, componentInfoObjects) !==
                undefined
        );
    }

    /**
     * Whether `component` holds an error reported already (an input written
     * in it, `doenet-e0100`): one cause gives one diagnostic (DIAG-5).
     */
    function holdsError(component: SerializedComponent): boolean {
        return (component.children ?? []).some(
            (child) =>
                typeof child === "object" &&
                (child.componentType === "_error" || holdsError(child)),
        );
    }

    // the lists among the angles of a `<constrainToAngles>` are taken out
    // of the math its sugar made, each its items (see `separateAngleLists`)
    for (const component of angleComponents) {
        const { removed, added } = separateAngleLists(component);
        if (removed.length > 0) {
            const kept = maths.filter(({ math }) => !removed.includes(math));
            maths.length = 0;
            maths.push(...kept);
        }
        for (const math of added) {
            if ((math.children ?? []).some((c) => typeof c === "object")) {
                maths.push({
                    math,
                    owner: component,
                    attributeName: undefined,
                });
            }
        }
    }

    for (const { math, owner, attributeName } of maths) {
        const children = math.children ?? [];
        const latex =
            textOf(attributeOf(math, "format"))?.toLowerCase() === "latex";
        // the pieces of the math, in order: a bracket or comma as itself, a
        // component as `null`, anything else as `"x"`
        const pieces: { piece: string | null; child?: number }[] = [];
        for (const [ind, child] of children.entries()) {
            if (typeof child === "object") {
                pieces.push({ piece: null, child: ind });
            } else {
                pieces.push(
                    ...piecesOf(child, latex).map((piece) => ({ piece })),
                );
            }
        }
        // a math the sugar made of what is written between the brackets
        // and commas of a point's or vector's coordinates
        // (`<point>($l, 7)</point>`) is written in brackets
        if (math.doenetAttributes?.writtenInBrackets) {
            pieces.unshift({ piece: "(" });
            pieces.push({ piece: ")" });
        }
        const listsOutside: SerializedComponent[] = [];
        let depth = 0;
        for (const [ind, { piece, child }] of pieces.entries()) {
            if (piece !== null) {
                if (OPENING.has(piece)) {
                    depth++;
                } else if (CLOSING.has(piece)) {
                    depth = Math.max(0, depth - 1);
                }
                continue;
            }
            const component = children[child!] as SerializedComponent;
            if (!isList(component)) {
                continue;
            }
            const before = pieces[ind - 1]?.piece;
            const after = pieces[ind + 1]?.piece;
            const anItemOfBrackets =
                depth > 0 &&
                (before === "," ||
                    (before !== undefined &&
                        before !== null &&
                        OPENING.has(before))) &&
                (after === "," ||
                    (after !== undefined &&
                        after !== null &&
                        CLOSING.has(after)));
            if (!anItemOfBrackets) {
                listsOutside.push(component);
            }
        }
        if (listsOutside.length === 0) {
            continue;
        }
        // a plain `<mathInput>` bound to the list: its content, wrapped in
        // this math by its sugar, or its `bindValueTo`
        const boundInput =
            owner !== undefined &&
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: owner.componentType,
                baseComponentType: "mathInput",
            }) &&
            (attributeName === "bindValueTo" ||
                (attributeName === undefined &&
                    (owner.children ?? []).includes(math)));
        for (const component of listsOutside) {
            const { source, form } = asWritten(component);
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0203",
                    args: {
                        reason: boundInput
                            ? "mathInputBoundToList"
                            : "listInMath",
                        source,
                        form,
                    },
                    position: component.position ?? math.position,
                    sourceDoc: component.sourceDoc ?? math.sourceDoc,
                }),
            );
            blankPlace(math, component, source);
        }
    }

    return { diagnostics, nComponents };

    /**
     * Take the lists out of the angles written as text and references in
     * `component`, a `<constrainToAngles>` or `<attractToAngles>`, so that
     * each list is its items, one angle each, beside the other angles
     * written there (lists usable in `<constrainToAngles>`, decided
     * 2026-12-01). An angle here is what is written between two commas
     * outside brackets; it is a list when it is only references, separated
     * by white space, and one of them is a list (`$l`, `$l $m`, `$a $l`).
     * Then each of those references is an angle, or a list of angles, of
     * its own: `$l, pi/4`, `pi/4, $l`, `$l $m` and `$l, $a` give every item
     * and angle. Anything else stays as the sugar made it: references with
     * no list (`$a $b` is their product, `$a, $b` two angles), and text
     * (`3 pi / 4`, `$a + pi/4`), where a list is an operand, the mismatch
     * (`$l + pi/4`, `$l pi/4`).
     *
     * The sugar (`ConstrainToAngles.js`) made one `<mathList>` of the
     * references when only references are written, whose entries are the
     * references written between commas, and a `<math>` of those written
     * next to each other; else one `<math>` of all. Returns the maths taken
     * out and those made.
     */
    function separateAngleLists(component: SerializedComponent): {
        removed: SerializedComponent[];
        added: SerializedComponent[];
    } {
        const removed: SerializedComponent[] = [];
        const added: SerializedComponent[] = [];
        const isReference = (child: string | SerializedComponent) =>
            typeof child === "object" &&
            child.componentType === "_copy" &&
            child.extending !== undefined &&
            "Ref" in child.extending;
        /** Whether `children` are references, one of them a list. */
        const referencesWithList = (
            children: (string | SerializedComponent)[],
        ) =>
            children.some((child) => typeof child === "object") &&
            children.every((child) =>
                typeof child === "string"
                    ? child.trim() === ""
                    : isReference(child),
            ) &&
            children.some(
                (child) => typeof child === "object" && isList(child),
            );
        const fromSugar = (child: string | SerializedComponent) =>
            typeof child === "object" &&
            child.doenetAttributes?.createdFromSugar === true;
        const newComponent = (
            componentType: string,
            children: (string | SerializedComponent)[],
            from: SerializedComponent,
        ): SerializedComponent => ({
            type: "serialized",
            componentType,
            componentIdx: nComponents++,
            attributes: {},
            children,
            state: {},
            doenetAttributes: { createdFromSugar: true },
            position: from.position,
            sourceDoc: from.sourceDoc,
        });

        const children = component.children ?? [];
        for (const [ind, wrapper] of children.entries()) {
            if (typeof wrapper !== "object" || !fromSugar(wrapper)) {
                continue;
            }
            if (wrapper.componentType === "mathList") {
                // an entry `$l $m` is a `<math>` of its references: with a
                // list among them, each is an entry
                const entries: (string | SerializedComponent)[] = [];
                for (const entry of wrapper.children ?? []) {
                    if (
                        typeof entry === "object" &&
                        entry.componentType === "math" &&
                        fromSugar(entry) &&
                        referencesWithList(entry.children ?? [])
                    ) {
                        removed.push(entry);
                        entries.push(
                            ...(entry.children ?? []).filter(
                                (child) => typeof child === "object",
                            ),
                        );
                    } else {
                        entries.push(entry);
                    }
                }
                wrapper.children = entries;
            } else if (wrapper.componentType === "math") {
                const segments = commaSeparated(wrapper.children ?? []);
                if (!segments.some(referencesWithList)) {
                    continue;
                }
                // the other angles, between the lists, stay one math each,
                // with their commas
                const replacements: SerializedComponent[] = [];
                let run: (string | SerializedComponent)[] = [];
                const endRun = () => {
                    if (
                        run.some(
                            (child) =>
                                typeof child === "object" ||
                                child.trim() !== "",
                        )
                    ) {
                        const math = newComponent("math", run, wrapper);
                        replacements.push(math);
                        added.push(math);
                    }
                    run = [];
                };
                for (const segment of segments) {
                    if (referencesWithList(segment)) {
                        endRun();
                        replacements.push(
                            newComponent(
                                "mathList",
                                segment.filter(
                                    (child) => typeof child === "object",
                                ),
                                wrapper,
                            ),
                        );
                    } else {
                        if (run.length > 0) {
                            run.push(",");
                        }
                        run.push(...segment);
                    }
                }
                endRun();
                removed.push(wrapper);
                children.splice(ind, 1, ...replacements);
                // only one child is made by the sugar
                break;
            }
        }
        return { removed, added };
    }

    /** The list as written, for the message, and its form. */
    function asWritten(component: SerializedComponent): {
        source: string;
        form: "reference" | "tag";
    } {
        if (
            component.componentType === "_copy" &&
            component.extending &&
            textOf(component.attributes?._createComponentOfType) === undefined
        ) {
            const ref: any = unwrapSource(component.extending as any);
            return {
                source: doenetMLReferenceAsWritten(ref?.originalPath, sources),
                form: "reference",
            };
        }
        const tag =
            component.componentType === "_copy"
                ? (componentInfoObjects.componentTypeAsWritten(
                      textOf(component.attributes?._createComponentOfType)!,
                  ) ?? "list")
                : writtenComponentType(component);
        return { source: `<${tag}>`, form: "tag" };
    }

    /** Make `component` a blank: a reference that names nothing (D37). */
    function blank(component: SerializedComponent, written: string) {
        const ref: any =
            component.componentType === "_copy" && component.extending
                ? unwrapSource(component.extending as any)
                : undefined;
        const blanked = component as any;
        blanked.componentType = "_copy";
        blanked.attributes = {};
        blanked.children = [];
        blanked.state = {};
        blanked.doenetAttributes = {
            noReferent: true,
            typeMixAtLoad: true,
            typeMixSource: written,
        };
        blanked.extending = {
            Ref: {
                nodeIdx: -1,
                unresolvedPath: null,
                originalPath: ref?.originalPath ?? [],
                nodesInResolvedPath: [],
            },
        };
    }

    /**
     * Make the place of `child`, one of `parent`'s children, a blank, as
     * `booleanNumberMixAtLoad.ts` does: a bare reference is made the blank;
     * a tag written there is a component of its own, which a reference
     * elsewhere still reads, so a new blank takes its place and the tag is
     * kept in a `<setup>` after it.
     */
    function blankPlace(
        parent: SerializedComponent,
        child: SerializedComponent,
        written: string,
    ) {
        const children = parent.children ?? [];
        const ind = children.indexOf(child);
        const bare =
            child.componentType === "_copy" &&
            child.attributes?._createComponentOfType === undefined;
        if (bare || ind === -1) {
            blank(child, written);
            return;
        }
        const sourceDoc = child.sourceDoc ?? parent.sourceDoc;
        const newBlank: SerializedComponent = {
            type: "serialized",
            componentType: "_copy",
            componentIdx: nComponents++,
            attributes: {},
            children: [],
            state: {},
            doenetAttributes: {},
            position: child.position,
            sourceDoc,
        };
        blank(newBlank, written);
        children[ind] = newBlank;
        children.push({
            type: "serialized",
            componentType: "setup",
            componentIdx: nComponents++,
            attributes: {},
            children: [child],
            state: {},
            doenetAttributes: {},
            position: child.position,
            sourceDoc,
        });
    }
}

/**
 * `children`, the text and components of a math, split at each comma
 * outside brackets, the commas left out.
 */
function commaSeparated(
    children: (string | SerializedComponent)[],
): (string | SerializedComponent)[][] {
    const segments: (string | SerializedComponent)[][] = [[]];
    let depth = 0;
    for (const child of children) {
        if (typeof child === "object") {
            segments[segments.length - 1].push(child);
            continue;
        }
        let text = "";
        for (const char of child) {
            if (OPENING.has(char)) {
                depth++;
            } else if (CLOSING.has(char)) {
                depth = Math.max(0, depth - 1);
            }
            if (char === "," && depth === 0) {
                if (text !== "") {
                    segments[segments.length - 1].push(text);
                }
                segments.push([]);
                text = "";
            } else {
                text += char;
            }
        }
        if (text !== "") {
            segments[segments.length - 1].push(text);
        }
    }
    return segments;
}

/**
 * The pieces of `text`, written in a math, that place a component in it: an
 * opening or closing bracket or a comma as itself, and `"x"` for anything
 * else, white space left out. `\left` and `\right` are left out; in LaTeX,
 * `\{` and `\}` are a set's braces, and `{` and `}` group, so are `"x"`.
 * `\langle` and `\rangle` are angle brackets, as `⟨` and `⟩` are.
 */
function piecesOf(text: string, latex: boolean): string[] {
    const pieces: string[] = [];
    const stripped = text
        .replace(/\\(left|right)(?![a-zA-Z])/g, "")
        .replace(/\\langle(?![a-zA-Z])/g, "⟨")
        .replace(/\\rangle(?![a-zA-Z])/g, "⟩");
    for (let i = 0; i < stripped.length; i++) {
        const char = stripped[i];
        if (char.trim() === "") {
            continue;
        }
        if (
            char === "\\" &&
            (stripped[i + 1] === "{" || stripped[i + 1] === "}")
        ) {
            pieces.push(stripped[i + 1]);
            i++;
        } else if (latex && (char === "{" || char === "}")) {
            pieces.push("x");
        } else if (OPENING.has(char) || CLOSING.has(char) || char === ",") {
            pieces.push(char);
        } else {
            pieces.push("x");
        }
    }
    return pieces;
}
