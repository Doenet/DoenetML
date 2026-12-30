/**
 * Booleans and numbers are kept apart unless the author asks (VALUES-1.4, #2582), and a text is not ordered against a number (VALUES-1.4). Each is
 * a type mix, decided at load from what is written (DIAGNOSTICS-2.2), wherever it is:
 *
 * - **A boolean where a number or a math is wanted** (`doenet-w0203`,
 *   `booleanAsNumber`): a boolean child of a `<math>`, of a `<number>`
 *   without `convertBoolean`, of a list of numbers or maths, of a math
 *   operator, or of a math attribute (`<point x="$b">`), also one in a
 *   `<group>` written there (each item is judged), and a boolean in
 *   arithmetic inside a comparison (`<boolean>$b + 1 = 2</boolean>`). It is
 *   a blank in its place (VALUES-1.2), and the warning names the way to ask for
 *   `1` or `0`: `<number convertBoolean>`, the one place a boolean is read
 *   as a number.
 * - **A number or a math where a boolean is wanted** (`numberAsBoolean`,
 *   and `literalAsBoolean` for a literal `1` or `0`): a `<boolean>`'s
 *   content, or a boolean attribute's (`hide="$n"`, `hide="1"`), or an
 *   operand of its `and`, `or` or `not`, and a number child of a
 *   `<booleanList>` or a boolean operator (`<and>`). It is a blank, which
 *   is not true (VALUES-1.3), and the warning suggests the comparison meant
 *   (`$n != 0`).
 * - **A point or a vector where a boolean is wanted** (`pointAsBoolean`):
 *   `<boolean>$P</boolean>`, in a `<boolean>`'s content or a boolean
 *   attribute's, or an operand of its logic. It is a blank, as a number is.
 * - **A boolean compared with a number** (`comparedWithNumber`):
 *   `<boolean>$b = 1</boolean>`. The boolean is a blank, so the comparison
 *   is `false` (VALUES-1.3). `$b = true` compares booleans.
 * - **A number compared with `true` or `false`**
 *   (`numberComparedWithBoolean`): `<boolean>$n = true</boolean>`, whose
 *   warning suggests a comparison such as `$n != 0`. The comparison is
 *   `false`, as for a blank.
 * - **An input bound to the other type** (`mathInputBoundToBoolean`,
 *   `booleanInputBoundToNumber`): `<mathInput bindValueTo="$b">`, whose
 *   warning suggests a `<booleanInput>`, and the reverse. It is bound to a
 *   blank.
 * - **A text ordered against a number** (`doenet-w0204`): `<`, `>`, `<=` or
 *   `>=` between them is never true (`$s.sectionNumber > 2`). Nothing is
 *   converted, and `=` is unchanged. For a `sectionNumber`, the warning
 *   suggests `ownNumber` (PROPERTIES-1.4).
 *
 * A mix is found also inside logic that is compared (`$bi = not ($b =
 * 1)`). In logic written as a tag or in an attribute, each child the mix
 * is made of becomes a blank, and logic over the blank is two-valued (VALUES-1.3):
 * `$b = 1` is `false` and `not ($b = 1)` `true`, so `hide="not ($b = 1)"`
 * hides. A literal (`not 1`) stays as written, and logic reads a number in
 * its place as a blank (`evaluateLogic`), so `not 1` is `true`. In an
 * `extend` or a `copy`, or for an expression of literals alone (`-1`), the
 * whole content becomes one blank instead. A tag written where a mix is
 * (`<math><boolean name="q">true</boolean> + 1</math>`) keeps its own value
 * for references elsewhere: a new blank takes its place, and the tag is
 * kept in a `<setup>` (`blankPlace`).
 *
 * A type change between them (`<math extend="$b"/>`, `<boolean
 * extend="$n"/>`) is a REFERENCES-2.2 error, decided by `typeChangeRule`
 * (`typeChange.js`), not here.
 *
 * What is written on an `extend` or a `copy` (`<boolean extend="$c">$n</boolean>`,
 * `<p extend="$pp" hide="$n"/>`) is checked as it would be on a tag of the
 * type it makes: its attributes are kept as written until the reference is
 * expanded, so each is read as the attribute component it will become.
 *
 * What a child is, is read as `itemReader` reads the items of a `<sort>`
 * (`reorderedItemsAtLoad.ts`): a bare reference is its referent's type, a
 * property its declared or decided type (TYPES-1.1), a list its entries'
 * type, and a wrapper of one component that component. A child whose type
 * the DoenetML doesn't decide, or a wrapper holding several, is not judged.
 * A composite (and a reference to one) is read once (`summaryOf`), so
 * composites whose cases name the same composite don't make the reading
 * exponential.
 *
 * Runs after sugar (which wraps a `<number>`'s several children in a
 * `<math>`, and splits a `<booleanList>`'s text) and after the type-change
 * check, and before the list forms and the value references, while each
 * reference is still a `_copy`, and before the checks of random choices
 * (CHOICES-2.6), which then read the blank.
 */
import type { SerializedAttribute, SerializedComponent } from "./types";
import type { ComponentInfoObjects } from "../componentInfoObjects";
import type { DiagnosticRecord } from "@doenet/utils";
import { codedDiagnostic } from "../diagnostics";
import { documentReferents } from "./valueReferences";
import { itemReader } from "./reorderedItemsAtLoad";
import { unwrapSource } from "./convertNormalizedDast";
import { attributeOf, literalText } from "./choiceErrorsAtLoad";
import { doenetMLReferenceAsWritten } from "../sourceLocation";
import { buildParsedExpression } from "../booleanLogic";
import me from "math-expressions";
import {
    adapterTypesOf,
    standsInAsValueOnly,
    valuePropertyFor,
} from "../typeChange";
import { kindOfComponentType } from "../componentKinds";

/** Why a value is a type mix (`doenet-w0203`'s `reason`). */
type MixReason =
    | "booleanAsNumber"
    | "numberAsBoolean"
    | "literalAsBoolean"
    | "comparedWithNumber"
    | "numberComparedWithBoolean"
    | "mathInputBoundToBoolean"
    | "booleanInputBoundToNumber"
    | "textAsBoolean"
    | "booleanInputBoundToText"
    | "pointAsBoolean"
    | "standsInAs";

/** The relations that order (VALUES-1.4); `=` and `≠` don't. */
const ORDERINGS = new Set(["<", ">", "le", "ge", "lts", "gts"]);

/** The relations between two values, which compare them. */
const RELATIONS = new Set([...ORDERINGS, "=", "ne"]);

/**
 * The symbols math-expressions writes for operators DoenetML spells in
 * words or ASCII, with those spellings.
 */
const SPELLINGS: [symbol: string, spelling: string][] = [
    ["¬", "not "],
    ["≠", "!="],
    ["≤", "<="],
    ["≥", ">="],
    ["∉", "notelementof"],
    ["∈", "elementof"],
];

/** The operators of logic, whose operands are each true or false. */
const LOGIC = new Set(["and", "or", "not"]);

/**
 * The operators of arithmetic, whose value is a number. A function applied
 * (`apply`) is not one: `isnumber($x)` is true or false, and what another
 * function gives isn't known here.
 */
const ARITHMETIC = new Set(["+", "-", "*", "/", "^"]);

/** What a value read at load is, for this check. */
type ValueType = "math" | "boolean" | "text";

export function checkBooleanNumberMixAtLoad({
    serializedComponents,
    componentInfoObjects,
    sources,
    nComponents,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
    sources: string[];
    nComponents: number;
}): { diagnostics: DiagnosticRecord[]; nComponents: number } {
    const diagnostics: DiagnosticRecord[] = [];
    const referents = documentReferents({
        serializedComponents,
        componentInfoObjects,
        typeRepeatValues: true,
    });
    const reader = itemReader({ componentInfoObjects, referents });
    const allClasses = componentInfoObjects.allComponentClasses as Record<
        string,
        any
    >;
    const booleanClass = allClasses.boolean;

    function inherits(componentType: string, base: string) {
        return componentInfoObjects.isInheritedComponentType({
            inheritedComponentType: componentType,
            baseComponentType: base,
        });
    }

    /**
     * What a number or a math of a component with tag `tag` is called in a
     * message: a math, or a number (`<number>`, `<integer>`, a
     * `<numberInput>`).
     */
    function kindOfTag(tag: string): "number" | "math" {
        return inherits(tag, "math") || inherits(tag, "mathInput")
            ? "math"
            : "number";
    }

    /**
     * `point` or `vector` when `child` is one point or vector, or a list
     * of them (`summaryOf`), else `undefined`.
     */
    function pointOrVectorOf(child: SerializedComponent): string | undefined {
        const value = summaryOf(child);
        return value !== "none" &&
            value !== undefined &&
            (value.type === "point" || value.type === "vector")
            ? value.type
            : undefined;
    }

    /**
     * The type of the value `child` is, and the tag it is of, when the
     * DoenetML decides it: one component, or a list or wrapper whose
     * components are all of one type.
     */
    function valueOf(
        child: SerializedComponent,
    ): { type: ValueType; tag: string } | undefined {
        const value = summaryOf(child);
        return value === "none" ||
            value === undefined ||
            !VALUE_SUMMARY_TYPES.has(value.type)
            ? undefined
            : (value as { type: ValueType; tag: string });
    }

    /**
     * What `component` is, as `itemReader` reads it, folded as it is read:
     * the one type of value its items are of (and the first one's tag),
     * `"none"` for no items, or `undefined` when they aren't all one
     * component of one value type, or may be others not known. A composite
     * written plainly (a `<conditionalContent>`, `<select>`, `<group>`,
     * repeat, `<sort>` or `<shuffle>`), and a reference to one, is read
     * here, once per component: each of its cases may name the same
     * composite, and listing the items of every path, as `itemReader` does,
     * can take time and memory exponential in how deep they nest.
     * Everything else is read by `itemReader`.
     */
    type Summary = ValueSummary;
    const summaryCache = new Map<number, Summary>();
    const reading = new Set<number>();
    function summaryOf(component: SerializedComponent): Summary {
        const idx = component.componentIdx;
        if (summaryCache.has(idx)) {
            return summaryCache.get(idx);
        }
        if (reading.has(idx)) {
            // a cycle, an error of its own at load
            return undefined;
        }
        reading.add(idx);
        const summary = readSummaryOf(component);
        reading.delete(idx);
        summaryCache.set(idx, summary);
        return summary;
    }
    function readSummaryOf(component: SerializedComponent): Summary {
        const type = component.componentType;
        if (type === "_error") {
            return undefined;
        }
        if (type === "_copy") {
            const typeChange = component.doenetAttributes?.typeChangeAtLoad;
            if (typeChange !== undefined && typeChange !== "allowed") {
                // an error in its place (`typeChangeAtLoad.ts`), already
                // reported, of no type here
                return undefined;
            }
            const target = plainReferent(component);
            return target === undefined
                ? itemsSummary(component)
                : summaryOf(target);
        }
        if (component.extending !== undefined) {
            return itemsSummary(component);
        }
        if (type === "select" || type === "conditionalContent") {
            // every pick or case, each a wrapper of what it holds
            let summary: Summary = "none";
            for (const part of component.children ?? []) {
                if (typeof part !== "object") {
                    continue;
                }
                if (
                    part.componentType !== "option" &&
                    part.componentType !== "case"
                ) {
                    return undefined;
                }
                summary = union(
                    summary,
                    wrapperSummary(withoutSugarGroup(part.children ?? [])),
                );
            }
            return summary;
        }
        if (type === "group") {
            return wrapperSummary(component.children ?? []);
        }
        if (
            type === "repeat" ||
            type === "repeatForSequence" ||
            type === "sort" ||
            type === "shuffle" ||
            // a `<list>` of objects or content
            type === "list"
        ) {
            if (component.doenetAttributes?.reorderErrorAtLoad) {
                return undefined;
            }
            if (type === "repeat" || type === "repeatForSequence") {
                // each iteration is a wrapper of the template
                return wrapperSummary(component.children ?? []);
            }
            // flattened into its items
            let summary: Summary = "none";
            for (const child of component.children ?? []) {
                if (typeof child === "object") {
                    summary = union(summary, summaryOf(child));
                }
            }
            return summary;
        }
        return itemsSummary(component);
    }

    /**
     * The component the reference `copy` names, when what it is is what
     * that component is (`itemsOfCopy`), and that is a composite read here
     * or another reference; otherwise `undefined`.
     */
    function plainReferent(
        copy: SerializedComponent,
    ): SerializedComponent | undefined {
        if (!copy.extending) {
            return undefined;
        }
        const createdType = copy.attributes?._createComponentOfType;
        const written =
            createdType === undefined
                ? undefined
                : componentInfoObjects.componentTypeAsWritten(
                      String(literalText(createdType) ?? ""),
                  );
        if (
            (written !== undefined &&
                !componentInfoObjects.isCompositeComponent({
                    componentType: written,
                    includeNonStandard: true,
                })) ||
            (copy.children ?? []).some((child) =>
                typeof child === "string" ? child.trim() !== "" : true,
            )
        ) {
            return undefined;
        }
        const ref: any = unwrapSource(copy.extending as any);
        if (!ref || ref.nodeIdx < 0 || (ref.unresolvedPath ?? []).length > 0) {
            return undefined;
        }
        const node =
            referents.componentsByIdx.get(ref.nodeIdx) ??
            referents.copiesByCreatedIdx.get(ref.nodeIdx);
        if (
            node === undefined ||
            !(
                node.componentType === "_copy" ||
                (node.extending === undefined &&
                    READ_HERE.has(node.componentType))
            )
        ) {
            return undefined;
        }
        return node;
    }

    /** What a wrapper holding `children` is (`wrapperItems`). */
    function wrapperSummary(children: (SerializedComponent | string)[]) {
        const held = children.filter((child) =>
            typeof child === "string"
                ? child.trim() !== ""
                : child.componentType !== "setup" &&
                  child.componentType !== "_repeatSetup",
        );
        if (
            held.some(
                (child) =>
                    typeof child === "object" &&
                    child.componentType === "_error",
            )
        ) {
            return undefined;
        }
        if (held.length === 0) {
            return "none";
        }
        if (held.length > 1) {
            // an item of several components, which has no one value
            return undefined;
        }
        const [only] = held;
        return typeof only === "string"
            ? { type: "text" as const, tag: "text" }
            : summaryOf(only);
    }

    /** What `component` is, read by `itemReader`. */
    function itemsSummary(component: SerializedComponent): Summary {
        const { items, unknown } = reader.itemsOfChildren(
            [component],
            new Set(),
        );
        if (unknown) {
            return undefined;
        }
        let summary: Summary = "none";
        for (const item of items) {
            if (item.kind !== "one") {
                return undefined;
            }
            // of a value's type, or another kind of one tag (a `<line>`,
            // which `standsInOf` reads through a composite)
            const type = reader.typeOf(item);
            if (type === undefined) {
                return undefined;
            }
            summary = union(summary, { type, tag: item.tag });
        }
        return summary;
    }

    /**
     * Whether a child of `componentType` is taken by a component of class
     * `parentClass`, as `ChildMatcher`'s `findChildGroup` decides: as its
     * own type, or as the type of one of its adapters.
     */
    function takes(parentClass: any, componentType: string) {
        const takesAs = (type: string) =>
            (parentClass.childGroups ?? []).some((group: any) =>
                group.componentTypes.some((base: string) =>
                    inherits(type, base),
                ),
            );
        if (takesAs(componentType)) {
            return true;
        }
        const childClass = allClasses[componentType];
        for (let n = 0; n < (childClass?.numAdapters ?? 0); n++) {
            const adapterType = childClass.getAdapterComponentType(
                n,
                componentInfoObjects.publicStateVariableInfo,
            );
            if (adapterType && takesAs(adapterType)) {
                return true;
            }
        }
        return false;
    }

    /**
     * Whether `attribute` is written as true (`convertBoolean`,
     * `convertBoolean="true"`), or may be, as a reference.
     */
    function mayBeTrue(attribute: SerializedAttribute | undefined) {
        const attr: any = attribute;
        if (attr === undefined) {
            return false;
        }
        if (attr.type === "primitive") {
            return (
                attr.primitive.value === true ||
                String(attr.primitive.value).trim().toLowerCase() === "true"
            );
        }
        if (attr.type === "component" || attr.type === "unresolved") {
            // an attribute of a reference is kept as written (unresolved)
            const component = attr.type === "component" ? attr.component : attr;
            if (typeof component.state?.value === "boolean") {
                return component.state.value;
            }
            const children = component.children ?? [];
            if (children.every((c: unknown) => typeof c === "string")) {
                // read as a boolean primitive is (`convertNormalizedDast`):
                // true written with no value, else only the word `true`
                return (
                    children.length === 0 ||
                    children.join("").trim().toLowerCase() === "true"
                );
            }
            return true;
        }
        return true;
    }

    /**
     * Whether the number `component` may convert booleans: `convertBoolean`
     * written on it, or, when it is an `extend` or a `copy` that doesn't
     * write it, on the component it copies, whose attributes it takes
     * (`<number extend="$nc">$b</number>` of a `<number convertBoolean>`).
     * When that component isn't known, it may.
     */
    function mayConvertBoolean(
        component: SerializedComponent,
        seen = new Set<SerializedComponent>(),
    ): boolean {
        const written = component.attributes?.convertBoolean;
        if (written !== undefined || component.componentType !== "_copy") {
            return mayBeTrue(written);
        }
        if (seen.has(component)) {
            return true;
        }
        seen.add(component);
        const ref: any = component.extending
            ? unwrapSource(component.extending as any)
            : undefined;
        if (!ref || ref.nodeIdx < 0) {
            return false;
        }
        if ((ref.unresolvedPath ?? []).length > 0) {
            return true;
        }
        const node =
            referents.componentsByIdx.get(ref.nodeIdx) ??
            referents.copiesByCreatedIdx.get(ref.nodeIdx);
        return node === undefined || node === component
            ? true
            : mayConvertBoolean(node, seen);
    }

    /**
     * What `child` is, when it is a component that stands in as a value only
     * through its adapters (REFERENCES-2.2, `standsInAsValueOnly`): a `<line>`, an
     * `<ion>`, a `<label>`, written as a tag, or a reference to one with
     * nothing after the name. Its type and the types it stands in as.
     */
    function standsInOf(child: SerializedComponent): StandsIn | undefined {
        const direct = directStandsInOf(child);
        if (direct !== undefined) {
            return direct;
        }
        // Through a composite, or a reference to one (`$cc`, `$g`, `$s`,
        // `$r[1]`), what it shows, when that is always one component of
        // one tag, read as `summaryOf` reads a boolean–number mix there
        // (#2677 item 1). What may show several (`$r` of a repeat, `$s` of
        // a select of two picks) is not: the property the message suggests
        // (`$r.slope`) doesn't reach into its items (`doenet-w0200`). A
        // composite written in place (`<number><conditionalContent>…<line/>
        // …</conditionalContent></number>`) is read the same way (#2707
        // item 5), but for a `<label>` it shows, which is written as a tag
        // there, and so read as a `<label>` written in the value tag is.
        const writtenInPlace =
            child.componentType !== "_copy" &&
            componentInfoObjects.isCompositeComponent({
                componentType: child.componentType,
                includeNonStandard: true,
            });
        if (!writtenInPlace && !isComposite(child)) {
            return undefined;
        }
        const indexed = writtenInPlace ? undefined : indexedComposite(child);
        const shown = summaryOf(indexed ?? child);
        if (
            shown === undefined ||
            shown === "none" ||
            !allClasses[shown.tag] ||
            (writtenInPlace && inherits(shown.tag, "label")) ||
            !standsInAsValueOnly(shown.tag, componentInfoObjects) ||
            !(indexed ? eachPartShowsAtMostOne(indexed) : showsAtMostOne(child))
        ) {
            return undefined;
        }
        return {
            type: shown.tag,
            standsInAs: adapterTypesOf(shown.tag, componentInfoObjects),
        };
    }

    const atMostOneCache = new Map<number, boolean>();
    const readingAtMostOne = new Set<number>();

    /**
     * Whether `component` shows at most one component, whatever case or
     * pick is shown: a `<group>`, a `<conditionalContent>` and a select of
     * one pick each showing at most one, or a reference to one, but not a
     * repeat, a `<sort>` or a `<shuffle>`, which are collections, nor a
     * select whose `numToSelect` may be more than one.
     */
    function showsAtMostOne(component: SerializedComponent): boolean {
        const idx = component.componentIdx;
        const cached = atMostOneCache.get(idx);
        if (cached !== undefined) {
            return cached;
        }
        if (readingAtMostOne.has(idx)) {
            // a cycle, an error of its own at load
            return false;
        }
        readingAtMostOne.add(idx);
        const result = readShowsAtMostOne(component);
        readingAtMostOne.delete(idx);
        atMostOneCache.set(idx, result);
        return result;
    }
    function readShowsAtMostOne(component: SerializedComponent): boolean {
        const type = component.componentType;
        if (type === "_copy") {
            const target = plainReferent(component);
            if (target !== undefined) {
                return showsAtMostOne(target);
            }
            const indexed = indexedComposite(component);
            return indexed !== undefined
                ? eachPartShowsAtMostOne(indexed)
                : itemsAtMostOne(component);
        }
        if (component.extending !== undefined) {
            return itemsAtMostOne(component);
        }
        if (type === "group" || type === "conditionalContent") {
            return eachPartShowsAtMostOne(component);
        }
        if (type === "select") {
            const numToSelect = attributeOf(component, "numToSelect");
            return (
                (numToSelect === undefined ||
                    literalText(numToSelect) === "1") &&
                eachPartShowsAtMostOne(component)
            );
        }
        if (READ_HERE.has(type)) {
            // a repeat, a `<sort>` or a `<shuffle>`: a collection
            return false;
        }
        return itemsAtMostOne(component);
    }

    /**
     * Whether each part of the composite `component` shows at most one
     * component: each case or option of a `<conditionalContent>` or
     * `<select>`, the template of a repeat (one iteration), and the
     * children of a `<group>` together, or each item of a `<sort>` or
     * `<shuffle>` (one entry).
     */
    function eachPartShowsAtMostOne(component: SerializedComponent): boolean {
        const children = component.children ?? [];
        switch (component.componentType) {
            case "group":
            case "repeat":
            case "repeatForSequence":
                return wrapperShowsAtMostOne(children);
            case "select":
            case "conditionalContent":
                return children.every(
                    (part) =>
                        typeof part !== "object" ||
                        wrapperShowsAtMostOne(
                            withoutSugarGroup(part.children ?? []),
                        ),
                );
            default:
                return children.every(
                    (child) =>
                        typeof child !== "object" || showsAtMostOne(child),
                );
        }
    }

    /** Whether a wrapper holding `children` shows at most one component. */
    function wrapperShowsAtMostOne(
        children: (SerializedComponent | string)[],
    ): boolean {
        const held = children.filter((child) =>
            typeof child === "string"
                ? child.trim() !== ""
                : child.componentType !== "setup" &&
                  child.componentType !== "_repeatSetup",
        );
        if (held.length > 1) {
            return false;
        }
        const [only] = held;
        return (
            only === undefined ||
            typeof only === "string" ||
            showsAtMostOne(only)
        );
    }

    /** Whether `component`, read by `itemReader`, is at most one item of one. */
    function itemsAtMostOne(component: SerializedComponent): boolean {
        const { items, unknown } = reader.itemsOfChildren(
            [component],
            new Set(),
        );
        return (
            !unknown &&
            items.length <= 1 &&
            items.every((item) => item.kind === "one")
        );
    }

    /**
     * The composite `child` indexes into with nothing after the index
     * (`$r[1]`, `$s[2]`), whose every iteration, pick or case `summaryOf`
     * reads, if it is one read there.
     */
    function indexedComposite(
        child: SerializedComponent,
    ): SerializedComponent | undefined {
        if (child.componentType !== "_copy" || !child.extending) {
            return undefined;
        }
        const ref: any = unwrapSource(child.extending as any);
        const path = ref?.unresolvedPath ?? [];
        if (
            !ref ||
            ref.nodeIdx < 0 ||
            path.length !== 1 ||
            path[0].name !== "" ||
            (path[0].index ?? []).length !== 1
        ) {
            return undefined;
        }
        const node = referents.componentsByIdx.get(ref.nodeIdx);
        return node !== undefined &&
            node.extending === undefined &&
            READ_HERE.has(node.componentType)
            ? node
            : undefined;
    }

    /**
     * Whether `child` is a reference that names a composite (`$cc`), written
     * alone or as one, or an index into one (`$r[1]`). A composite written
     * in place is not: a `<group>` holding a `<label>` there is the label
     * written as a tag, which is not read as a stand-in.
     */
    function isComposite(child: SerializedComponent) {
        const composite = (type: string | undefined) =>
            type !== undefined &&
            componentInfoObjects.isCompositeComponent({
                componentType: type,
                includeNonStandard: true,
            });
        if (child.componentType !== "_copy") {
            return false;
        }
        const created = createdTypeOf(child);
        if (created !== undefined) {
            return composite(created);
        }
        if (indexedComposite(child) !== undefined) {
            return true;
        }
        const ref: any = child.extending
            ? unwrapSource(child.extending as any)
            : undefined;
        return (
            Boolean(ref) &&
            ref.nodeIdx >= 0 &&
            (ref.unresolvedPath ?? []).length === 0 &&
            composite(referents.referentType(ref.nodeIdx))
        );
    }

    /** What `child` stands in as, read from its own type (`standsInOf`). */
    function directStandsInOf(
        child: SerializedComponent,
    ): StandsIn | undefined {
        let type: string | undefined;
        if (child.componentType === "_copy") {
            const created = createdTypeOf(child);
            if (created !== undefined) {
                type = created;
            } else {
                const ref: any = child.extending
                    ? unwrapSource(child.extending as any)
                    : undefined;
                if (
                    !ref ||
                    ref.nodeIdx < 0 ||
                    (ref.unresolvedPath ?? []).length > 0
                ) {
                    return undefined;
                }
                type = referents.referentType(ref.nodeIdx);
                // A bare reference reads the referent's implicit property
                // (REFERENCES-1.3): `$c` of a `<choice>` is whether it was
                // submitted, a boolean, not the choice. A `<label>`'s is the
                // label itself (`implicitPropReturnsSameType`).
                const implicit =
                    type === undefined
                        ? undefined
                        : allClasses[type]?.variableForImplicitProp;
                if (
                    implicit !== undefined &&
                    !allClasses[type!]?.implicitPropReturnsSameType
                ) {
                    const implicitType = (componentInfoObjects as any)
                        .publicStateVariableInfo?.[type!]
                        ?.stateVariableDescriptions?.[implicit]
                        ?.createComponentOfType;
                    if (
                        implicitType !== undefined &&
                        !inherits(implicitType, "text")
                    ) {
                        return undefined;
                    }
                }
            }
        } else {
            type = child.componentType;
        }
        if (
            type === undefined ||
            !allClasses[type] ||
            !standsInAsValueOnly(type, componentInfoObjects)
        ) {
            return undefined;
        }
        return {
            type,
            standsInAs: adapterTypesOf(type, componentInfoObjects),
        };
    }

    /**
     * Whether what stands in only as the types `standsInAs` is read as a
     * `baseType` (REFERENCES-2.2): one of them is one.
     */
    function readAs(standsInAs: string[], baseType: string) {
        return standsInAs.some((type) => inherits(type, baseType));
    }

    /** `child` as the author wrote it, for the message. */
    function asWritten(child: SerializedComponent): {
        source: string;
        form: "reference" | "tag";
    } {
        if (child.componentType === "_copy" && child.extending) {
            const ref: any = unwrapSource(child.extending as any);
            const source = doenetMLReferenceAsWritten(
                ref?.originalPath,
                sources,
            );
            if (source !== "") {
                return { source, form: "reference" };
            }
        }
        const tag =
            child.componentType === "_copy"
                ? String(
                      (child.attributes?._createComponentOfType as any)
                          ?.primitive?.value ?? "boolean",
                  )
                : child.componentType;
        return { source: `<${tag}>`, form: "tag" };
    }

    /**
     * `child` as the author wrote it, as `asWritten`, for what stands in as
     * a value (`standsInOf`): a composite written in place showing it
     * (`<conditionalContent>`) is of the form `shown`, whose message names
     * the tag it shows (#2707 item 5).
     */
    function asWrittenStandIn(child: SerializedComponent): {
        source: string;
        form: "reference" | "tag" | "shown";
    } {
        const written = asWritten(child);
        return written.form === "tag" &&
            child.componentType !== "_copy" &&
            componentInfoObjects.isCompositeComponent({
                componentType: child.componentType,
                includeNonStandard: true,
            })
            ? { ...written, form: "shown" }
            : written;
    }

    /**
     * `child` as the author wrote it, as `asWritten`, with the form `list`
     * for a reference to a list (`$bl`), whose message suggests an entry
     * (`$bl[1]`).
     */
    function asWrittenOrList(child: SerializedComponent): {
        source: string;
        form: "reference" | "tag" | "list";
    } {
        const written = asWritten(child);
        if (written.form !== "reference") {
            return written;
        }
        const createdType = child.attributes?._createComponentOfType;
        let type: string | undefined =
            createdType === undefined
                ? undefined
                : componentInfoObjects.componentTypeAsWritten(
                      String(literalText(createdType) ?? ""),
                  );
        if (type === undefined) {
            const ref: any = unwrapSource(child.extending as any);
            if (
                ref &&
                ref.nodeIdx >= 0 &&
                (ref.unresolvedPath ?? []).length === 0
            ) {
                type = referents.referentType(ref.nodeIdx);
            }
        }
        const typeClass = type === undefined ? undefined : allClasses[type];
        return typeClass?.listEntryComponentType !== undefined ||
            typeClass?.listEntryTypeAttribute !== undefined
            ? { ...written, form: "list" }
            : written;
    }

    /**
     * `component` as the author wrote it in full: a reference, or a tag's
     * source text (`<boolean>true</boolean>`).
     */
    function fullyAsWritten(component: SerializedComponent): string {
        const { source, form } = asWritten(component);
        if (form === "reference") {
            return source;
        }
        const start = component.position?.start?.offset;
        const end = component.position?.end?.offset;
        const text = sources[component.sourceDoc ?? 0];
        if (
            typeof start === "number" &&
            typeof end === "number" &&
            text?.[start] === "<"
        ) {
            return text.substring(start, end);
        }
        return source;
    }

    /**
     * Make `component` a blank: a reference that names nothing (VALUES-1.2).
     * `written` is what it stands for, as written, which a random choice's
     * error names (CHOICES-2.6, `choiceFeasibilityAtLoad.ts`).
     */
    function blank(component: SerializedComponent, written?: string) {
        written ??= fullyAsWritten(component);
        const ref: any =
            component.componentType === "_copy" && component.extending
                ? unwrapSource(component.extending as any)
                : undefined;
        const blanked = component as any;
        blanked.componentType = "_copy";
        blanked.attributes = {};
        blanked.children = [];
        blanked.state = {};
        // `typeMixAtLoad`: a selection's parameter that is one is not
        // analysable (CHOICES-2.6, `choiceFeasibilityAtLoad.ts`)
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
     * Make the place of `child`, one of `parent`'s children, a blank (VALUES-1.2).
     * A bare reference (`$b`) is that place, and is made the blank. A tag
     * written there (`<boolean name="q">true</boolean>`, also one written
     * with `extend` or `copy`) is a component of its own, which a reference
     * elsewhere (`$q`) still reads: a new blank takes its place, and the tag
     * is kept in a `<setup>` after it, which shows nothing and gives its
     * parent nothing.
     */
    function blankPlace(
        parent: SerializedComponent,
        child: SerializedComponent,
    ) {
        if (child.doenetAttributes?.typeMixAtLoad) {
            return;
        }
        const children = parent.children ?? [];
        const ind = children.indexOf(child);
        if (isBareReference(child) || ind === -1) {
            blank(child);
            return;
        }
        const sourceDoc = child.sourceDoc ?? parent.sourceDoc;
        children[ind] = newBlank(
            child.position,
            sourceDoc,
            fullyAsWritten(child),
        );
        children.push(setupHolding([child], child.position, sourceDoc));
    }

    /**
     * A new `<setup>` holding `tags`, which keeps them, for references
     * elsewhere to read, while it shows nothing and gives its parent
     * nothing.
     */
    function setupHolding(
        tags: SerializedComponent[],
        position: SerializedComponent["position"],
        sourceDoc: number | undefined,
    ): SerializedComponent {
        return {
            type: "serialized",
            componentType: "setup",
            componentIdx: nComponents++,
            attributes: {},
            children: tags,
            state: {},
            doenetAttributes: {},
            position,
            sourceDoc,
        };
    }

    /** A new blank, to stand for content that is all literal. */
    function newBlank(
        position: SerializedComponent["position"],
        sourceDoc: number | undefined,
        written: string,
    ): SerializedComponent {
        const component: SerializedComponent = {
            type: "serialized",
            componentType: "_copy",
            componentIdx: nComponents++,
            attributes: {},
            children: [],
            state: {},
            doenetAttributes: {},
            position,
            sourceDoc,
        };
        blank(component, written);
        return component;
    }

    /**
     * Report a type mix. `inAttribute` is whether it is written in an
     * attribute (`<point x="$b">`), where no tag can be written, so the
     * message suggests a `<number convertBoolean>` written outside it.
     */
    function warn({
        reason,
        source,
        form,
        literal,
        position,
        sourceDoc,
        inAttribute,
        standsIn,
        valueKind,
        objectType,
    }: {
        reason: MixReason;
        source: string;
        form: "reference" | "tag" | "list" | "literal" | "expression" | "shown";
        literal?: string;
        position: SerializedComponent["position"];
        sourceDoc: number | undefined;
        inAttribute: boolean;
        /** for `standsInAs`, what the component is and is read as (REFERENCES-2.2) */
        standsIn?: StandsIn & { componentType: string };
        /** what a number or a math is called (`a number`, `a math`) */
        valueKind?: "number" | "math";
        /** for `pointAsBoolean`, `point` or `vector` */
        objectType?: string;
    }) {
        if (quiet > 0) {
            return;
        }
        diagnostics.push(
            codedDiagnostic({
                type: "warning",
                code: "doenet-w0203",
                args: {
                    reason,
                    source,
                    form,
                    place: inAttribute ? "attribute" : "content",
                    literal: literal ?? "",
                    valueKind: valueKind ?? "number",
                    objectType: objectType ?? "point",
                    ...(standsIn && {
                        sourceType: standsIn.type,
                        componentType: standsIn.componentType,
                        standsInAs: standsIn.standsInAs
                            .map((type) => `\`<${type}>\``)
                            .join(", "),
                        standsInAsCount: standsIn.standsInAs.length,
                        property:
                            valuePropertyFor(
                                standsIn.type,
                                standsIn.componentType,
                                componentInfoObjects,
                            ) || "none",
                    }),
                },
                position,
                sourceDoc,
            }),
        );
    }

    /**
     * The content of `component`, a `<boolean>` or a component that reads
     * its content as one (a `<when>`, a boolean attribute), read as logic:
     * a number or a math at a place of logic, a boolean compared with a
     * number, and a text ordered against a number. With `bound`, it is the
     * `bindValueTo` of a `<booleanInput>`; with `inAttribute`, it is written
     * in an attribute.
     *
     * With `counted`, it is the content of a `<number convertBoolean>` (also
     * an `<award>`'s or `<choice>`'s `credit`), where every boolean counts as
     * 1 or 0 (VALUES-1.4): nothing there is a mix, but a boolean compared
     * with a number (`$b = 1`, `$n = true`), which works, is hard to read, and
     * is warned of (`doenet-w0208`), wherever it is in the expression.
     */
    function checkLogic(
        component: SerializedComponent,
        fallback: SerializedComponent["position"],
        bound: boolean,
        inAttribute: boolean,
        counted = false,
    ) {
        const children = component.children ?? [];
        const objects = children.filter(
            (c): c is SerializedComponent => typeof c === "object",
        );
        if (objects.length === 0 && children.join("").trim() === "") {
            return;
        }
        const strings = children.filter(
            (c): c is string => typeof c === "string",
        );
        let parsed: any;
        let codePre: string;
        try {
            const result = buildParsedExpression({
                dependencyValues: {
                    stringChildren: strings,
                    allChildren: children.map((c) =>
                        typeof c === "string"
                            ? c
                            : { componentType: c.componentType },
                    ),
                },
                componentInfoObjects,
                doNotSplit: true,
            }).setValue;
            parsed = result.parsedExpression;
            codePre = result.codePre;
        } catch (e) {
            return;
        }
        if (!parsed) {
            return;
        }
        const position = component.position ?? fallback;
        const sourceDoc = component.sourceDoc;
        const childOfCode = (code: unknown) => {
            if (typeof code !== "string" || !code.startsWith(codePre)) {
                return undefined;
            }
            const ind = Number(code.slice(codePre.length));
            return Number.isInteger(ind) ? objects[ind] : undefined;
        };

        /**
         * What `tree` is: a number or math, a boolean, or a text, if known,
         * and the child it is, if it is one.
         */
        function typeOfTree(tree: any): {
            type?: ValueType;
            child?: SerializedComponent;
        } {
            const child = childOfCode(tree);
            if (child) {
                return { type: valueOf(child)?.type, child };
            }
            if (typeof tree === "number") {
                return { type: "math" };
            }
            if (
                typeof tree === "boolean" ||
                tree === "true" ||
                tree === "false"
            ) {
                return { type: "boolean" };
            }
            if (Array.isArray(tree)) {
                const [operator, ...operands] = tree;
                if (RELATIONS.has(operator) || LOGIC.has(operator)) {
                    return { type: "boolean" };
                }
                // Components written side by side (`$s $m`, a product of
                // codes alone) are not taken for arithmetic: an award's
                // `<when>` may hold its responses that way.
                const sideBySide =
                    operator === "*" &&
                    operands.every((x) => childOfCode(x) !== undefined);
                if (
                    ARITHMETIC.has(operator) &&
                    !sideBySide &&
                    operands.some((x) => typeOfTree(x).type === "math")
                ) {
                    return { type: "math" };
                }
            }
            return {};
        }

        const found: {
            reason: MixReason;
            source: string;
            form:
                | "reference"
                | "tag"
                | "list"
                | "literal"
                | "expression"
                | "shown";
            /** the word `true` or `false` a number is compared with */
            literal?: string;
            /** in full, for a random choice's error */
            written: string;
            /**
             * the children it is made of, which are made blanks, or none,
             * for a literal, when the whole content is
             */
            children: SerializedComponent[];
            standsIn?: StandsIn & { componentType: string };
            valueKind?: "number" | "math";
            /** for `pointAsBoolean`, `point` or `vector` */
            objectType?: string;
        }[] = [];
        const orderings: {
            source: string;
            operator: string;
            sectionOf?: string;
        }[] = [];
        /** comparisons in counted content (`doenet-w0208`) */
        const countedComparisons: {
            reason: "boolean" | "negated" | "other" | "literal";
            source: string;
            literal?: string;
            rewritten?: string;
        }[] = [];

        /**
         * What a number or a math in `tree` is called: `"math"` when it is
         * a `<math>` (or a math input), or holds one or a variable (`x`,
         * `$m + 1`), else `"number"` (`$n`, `2`, `$n + 1`).
         */
        function kindOfTree(tree: any): "number" | "math" {
            const child = childOfCode(tree);
            if (child) {
                const tag = valueOf(child)?.tag;
                return tag === undefined ? "number" : kindOfTag(tag);
            }
            if (typeof tree === "string") {
                return "math";
            }
            if (!Array.isArray(tree)) {
                return "number";
            }
            // the operands, not the operator (`["apply", "f", x]` names a
            // function)
            const operands =
                tree[0] === "apply" ? tree.slice(2) : tree.slice(1);
            return operands.some((x: any) => kindOfTree(x) === "math")
                ? "math"
                : "number";
        }

        /**
         * `text`, an expression as math-expressions writes it, with each
         * operator it writes as a symbol (`¬`, `≠`, `≤`, `≥`, `∈`, `∉`)
         * spelled as DoenetML spells it (`not `, `!=`, `<=`, `>=`,
         * `elementof`, `notelementof`), unless the author wrote the symbol
         * (DIAGNOSTICS-2.3).
         */
        function asSpelled(text: string) {
            const written = strings.join(" ");
            let spelled = text;
            for (const [symbol, spelling] of SPELLINGS) {
                if (!written.includes(symbol)) {
                    spelled = spelled.split(symbol).join(spelling);
                }
            }
            return spelled;
        }

        function describe(
            tree: any,
            child?: SerializedComponent,
        ): {
            source: string;
            form:
                | "reference"
                | "tag"
                | "list"
                | "literal"
                | "expression"
                | "shown";
        } {
            if (child) {
                return asWrittenOrList(child);
            }
            if (typeof tree === "number") {
                return { source: String(tree), form: "literal" };
            }
            // an expression, with each child it holds as written (`$n + 1`)
            let source: string;
            try {
                source = asSpelled(me.fromAst(tree).toString());
            } catch (e) {
                source = String(tree);
            }
            const codes = objects
                .map((child, ind) => ({ code: codePre + ind, child }))
                .reverse(); // `comp10` before `comp1`
            for (const { code, child } of codes) {
                source = source.split(code).join(asWritten(child).source);
            }
            return { source, form: "expression" };
        }

        /**
         * The boolean children that are operands of arithmetic in `tree`, a
         * value compared (`$b` of `$b + 1`), but not of a function applied
         * (`isnumber($x)`) or of components written side by side, which
         * `typeOfTree` doesn't take for arithmetic either.
         */
        function booleansInArithmetic(tree: any): SerializedComponent[] {
            if (!Array.isArray(tree)) {
                return [];
            }
            const [operator, ...operands] = tree;
            const sideBySide =
                operator === "*" &&
                operands.every((x) => childOfCode(x) !== undefined);
            if (!ARITHMETIC.has(operator) || sideBySide) {
                return [];
            }
            return operands.flatMap((operand) => {
                const child = childOfCode(operand);
                if (child) {
                    return valueOf(child)?.type === "boolean" ? [child] : [];
                }
                return booleansInArithmetic(operand);
            });
        }

        /** The children of a number or a math in `tree`. */
        function mathChildrenIn(tree: any): SerializedComponent[] {
            const child = childOfCode(tree);
            if (child) {
                return valueOf(child)?.type === "math" ? [child] : [];
            }
            return Array.isArray(tree)
                ? tree.slice(1).flatMap(mathChildrenIn)
                : [];
        }

        function atPlaceOfLogic(tree: any) {
            if (Array.isArray(tree) && LOGIC.has(tree[0])) {
                tree.slice(1).forEach(atPlaceOfLogic);
                return;
            }
            if (Array.isArray(tree) && RELATIONS.has(tree[0])) {
                relation(tree);
                return;
            }
            const { type, child } = typeOfTree(tree);
            // What stands in as a value only through its adapters, even
            // when one of them is a text (an `<ion>`, an `<m>`): it is a
            // text only if it stands in only as one (a `<label>`, VALUES-1.4)
            const standsIn = child ? standsInOf(child) : undefined;
            const onlyText =
                standsIn !== undefined &&
                standsIn.standsInAs.every((adapterType) =>
                    inherits(adapterType, "text"),
                );
            if (standsIn && !onlyText) {
                // what stands in as a math, or as several types, none true
                // or false (REFERENCES-2.2), suggesting nothing, as
                // `<boolean extend="$ion"/>` does (#2677 item 4)
                found.push({
                    reason: "standsInAs",
                    ...asWrittenStandIn(child!),
                    written: fullyAsWritten(child!),
                    children: [child!],
                    standsIn: { ...standsIn, componentType: "boolean" },
                });
            } else if ((type === "text" && child) || onlyText) {
                // A text is not true or false, nor is what stands in as
                // one (a `<label>`); a comparison decides a boolean from it
                // (VALUES-1.4)
                found.push({
                    reason: bound ? "booleanInputBoundToText" : "textAsBoolean",
                    ...asWrittenOrList(child!),
                    written: fullyAsWritten(child!),
                    children: [child!],
                });
            } else if (child && pointOrVectorOf(child) !== undefined) {
                // A point or a vector is not true or false (VALUES-1.4): a
                // blank, as a number is
                found.push({
                    reason: "pointAsBoolean",
                    ...asWrittenOrList(child),
                    written: fullyAsWritten(child),
                    children: [child],
                    objectType: pointOrVectorOf(child),
                });
            } else if (type === "math") {
                const { source, form } = describe(tree, child);
                found.push({
                    reason: bound
                        ? "booleanInputBoundToNumber"
                        : form === "literal"
                          ? "literalAsBoolean"
                          : "numberAsBoolean",
                    source,
                    form,
                    written: child ? fullyAsWritten(child) : source,
                    children: child ? [child] : mathChildrenIn(tree),
                    valueKind: kindOfTree(tree),
                });
            }
        }

        function relation(tree: any[]) {
            const operator = tree[0];
            // A chain (`1 < $t <= 3`) is `lts` or `gts` of the tuple of its
            // operands, each pair ordered, and the tuple of whether each
            // ordering is strict.
            const chained = operator === "lts" || operator === "gts";
            const operands = chained
                ? Array.isArray(tree[1]) && tree[1][0] === "tuple"
                    ? tree[1].slice(1)
                    : []
                : tree.slice(1);
            const orders = chained || ORDERINGS.has(operator);
            const typed = operands.map((x: any) => ({
                tree: x,
                ...typeOfTree(x),
            }));
            if (counted) {
                for (let i = 0; i + 1 < typed.length; i++) {
                    const pair = [typed[i], typed[i + 1]];
                    const boolean = pair.find((x) => x.type === "boolean");
                    const number = pair.find((x) => x.type === "math");
                    // the comparison as written (`!=` of `$b != 1`), so
                    // that the form suggested means the same
                    const written = chained
                        ? chainedOrdering(operator, tree[2], i)
                        : RELATION_AS_WRITTEN[operator];
                    if (
                        boolean &&
                        number &&
                        (boolean.child || Array.isArray(boolean.tree))
                    ) {
                        // A boolean child (`$b`) or logic (`($n > 1) = 1`,
                        // written in parentheses in the message).
                        // `$b = 1` and `$b != 0` test that `b` is true,
                        // `$b = 0` and `$b != 1` that it is false; anything
                        // else (`$b > 0`, `$b = $n`) only a comparison with
                        // `true` or `false` says plainly
                        const tested =
                            (written === "=" || written === "!=") &&
                            (number.tree === 1 || number.tree === 0)
                                ? (number.tree === 1) === (written === "=")
                                : undefined;
                        countedComparisons.push({
                            reason:
                                tested === undefined
                                    ? "other"
                                    : tested
                                      ? "boolean"
                                      : "negated",
                            source: boolean.child
                                ? asWritten(boolean.child).source
                                : `(${describe(boolean.tree).source})`,
                        });
                    } else if (
                        boolean &&
                        number &&
                        booleanLiteral(boolean.tree) !== undefined
                    ) {
                        const literal = booleanLiteral(boolean.tree)!;
                        const source = describe(
                            number.tree,
                            number.child,
                        ).source;
                        const count = literal === "true" ? "1" : "0";
                        countedComparisons.push({
                            reason: "literal",
                            source,
                            literal,
                            // with the count in place of the word, in the
                            // order written (`$n != 1` of `$n != true`)
                            rewritten:
                                pair[0] === boolean
                                    ? `${count} ${written} ${source}`
                                    : `${source} ${written} ${count}`,
                        });
                    }
                }
                return;
            }
            // Logic compared (`$bi = not ($b = 1)`) is read as logic too.
            for (const operand of operands) {
                if (
                    Array.isArray(operand) &&
                    (LOGIC.has(operand[0]) || RELATIONS.has(operand[0]))
                ) {
                    atPlaceOfLogic(operand);
                }
            }
            // A boolean in arithmetic (`$b + 1 = 2`) is one where a number
            // is wanted, as in a `<math>`.
            for (const { tree: operand } of typed) {
                for (const child of booleansInArithmetic(operand)) {
                    found.push({
                        reason: "booleanAsNumber",
                        ...asWrittenOrList(child),
                        written: fullyAsWritten(child),
                        children: [child],
                    });
                }
            }
            for (let i = 0; i + 1 < typed.length; i++) {
                const pair = [typed[i], typed[i + 1]];
                const boolean = pair.find((x) => x.type === "boolean");
                const number = pair.find((x) => x.type === "math");
                const text = pair.find((x) => x.type === "text");
                if (boolean && number && boolean.child) {
                    found.push({
                        reason: "comparedWithNumber",
                        ...asWritten(boolean.child),
                        written: fullyAsWritten(boolean.child),
                        children: [boolean.child],
                    });
                } else if (
                    boolean &&
                    number &&
                    booleanLiteral(boolean.tree) !== undefined
                ) {
                    // a number compared with the word `true` or `false`
                    // (`$n = true`)
                    const { source, form } = describe(
                        number.tree,
                        number.child,
                    );
                    found.push({
                        reason: "numberComparedWithBoolean",
                        source,
                        form,
                        literal: booleanLiteral(boolean.tree),
                        written: number.child
                            ? fullyAsWritten(number.child)
                            : source,
                        children: number.child
                            ? [number.child]
                            : mathChildrenIn(number.tree),
                        valueKind: kindOfTree(number.tree),
                    });
                }
                if (orders && text && number && text.child) {
                    const { source } = asWritten(text.child);
                    orderings.push({
                        source,
                        operator: chained
                            ? chainedOrdering(operator, tree[2], i)
                            : ORDERING_AS_WRITTEN[operator],
                        ...(sectionNumberOf(text.child, source) !== undefined
                            ? {
                                  sectionOf: sectionNumberOf(
                                      text.child,
                                      source,
                                  ),
                              }
                            : {}),
                    });
                }
            }
        }

        /** Every comparison in `tree`, in counted content. */
        function everyRelation(tree: any) {
            if (!Array.isArray(tree)) {
                return;
            }
            if (RELATIONS.has(tree[0])) {
                relation(tree);
            }
            tree.slice(1).forEach(everyRelation);
        }

        if (counted) {
            everyRelation(parsed.tree);
            for (const {
                reason,
                source,
                literal,
                rewritten,
            } of countedComparisons) {
                diagnostics.push(
                    codedDiagnostic({
                        type: "warning",
                        code: "doenet-w0208",
                        args: {
                            reason,
                            source,
                            literal: literal ?? "",
                            count: literal === "true" ? "1" : "0",
                            rewritten: rewritten ?? "",
                        },
                        position,
                        sourceDoc,
                    }),
                );
            }
            return;
        }

        atPlaceOfLogic(parsed.tree);

        for (const {
            reason,
            source,
            form,
            literal,
            standsIn,
            valueKind,
            objectType,
            children,
        } of found) {
            warn({
                reason,
                source,
                form,
                literal,
                // a point or a vector is marked where it is written
                position:
                    reason === "pointAsBoolean"
                        ? (children[0]?.position ?? position)
                        : position,
                sourceDoc,
                inAttribute,
                standsIn,
                valueKind,
                objectType,
            });
        }
        for (const { source, operator, sectionOf } of orderings) {
            diagnostics.push(
                codedDiagnostic({
                    type: "warning",
                    code: "doenet-w0204",
                    args: {
                        source,
                        operator,
                        sectionOf: sectionOf ?? "",
                        isSectionNumber:
                            sectionOf === undefined ? "false" : "true",
                    },
                    position,
                    sourceDoc,
                }),
            );
        }
        if (found.length > 0) {
            // A type mix is a blank in its place (VALUES-1.2), and logic over a
            // blank is two-valued (VALUES-1.3): `<boolean>$b = 1</boolean>` is
            // `false`. In a component written as a tag or in an attribute,
            // each child the mix is made of is made a blank, so that what else
            // is written stays (an award's responses) and the logic around it
            // is the same in either (`hide="not ($b = 1)"` hides, as
            // `<boolean>not ($b = 1)</boolean>` is `true`). A literal (`1`)
            // is left as written: logic reads a number in its place as a
            // blank (`evaluateLogic`), so `not 1` is `true`, as `not ($b =
            // 1)` is. In an `extend` or a `copy`, and for an expression of
            // literals alone (`-1`), the whole content is made one blank; a
            // tag written in it is kept in a `<setup>`, for a reference
            // elsewhere to read.
            if (
                component.componentType !== "_copy" &&
                found.every(
                    (item) =>
                        item.children.length > 0 ||
                        item.reason === "literalAsBoolean",
                )
            ) {
                for (const item of found) {
                    for (const child of item.children) {
                        blankPlace(component, child);
                    }
                }
            } else {
                const tags = objects.filter((c) => !isBareReference(c));
                component.children = [
                    newBlank(position, sourceDoc, found[0].written),
                    ...(tags.length > 0
                        ? [setupHolding(tags, position, sourceDoc)]
                        : []),
                ];
            }
        }
    }

    /**
     * Inside content of an `<answer>` reported as of another type than its
     * input (`doenet-w0205`, `answerTypesAtLoad.ts`), whose advice ("write it
     * as a boolean") resolves a mix too: a mix there is blanked, but not
     * reported again (ANSWERS-1.3, DIAGNOSTICS-2.3).
     */
    let quiet = 0;

    /**
     * Check the children of `component`, and then everything in it. `owner`
     * and `attributeName` are the component and attribute it is the
     * attribute component of, if it is one, `parentPosition` where its
     * parent is reported, and `inAttribute` whether it is written in an
     * attribute (an attribute component, or what it holds).
     */
    function visit(
        component: SerializedComponent,
        owner?: SerializedComponent,
        attributeName?: string,
        parentPosition?: SerializedComponent["position"],
        inAttribute = false,
    ) {
        const quieted = Boolean(
            component.doenetAttributes?.typeMixReportedAtLoad,
        );
        if (quieted) {
            quiet++;
        }
        try {
            visitWithin(
                component,
                owner,
                attributeName,
                parentPosition,
                inAttribute,
            );
        } finally {
            if (quieted) {
                quiet--;
            }
        }
    }

    function visitWithin(
        component: SerializedComponent,
        owner?: SerializedComponent,
        attributeName?: string,
        parentPosition?: SerializedComponent["position"],
        inAttribute = false,
    ) {
        // A reference that makes a component (`<boolean extend="$c">$n</boolean>`)
        // takes what is written in it as that component would.
        const checkedType =
            component.componentType === "_copy"
                ? createdTypeOf(component)
                : component.componentType;
        // Children written inside an `extend` are not what it holds: an
        // extend of a value or an object is the same component again, so
        // they are an error at load (`doenet-e0057`, REFERENCES-1.9,
        // `extendErrorsAtLoad.ts`), not also judged here as a type mix
        // (`<boolean extend="$b"><label>L</label></boolean>`).
        const componentClass =
            checkedType === undefined || isExtendGivenChildren(component)
                ? undefined
                : allClasses[checkedType];
        // Where to report what has no position of its own: a component the
        // sugar made (a `<boolean>` from a `<booleanList>`'s text) is
        // reported at its parent, and an attribute component at its
        // attribute.
        const fallback =
            component.position ??
            (owner && attributeName
                ? ((owner.attributes[attributeName] as any)?.position ??
                  owner.position)
                : parentPosition);
        const bound =
            attributeName === "bindValueTo" && owner !== undefined
                ? owner.componentType
                : undefined;

        if (componentClass) {
            if (
                componentClass.returnChildGroups ===
                booleanClass?.returnChildGroups
            ) {
                if (isWordOfAttribute(component, owner, attributeName)) {
                    component.doenetAttributes.givenText = true;
                } else {
                    checkLogic(
                        component,
                        fallback,
                        bound !== undefined && inherits(bound, "booleanInput"),
                        inAttribute,
                    );
                }
            } else {
                const isNumber = inherits(checkedType!, "number");
                if (isNumber && mayConvertBoolean(component)) {
                    // every boolean in it counts as 1 or 0 (VALUES-1.4)
                    checkLogic(component, fallback, false, inAttribute, true);
                }
                // Only a component that takes one of the two types, and not
                // the other, can find a mix among its children: read what
                // they are only then, as reading a reference can follow
                // every branch of the composites it names.
                const takesMath =
                    takes(componentClass, "math") ||
                    takes(componentClass, "number");
                const takesBoolean = takes(componentClass, "boolean");
                /**
                 * Judge `child`, one of the children of `holder`: the
                 * component itself, or a `<group>` among them, written in
                 * place, which holds values of several types (a boolean
                 * beside a math), each judged in its place.
                 */
                function judge(
                    holder: SerializedComponent,
                    child: SerializedComponent,
                ) {
                    // A reference to what it is written in
                    // (`<list type="boolean" name="x">$x.numItems</list>`)
                    // is circular, the error the document reports when it
                    // runs (DIAGNOSTICS-2.5): left as written, not made a
                    // blank, which would hide it.
                    if (refersTo(child, component)) {
                        return;
                    }
                    const value = valueOf(child);
                    if (value === undefined) {
                        if (
                            child.componentType === "group" &&
                            child.extending === undefined
                        ) {
                            for (const held of [...(child.children ?? [])]) {
                                if (typeof held === "object") {
                                    judge(child, held);
                                }
                            }
                        }
                        return;
                    }
                    let reason: MixReason | undefined;
                    // Taken neither as its tag (an input, a `<sum>`)
                    // nor as its value's type, but the other type is
                    // wanted (`ChildMatcher` would drop it, `w0107`).
                    const takesIt =
                        takes(componentClass, value.tag) ||
                        (value.type === "boolean"
                            ? takes(componentClass, "boolean")
                            : takes(componentClass, "math") ||
                              takes(componentClass, "number"));
                    if (value.type === "boolean") {
                        const wantsNumber = isNumber
                            ? true
                            : !takesIt &&
                              (takes(componentClass, "math") ||
                                  takes(componentClass, "number"));
                        if (wantsNumber) {
                            reason =
                                bound !== undefined &&
                                inherits(bound, "mathInput")
                                    ? "mathInputBoundToBoolean"
                                    : "booleanAsNumber";
                        }
                    } else if (value.type === "math" && !isNumber) {
                        if (!takesIt && takes(componentClass, "boolean")) {
                            reason = "numberAsBoolean";
                        }
                    } else if (
                        value.type === "text" &&
                        !isNumber &&
                        // text written in a `<group>` is read by what holds
                        // it, as a `<booleanList>` reads `true false`
                        child.componentType !== "group"
                    ) {
                        // a text where only true or false is taken (VALUES-1.4): `<booleanInput>$t</booleanInput>`,
                        // a `<booleanList>`
                        if (
                            !takesIt &&
                            takes(componentClass, "boolean") &&
                            !takes(componentClass, "math") &&
                            !takes(componentClass, "number")
                        ) {
                            reason = inherits(checkedType!, "booleanInput")
                                ? "booleanInputBoundToText"
                                : "textAsBoolean";
                        }
                    }
                    if (reason !== undefined) {
                        const { source, form } = asWrittenOrList(child);
                        warn({
                            reason,
                            source,
                            form,
                            position: child.position ?? fallback,
                            sourceDoc: child.sourceDoc ?? component.sourceDoc,
                            inAttribute,
                            valueKind: kindOfTag(value.tag),
                        });
                        blankPlace(holder, child);
                    }
                }
                // A component that stands in as a value only through its
                // adapters is read in a value tag only as what it stands in
                // as, never as what that could be made into (REFERENCES-2.2): `<number>$line</number>` is a blank, as
                // `<number extend="$line"/>` is an error.
                const baseType = valueTagBase(checkedType!);
                if (baseType !== undefined) {
                    for (const child of [...(component.children ?? [])]) {
                        if (
                            typeof child !== "object" ||
                            // a `<label>` written as a tag, which is not
                            // read here as a reference to a stand-in
                            inherits(child.componentType, "label")
                        ) {
                            continue;
                        }
                        const standsIn = standsInOf(child);
                        if (
                            !standsIn ||
                            readAs(standsIn.standsInAs, baseType)
                        ) {
                            continue;
                        }
                        warn({
                            reason: "standsInAs",
                            ...asWrittenStandIn(child),
                            position: child.position ?? fallback,
                            sourceDoc: child.sourceDoc ?? component.sourceDoc,
                            inAttribute,
                            standsIn: {
                                ...standsIn,
                                componentType: checkedType!,
                            },
                        });
                        blankPlace(component, child);
                    }
                }
                if (
                    isNumber
                        ? !mayConvertBoolean(component)
                        : takesMath !== takesBoolean
                ) {
                    // a copy: a child judged may be moved into a `<setup>`
                    for (const child of [...(component.children ?? [])]) {
                        if (typeof child === "object") {
                            judge(component, child);
                        }
                    }
                }
            }
        }

        for (const child of component.children ?? []) {
            if (typeof child === "object") {
                visit(child, undefined, undefined, fallback, inAttribute);
            }
        }
        for (const [name, attribute] of Object.entries(
            component.attributes ?? {},
        )) {
            if (attribute.type === "component") {
                visit(
                    attribute.component,
                    component,
                    name,
                    undefined,
                    inAttribute || writtenInTag(attribute.component, component),
                );
            }
        }
        if (component.componentType === "_copy") {
            visitAttributesAsWritten(component);
        }
    }

    /**
     * Check the attributes written on a reference that makes a component
     * (`<p extend="$pp" hide="$n"/>`, `<point copy="$P" x="$b"/>`). They
     * are kept as written until the reference is expanded, so each is read
     * here as the attribute component it will become, and what in it is
     * blanked stays blanked in what is written.
     */
    function visitAttributesAsWritten(copy: SerializedComponent) {
        const createdType = createdTypeOf(copy);
        if (createdType === undefined) {
            return;
        }
        const attributeDefinitions = attributesObjectOf(createdType);
        const owner = { ...copy, componentType: createdType };
        for (const [name, attribute] of Object.entries(copy.attributes ?? {})) {
            const written: any = attribute;
            const type = attributeDefinitions[name]?.createComponentOfType;
            if (
                written.type !== "unresolved" ||
                typeof type !== "string" ||
                allClasses[type] === undefined
            ) {
                continue;
            }
            const stand: SerializedComponent = {
                type: "serialized",
                componentType: type,
                componentIdx: -1,
                attributes: {},
                children: written.children ?? [],
                state: {},
                doenetAttributes: {},
                sourceDoc: written.sourceDoc ?? copy.sourceDoc,
            };
            visit(stand, owner, name, undefined, true);
            // content all literal is made one new blank
            written.children = stand.children;
            if (stand.doenetAttributes?.givenText) {
                written.givenText = true;
            }
        }
    }

    /**
     * The value type a value tag of `componentType` reads its content as
     * (`number`, `math` or `text`), or `undefined` for any other tag: an
     * input, an object or content, or a `<boolean>`, whose content is logic
     * (`checkLogic`).
     */
    function valueTagBase(componentType: string) {
        if (
            inherits(componentType, "_input") ||
            kindOfComponentType(componentType, componentInfoObjects)?.kind !==
                "value"
        ) {
            return undefined;
        }
        return ["number", "math", "text"].find((base) =>
            inherits(componentType, base),
        );
    }

    /**
     * Whether `component` is an `extend` (a linked `_copy`, not a `copy` or
     * a `copyWithState`) of a value or an object, not a container, with
     * children written inside it (`doenet-e0057`). Not a list tag written
     * with `extend` (`<mathList extend="$ml">$b</mathList>`), which holds
     * the extend beside the children written in it (`convertToCopy.ts`):
     * they are its own entries after the source's (REFERENCES-1.9), judged as
     * in `<mathList>$ml $b</mathList>`.
     */
    function isExtendGivenChildren(component: SerializedComponent) {
        if (
            component.componentType !== "_copy" ||
            !component.attributes?._copyInChildren ||
            component.attributes?._copyWithState
        ) {
            return false;
        }
        const linkAttr: any = component.attributes?._link;
        if (
            linkAttr &&
            (linkAttr.primitive?.value === false ||
                linkAttr.children?.join?.("").trim() === "false")
        ) {
            return false;
        }
        // A container's extend may be given children, which are added to
        // what it holds, so they are judged as its own are
        // (`<chart extend="$c">$b</chart>`, as `<chart>$b</chart>`).
        const type = createdTypeOf(component);
        const typeClass = type === undefined ? undefined : allClasses[type];
        return !(
            typeClass &&
            ((typeClass.isContent && !typeClass.extendTakesNoContent) ||
                componentInfoObjects.isCompositeComponent({
                    componentType: type!,
                    includeNonStandard: true,
                }))
        );
    }

    /** The type of component the reference `copy` makes, if written. */
    function createdTypeOf(copy: SerializedComponent) {
        const created = copy.attributes?._createComponentOfType;
        return created === undefined
            ? undefined
            : componentInfoObjects.componentTypeAsWritten(
                  String(literalText(created) ?? ""),
              );
    }

    /**
     * Whether `component`, the attribute component of `owner`'s
     * `attributeName`, is one text (`displayXAxis="$t"`) in a boolean
     * attribute that also takes words (it has `validValues`): it may be one of
     * them, so it isn't a type mix. The attribute is marked `givenText`, and
     * its component says when the text is none of them (`axisDisplay.js`).
     */
    function isWordOfAttribute(
        component: SerializedComponent,
        owner: SerializedComponent | undefined,
        attributeName: string | undefined,
    ) {
        if (
            owner === undefined ||
            attributeName === undefined ||
            allClasses[owner.componentType] === undefined ||
            attributesObjectOf(owner.componentType)[attributeName]
                ?.validValues === undefined
        ) {
            return false;
        }
        const content = component.children.filter(
            (child) => typeof child !== "string" || child.trim() !== "",
        );
        return (
            content.length === 1 &&
            typeof content[0] !== "string" &&
            valueOf(content[0])?.type === "text"
        );
    }

    const attributesObjects = new Map<string, Record<string, any>>();
    /** The attributes a component of `componentType` takes, by name. */
    function attributesObjectOf(componentType: string): Record<string, any> {
        let attributes = attributesObjects.get(componentType);
        if (attributes === undefined) {
            attributes = allClasses[componentType].createAttributesObject();
            attributesObjects.set(componentType, attributes!);
        }
        return attributes!;
    }

    /**
     * Whether `attributeComponent`, an attribute component of `owner`, was
     * written in `owner`'s tag (`<point x="$b">`) rather than made by a
     * sugar from its children (`<point>($b, 2)</point>`, whose `xs` hold
     * what was written as content): what it holds lies outside `owner`'s
     * children.
     */
    function writtenInTag(
        attributeComponent: SerializedComponent,
        owner: SerializedComponent,
    ): boolean {
        const offset = firstOffsetIn(attributeComponent);
        if (offset === undefined) {
            return false;
        }
        // A component made from what is written, with no tag of its own,
        // holds what is written as content, not in an attribute of a tag:
        // one sugar made (the `<point>` a `<list type="point">` makes of
        // its entry `($b, 1)`), or one wrapped around an entry, which
        // starts where what it holds starts (the `<point>` made of `$b`).
        if (
            owner.childrenPosition === undefined &&
            (owner.doenetAttributes?.createdFromSugar ||
                owner.position?.start?.offset === offset)
        ) {
            return false;
        }
        const start = owner.childrenPosition?.start?.offset;
        const end = owner.childrenPosition?.end?.offset;
        return !(
            typeof start === "number" &&
            typeof end === "number" &&
            offset >= start &&
            offset <= end
        );
    }

    /** Whether `child` is a reference that names `component`. */
    function refersTo(
        child: SerializedComponent,
        component: SerializedComponent,
    ): boolean {
        if (child.componentType !== "_copy" || !child.extending) {
            return false;
        }
        const ref: any = unwrapSource(child.extending as any);
        return ref?.nodeIdx === component.componentIdx;
    }

    /** The offset in the source of the first thing in `component` written. */
    function firstOffsetIn(component: SerializedComponent): number | undefined {
        const offset = component.position?.start?.offset;
        if (typeof offset === "number") {
            return offset;
        }
        for (const child of component.children ?? []) {
            if (typeof child === "object") {
                const found = firstOffsetIn(child);
                if (found !== undefined) {
                    return found;
                }
            }
        }
        return undefined;
    }

    for (const component of serializedComponents) {
        if (typeof component === "object") {
            visit(component);
        }
    }

    return { diagnostics, nComponents };
}

/**
 * How the `index`th ordering of a chain (`lts` or `gts`, with `strict` the
 * tuple of whether each is strict) is written: `1 <= $t < 3` is `<=` then
 * `<`.
 */
function chainedOrdering(operator: string, strict: any, index: number) {
    const isStrict = Array.isArray(strict) ? strict[index + 1] : true;
    return operator === "lts"
        ? isStrict === false
            ? "<="
            : "<"
        : isStrict === false
          ? ">="
          : ">";
}

/**
 * The composites `summaryOf` reads itself, as `itemReader` reads them, when
 * written plainly.
 */
const READ_HERE = new Set([
    "select",
    "conditionalContent",
    "group",
    "repeat",
    "repeatForSequence",
    "sort",
    "shuffle",
    "list",
]);

/** What stands in as a value only through its adapters (REFERENCES-2.2). */
type StandsIn = { type: string; standsInAs: string[] };

/**
 * What the items read are: of one value type (`math`, `boolean`, `text`,
 * with the first one's tag), or of one other tag (`type` its kind's type,
 * `kindOfComponentType`), `"none"` for no items, or `undefined`.
 */
type ValueSummary = { type: string; tag: string } | "none" | undefined;

/** The types of a value, which `valueOf` reads. */
const VALUE_SUMMARY_TYPES = new Set(["math", "boolean", "text"]);

/**
 * What the items of two parts are together: of one value type if both are
 * (the first one's tag), of one tag if both are another kind, `"none"` if
 * neither has any.
 */
function union(a: ValueSummary, b: ValueSummary): ValueSummary {
    if (a === undefined || b === undefined) {
        return undefined;
    }
    if (a === "none") {
        return b;
    }
    if (b === "none") {
        return a;
    }
    if (a.type !== b.type) {
        return undefined;
    }
    return VALUE_SUMMARY_TYPES.has(a.type) || a.tag === b.tag ? a : undefined;
}

/**
 * The children of a case or an option, through the `<group>` with no
 * attributes that its sugar wraps them in (as `itemReader` reads them).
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

/** Whether `component` is a reference written alone (`$b`), not as a tag. */
function isBareReference(component: SerializedComponent) {
    return (
        component.componentType === "_copy" &&
        component.attributes?._createComponentOfType === undefined
    );
}

/**
 * The word `true` or `false`, if `tree` is that literal in an expression, as
 * `typeOfTree` reads it.
 */
function booleanLiteral(tree: any): string | undefined {
    if (tree === true || tree === "true") {
        return "true";
    }
    if (tree === false || tree === "false") {
        return "false";
    }
    return undefined;
}

/** How an ordering is written, for the message. */
const ORDERING_AS_WRITTEN: Record<string, string> = {
    "<": "<",
    ">": ">",
    le: "<=",
    ge: ">=",
};

/** How a comparison is written, for the message. */
const RELATION_AS_WRITTEN: Record<string, string> = {
    ...ORDERING_AS_WRITTEN,
    "=": "=",
    ne: "!=",
};

/**
 * The section whose `sectionNumber` the reference `child`, written as
 * `source`, reads (`$s` of `$s.sectionNumber`), if it reads one.
 */
function sectionNumberOf(
    child: SerializedComponent,
    source: string,
): string | undefined {
    const ref: any =
        child.componentType === "_copy" && child.extending
            ? unwrapSource(child.extending as any)
            : undefined;
    const path = ref?.unresolvedPath ?? [];
    const last = path[path.length - 1];
    if (
        path.length === 0 ||
        last?.name !== "sectionNumber" ||
        (last.index ?? []).length > 0 ||
        !source.endsWith(".sectionNumber")
    ) {
        return undefined;
    }
    return source.slice(0, -".sectionNumber".length);
}
