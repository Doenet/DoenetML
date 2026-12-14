/**
 * The errors of a `<sort>`, `<sortIndices>` or `<shuffle>` whose items are
 * not of one type, decided when the document loads (LISTS-2.5,
 * DIAGNOSTICS-1.1):
 *
 * - `doenet-e0076`: items of more than one type, as a `<number>` and a
 *   `<text>`, or a `<math>` and a `<group>` of several components. Of a
 *   `<tally>` or `<markers>` too, whose categories or markers are of one
 *   type (TYPES-2.6): there each component a wrapper of several holds
 *   (a `<group>`) counts on its own, as the tally counts it, and the tag
 *   becomes the error, as a `<sortIndices>` does;
 * - `doenet-e0077`: a `<sort>` or `<sortIndices>` of an item holding
 *   several components (a
 *   `<group>` of several, or the items of a `<repeat>`, `<select>` or
 *   `<conditionalContent>` that each hold several), which has nothing to be
 *   compared by.
 *
 * What an item is follows LISTS-2.5: a child that is a list or a collection is
 * flattened into its items; a wrapper (a `<group>`, an iteration, a pick, a
 * case) is not, and with one component it stands for that component.
 *
 * What a type is follows LISTS-2.5 (`utils/componentKinds.ts`): a value (a
 * `<math>`, a `<text>`, an input) is of its value's type, with integer,
 * number and math one type; an object (a `<point>`, a `<line>`, an `<atom>`)
 * is of its tag, with the tags built on it; and all content (a `<p>`, a
 * `<feedback>`, an `<m>`, a `<label>`) is one type, with an item holding
 * several components. A `<shuffle>` compares nothing, but takes one type all
 * the same, so that the two agree (LISTS-2.5).
 *
 * A `<sort>` or `<sortIndices>` compares values by value, and points and
 * vectors by a coordinate. Other objects, and content, have no value to be
 * compared by, so a sort of them needs `sortByProp`, and without it is
 * `doenet-e0080`.
 *
 * Only what the DoenetML says is read (DIAGNOSTICS-1.1). An item whose type it does
 * not say (a reference to a property of a composite, the `valueName` of a
 * `<repeat>` whose `for` does not decide it) is left out of the decision,
 * so the error is reported only for the types that are known; and a
 * reference that names nothing is a blank, of no type. A reference to a
 * `<slider>` or a `<choiceInput>` is of the type of its value, decided from
 * what is written (`propertyTypesAtLoad.ts`, TYPES-1.1), and left out when
 * what is written doesn't decide it. An input written as an item is an
 * error, made so before any of this is read
 * (`inputsWrittenWhereNotShownAtLoad`, `doenet-e0100`), and an error adds
 * no type and nothing more. A `<sort>` or
 * `<shuffle>` that is an error is marked
 * (`doenetAttributes.reorderErrorAtLoad`), is not made a list
 * (`listForms.ts`), and shows the same error in place of its items, kept
 * once. A `<sortIndices>`, which sorts as a `<sort>` does but is not a
 * composite, becomes that error itself.
 *
 * A `<repeat>`'s `for` holds one type too (REPEATS-2.1, LISTS-2.5), read as a
 * `<shuffle>`'s children are: `doenet-e0081`, reported at the `for`, for
 * items of more than one type, or, with `type` written, an item of another
 * type than it says. The repeat is marked as a `<sort>` is, and shows the
 * error in place of its iterations. The same reading gives the type of the
 * repeat's `valueName` (`repeatValueType`, read by `documentReferents`).
 */
import { collectsNoComponentType } from "./collectComponentTypeAtLoad";
import type { SerializedComponent } from "./types";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import { codedDiagnostic } from "../diagnostics";
import { errorComponentState } from "./errors";
import {
    type ReorderErrorAtLoad,
    reorderErrorDiagnostic,
} from "../reorderErrors";
import { documentReferents } from "./valueReferences";
import { staticValueReferenceTarget } from "../valueReference";
import { isCopySource, unwrapSource } from "./convertNormalizedDast";
import { attributeOf, literalText } from "./choiceErrorsAtLoad";
import { sequenceEntryComponentType } from "../sequence";
import { kindOfComponentType } from "../componentKinds";
import { LIST_TYPES, listTypeNamed } from "../listTypes";
import { typeHasProperty } from "./typeChangeAtLoad";
import { propertyDifferingOnlyInCase, suggestionArgs } from "./nameCase";

/**
 * An item of a `<sort>` or `<shuffle>`: one component, of the tag `tag`, or
 * an item holding `count` components, which is a `<group>` (`how` is
 * `"group"`) or an item of the collection `tag` (`"item"`), whose
 * components a `<collect>` of `first` collects, if known; or an empty list
 * of content (`"emptyContent"`, `tag` `list`, `count` 0: an empty
 * `<list type="content">`, or an empty `<list>` with no `type` written in
 * one), which is content where it is an item (LISTS-1.8, LISTS-2.8).
 */
type Item =
    | {
          kind: "one";
          tag: string;
          piece?: string;
          /**
           * The types of its properties decided from what is written
           * (`doenetAttributes.propertyTypes`), which give an input's
           * value its type (a `<slider>`, a `<choiceInput>`)
           */
          propertyTypes?: Record<string, string>;
      }
    | {
          kind: "several";
          tag: string;
          count: number;
          how: "group" | "item" | "emptyContent";
          first?: string;
          /** what it holds, as written */
          children: (SerializedComponent | string)[];
          /**
           * The option or case of the `<select>` or `<conditionalContent>`
           * `container` it is, the `ordinal`th of its kind, if it is one
           */
          part?: {
              container: SerializedComponent;
              branch: "option" | "case" | "else";
              ordinal: number;
          };
      };

/**
 * The items found, and whether there may be others not known. For the items
 * of a repeat's `for` (`forItemsOf`), `placesKnown`: how many of the first
 * items are known to be in their place as the document runs. `error`: what is not
 * known is an error reported already (an `_error`, or a wrapper holding one,
 * as an input written in a list is, `doenet-e0100`), so nothing more is said
 * of it.
 */
type Items = {
    items: Item[];
    unknown: boolean;
    placesKnown?: number;
    error?: boolean;
    /**
     * What is not known is only what a `<collect>` with no
     * `componentType` holds, reported at it (`doenet-w0252`,
     * `collectComponentTypeAtLoad.ts`), so the checks that would say they
     * can't read it say nothing (DIAGNOSTICS-2.4).
     */
    uncollected?: boolean;
};

const NONE: Items = { items: [], unknown: false };
const UNKNOWN: Items = { items: [], unknown: true };
/** An error reported already, of no type known (`Items.error`). */
const ERROR: Items = { items: [], unknown: true, error: true };
/** What a `<collect>` with no `componentType` holds (`Items.uncollected`). */
const UNCOLLECTED: Items = { items: [], unknown: true, uncollected: true };

/**
 * The lists an author fills with what is written in them (others, a
 * `<sequence>`, a `<sampleRandomNumbers>`, make their entries from their
 * attributes).
 */
const AUTHORED_LISTS = new Set([
    "mathList",
    "numberList",
    "textList",
    "booleanList",
    "intervalList",
    "pointList",
    "vectorList",
]);

/** The composites that reorder their items, which are flattened. */
const REORDERED = new Set(["sort", "shuffle"]);

/**
 * The collections an index picks one of the items of (`$l[2]`, `$so[2]`,
 * `$sel[1]`), each read as one of those items. (A repeat's iteration is
 * read from its template.)
 */
const ITEMS_PICKED_BY_INDEX = new Set([
    "list",
    "select",
    "sort",
    "shuffle",
    "collect",
]);

/**
 * The components that take items of one type: those that reorder them, and
 * a `<tally>` and `<markers>`, whose categories or markers are of one type
 * (TYPES-2.6).
 */
const CHECKED = new Set(["sort", "sortIndices", "shuffle", "tally", "markers"]);

/** The types a `<repeat>`'s `type` gives the text in its `for` (the sugar's). */
const REPEAT_TYPES = ["math", "text", "number", "boolean"];

/** The components that order their items (the message speaks of sorting). */
const ORDERS = new Set(["sort", "sortIndices", "shuffle"]);

/** The components that compare their items, and so take no item of several. */
const SORTS = new Set(["sort", "sortIndices"]);

/**
 * The children of a case or an option, through the `<group>` with no
 * attributes that its sugar wraps them in.
 */
function withoutSugarGroup(children: (SerializedComponent | string)[]) {
    const shown = children.filter(
        (child) => typeof child !== "string" || child.trim() !== "",
    );
    const [only] = shown;
    if (
        shown.length === 1 &&
        typeof only === "object" &&
        only.componentType === "group" &&
        Object.keys(only.attributes ?? {}).length === 0
    ) {
        return only.children;
    }
    return children;
}

/**
 * The tags of the inputs that are not built on `_input`: an input is a thing
 * an author interacts with, shown where it is written (REFERENCES-1.11).
 */
const INPUTS_NOT_ON_INPUT = new Set([
    "slider",
    "codeEditor",
    "subsetOfRealsInput",
    "orbitalDiagramInput",
]);

/** The blank text, comments and setups a wrapper's one component ignores. */
function heldByWrapper(children: (SerializedComponent | string)[]) {
    return children.filter((child) =>
        typeof child === "string"
            ? child.trim() !== ""
            : child.componentType !== "setup" &&
              child.componentType !== "_repeatSetup",
    );
}

/**
 * What the `for` of the `<repeat>` `repeat` holds, as written (before the
 * sugar) or as the sugar made it.
 */
function forChildren(
    repeat: SerializedComponent,
): (SerializedComponent | string)[] | undefined {
    const forAttribute: any = attributeOf(repeat, "for");
    const children =
        forAttribute?.type === "component"
            ? forAttribute.component?.children
            : forAttribute?.type === "unresolved"
              ? forAttribute.children
              : undefined;
    return Array.isArray(children) ? children : undefined;
}

/**
 * The tag of `component` if it is an input written as a tag
 * (`<mathInput/>`, or one made with `copy` or `extend`,
 * `<mathInput extend="$mi"/>`), else `undefined`.
 */
function writtenInputTag(
    component: SerializedComponent,
    componentInfoObjects: ComponentInfoObjects,
) {
    let tag: string | undefined = component.componentType;
    if (tag === "_copy") {
        const created = component.attributes?._createComponentOfType;
        tag =
            created === undefined
                ? undefined
                : componentInfoObjects.componentTypeAsWritten(
                      literalText(created) ?? "",
                  );
    }
    return tag !== undefined &&
        (INPUTS_NOT_ON_INPUT.has(tag) ||
            (tag in componentInfoObjects.allComponentClasses &&
                componentInfoObjects.isInheritedComponentType({
                    inheritedComponentType: tag,
                    baseComponentType: "_input",
                })))
        ? tag
        : undefined;
}

/**
 * The inputs written as items of a `<list>`, `<sort>` or `<shuffle>`
 * holding `children` (`inputsWrittenWhereNotShownAtLoad`, which also asks
 * it whether one component is an input):
 * each written there (`<slider/>`, or `<slider extend="$s"/>`, which is an
 * input too), or as the one component of a wrapper that is an item there (a
 * `<group>`, an iteration, a pick or a case, which stands for it, LISTS-2.4).
 * A reference to an input (`$s`) is its value (REFERENCES-1.3), not one of these. A
 * list, `<sort>` or `<shuffle>` inside is a collection of its own, whose
 * inputs are its own. This is the item reader's reading of an item
 * (`itemReader`), so every collection reading items agrees.
 */
export function inputsWrittenAsItems(
    children: (SerializedComponent | string)[],
    componentInfoObjects: ComponentInfoObjects,
): { input: SerializedComponent; tag: string }[] {
    function inputTag(component: SerializedComponent) {
        return writtenInputTag(component, componentInfoObjects);
    }
    function oneHeld(
        held: (SerializedComponent | string)[],
    ): { input: SerializedComponent; tag: string }[] {
        const shown = heldByWrapper(held);
        const [only] = shown;
        return shown.length === 1 && typeof only === "object"
            ? asItem(only)
            : [];
    }
    function asItem(
        component: SerializedComponent,
    ): { input: SerializedComponent; tag: string }[] {
        const tag = inputTag(component);
        if (tag !== undefined) {
            return [{ input: component, tag }];
        }
        if (component.extending !== undefined) {
            return [];
        }
        const type = component.componentType;
        if (
            type === "group" ||
            type === "repeat" ||
            type === "repeatForSequence"
        ) {
            return oneHeld(component.children ?? []);
        }
        if (type === "select" || type === "conditionalContent") {
            return (component.children ?? []).flatMap((part) =>
                typeof part === "object" &&
                (part.componentType === "option" ||
                    part.componentType === "case")
                    ? oneHeld(withoutSugarGroup(part.children ?? []))
                    : [],
            );
        }
        return [];
    }
    return children.flatMap((child) =>
        typeof child === "object" ? asItem(child) : [],
    );
}

/**
 * The wrappers (LISTS-2.4): a `<group>`, a `<module>`, a `<repeat>` or
 * `<repeatForSequence>` (its template), a `<select>` (its options) and a
 * `<conditionalContent>` (its cases), which hold what is written in them
 * for what holds them, where it is shown or not. Also the containers the
 * parser's sugar adds before this pass, which hold what the author wrote
 * for the tag holding them: the `_postponeRenderContainer` of a
 * `<solution>`, `<givenAnswer>` (a pretzel's `<answer>`), and an `<aside>`
 * or `<proof>` with `postponeRendering`, and the `_pretzelArranger` of a
 * `<pretzel>`.
 */
const WRAPPERS = new Set([
    "group",
    "module",
    "_postponeRenderContainer",
    "_pretzelArranger",
    "repeat",
    "repeatForSequence",
    "_repeatSetup",
    "select",
    "option",
    "conditionalContent",
    "case",
    "else",
]);

/**
 * The tags that name something in a few words, which show their children
 * but may not hold an input (REFERENCES-1.3), with the tags built on them.
 */
const NAMES = ["label", "title", "shortDescription"];

/**
 * The inputs that read their children as their value, in a `<math>` (or,
 * for a `<textInput>`, a `<text>`) their
 * sugar makes (`returnWrapNonLabelsDescriptionsSugarFunction`) or reads,
 * not shown: an input there is read as its value, so is an error (REFERENCES-1.3).
 * Their `<label>`, `<description>` and `<shortDescription>` are their own,
 * and shown.
 */
const INPUTS_READING_CHILDREN = ["mathInput", "matrixInput", "textInput"];
const OWN_PARTS_OF_INPUT = ["label", "description", "shortDescription"];

/**
 * The collections that show their items (LISTS-1.8): an item
 * that is content, a `<p>` or a wrapper of several, is shown there, so an
 * input in it is no error (REFERENCES-1.3, 98b44b0); only an input written as an
 * item, or as a wrapper's one component, is, since it would stand for a
 * value.
 */
const SHOWS_ITEMS = new Set(["list", "sort", "shuffle"]);

/**
 * An input written as a child of a tag that does not show its children is
 * an error at load (`doenet-e0100`, REFERENCES-1.11): an input is shown where it
 * is written, not a value, and there it can't be shown; a reference to it
 * (`$s`) is its value (REFERENCES-1.3). A tag shows its children when its class
 * renders them (`renderChildren`): a `<p>`, a `<div>`, a section, an
 * `<li>`, a `<label>`, a `<feedback>`, an `<answer>`, a `<graph>`, an
 * input, and the like (also a `<caption>` and a `<description>`, which
 * may hold long content). Some that show their children may not hold an
 * input all the same (REFERENCES-1.3): a `<label>`, `<title>` or
 * `<shortDescription>` (`NAMES`) names something, often an input, in a few
 * words, so an input in one has no meaning; a `<ref>`'s children are the
 * text of its link, clicked as a whole, so an input there can't be used;
 * and a `<choice>` of an inline `<choiceInput>` (or inline `<answer>`) is
 * shown as text in its menu (a choice of a `<choiceInput>` shown as a list
 * of choices shows an input, and may hold one, `inlineChoiceInput`). The
 * others are an error to write an input in: a
 * `<list>` (with or without `type`), a typed list (`<mathList>`, …), a
 * `<sort>` or `<shuffle>`, a list operator (`<tally>`, `<sortIndices>`,
 * `<argMin>`, `<indexOf>`, …), a `<math>`, a `<text>`, a `<point>`, a
 * `<sum>`, a `<row>` or `<column>` of a `<matrix>` (which the matrix's
 * sugar makes a `matrixRow` or `matrixColumn`, not the `<row>` of a
 * `<tabular>`), and so on. A `<setup>` shows nothing, but it is where a
 * named input is defined for its references, so an input there is no
 * error.
 *
 * This holds at any depth (REFERENCES-1.3, 98b44b0): an input is the error when
 * any tag around it, up to a `<setup>`, may not hold one, the nearest
 * named, so `<tally><group><mathInput/> <math>4</math></group></tally>`
 * and `<math><p><mathInput/></p></math>` are the error, and
 * `<p><group><mathInput/></group></p>` is not. A wrapper (`WRAPPERS`)
 * is not such a tag, nor a tag that shows its children. A `<list>`,
 * `<sort>` or `<shuffle>` shows its items (`SHOWS_ITEMS`), so there only
 * an input written as an item, or as the one component of a wrapper that
 * is an item, as the item reader reads items (`inputsWrittenAsItems`), is
 * the error; a wrapper of several or a `<p>` there is content, shown.
 * An input in an attribute (as the `<answer>` sugar makes one) is not
 * written as a child, and is not read here. A tag the document doesn't
 * know (its own error, `doenet-e0002`) is not read as holding anything:
 * an input in it is read for the tag around it.
 *
 * The error is at the input, which becomes it (an `_error`), so every pass
 * after it, and the run time, read nothing else there: no type, and no
 * other diagnostic (the tag holding it is that error as the document runs,
 * as a component that can't show an error becomes its child's). Runs
 * first among the passes reading items (before `decideListTypesAtLoad`).
 */
/**
 * Whether `list`, a `<list>`, has a literal `type` naming a value type, a
 * point, a vector or an interval (LISTS-2.8): it is made that typed list,
 * which shows no children.
 */
function namesListOfValues(list: SerializedComponent) {
    const attribute = attributeOf(list, "type");
    const value = attribute === undefined ? undefined : literalText(attribute);
    if (value === undefined) {
        return false;
    }
    // matched exactly, as a tag is (TYPES-2.5)
    return Object.prototype.hasOwnProperty.call(LIST_TYPES, value);
}

export function inputsWrittenWhereNotShownAtLoad({
    serializedComponents,
    componentInfoObjects,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
}) {
    const diagnostics: ReturnType<typeof codedDiagnostic>[] = [];
    const visited = new Set<SerializedComponent>();
    /** The nearest non-wrapper holder of each component visited. */
    const parentOf = new Map<
        SerializedComponent,
        { holder?: string; holderComponent?: SerializedComponent }
    >();
    const allClasses = componentInfoObjects.allComponentClasses as Record<
        string,
        any
    >;
    type Reason = "names" | "choice" | "link" | "notShown";
    function report(
        inputs: {
            input: SerializedComponent;
            tag: string;
            copy?: string;
            /**
             * an inline `<choiceInput>` or `<answer>` made with `copy` or
             * `extend` from one whose choice holds the input `tag`
             */
            choices?: boolean;
        }[],
        tag: string,
        reason: Reason,
    ) {
        for (const { input, tag: inputTag, copy, choices } of inputs) {
            const extending: any = input.extending;
            const diagnostic = codedDiagnostic({
                type: "error",
                code: "doenet-e0100",
                args: {
                    input: inputTag,
                    tag,
                    reason,
                    copied: choices
                        ? "choices"
                        : copy === undefined
                          ? "no"
                          : "yes",
                    copyTag: copy ?? "",
                    copyAttribute:
                        copy !== undefined &&
                        extending !== undefined &&
                        "CopyWithStateAttribute" in extending
                            ? "copyWithState"
                            : copy !== undefined &&
                                extending !== undefined &&
                                !isCopySource(extending)
                              ? "extend"
                              : "copy",
                },
                position: input.position,
                sourceDoc: input.sourceDoc,
            });
            diagnostics.push(diagnostic);
            const error = input as any;
            error.componentType = "_error";
            error.state = errorComponentState(diagnostic.message, diagnostic);
            error.attributes = {};
            error.children = [];
            error.doenetAttributes = {};
            delete error.extending;
            delete error.variants;
        }
    }
    /**
     * The tag `component` is, as written and as its class, with `holder` the
     * tag of the nearest component holding it that is not a wrapper: what a
     * `copy` or `extend` makes, and a `<row>` or `<column>` of a `<matrix>`
     * its `matrixRow` or `matrixColumn` (written as `<row>` or `<column>`,
     * also when renamed already).
     */
    function tagOf(component: SerializedComponent, holder?: string) {
        let written: string | undefined = component.componentType;
        if (written === "_copy") {
            const created = component.attributes?._createComponentOfType;
            written =
                created === undefined
                    ? undefined
                    : componentInfoObjects.componentTypeAsWritten(
                          literalText(created) ?? "",
                      );
        }
        if (written === undefined) {
            return undefined;
        }
        const type =
            holder === "matrix" && (written === "row" || written === "column")
                ? written === "row"
                    ? "matrixRow"
                    : "matrixColumn"
                : written;
        // a `<row>` or `<column>` of a matrix renamed before this pass
        // (`matrixRowsAtLoad.ts`) keeps the tag the author wrote
        return {
            written: (component as any).authoredComponentType ?? written,
            type,
        };
    }
    /**
     * The boolean an `inline` attribute written as text is, as the document
     * reads it (`inline` with no value is true, `"true"` in any case is
     * true, any other text, also `""`, is false), or `undefined` when it is
     * not written, or written with a reference (on a `<choiceInput>` or an
     * `<answer>` that is its own error, `doenet-e0090`).
     */
    function literalInline(component: SerializedComponent) {
        const attribute: any = attributeOf(component, "inline");
        if (attribute === undefined) {
            return undefined;
        }
        if (attribute.type === "primitive") {
            return typeof attribute.primitive?.value === "boolean"
                ? (attribute.primitive.value as boolean)
                : undefined;
        }
        const children = attribute.children;
        if (
            Array.isArray(children) &&
            children.every((child: unknown) => typeof child === "string")
        ) {
            // `inline` with no value is true; `inline=""` is false
            return (
                children.length === 0 ||
                children.join("").trim().toLowerCase() === "true"
            );
        }
        return undefined;
    }
    let referents: ReturnType<typeof documentReferents> | undefined;
    /**
     * The component a `copy` or `extend` (`_copy`) names, as written (no
     * index or property after it), or `undefined`.
     */
    function sourceOf(component: SerializedComponent) {
        if (component.componentType !== "_copy" || !component.extending) {
            return undefined;
        }
        const ref: any = unwrapSource(component.extending as any);
        if (!ref || ref.nodeIdx < 0) {
            return undefined;
        }
        referents ??= documentReferents({
            serializedComponents,
            componentInfoObjects,
        });
        const referent =
            referents.componentsByIdx.get(ref.nodeIdx) ??
            referents.copiesByCreatedIdx.get(ref.nodeIdx);
        const path: any[] = ref.unresolvedPath ?? [];
        if (path.length === 0) {
            return referent;
        }
        // A name in an iteration of a repeat (`$r[1].c`, whatever the
        // index): every iteration holds what its template holds, so it is
        // the one written there of that name (not in a repeat inside,
        // whose names are its own, NAMES-1.4).
        if (
            referent !== undefined &&
            referent.extending === undefined &&
            (referent.componentType === "repeat" ||
                referent.componentType === "repeatForSequence") &&
            path.length === 2 &&
            path[0].name === "" &&
            path[0].index?.length === 1 &&
            typeof path[1].name === "string" &&
            path[1].name !== "" &&
            !path[1].index?.length
        ) {
            const named = namedInTemplate(
                referent.children ?? [],
                path[1].name,
            );
            return named.length === 1 ? named[0] : undefined;
        }
        return undefined;
    }
    /**
     * The components named `name` written in `components` or their
     * descendants, but in a repeat there, whose names are its own.
     */
    function namedInTemplate(
        components: (SerializedComponent | string)[],
        name: string,
    ): SerializedComponent[] {
        const found: SerializedComponent[] = [];
        for (const component of components) {
            if (typeof component !== "object") {
                continue;
            }
            const nameAttribute = attributeOf(component, "name");
            if (
                nameAttribute !== undefined &&
                literalText(nameAttribute) === name
            ) {
                found.push(component);
            }
            if (
                component.componentType !== "repeat" &&
                component.componentType !== "repeatForSequence"
            ) {
                found.push(...namedInTemplate(component.children ?? [], name));
            }
        }
        return found;
    }
    /**
     * The `inline` written on `component`, a `<choiceInput>` or an
     * `<answer>`: its own, else, for one made with `copy` or `extend`, its
     * source's, as written (the attribute is copied; not the `inline` of an
     * `<answer>` holding the source), or `undefined` when none is written.
     * One written with a reference is its own error (`doenet-e0090`), and
     * reads as false here.
     */
    function writtenInline(
        component: SerializedComponent,
        seen = new Set<SerializedComponent>(),
    ): boolean | undefined {
        if (seen.has(component)) {
            return undefined;
        }
        seen.add(component);
        if (attributeOf(component, "inline") !== undefined) {
            return literalInline(component) === true;
        }
        const source = sourceOf(component);
        // only of its own tag: a `<choiceInput>` made from an `<answer>` is
        // no choice input at all (`doenet-e0065`, REFERENCES-2.2), whose choices
        // nothing more is said of
        return source === undefined ||
            tagOf(source)?.type !== tagOf(component)?.type
            ? undefined
            : writtenInline(source, seen);
    }
    /**
     * Whether a `<choice>` held by `holderComponent` (of type `holder`) is a
     * choice of an inline `<choiceInput>`, shown as text in its menu, so it
     * can't show an input (REFERENCES-1.3, 8612a0a). `inline` is literal on a
     * `<choiceInput>` and on an `<answer>` (one written with a reference is
     * `doenet-e0090`, and no more is said here), so whether one is inline is
     * known at load: its own `inline`, else its source's for one made with
     * `copy` or `extend` (`writtenInline`); with none written, a
     * `<choiceInput>` takes the `inline` of an `<answer>` holding it, and
     * the choices of an `<answer>` (which its sugar makes into a
     * `<choiceInput>`) the `<answer>`'s. A choice elsewhere (a `<setup>`)
     * may hold an input.
     */
    function inlineChoiceInput(
        holder: string | undefined,
        holderComponent: SerializedComponent | undefined,
    ) {
        if (holderComponent === undefined) {
            return false;
        }
        if (holder === "answer") {
            return writtenInline(holderComponent) === true;
        }
        if (holder !== "choiceInput") {
            return false;
        }
        const own = writtenInline(holderComponent);
        if (own !== undefined) {
            return own;
        }
        const parent = parentOf.get(holderComponent);
        return (
            parent?.holder === "answer" &&
            parent.holderComponent !== undefined &&
            writtenInline(parent.holderComponent) === true
        );
    }
    /** `component` itself, if it is an input written as a tag. */
    function asInput(component: SerializedComponent) {
        return inputsWrittenAsItems([component], componentInfoObjects).filter(
            ({ input }) => input === component,
        );
    }
    /**
     * Visit `components`, with `holder` the type of the nearest component
     * holding them that is not a wrapper, and `around` the nearest tag
     * around them, up to a `<setup>`, that may not hold an input (with why),
     * if any: an input there is the error, at any depth (REFERENCES-1.3).
     */
    function visit(
        components: (SerializedComponent | string)[],
        holder?: string,
        around?: { tag: string; reason: Reason },
        holderComponent?: SerializedComponent,
    ) {
        for (const component of components) {
            if (typeof component !== "object" || visited.has(component)) {
                continue;
            }
            visited.add(component);
            parentOf.set(component, { holder, holderComponent });
            if (around !== undefined) {
                const input = asInput(component);
                if (input.length > 0) {
                    report(input, around.tag, around.reason);
                    continue;
                }
                if (isPastingCopy(component)) {
                    pastingCopies.push({ copy: component, around });
                }
            }
            if (
                component.componentType === "_copy" &&
                component.extending !== undefined
            ) {
                const madeAs = tagOf(component)?.type;
                if (
                    madeAs !== undefined &&
                    ["choiceInput", "answer"].some((base) =>
                        componentInfoObjects.isInheritedComponentType({
                            inheritedComponentType: madeAs,
                            baseComponentType: base,
                        }),
                    )
                ) {
                    choosersMade.push(component);
                }
            }
            const tag = tagOf(component, holder);
            const wrapper = tag !== undefined && WRAPPERS.has(tag.type);
            let aroundChildren = around;
            if (tag?.type === "setup") {
                aroundChildren = undefined;
            } else if (
                tag !== undefined &&
                !wrapper &&
                tag.type in allClasses
            ) {
                const reason: Reason | undefined = NAMES.some((base) =>
                    componentInfoObjects.isInheritedComponentType({
                        inheritedComponentType: tag.type,
                        baseComponentType: base,
                    }),
                )
                    ? "names"
                    : componentInfoObjects.isInheritedComponentType({
                            inheritedComponentType: tag.type,
                            baseComponentType: "ref",
                        })
                      ? "link"
                      : componentInfoObjects.isInheritedComponentType({
                              inheritedComponentType: tag.type,
                              baseComponentType: "choice",
                          }) && inlineChoiceInput(holder, holderComponent)
                        ? "choice"
                        : !allClasses[tag.type].renderChildren
                          ? "notShown"
                          : undefined;
                // a `<list>` whose `type` names a value, a point, a vector
                // or an interval is the typed list, which shows no children
                const listOfValues =
                    tag.type === "list" && namesListOfValues(component);
                if (listOfValues) {
                    aroundChildren = { tag: tag.written, reason: "notShown" };
                } else if (SHOWS_ITEMS.has(tag.type)) {
                    // its items: an input, or a wrapper's one component
                    report(
                        inputsWrittenAsItems(
                            component.children ?? [],
                            componentInfoObjects,
                        ),
                        tag.written,
                        "notShown",
                    );
                    showingItems.push({ component, tag: tag.written });
                } else if (reason !== undefined) {
                    aroundChildren = { tag: tag.written, reason };
                }
            }
            for (const attribute of Object.values(component.attributes ?? {})) {
                const attr: any = attribute;
                if (attr?.type === "component" && attr.component) {
                    visit([attr.component]);
                } else if (Array.isArray(attr?.children)) {
                    visit(attr.children);
                }
            }
            const childHolder = wrapper
                ? holder
                : (tag?.type ?? component.componentType);
            const childHolderComponent = wrapper ? holderComponent : component;
            if (
                tag !== undefined &&
                aroundChildren === around &&
                INPUTS_READING_CHILDREN.some((base) => inherits(tag.type, base))
            ) {
                // a `<mathInput>` reads its children as its value, but for
                // its own label and descriptions
                for (const child of component.children ?? []) {
                    const own =
                        typeof child === "object" &&
                        OWN_PARTS_OF_INPUT.some((base) => {
                            const childTag = tagOf(child)?.type;
                            return (
                                childTag !== undefined &&
                                inherits(childTag, base)
                            );
                        });
                    visit(
                        [child],
                        childHolder,
                        own
                            ? aroundChildren
                            : { tag: tag.written, reason: "notShown" },
                        childHolderComponent,
                    );
                }
                continue;
            }
            visit(
                component.children ?? [],
                childHolder,
                aroundChildren,
                childHolderComponent,
            );
        }
    }
    function inherits(type: string, base: string) {
        return (
            type in allClasses &&
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: type,
                baseComponentType: base,
            })
        );
    }
    /**
     * Whether `component` is a `copy` (or `copyWithState`) that is not
     * itself an input: the source's DoenetML pasted in place (COPIES-1.1), so
     * an input in the source is a new input written here.
     */
    function isPastingCopy(component: SerializedComponent) {
        return (
            component.componentType === "_copy" &&
            component.extending !== undefined &&
            isCopySource(component.extending as any) &&
            writtenInputTag(component, componentInfoObjects) === undefined
        );
    }
    /**
     * The source the `copy` `copy` pastes: one of the copy's own tag, or,
     * for a `<group>`, a `<conditionalContent>` or `<select>`. A copy
     * of another tag is made from the source's value (`<number
     * copy="$mi"/>`, COPIES-2.2, REFERENCES-2.2; `<math copy="$g"/>` of a group of one,
     * LISTS-2.4), not its DoenetML pasted, so it pastes no input.
     */
    function pastedSourceOf(copy: SerializedComponent) {
        const source = sourceOf(copy);
        if (source === undefined) {
            return undefined;
        }
        const copyType = tagOf(copy)?.type;
        const sourceType = tagOf(source)?.type;
        // A `<group>` made from a `<conditionalContent>` or a `<select>`
        // holds what it shows (REFERENCES-2.2: a group is made from a composite), so
        // pastes what any case or option holds.
        return copyType !== undefined &&
            (copyType === sourceType ||
                (copyType === "group" &&
                    (sourceType === "conditionalContent" ||
                        sourceType === "select")))
            ? source
            : undefined;
    }
    /**
     * The tag of an input the `copy` `copy` pastes, at any depth of its
     * source, as `visit` reads one written there: not in a `<setup>`, nor
     * one reported already (an `_error`), through a `copy` in the source
     * (pasted too) but not a reference or an `extend` there (linked, so a
     * value where it is read, REFERENCES-1.3), except what an `extend` adds, which
     * is written there.
     */
    function inputPastedBy(
        copy: SerializedComponent,
        seen: Set<SerializedComponent>,
    ): string | undefined {
        if (seen.has(copy)) {
            return undefined;
        }
        seen.add(copy);
        const source = pastedSourceOf(copy);
        return source === undefined ? undefined : inputIn(source, seen);
    }
    function inputIn(
        component: SerializedComponent,
        seen: Set<SerializedComponent>,
    ): string | undefined {
        const input = writtenInputTag(component, componentInfoObjects);
        if (input !== undefined) {
            return input;
        }
        const type = component.componentType;
        if (type === "setup" || type === "_repeatSetup" || type === "_error") {
            return undefined;
        }
        if (isPastingCopy(component)) {
            return inputPastedBy(component, seen);
        }
        // a reference or an `extend` in the source is linked, not pasted
        // (its source's inputs are values where read, REFERENCES-1.3), but what an
        // `extend` adds is written in it, so pasted with it
        for (const child of component.children ?? []) {
            if (typeof child === "object") {
                const found = inputIn(child, seen);
                if (found !== undefined) {
                    return found;
                }
            }
        }
        return undefined;
    }
    /**
     * The tag of an input in a `<choice>` of `component`, a `<choiceInput>`
     * or an `<answer>` (directly, or in its `<choiceInput>`), as
     * `inputIn` reads one: through a source of its own tag it is made
     * from with `copy` or `extend`, and in the choices it adds.
     */
    function inputInChoicesOf(
        component: SerializedComponent,
        seen: Set<SerializedComponent>,
    ): string | undefined {
        if (seen.has(component)) {
            return undefined;
        }
        seen.add(component);
        for (const child of component.children ?? []) {
            if (typeof child !== "object") {
                continue;
            }
            const childType = tagOf(child)?.type;
            if (childType === undefined) {
                continue;
            }
            const isA = (base: string) =>
                componentInfoObjects.isInheritedComponentType({
                    inheritedComponentType: childType,
                    baseComponentType: base,
                });
            const found = isA("choice")
                ? inputIn(child, new Set())
                : isA("choiceInput")
                  ? inputInChoicesOf(child, seen)
                  : undefined;
            if (found !== undefined) {
                return found;
            }
        }
        const source =
            component.componentType === "_copy"
                ? sourceOf(component)
                : undefined;
        return source !== undefined &&
            tagOf(source)?.type === tagOf(component)?.type
            ? inputInChoicesOf(source, seen)
            : undefined;
    }
    /**
     * The tag of an input the `copy` `copy` pastes as an item of a
     * `<list>`, `<sort>` or `<shuffle>`, as `inputsWrittenAsItems` reads
     * one written there: the source is an input, or a wrapper whose one
     * component is one (or a copy pasting one).
     */
    function itemInputPastedBy(
        copy: SerializedComponent,
        seen: Set<SerializedComponent>,
    ): string | undefined {
        if (seen.has(copy)) {
            return undefined;
        }
        seen.add(copy);
        const source = pastedSourceOf(copy);
        return source === undefined ? undefined : itemInput(source, seen);
    }
    function itemInput(
        component: SerializedComponent,
        seen: Set<SerializedComponent>,
    ): string | undefined {
        if (component.componentType === "_error") {
            return undefined;
        }
        const input = writtenInputTag(component, componentInfoObjects);
        if (input !== undefined) {
            return input;
        }
        if (isPastingCopy(component)) {
            return itemInputPastedBy(component, seen);
        }
        if (component.extending !== undefined) {
            return undefined;
        }
        const type = component.componentType;
        const oneOf = (held: (SerializedComponent | string)[]) => {
            const shown = heldByWrapper(held);
            const [only] = shown;
            return shown.length === 1 && typeof only === "object"
                ? itemInput(only, seen)
                : undefined;
        };
        if (
            type === "group" ||
            type === "repeat" ||
            type === "repeatForSequence"
        ) {
            return oneOf(component.children ?? []);
        }
        if (type === "select" || type === "conditionalContent") {
            for (const part of component.children ?? []) {
                if (
                    typeof part === "object" &&
                    (part.componentType === "option" ||
                        part.componentType === "case")
                ) {
                    const found = oneOf(withoutSugarGroup(part.children ?? []));
                    if (found !== undefined) {
                        return found;
                    }
                }
            }
        }
        return undefined;
    }
    /**
     * The `copy` items of `children` (an item, or a wrapper's one component,
     * as `inputsWrittenAsItems` reads them) that paste an input there.
     */
    function itemCopiesPastingInputs(
        children: (SerializedComponent | string)[],
    ): { input: SerializedComponent; tag: string; copy: string }[] {
        const found: {
            input: SerializedComponent;
            tag: string;
            copy: string;
        }[] = [];
        function item(component: SerializedComponent) {
            if (isPastingCopy(component)) {
                const tag = itemInputPastedBy(component, new Set());
                if (tag !== undefined) {
                    found.push({
                        input: component,
                        tag,
                        copy: tagOf(component)?.written ?? "group",
                    });
                }
                return;
            }
            if (component.extending !== undefined) {
                return;
            }
            const type = component.componentType;
            const oneOf = (held: (SerializedComponent | string)[]) => {
                const shown = heldByWrapper(held);
                const [only] = shown;
                if (shown.length === 1 && typeof only === "object") {
                    item(only);
                }
            };
            if (
                type === "group" ||
                type === "repeat" ||
                type === "repeatForSequence"
            ) {
                oneOf(component.children ?? []);
            } else if (type === "select" || type === "conditionalContent") {
                for (const part of component.children ?? []) {
                    if (
                        typeof part === "object" &&
                        (part.componentType === "option" ||
                            part.componentType === "case")
                    ) {
                        oneOf(withoutSugarGroup(part.children ?? []));
                    }
                }
            }
        }
        for (const child of children) {
            if (typeof child === "object") {
                item(child);
            }
        }
        return found;
    }
    /** A `copy` met under a tag that may not hold an input (`visit`). */
    const pastingCopies: {
        copy: SerializedComponent;
        around: { tag: string; reason: Reason };
    }[] = [];
    /** The `<list>`, `<sort>` and `<shuffle>` met (`visit`). */
    const showingItems: { component: SerializedComponent; tag: string }[] = [];
    /**
     * The `<choiceInput>`s and `<answer>`s made with `copy` or `extend` met
     * (`visit`).
     */
    const choosersMade: SerializedComponent[] = [];
    visit(serializedComponents);
    // An inline `<choiceInput>` or `<answer>` made with `copy` or `extend`
    // shows its source's choices as text in its menu, so an input in one,
    // which its source, shown as a list of choices, may hold, can't be
    // shown there (REFERENCES-1.3): the error, at the copy, naming the input. Its
    // `inline` is its own, else its source's, else, for a `<choiceInput>`,
    // an `<answer>` holding it (`inlineChoiceInput`). A source inline too
    // has its own error at its input (an `_error`), which isn't read again.
    for (const component of choosersMade) {
        if (component.componentType !== "_copy") {
            continue;
        }
        const madeAs = tagOf(component)?.type;
        const isAnswer =
            madeAs !== undefined &&
            componentInfoObjects.isInheritedComponentType({
                inheritedComponentType: madeAs,
                baseComponentType: "answer",
            });
        const parent = parentOf.get(component);
        const inline = isAnswer
            ? writtenInline(component) === true
            : (writtenInline(component) ??
              (parent?.holder === "answer" &&
                  parent.holderComponent !== undefined &&
                  writtenInline(parent.holderComponent) === true));
        if (!inline) {
            continue;
        }
        const source = sourceOf(component);
        if (source === undefined || tagOf(source)?.type !== madeAs) {
            continue;
        }
        const input = inputInChoicesOf(source, new Set());
        if (input !== undefined) {
            report(
                [
                    {
                        input: component,
                        tag: input,
                        copy: tagOf(component)?.written ?? madeAs,
                        choices: true,
                    },
                ],
                "choice",
                "choice",
            );
        }
    }
    // A `copy` pastes its source's DoenetML (COPIES-1.1), so an input in the
    // source is a new input written where the copy is: the error, at the
    // copy, as for an input written there. Read once every input written
    // has been read, so one already the error in its source (an `_error`)
    // is not pasted as another.
    for (const { copy, around } of pastingCopies) {
        if (copy.componentType !== "_copy") {
            continue;
        }
        const tag = inputPastedBy(copy, new Set());
        if (tag !== undefined) {
            report(
                [{ input: copy, tag, copy: tagOf(copy)?.written ?? "group" }],
                around.tag,
                around.reason,
            );
        }
    }
    for (const { component, tag } of showingItems) {
        report(
            itemCopiesPastingInputs(component.children ?? []),
            tag,
            "notShown",
        );
    }
    return diagnostics;
}

/**
 * What the items of a collection are, read from the DoenetML (LISTS-2.5,
 * REPEATS-2.1), with `referents` the document's (`documentReferents`): the
 * reading a `<sort>`, `<shuffle>` and a repeat's `for` share, and the items
 * of the one description of a collection at load (`collectionsAtLoad.ts`),
 * which every pass reading items reads them with.
 */
export function itemReader({
    componentInfoObjects,
    referents,
}: {
    componentInfoObjects: ComponentInfoObjects;
    referents: ReturnType<typeof documentReferents>;
}) {
    const { componentsByIdx, copiesByCreatedIdx, referentType, referentClass } =
        referents;
    const allClasses = componentInfoObjects.allComponentClasses as Record<
        string,
        any
    >;

    function isComposite(componentType: string) {
        return componentInfoObjects.isCompositeComponent({
            componentType,
            includeNonStandard: true,
        });
    }

    function inherits(componentType: string, base: string) {
        return componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType: base,
        });
    }

    /**
     * The one type an item is of (LISTS-2.5): a value's type (`math`, `text`,
     * `boolean`), an object's tag, or `content`, which an item holding
     * several components is too. `undefined` when the DoenetML doesn't say.
     */
    function typeOf(item: Item) {
        return item.kind === "several"
            ? "content"
            : kindOfComponentType(
                  item.tag,
                  componentInfoObjects,
                  undefined,
                  item.propertyTypes,
              )?.type;
    }

    /**
     * The object tag a `<list>`'s literal `type` names, when it has no typed
     * list (`type="polygon"`, LISTS-2.8), else `undefined`.
     */
    function writtenObjectTag(list: SerializedComponent): string | undefined {
        const attribute = attributeOf(list, "type");
        const value =
            attribute === undefined ? undefined : literalText(attribute);
        if (value === undefined) {
            return undefined;
        }
        const named = listTypeNamed(value, componentInfoObjects);
        return named.kind === "object" &&
            !Object.prototype.hasOwnProperty.call(LIST_TYPES, named.tag)
            ? named.tag
            : undefined;
    }

    /** Whether `item` is one component of a tag built on `base`. */
    function isOf(item: Item, base: string) {
        return item.kind === "one" && inherits(item.tag, base);
    }

    // Matched exactly, as a tag is (NAMES-1.1), and a tag written as a
    // value (`<collect componentType>`, NAMES-1.1), which was given the tag's
    // spelling before the document loads if written in another case.
    function canonical(type: string | undefined) {
        return type === undefined
            ? undefined
            : componentInfoObjects.componentTypeAsWritten(type);
    }

    /** The tag of the entries of the list `component`, if known. */
    function entryTag(component: SerializedComponent): string | undefined {
        const componentClass = allClasses[component.componentType];
        if (componentClass?.listEntryTypeAttribute !== undefined) {
            return sequenceEntryComponentType(
                attributeOf(component, componentClass.listEntryTypeAttribute),
            );
        }
        return componentClass?.listEntryComponentType;
    }

    function merge(into: Items, more: Items) {
        const onlyUncollected =
            (!into.unknown || into.uncollected === true) &&
            (!more.unknown || more.uncollected === true);
        into.items.push(...more.items);
        into.unknown ||= more.unknown;
        if (into.unknown && onlyUncollected) {
            into.uncollected = true;
        } else {
            delete into.uncollected;
        }
        if (more.error) {
            into.error = true;
        }
    }

    /** The items `children`, written in a collection, are together. */
    function itemsOfChildren(
        children: (SerializedComponent | string)[],
        seen: Set<number>,
    ): Items {
        const result: Items = { items: [], unknown: false };
        for (const child of children) {
            // Text is either split into components by the sugar, or blank,
            // or left out, with `doenet-w0015`.
            if (typeof child === "object") {
                merge(result, itemsOf(child, seen));
            }
        }
        return result;
    }

    /**
     * The items a wrapper holding `children` is: none, what its one
     * component is (it stands for it), or one item holding several.
     */
    function wrapperItems(
        children: (SerializedComponent | string)[],
        how: "group" | "item",
        tag: string,
        seen: Set<number>,
    ): Items {
        const held = heldByWrapper(children);
        if (
            held.some(
                (child) =>
                    typeof child === "object" &&
                    child.componentType === "_error",
            )
        ) {
            return ERROR;
        }
        if (held.length === 0) {
            return NONE;
        }
        if (held.length > 1) {
            // The tag a `<collect>` of the components the message suggests
            // collects: one every component is of, where there is one (a
            // `<number>` beside an `<integer>`, which a `<collect>` of
            // integers would leave out), else the first component's (no
            // `<collect>` collects a piece of text). A `<collect>` collects
            // the components of a `<group>` inside too.
            const tags = held.flatMap((child) => {
                if (typeof child !== "object") {
                    return [];
                }
                const item = itemsOf(child as SerializedComponent, seen)
                    .items[0];
                return item?.kind === "one"
                    ? [item.tag]
                    : item?.first !== undefined
                      ? [item.first]
                      : [];
            });
            const collected =
                tags.find((base) => tags.every((t) => inherits(t, base))) ??
                tags[0];
            return {
                items: [
                    {
                        kind: "several",
                        tag,
                        count: held.length,
                        how,
                        ...(collected !== undefined
                            ? { first: collected }
                            : {}),
                        children: held,
                    },
                ],
                unknown: false,
            };
        }
        const [only] = held;
        return typeof only === "string"
            ? { items: [{ kind: "one", tag: "text" }], unknown: false }
            : itemsOf(only, seen);
    }

    /**
     * Whether `component`, not a composite, is an error reported already as
     * the document runs: it can't show an error among its children
     * (`canDisplayChildErrors`), so it becomes the error of an `_error`
     * written in it (`ComponentBuilder`), also through children that can't
     * show one either (`<math><group><bogus/></group></math>`). Not through
     * a reference, which shows a blank for a component in error (VALUES-1.2).
     */
    function holdsError(component: SerializedComponent): boolean {
        const type = component.componentType;
        if (type === "_copy" || allClasses[type]?.canDisplayChildErrors) {
            return false;
        }
        return (component.children ?? []).some(
            (child) =>
                typeof child === "object" &&
                (child.componentType === "_error" || holdsError(child)),
        );
    }

    /** The items `component`, written in a collection, is. */
    function itemsOf(component: SerializedComponent, seen: Set<number>): Items {
        const idx = component.componentIdx;
        if (seen.has(idx)) {
            return UNKNOWN;
        }
        seen = new Set(seen).add(idx);
        const type = component.componentType;
        if (type === "_error") {
            return ERROR;
        }
        if (type === "_copy") {
            return itemsOfCopy(component, seen);
        }
        if (type === "_placeholder") {
            // the value of a repeat, of the type its `type` gives
            const valueType = referentType(idx);
            return valueType === undefined
                ? UNKNOWN
                : { items: [{ kind: "one", tag: valueType }], unknown: false };
        }
        if (component.extending !== undefined) {
            return UNKNOWN;
        }
        if (
            (REORDERED.has(type) ||
                type === "list" ||
                allClasses[type]?.listEntryComponentType !== undefined) &&
            (component.children ?? []).some(
                (child) =>
                    typeof child === "object" &&
                    (child.componentType === "_error" || holdsError(child)),
            )
        ) {
            // holding an error reported already (an input written in it,
            // `doenet-e0100`), also inside a value it holds (`<math><bogus/>
            // </math>`), it is that error as the document runs
            return ERROR;
        }
        if (REORDERED.has(type)) {
            // flattened into its items, unless it is an error itself
            return component.doenetAttributes?.reorderErrorAtLoad
                ? UNKNOWN
                : itemsOfChildren(sugaredChildren(component), seen);
        }
        if (type === "list") {
            // a `<list>` of objects or content (one of values is made a
            // typed list when the document loads, before this is read),
            // flattened into its items; an empty one written in such a
            // collection is of its kind (#2735), as an empty typed list is
            // of its type (every list has a type, LISTS-1.8)
            const emptyOf = component.doenetAttributes?.emptyCollectionOf;
            if (emptyOf) {
                return { items: [emptyOf as Item], unknown: false };
            }
            const found = itemsOfChildren(component.children ?? [], seen);
            const writtenTag = writtenObjectTag(component);
            if (writtenTag === undefined) {
                return found;
            }
            // its items are of the type written, whatever their own tags
            // (TYPES-2.1, LISTS-2.8): the items of `<list type="polygon">`
            // are polygons, a `<triangle>` among them
            return {
                ...found,
                items: found.items.map((item) =>
                    item.kind === "one" && inherits(item.tag, writtenTag)
                        ? { kind: "one", tag: writtenTag }
                        : item,
                ),
            };
        }
        if (type === "group") {
            return wrapperItems(
                component.children ?? [],
                "group",
                "group",
                seen,
            );
        }
        if (
            type === "repeat" &&
            component.doenetAttributes?.reorderErrorAtLoad
        ) {
            // its `for` in error: it shows the error
            return UNKNOWN;
        }
        if (type === "repeat" || type === "repeatForSequence") {
            // each iteration is a wrapper of the template
            return wrapperItems(component.children ?? [], "item", type, seen);
        }
        if (type === "select" || type === "conditionalContent") {
            // each pick or case shown is a wrapper of what it holds
            const result: Items = { items: [], unknown: false };
            let ordinal = 0;
            for (const part of component.children ?? []) {
                if (typeof part !== "object") {
                    continue;
                }
                if (
                    part.componentType !== "option" &&
                    part.componentType !== "case"
                ) {
                    return UNKNOWN;
                }
                const isElse =
                    part.componentType === "case" &&
                    attributeOf(part, "condition") === undefined;
                if (!isElse) {
                    ordinal++;
                }
                const found = wrapperItems(
                    withoutSugarGroup(part.children ?? []),
                    "item",
                    type,
                    seen,
                );
                merge(result, {
                    ...found,
                    // which part each is, for the messages of a repeat
                    // over them
                    items: found.items.map((item) =>
                        item.kind === "several" && item.part === undefined
                            ? {
                                  ...item,
                                  part: {
                                      container: component,
                                      branch: isElse
                                          ? "else"
                                          : type === "select"
                                            ? "option"
                                            : "case",
                                      ordinal: isElse ? 1 : ordinal,
                                  },
                              }
                            : item,
                    ),
                });
            }
            return result;
        }
        if (type === "collect") {
            if (collectsNoComponentType(component)) {
                return UNCOLLECTED;
            }
            const attribute = attributeOf(component, "componentType");
            const written = canonical(
                attribute === undefined ? undefined : literalText(attribute),
            );
            if (
                written === undefined ||
                isComposite(written) ||
                allClasses[written]?.listEntryComponentType !== undefined
            ) {
                return UNKNOWN;
            }
            return { items: [{ kind: "one", tag: written }], unknown: false };
        }
        if (allClasses[type]?.listEntryComponentType !== undefined) {
            // a list, flattened into its entries; of its type also when it
            // is empty (every list has a type, LISTS-1.8)
            const tag = entryTag(component);
            return tag === undefined
                ? UNKNOWN
                : { items: [{ kind: "one", tag }], unknown: false };
        }
        if (isComposite(type)) {
            return UNKNOWN;
        }
        if (holdsError(component)) {
            // it is the error it holds as the document runs
            return ERROR;
        }
        // A component made from a piece of text the author wrote (`z` of
        // `<sort>$m z</sort>`) is named by that text.
        const piece = component.doenetAttributes?.textPiece;
        const propertyTypes = component.doenetAttributes?.propertyTypes;
        return {
            items: [
                {
                    kind: "one",
                    tag: type,
                    ...(typeof piece === "string" && piece !== ""
                        ? { piece }
                        : {}),
                    ...(propertyTypes ? { propertyTypes } : {}),
                },
            ],
            unknown: false,
        };
    }

    /** The items a reference, or an `extend` or `copy` written as a tag, is. */
    function itemsOfCopy(copy: SerializedComponent, seen: Set<number>): Items {
        if (!copy.extending) {
            return UNKNOWN;
        }
        const createdType = copy.attributes?._createComponentOfType;
        const written = canonical(
            createdType === undefined ? undefined : literalText(createdType),
        );
        if (written !== undefined && !isComposite(written)) {
            const entry = allClasses[written]?.listEntryComponentType;
            const propertyTypes = copy.doenetAttributes?.propertyTypes;
            return {
                items: [
                    {
                        kind: "one",
                        tag: entry ?? written,
                        ...(propertyTypes && entry === undefined
                            ? { propertyTypes }
                            : {}),
                    },
                ],
                unknown: false,
            };
        }
        if (hasOwnChildren(copy)) {
            // `<group extend="$g">…</group>` holds what `g` holds and the
            // children it adds
            const children = groupChildren(copy, seen);
            return children === undefined
                ? UNKNOWN
                : wrapperItems(children, "group", "group", seen);
        }
        const ref: any = unwrapSource(copy.extending as any);
        if (!ref) {
            return UNKNOWN;
        }
        if (ref.nodeIdx < 0) {
            // names nothing: a blank, of no type, which a repeat iterates
            // over
            return NONE;
        }
        const path = ref.unresolvedPath ?? [];
        if (
            path.length === 1 &&
            path[0].name === "" &&
            path[0].index?.length === 1
        ) {
            // An index into a collection whose items an index picks among
            // (`$l[2]` of a `<list>` of objects or content, `$so[2]`,
            // `$sel[1]`) is one of its items, read as the first when they
            // are all of one type.
            const picked = itemPickedFrom(
                componentsByIdx.get(ref.nodeIdx) ??
                    copiesByCreatedIdx.get(ref.nodeIdx),
                seen,
            );
            if (picked !== undefined) {
                return picked;
            }
        }
        if (path.length > 0) {
            const targetType = referentType(ref.nodeIdx);
            if (targetType === undefined) {
                return UNKNOWN;
            }
            const targetClass = referentClass(ref.nodeIdx, targetType);
            if (targetClass === undefined) {
                return UNKNOWN;
            }
            const target = staticValueReferenceTarget({
                targetComponentType: targetType,
                targetClass,
                unresolvedPath: path,
                componentInfoObjects,
                // a property whose type the DoenetML decides
                // (`$s.value` of a `<slider>`)
                propertyTypes: (
                    componentsByIdx.get(ref.nodeIdx) ??
                    copiesByCreatedIdx.get(ref.nodeIdx)
                )?.doenetAttributes?.propertyTypes,
            });
            return target
                ? {
                      items: [{ kind: "one", tag: target.valueComponentType }],
                      unknown: false,
                  }
                : UNKNOWN;
        }
        const node =
            componentsByIdx.get(ref.nodeIdx) ??
            copiesByCreatedIdx.get(ref.nodeIdx);
        if (node === undefined) {
            return UNKNOWN;
        }
        if (!isComposite(node.componentType) && holdsError(node)) {
            // a component in error as the document runs (`$m` of `<math
            // name="m"><mathInput/></math>`), which is a blank (VALUES-1.2): its
            // error is reported where it is written
            return ERROR;
        }
        // An input whose value is a list (`<mathInput list>`) is that list,
        // of its entry type (REFERENCES-1.3)
        const valueListEntryType =
            referentType(ref.nodeIdx) === undefined
                ? undefined
                : allClasses[referentType(ref.nodeIdx)!]?.valueListEntryType;
        if (valueListEntryType !== undefined) {
            return {
                items: [{ kind: "one", tag: valueListEntryType }],
                unknown: false,
            };
        }
        // A reference to a tag that gives a value of its own, as an input
        // does (`$m` of a `<mathInput>` is its math), is that value, also
        // when the tag is made with `extend` or `copy` (`<slider name="s2"
        // extend="$s"/>`), which says its tag.
        const targetType = referentType(ref.nodeIdx);
        if (
            targetType !== undefined &&
            (node.componentType !== "_copy" ||
                node.attributes?._createComponentOfType !== undefined) &&
            !isComposite(targetType) &&
            allClasses[targetType]?.listEntryComponentType === undefined
        ) {
            const target = staticValueReferenceTarget({
                targetComponentType: targetType,
                unresolvedPath: null,
                componentInfoObjects,
                // its value's type, where the DoenetML decides it (a
                // `<slider>` of texts)
                propertyTypes: node.doenetAttributes?.propertyTypes,
            });
            if (target?.fromImplicitProp) {
                return {
                    items: [{ kind: "one", tag: target.valueComponentType }],
                    unknown: false,
                };
            }
        }
        return itemsOf(node, seen);
    }

    /**
     * What an index into `node` picks (`itemsOfCopy`), when `node` is a
     * collection whose items an index picks among, else `undefined`: one of
     * its items, read as the first when the DoenetML gives them as all of
     * one type and tag, as the tag they share when they are of one type but
     * not one tag (`$so[3]` of `<sort>3 $m 2</sort>` is a math, which may
     * be `$m`, not a number), or not known.
     */
    function itemPickedFrom(
        node: SerializedComponent | undefined,
        seen: Set<number>,
    ): Items | undefined {
        if (
            node === undefined ||
            !ITEMS_PICKED_BY_INDEX.has(node.componentType) ||
            (node.componentType !== "list" && node.extending !== undefined)
        ) {
            return undefined;
        }
        const found = itemsOf(node, seen);
        const types = new Set(found.items.map((item) => typeOf(item)));
        if (
            found.unknown ||
            found.items.length === 0 ||
            types.size !== 1 ||
            types.has(undefined)
        ) {
            return UNKNOWN;
        }
        const first = found.items[0];
        const tag = sharedTag(found.items);
        return {
            items: [
                tag === undefined || tag === first.tag
                    ? first.kind === "one"
                        ? // any item may be picked, not the text written
                          // first: a message names `$so[2]` of `<sort>3 1
                          // 2</sort>` as a number, not as `3` (DIAGNOSTICS-2.3)
                          { ...first, piece: undefined }
                        : first
                    : { kind: "one", tag },
            ],
            unknown: false,
        };
    }

    const sugared = new Map<
        SerializedComponent,
        (SerializedComponent | string)[]
    >();

    /**
     * The children of `component`, a `<sort>` or `<shuffle>`, as its sugar
     * makes them (`returnBreakStringsIntoTypeSugarInstruction`): text
     * written in it, read before the sugar runs, is the components the
     * sugar makes of it, so that a pass before the sugar reads the items a
     * pass after it reads (`<list>$so <text>hi</text></list>` of `<sort
     * name="so">3 1 2</sort>`, TYPES-2.6). After the sugar, no text is left but
     * blanks, and the children are read as they are.
     */
    function sugaredChildren(
        component: SerializedComponent,
    ): (SerializedComponent | string)[] {
        const children = component.children ?? [];
        if (
            !children.some(
                (child) => typeof child === "string" && child.trim() !== "",
            )
        ) {
            return children;
        }
        const known = sugared.get(component);
        if (known) {
            return known;
        }
        // the attributes the sugar is given (`applySugar`): those written
        // as a primitive
        const componentAttributes: Record<string, unknown> = {};
        for (const [name, attribute] of Object.entries(
            component.attributes ?? {},
        )) {
            const attr: any = attribute;
            if (attr.type === "primitive") {
                componentAttributes[name] = attr.primitive;
            }
        }
        let result = children;
        for (const instruction of allClasses[
            component.componentType
        ]?.returnSugarInstructions() ?? []) {
            if (instruction.childrenRegex) {
                const childTypes = result
                    .map((child) => (typeof child === "string" ? "s" : "n"))
                    .join("");
                const match = childTypes.match(instruction.childrenRegex);
                if (!match || match[0].length !== result.length) {
                    continue;
                }
            }
            const made = instruction.replacementFunction({
                matchedChildren: [...result],
                componentAttributes,
                writtenAttributeNames: Object.keys(component.attributes ?? {}),
                componentInfoObjects,
                // indices no component of the document has, so that none
                // made here is taken for one being read (`seen`)
                nComponents: -1e9,
            });
            if (made?.success && made.newChildren) {
                result = made.newChildren;
            }
        }
        sugared.set(component, result);
        return result;
    }

    /** Whether the copy `copy` is written with children it adds. */
    function hasOwnChildren(copy: SerializedComponent) {
        return (copy.children ?? []).some((child) =>
            typeof child === "string" ? child.trim() !== "" : true,
        );
    }

    /**
     * What the `<group>` `node` holds, written as a group or as an `extend`
     * or `copy` of one (with the children it adds after those of the one it
     * copies); `undefined` if it is not one, or that isn't written.
     */
    function groupChildren(
        node: SerializedComponent,
        seen: Set<number>,
    ): (SerializedComponent | string)[] | undefined {
        if (node.componentType === "group" && node.extending === undefined) {
            return node.children ?? [];
        }
        if (node.componentType !== "_copy" || !node.extending) {
            return undefined;
        }
        const createdType = node.attributes?._createComponentOfType;
        if (
            createdType === undefined ||
            canonical(literalText(createdType)) !== "group"
        ) {
            return undefined;
        }
        const ref: any = unwrapSource(node.extending as any);
        if (
            !ref ||
            ref.nodeIdx < 0 ||
            (ref.unresolvedPath ?? []).length > 0 ||
            seen.has(ref.nodeIdx)
        ) {
            return undefined;
        }
        const target =
            componentsByIdx.get(ref.nodeIdx) ??
            copiesByCreatedIdx.get(ref.nodeIdx);
        const held =
            target === undefined
                ? undefined
                : groupChildren(target, new Set(seen).add(ref.nodeIdx));
        return held === undefined
            ? undefined
            : [...held, ...(node.children ?? [])];
    }

    /** How an item is named in a message, as fluent arguments. */
    function describe(item: Item, prefix: string) {
        return item.kind === "one"
            ? {
                  [`${prefix}Kind`]: item.piece === undefined ? "one" : "piece",
                  [prefix]: valueTagOf(item),
                  [`${prefix}Count`]: 1,
                  [`${prefix}Piece`]: item.piece ?? "",
              }
            : {
                  [`${prefix}Kind`]: item.how,
                  [prefix]: item.tag,
                  [`${prefix}Count`]: item.count,
                  [`${prefix}Piece`]: "",
              };
    }

    /**
     * The tag a message names the one component `item` by: an input whose
     * value's type the DoenetML decides (`propertyTypes`, a `<choiceInput>`
     * of texts) by that value's tag, as a `<slider>` of numbers is named a
     * `<number>` (DIAGNOSTICS-2.3, REFERENCES-1.3), else its own tag.
     */
    function valueTagOf(item: Item & { kind: "one" }) {
        const implicitProp =
            allClasses[item.tag]?.variableForImplicitProp ?? undefined;
        const decided =
            implicitProp === undefined
                ? undefined
                : item.propertyTypes?.[implicitProp];
        return typeof decided === "string" &&
            allClasses[item.tag]?.isValue &&
            allClasses[decided] !== undefined
            ? decided
            : item.tag;
    }

    /**
     * The `type` written on the `<repeat>` `repeat`, which types the text
     * written in its `for` (`math`, `number`, `text` or `boolean`, as the
     * sugar reads it), `undefined` if not written, or `null` if written as
     * other than one of those, which the sugar reads as `math`.
     */
    function typeWrittenOn(repeat: SerializedComponent) {
        const attribute = attributeOf(repeat, "type");
        if (attribute === undefined) {
            return undefined;
        }
        // as the sugar reads it (`repeatSugar` in the parser)
        const type = literalText(attribute);
        return type !== undefined && REPEAT_TYPES.includes(type) ? type : null;
    }

    /**
     * The items of the `for` of the `<repeat>` `repeat` (REPEATS-2.1), as for a
     * `<shuffle>`: a list or collection flattened, a wrapper of one
     * standing for it, a wrapper of several one item. A component the sugar
     * made from text written in `for` is named by that text. `undefined` if
     * it has no `for` written as a component.
     */
    function forItemsOf(repeat: SerializedComponent): Items | undefined {
        const children = forChildren(repeat);
        if (children === undefined) {
            return undefined;
        }
        const result: Items = { items: [], unknown: false };
        // An item's place is known only while each entry of `for` before it,
        // and its own, names a group written with several components, each
        // always there (`$g`, `namesGroupOfSeveral`): anything else may make a number of
        // items, or an order, decided as the document runs (a repeat, a
        // select, a shuffle, a blank).
        let placesKnown: number | undefined = 0;
        for (const child of children) {
            if (typeof child !== "object") {
                continue;
            }
            const more = itemsOf(child, new Set());
            if (
                placesKnown !== undefined &&
                !more.unknown &&
                more.items.length === 1 &&
                namesGroupOfSeveral(child)
            ) {
                placesKnown++;
            } else {
                result.placesKnown ??= placesKnown;
                placesKnown = undefined;
            }
            if (
                child.componentType !== "_copy" &&
                more.items.length === 1 &&
                more.items[0].kind === "one" &&
                (child.children ?? []).every(
                    (piece) => typeof piece === "string",
                )
            ) {
                // text written in `for`, which the sugar made a component
                // of the repeat's `type`
                more.items[0] = {
                    ...more.items[0],
                    piece: (child.children as string[]).join("").trim(),
                };
            }
            merge(result, more);
        }
        result.placesKnown ??= placesKnown;
        return result;
    }

    /**
     * Whether `child`, an entry of a repeat's `for`, is a reference with
     * nothing after the name to a `<group>` written with several
     * components, none a reference or a composite, which is one item, in
     * its place, however the document runs.
     */
    function namesGroupOfSeveral(child: SerializedComponent) {
        if (child.componentType !== "_copy" || !child.extending) {
            return false;
        }
        const ref: any = unwrapSource(child.extending as any);
        if (!ref || ref.nodeIdx < 0 || (ref.unresolvedPath ?? []).length > 0) {
            return false;
        }
        const node = componentsByIdx.get(ref.nodeIdx);
        if (node?.componentType !== "group" || node.extending !== undefined) {
            return false;
        }
        const held = (node.children ?? []).filter((child) =>
            typeof child === "string"
                ? child.trim() !== ""
                : child.componentType !== "setup",
        );
        // each always there: not a reference or a composite, which may
        // hold none as the document runs (a `<conditionalContent>` with no
        // case true), so that the group stays one item
        return (
            held.length > 1 &&
            held.every(
                (child) =>
                    typeof child === "string" ||
                    (child.componentType !== "_copy" &&
                        !isComposite(child.componentType)),
            )
        );
    }

    /**
     * The error of the `<repeat>` `repeat` whose `for` does not hold items
     * of one type (REPEATS-2.1, LISTS-2.5): `doenet-e0081`, for items of more than
     * one type, or, with `type` written, an item of another type. Text
     * written in `for` is of the repeat's `type` (`math` if not written).
     * Only the types the DoenetML gives are compared (DIAGNOSTICS-1.1).
     */
    function repeatForError(
        repeat: SerializedComponent,
    ): ReorderErrorAtLoad | undefined {
        const found = forItemsOf(repeat);
        if (!found) {
            return undefined;
        }
        const written = typeWrittenOn(repeat);
        const writtenKey =
            typeof written === "string"
                ? kindOfComponentType(written, componentInfoObjects)?.type
                : undefined;
        if (writtenKey !== undefined) {
            const other = found.items.find((item) => {
                const key = typeOf(item);
                return key !== undefined && key !== writtenKey;
            });
            if (other) {
                return {
                    code: "doenet-e0081",
                    args: {
                        reason: "type",
                        type: written as string,
                        ...describe(other, "first"),
                        ...describe(other, "second"),
                        suggestText: "no",
                    },
                };
            }
            return undefined;
        }
        const firstOfType = new Map<string, Item>();
        for (const item of found.items) {
            const key = typeOf(item);
            if (key !== undefined && !firstOfType.has(key)) {
                firstOfType.set(key, item);
            }
        }
        if (firstOfType.size < 2) {
            return undefined;
        }
        const [[, first], [, second]] = [...firstOfType.entries()];
        // Text beside a text is read as a math unless `type="text"` says
        // otherwise (REPEATS-2.1).
        const isPiece = (item: Item) =>
            item.kind === "one" && item.piece !== undefined;
        const suggestText =
            (isPiece(first) && typeOf(second) === "text") ||
            (isPiece(second) && typeOf(first) === "text");
        return {
            code: "doenet-e0081",
            args: {
                reason: "mix",
                type: "",
                ...describe(first, "first"),
                ...describe(second, "second"),
                suggestText: suggestText ? "yes" : "no",
            },
        };
    }

    /**
     * The tag `$v` is, for `v` the `valueName` of the `<repeat>` `repeat`,
     * decided from its `type` when written (REPEATS-2.1), else from its
     * `for` (REPEATS-2.1, LISTS-2.5): the tag its
     * items share, or, for values of one type, the widest (integer, then
     * number, then math), and for objects of tags built on one, that one.
     * `undefined` when the DoenetML doesn't decide it: an item whose type
     * it doesn't give, a `for` in error, items of several components or
     * content of several tags.
     */
    function repeatValueType(repeat: SerializedComponent): string | undefined {
        const found = forItemsOf(repeat);
        if (
            !found ||
            (!found.unknown && found.items.length === 0) ||
            repeatForError(repeat) !== undefined
        ) {
            // no items, as of a reference naming nothing: of no type,
            // whatever `type` says
            return undefined;
        }
        // `type`, when written, types every item (REPEATS-2.1), also
        // when the DoenetML doesn't give the items: a `<number>` item of
        // `type="math"` is a math
        const written = typeWrittenOn(repeat);
        if (typeof written === "string") {
            return written;
        }
        return found.unknown ? undefined : sharedTag(found.items);
    }

    /**
     * The tag the items `items`, all of one type (`typeOf`), share: the tag
     * of each, or, for values of tags built on one another, the widest
     * (integer, then number, then math), and for objects of tags built on
     * one, that one (REPEATS-2.1, LISTS-2.5: a `<number>` beside a
     * `<math>` is a math). `undefined` for items of several components or
     * content of several tags, or an item whose type isn't known.
     */
    function sharedTag(items: Item[]): string | undefined {
        const tags = new Set<string>();
        for (const item of items) {
            if (item.kind !== "one" || typeOf(item) === undefined) {
                return undefined;
            }
            tags.add(item.tag);
        }
        if (tags.size === 1) {
            return [...tags][0];
        }
        const key = typeOf(items[0])!;
        if (key === "math") {
            for (const widest of ["integer", "number"]) {
                if ([...tags].every((tag) => inherits(tag, widest))) {
                    return widest;
                }
            }
            return "math";
        }
        return key === "content" ? undefined : key;
    }

    /**
     * The items `items`, with each that holds several components (a
     * `<group>`, an iteration) replaced by the items of what it holds, as a
     * `<tally>` or `<markers>` reads each component a wrapper holds.
     */
    function eachComponent(items: Items, seen: Set<number>): Items {
        const result: Items = { items: [], unknown: items.unknown };
        for (const item of items.items) {
            if (item.kind === "one") {
                result.items.push(item);
                continue;
            }
            merge(
                result,
                eachComponent(itemsOfChildren(item.children, seen), seen),
            );
        }
        return result;
    }

    /**
     * The error of the `<sort>`, `<sortIndices>` or `<shuffle>` `component`,
     * if any.
     */
    function reorderError(
        component: SerializedComponent,
    ): ReorderErrorAtLoad | undefined {
        const written = itemsOfChildren(component.children ?? [], new Set());
        // A `<tally>` or `<markers>` reads each component a wrapper holds
        // (a `<group>` of a number and a text), so each counts on its own
        // (TYPES-2.6, #2606 item 6).
        const { items } = ORDERS.has(component.componentType)
            ? written
            : eachComponent(written, new Set());
        if (SORTS.has(component.componentType)) {
            // an empty list of content holds no component to
            // compare: it is content, but nothing to sort
            const several = items.find(
                (item) =>
                    item.kind === "several" && item.how !== "emptyContent",
            );
            if (several?.kind === "several") {
                return {
                    code: "doenet-e0077",
                    args: {
                        component: component.componentType,
                        ...describe(several, "item"),
                        // what the `<collect>` suggested collects
                        firstType: several.first ?? "number",
                    },
                };
            }
        }
        const firstOfType = new Map<string, Item>();
        const isEmptyContent = (item: Item | undefined) =>
            item?.kind === "several" && item.how === "emptyContent";
        for (const item of items) {
            const key = typeOf(item);
            // the first of its type, else a component in place of an empty
            // list of content, so that a sort of content with
            // nothing to compare it by is still `doenet-e0080`
            if (
                key !== undefined &&
                (!firstOfType.has(key) ||
                    (isEmptyContent(firstOfType.get(key)) &&
                        !isEmptyContent(item)))
            ) {
                firstOfType.set(key, item);
            }
        }
        if (firstOfType.size < 2) {
            return firstOfType.size === 1 && SORTS.has(component.componentType)
                ? sortByPropError(component, [...firstOfType.entries()][0])
                : undefined;
        }
        let [[firstKey, first], [secondKey, second]] = [
            ...firstOfType.entries(),
        ];
        // Content an author may take for a value (LISTS-2.5): an `<m>` beside a
        // math, or a `<label>` beside a text, which a `<math>` or `<text>`
        // around it makes one type. Name that one, and say so.
        let wrap: "m" | "label" | "no" = "no";
        const pair = new Set([firstKey, secondKey]);
        for (const [tag, valueType] of [
            ["m", "math"],
            ["label", "text"],
        ] as const) {
            if (
                ORDERS.has(component.componentType) &&
                pair.has("content") &&
                pair.has(valueType)
            ) {
                const wrapped = items.find((item) => isOf(item, tag));
                if (wrapped) {
                    wrap = tag;
                    if (firstKey === "content") {
                        first = wrapped;
                    } else {
                        second = wrapped;
                    }
                }
            }
        }
        // `type` says how to read text the author wrote, as a number, math,
        // text or boolean. It helps only when the text is beside an item
        // of a number, math or text, which any text reads as: not one with
        // no value to compare (`<p>`), a point or vector, a boolean, which
        // reads only `true` or `false` (`3` beside it is a number, and
        // `type="boolean"` would read it as one), or a group of several.
        const isPiece = (item: Item) =>
            item.kind === "one" && item.piece !== undefined;
        const typeCanRead = (item: Item) =>
            item.kind === "one" && ["math", "text"].includes(typeOf(item)!);
        const suggestType =
            (isPiece(first) && typeCanRead(second)) ||
            (isPiece(second) && typeCanRead(first));
        return {
            code: "doenet-e0076",
            args: {
                component: component.componentType,
                ...describe(first, "first"),
                ...describe(second, "second"),
                suggestType: suggestType ? "yes" : "no",
                wrap,
                mTag:
                    wrap === "m"
                        ? [first, second].find((item) => isOf(item, "m"))!.tag
                        : "m",
            },
        };
    }

    /**
     * The error of a `<sort>` or `<sortIndices>` `component` of items of the
     * one type `type`, first `item`, if it has nothing to compare them by:
     * content, or objects other than points and vectors, with no
     * `sortByProp`, or one written blank (LISTS-2.5).
     */
    function sortByPropError(
        component: SerializedComponent,
        [type, item]: [string, Item],
    ): ReorderErrorAtLoad | undefined {
        // A `sortByProp` written blank (`sortByProp=""`) names no property,
        // and the sort compares nothing by it, so it is as if not written.
        const sortByProp = attributeOf(component, "sortByProp");
        if (
            item.kind !== "one" ||
            (sortByProp !== undefined && literalText(sortByProp)?.trim() !== "")
        ) {
            return undefined;
        }
        const kind = kindOfComponentType(
            item.tag,
            componentInfoObjects,
            undefined,
            item.propertyTypes,
        )?.kind;
        if (
            kind === "value" ||
            kind === undefined ||
            type === "point" ||
            type === "vector"
        ) {
            return undefined;
        }
        const info: any =
            componentInfoObjects.publicStateVariableInfo[item.tag];
        return {
            code: "doenet-e0080",
            args: {
                component: component.componentType,
                item: item.tag,
                kind,
                suggestText:
                    kind === "content" &&
                    info?.stateVariableDescriptions?.text !== undefined
                        ? "yes"
                        : "no",
            },
        };
    }

    return {
        itemsOf,
        itemsOfChildren,
        entryTag,
        eachComponent,
        typeOf,
        isOf,
        inherits,
        canonical,
        describe,
        forItemsOf,
        repeatForError,
        repeatValueType,
        reorderError,
    };
}

/**
 * Mark each `<sort>` and `<shuffle>` among `serializedComponents` whose
 * items are not of one type, and each `<repeat>` whose `for` does not hold
 * one type, make each `<sortIndices>`, `<tally>` or `<markers>` whose items
 * are not of one type its error, and return the error, to report now.
 */
export function checkReorderedItemsAtLoad({
    serializedComponents,
    componentInfoObjects,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
}) {
    const diagnostics: ReturnType<typeof codedDiagnostic>[] = [];
    const referents = documentReferents({
        serializedComponents,
        componentInfoObjects,
        typeRepeatValues: true,
    });
    const { itemsOfChildren, typeOf, describe, repeatForError, reorderError } =
        itemReader({
            componentInfoObjects,
            referents,
        });

    /**
     * `doenet-w0198` for a `<sort>` or `<sortIndices>` `component` whose
     * `sortByProp` names no property of an item it sorts (DIAGNOSTICS-2.3, #2627
     * item 5): the sort can't compare its items by it, which the author
     * would otherwise not be told. An item made from text the author wrote
     * (`<sort sortByProp="x">3 1 2</sort>`, whose pieces are numbers) is
     * read too (#2627 item 13). Only items the DoenetML says the tag of are
     * read, as for the errors above, and a `sortByProp` that isn't written
     * as text isn't checked (one written as a reference is an error,
     * `doenet-e0090`).
     *
     * A `sortByProp` is a name, matched exactly (NAMES-1.1). One that
     * names, in another case, a property every item read has in one
     * spelling (`sortByProp="X"` of points) is applied in that spelling for
     * this release, with `doenet-w0197`, as an attribute in another case is
     * (NAMES-1.1): the value is rewritten here, before the sort reads it. Where
     * the items don't agree on one, it is `doenet-w0198`, suggesting the
     * spelling of the first item lacking it, if it has one.
     */
    function sortByPropWarning(component: SerializedComponent) {
        const attribute: any = component.attributes?.sortByProp;
        const propName =
            attribute === undefined ? undefined : literalText(attribute);
        if (!propName) {
            return undefined;
        }
        const { items } = itemsOfChildren(component.children ?? [], new Set());
        const read = items.filter(
            (item): item is Item & { kind: "one" } =>
                item.kind === "one" &&
                item.tag in componentInfoObjects.allComponentClasses,
        );
        const lacking = read.find(
            (item) =>
                !typeHasProperty({
                    componentType: item.tag,
                    propName,
                    componentInfoObjects,
                }),
        );
        if (lacking === undefined) {
            return undefined;
        }
        const suggestionFor = (tag: string) =>
            propertyDifferingOnlyInCase({
                propName,
                componentTypes: [tag],
                componentInfoObjects,
                // named alone, so an entry by its name (`x1`)
                entriesByIndex: false,
            });
        const suggestion = suggestionFor(lacking.tag);
        const position = attribute.position ?? component.position;
        const sourceDoc = attribute.sourceDoc ?? component.sourceDoc;
        if (
            suggestion !== undefined &&
            attribute.type === "primitive" &&
            read.every(
                (item) =>
                    typeHasProperty({
                        componentType: item.tag,
                        propName: suggestion,
                        componentInfoObjects,
                    }) &&
                    !typeHasProperty({
                        componentType: item.tag,
                        propName,
                        componentInfoObjects,
                    }),
            )
        ) {
            attribute.primitive = { ...attribute.primitive, value: suggestion };
            return codedDiagnostic({
                type: "warning",
                code: "doenet-w0197",
                args: {
                    kind: "value",
                    attribute: "sortByProp",
                    value: propName,
                    suggestion,
                    componentType: component.componentType,
                },
                position,
                sourceDoc,
            });
        }
        return codedDiagnostic({
            type: "warning",
            code: "doenet-w0198",
            args: {
                component: component.componentType,
                property: propName,
                item: lacking.tag,
                ...suggestionArgs(suggestion),
            },
            position,
            sourceDoc,
        });
    }

    const seen = new Set<SerializedComponent>();
    function visit(components: (SerializedComponent | string)[]) {
        for (const component of components) {
            if (typeof component !== "object" || seen.has(component)) {
                continue;
            }
            seen.add(component);
            // Inner ones first, so that one in error is not read again as
            // the items of the one holding it.
            for (const attribute of Object.values(component.attributes ?? {})) {
                const attr: any = attribute;
                if (attr.type === "component" && attr.component) {
                    visit([attr.component]);
                } else if (Array.isArray(attr.children)) {
                    visit(attr.children);
                }
            }
            visit(component.children ?? []);
            if (
                component.componentType === "repeat" &&
                component.extending === undefined
            ) {
                // A repeat's `for` holds one type (REPEATS-2.1): one that does
                // not is an error at the `for`, shown in place of the
                // iterations.
                const mark = repeatForError(component);
                if (mark) {
                    const forAttribute: any = attributeOf(component, "for");
                    mark.position =
                        forAttribute?.position ??
                        forAttribute?.component?.position ??
                        component.position;
                    diagnostics.push({
                        ...reorderErrorDiagnostic(mark),
                        position: mark.position,
                        sourceDoc: component.sourceDoc,
                    });
                    component.doenetAttributes = {
                        ...component.doenetAttributes,
                        reorderErrorAtLoad: mark,
                    };
                }
            }
            if (
                CHECKED.has(component.componentType) &&
                component.extending === undefined
            ) {
                const mark = reorderError(component);
                const warning =
                    mark || !SORTS.has(component.componentType)
                        ? undefined
                        : sortByPropWarning(component);
                if (warning) {
                    diagnostics.push(warning);
                }
                if (mark) {
                    const diagnostic = {
                        ...reorderErrorDiagnostic(mark),
                        position: component.position,
                        sourceDoc: component.sourceDoc,
                    };
                    diagnostics.push(diagnostic);
                    if (REORDERED.has(component.componentType)) {
                        component.doenetAttributes = {
                            ...component.doenetAttributes,
                            reorderErrorAtLoad: mark,
                        };
                    } else {
                        // A `<sortIndices>`, `<tally>` or `<markers>` is not
                        // a composite, to show the error in place of its
                        // items: it becomes the error, kept once when the
                        // `_error` is made.
                        component.componentType = "_error";
                        component.state = errorComponentState(
                            diagnostic.message,
                            diagnostic,
                        );
                        component.attributes = {};
                        component.children = [];
                        // its `numItems` is a blank, with nothing more
                        // reported (`replacementFromProp`)
                        component.doenetAttributes = {
                            reorderErrorAtLoad: mark,
                        };
                        delete (component as any).variants;
                    }
                }
            }
        }
    }
    visit(serializedComponents);
    return diagnostics;
}
