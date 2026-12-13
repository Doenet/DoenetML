/**
 * A math is one value; several values are a `<list>` (LISTS-1.7). So a list in a
 * `<math>` is a type mismatch (VALUES-1.4, LISTS-1.7), the blank with
 * `doenet-w0203` (VALUES-1.2), unless it stands as an item of brackets or is given
 * to a function:
 *
 * - `<math>$l + 1</math>`, `<math>2$l</math>` and a bare `<math>$l</math>`
 *   are each the mismatch, for every count of items (0, 1 and more): a list
 *   of one is still many things (LISTS-1.3), and a count is a value, not a type
 *   (TYPES-2.1), so this is decided from the tag, when the document loads;
 * - so is a list written in the math (`<math><sequence length="1"/> +
 *   1</math>`, a `<list>` inside a `<math>`);
 * - a list that is an item of brackets is its items written there (LISTS-2.9):
 *   `($l)`, `[$l]`, `{$l, 7}`, `⟨$l⟩` (LISTS-2.9, amended), also inside an
 *   operator (`($l) + 1`); between
 *   the bracket (or a comma inside it) before it and the bracket (or a
 *   comma) after it, nothing but white space;
 * - a list given to a function (`$$f($l)`) spreads its items into the
 *   arguments (LISTS-1.7); that is an `<evaluate>`, not a child of the
 *   math, so it is not judged here (`listArgumentsAtLoad.ts`).
 *
 * A list here is what the description of a collection calls one
 * (`namesList`, `collectionsAtLoad.ts`): a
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
import { collectionDescriber } from "./collectionsAtLoad";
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
 * (LISTS-2.9, amended December 2026), written `⟨ ⟩` or `\langle \rangle`.
 */
const OPENING = new Set(["(", "[", "{", "⟨"]);
const CLOSING = new Set([")", "]", "}", "⟩"]);

/**
 * Whether `content`, the children of a math or of an award as written, has
 * a comma outside every bracket (`1, 2`, `x=1, y=2`, `(1,2), 3`; not
 * `(1, 2)`, `[1, 2)` or `f(1, 2)`): what reads as several values, a list
 * (LISTS-1.7). A component counts as one piece; `latex` reads the text as LaTeX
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

    function visit(
        component: SerializedComponent,
        owner: SerializedComponent | undefined,
        attributeName: string | undefined,
    ) {
        if (
            (component.componentType === "math" ||
                // the coordinates of a point or vector (its content,
                // `coords` or `displacement`), one value too
                component.componentType === "coords") &&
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
    if (maths.length === 0) {
        return { diagnostics, nComponents };
    }

    const referents = documentReferents({
        serializedComponents,
        componentInfoObjects,
        typeRepeatValues: true,
    });
    const collections = collectionDescriber({
        componentInfoObjects,
        referents,
    });
    const { namesList, isCollection } = collections;

    /** Whether `child`, a child of a math, is a list (see above). */
    function isList(child: SerializedComponent) {
        if (child.doenetAttributes?.typeMixAtLoad) {
            return false;
        }
        if (child.componentType === "_copy") {
            // what an index reaches (an entry, `$l[1]`, or a row of a
            // matrix, `$m.matrix[1]`) is not judged here: a row is the
            // entries of one value (NAMES-1.3), not a list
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
                ? namesList(child, false) ||
                      namesGroupOfList(child, collections)
                : isCollection(child);
        }
        return !holdsError(child) && isCollection(child);
    }

    /**
     * Whether `component` holds an error reported already (an input written
     * in it, `doenet-e0100`): one cause gives one diagnostic (DIAGNOSTICS-2.5).
     */
    function holdsError(component: SerializedComponent): boolean {
        return (component.children ?? []).some(
            (child) =>
                typeof child === "object" &&
                (child.componentType === "_error" || holdsError(child)),
        );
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
                            : math.componentType === "coords"
                              ? "listInCoordinates"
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

    /** Make `component` a blank: a reference that names nothing (VALUES-1.2). */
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

/**
 * Whether `copy`, a reference by itself, names a `<group>` that stands for
 * one list (LISTS-2.4): a group of one component that is a collection or a
 * reference to one (`<group><mathList>1 2</mathList></group>`,
 * `<group>$ml</group>`, `<group><repeat …/></group>`), also through a group
 * inside. Where one value is read it is the list, and as a function's
 * argument it is given as the list is (`$$f($g)` is `$$f($ml)`, #2794).
 */
export function namesGroupOfList(
    copy: SerializedComponent,
    collections: ReturnType<typeof collectionDescriber>,
): boolean {
    const ref: any = copy.extending
        ? unwrapSource(copy.extending as any)
        : undefined;
    if (!ref || ref.nodeIdx < 0 || (ref.unresolvedPath ?? []).length > 0) {
        return false;
    }
    const group = collections.componentAt(ref.nodeIdx);
    if (group?.componentType !== "group") {
        return false;
    }
    const only = collections.standsFor(group);
    if (only?.length !== 1 || !("componentType" in only[0])) {
        return false;
    }
    const component = only[0] as SerializedComponent;
    return component.componentType === "_copy"
        ? collections.namesList(component, false)
        : collections.isCollection(component);
}
