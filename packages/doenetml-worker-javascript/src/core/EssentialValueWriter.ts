import type Core from "../Core";
import { literalWriteValue } from "../utils/literalAttribute";
import { reportInternalError } from "../utils/internalErrors";
import type { ComponentInstance } from "../types/componentInstance";
import type { ComponentIdx } from "@doenet/utils";
import me, { getComponent } from "math-expressions";
import { processNewDefiningChildren } from "./ComponentLifecycle";
import { expandAllComposites } from "./CompositeExpander";
import { ensureStateVariableMaterialized } from "./StateVariableInitializer";
import {
    preprocessMathInverseDefinition,
    removeFunctionsMathExpressionClass,
    isUnspecifiedComponentValue,
    coordinatesValueOf,
    numCoordinatesOf,
} from "../utils/math";
import { giveListEntriesToIndexParent } from "./listEntryResolverNodes";
import { isReferenceShadow } from "../utils/referenceShadow";
import { codedDiagnostic } from "../utils/diagnostics";
import { CircularDependencyError } from "./dependencies/CircularDependencyError";

/**
 * Passes of `replacementChangesFromCompositesToUpdate` after which composites
 * still being queued are taken to be looping. A composite may legitimately
 * need updating more than once, so this is far above what a document needs.
 */
const MAX_PASSES = 100;
/**
 * A composite queued in each of this many consecutive passes, at the end of
 * `MAX_PASSES` passes, may be one of those looping (see `loopingComposites`).
 */
const LOOP_WINDOW = 10;
/**
 * How many times composites are stopped for looping, in one call, before
 * giving up and stopping the document. Each time stops at least one
 * composite for good, so this only bounds a pathological case.
 */
const MAX_LOOP_REPORTS = 10;

/**
 * Loose-typed bag of `componentIdx → varName → newValue` entries that the
 * inverse-definition pipeline accumulates and the essential-write engine
 * applies. Keys are component-index strings (the form `for...in` yields);
 * indices are coerced to `Number` only at lookup time.
 */
type NewStateVariableValues = Record<string, Record<string, any>>;

/**
 * A written number, or a string that is one (a math's primitive child, as
 * `<math name="x">0.1</math>`'s inverse writes it); otherwise `null`.
 */
function writtenNumber(value: any): number | null {
    if (typeof value === "number") {
        return Number.isFinite(value) ? value : null;
    }
    if (typeof value === "string" && value.trim() !== "") {
        const number = Number(value);
        return Number.isFinite(number) ? number : null;
    }
    return null;
}

/**
 * Whether two numbers written to one place are one number up to rounding.
 * Two `NaN`s are one value: both write that the place isn't a number.
 */
function writtenNumbersAgree(a: number, b: number): boolean {
    if (Number.isNaN(a) && Number.isNaN(b)) {
        return true;
    }
    if (!Number.isFinite(a) || !Number.isFinite(b)) {
        // an infinity agrees only with itself
        return a === b;
    }
    return Math.abs(a - b) <= 1e-12 * Math.max(1, Math.abs(a), Math.abs(b));
}

/**
 * The numerals in a written string (not the digits of a name such as `x2`),
 * and the text around them. A numeral takes a sign written right before it
 * (`-0.01`, not the `- 1` of `x - 1`) and a power of ten written after it, as
 * a math writes a number close to zero: `7.2 * 10^(-16)`, or
 * `7.2 \cdot 10^{-16}` in LaTeX.
 */
const NUMERAL =
    /(?<![A-Za-z_\d.])-?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?(?:\s*(?:\*|\\cdot)\s*10\s*\^\s*(?:\(\s*-?\d+\s*\)|\{\s*-?\d+\s*\}|-?\d+))?/g;

/** The number a numeral (`NUMERAL`) is. */
function numeralValue(numeral: string): number {
    const [mantissa, power] = numeral.split(/\s*(?:\*|\\cdot)\s*10\s*\^\s*/);
    return power === undefined
        ? Number(mantissa)
        : Number(`${mantissa}e${power.replace(/[\s(){}]/g, "")}`);
}

/**
 * Whether two strings written to one place are one value up to rounding:
 * the same text around numerals that agree. A math's string child holding a
 * tuple, `<math name="P">(0.1, 1)</math>`, is written "(0.43, 1)" by one
 * vertex and "(0.43000000000000005, 1)" by another, and one close to zero
 * "7.2 * 10^(-16)" by one and "-6.9 * 10^(-16)" by another.
 */
function writtenStringsAgree(a: string, b: string): boolean {
    const numeralsA = a.match(NUMERAL) ?? [];
    const numeralsB = b.match(NUMERAL) ?? [];
    return (
        numeralsA.length > 0 &&
        numeralsA.length === numeralsB.length &&
        a.split(NUMERAL).join("#") === b.split(NUMERAL).join("#") &&
        numeralsA.every((numeral, i) =>
            writtenNumbersAgree(
                numeralValue(numeral),
                numeralValue(numeralsB[i]),
            ),
        )
    );
}

/**
 * Whether two math trees are one up to rounding of their numbers, a tuple
 * being a vector. (`equals` compares the entries of a vector exactly.)
 */
function mathTreesAgree(a: any, b: any): boolean {
    if (typeof a === "number" && typeof b === "number") {
        return writtenNumbersAgree(a, b);
    }
    if (Array.isArray(a) && Array.isArray(b)) {
        const vectorLike = (operator: any) =>
            operator === "tuple" || operator === "vector";
        return (
            a.length === b.length &&
            (a[0] === b[0] || (vectorLike(a[0]) && vectorLike(b[0]))) &&
            a.every((entry, i) => i === 0 || mathTreesAgree(entry, b[i]))
        );
    }
    return a === b;
}

/**
 * Whether two values written to one place in one update are the same value:
 * numbers (and strings that are numbers or hold numbers) up to rounding,
 * maths by their trees up to rounding (or, failing that, as equal
 * expressions), arrays and plain objects entry by entry, and anything else by
 * `===`.
 */
function writtenValuesAgree(a: any, b: any): boolean {
    if (a === b) {
        return true;
    }
    if (typeof a === "number" && typeof b === "number") {
        // `NaN` twice, or one number up to rounding
        return writtenNumbersAgree(a, b);
    }
    // Two routes to one number can differ in the last bits (`<math>0.1</math>`
    // is written "0.43" by one vertex and "0.43000000000000005" by
    // another). That is one value, not a disagreement.
    const numberA = writtenNumber(a);
    const numberB = writtenNumber(b);
    if (numberA !== null && numberB !== null) {
        return writtenNumbersAgree(numberA, numberB);
    }
    if (typeof a === "string" && typeof b === "string") {
        return writtenStringsAgree(a, b);
    }
    if (
        a == null ||
        b == null ||
        typeof a !== "object" ||
        typeof b !== "object"
    ) {
        return false;
    }
    if (a instanceof me.class && b instanceof me.class) {
        if (mathTreesAgree(a.tree, b.tree)) {
            return true;
        }
        try {
            return a.equals(b);
        } catch {
            return false;
        }
    }
    if (Array.isArray(a) || Array.isArray(b)) {
        return (
            Array.isArray(a) &&
            Array.isArray(b) &&
            a.length === b.length &&
            a.every((v, i) => writtenValuesAgree(v, b[i]))
        );
    }
    const keys = new Set([...Object.keys(a), ...Object.keys(b)]);
    return [...keys].every((k) => writtenValuesAgree(a[k], b[k]));
}

/** What a place held before tentative writes changed it. */
type KeptForUndo = {
    comp: any;
    childInd?: number;
    varName?: string;
    essentialVarName?: string;
    had?: boolean;
    value: any;
    usedDefault?: any;
    arrayKeys?: Set<string>;
};

/** Writes that can be undone (`EssentialValueWriter.beginTentativeWrites`). */
export type TentativeWrites = {
    /** By component and place, what it held before. */
    places: Map<string, KeptForUndo>;
    /** By `stateId`, what the saved state held before. */
    cumulative: Map<
        string,
        { had: boolean; entry: any; componentType: string | undefined }
    >;
    readerTouchedStateIds: Set<string>;
};

/** A copy of nested arrays, their entries shared. */
function copyNestedArrays(value: any): any {
    return Array.isArray(value) ? value.map(copyNestedArrays) : value;
}

/**
 * A copy of a component's entry in the saved state, deep enough that
 * `mergeIntoCumulative` changes only the copied objects: it sets the
 * entry's variables, and merges into a variable's object (`mergeObject`).
 */
function copyOfCumulativeEntry(entry: any): any {
    if (entry === undefined || entry === null || typeof entry !== "object") {
        return entry;
    }
    const copy: Record<string, any> = {};
    for (const varName in entry) {
        const value = entry[varName];
        copy[varName] =
            typeof value === "object" && value !== null && value.mergeObject
                ? { ...value }
                : value;
    }
    return copy;
}

/**
 * An inverse definition whose writes carry some entries of a vector from the
 * value before the update (`EssentialValueWriter._carrying`).
 */
type CarryingInverse = {
    /** The component whose inverse definition it is. */
    componentIdx: ComponentIdx;
    /** Its place in `_writePath`. */
    depth: number;
    /** The entries carried (1 for the first). */
    entries: number[];
    /** How many entries the vector has. */
    numEntries: number;
    /**
     * The component's own state variables written with its whole value,
     * where the carried entries are found.
     */
    ownVariables: string[];
    /** Whether its children are written only with entries it sets. */
    childrenWrittenOnlyWithEntriesSet: boolean;
};

/** The last value one path wrote to one place, and how it was written. */
type WriteNote = {
    value: any;
    path: ComponentIdx[];
    carrying: CarryingInverse[];
    /**
     * For each of `carrying`, the entries of its vector the write is, when
     * the vector is split into its entries further down the path
     * (`entriesOfSplitWrite`), else `null`.
     */
    entriesSplit: (Set<number> | null)[];
};

/**
 * The entries of `value`, when it is a whole vector of `numEntries`
 * entries: a vector or tuple, an array, or an object keyed by the entries'
 * indices from 0 (as a point's `xs` is written); else `null`.
 */
function entriesOfVector(value: any, numEntries: number): any[] | null {
    if (value instanceof me.class) {
        const tree = value.tree;
        return Array.isArray(tree) &&
            (tree[0] === "tuple" || tree[0] === "vector") &&
            tree.length === numEntries + 1
            ? tree.slice(1)
            : null;
    }
    if (Array.isArray(value)) {
        return value.length === numEntries ? value : null;
    }
    if (value !== null && typeof value === "object") {
        const keys = Object.keys(value).filter((key) => key !== "mergeObject");
        if (
            keys.length === numEntries &&
            keys.every((key) => /^\d+$/.test(key) && Number(key) < numEntries)
        ) {
            return keys
                .sort((k1, k2) => Number(k1) - Number(k2))
                .map((key) => value[key]);
        }
    }
    return null;
}

/** A single number written (a number, a numeral, a math of one), else `null`. */
function singleNumberWritten(value: any): number | null {
    if (typeof value === "number") {
        return value;
    }
    if (typeof value === "string") {
        return writtenNumber(value);
    }
    if (value instanceof me.class) {
        return numberOfTree(value.tree);
    }
    return null;
}

/**
 * The number a math tree is, when it is one: a number, or a constant such
 * as `-3` (`["-", 3]`) or `3/2` (`["/", 3, 2]`), as a math writes them;
 * else `null`.
 */
function numberOfTree(tree: any): number | null {
    if (typeof tree === "number") {
        return tree;
    }
    if (!Array.isArray(tree)) {
        return null;
    }
    try {
        const number = me.fromAst(tree).evaluate_to_constant();
        return typeof number === "number" && !Number.isNaN(number)
            ? number
            : null;
    } catch {
        return null;
    }
}

/**
 * When a carrying inverse's vector (of `numEntries` entries) is split into
 * its entries further down the path, which of them (from 1) a write there
 * is. `<math name="m">$P</math>` written whole writes the point `P` one
 * coordinate at a time, so the write itself doesn't say which coordinate it
 * is: it is told by value. `valuesAfter` are the values the path was asked
 * to take after the carrying inverse. The entries are those of the last
 * whole vector on it that equal the first single number after that vector;
 * `null` when that can't be told (no whole vector before the first value
 * that isn't one, that value not a single number, or no entry equal to it).
 */
function entriesOfSplitWrite(
    numEntries: number,
    valuesAfter: any[],
): Set<number> | null {
    let entries: any[] | null = null;
    for (const value of valuesAfter) {
        const asEntries = entriesOfVector(value, numEntries);
        if (asEntries) {
            entries = asEntries;
            continue;
        }
        const number = singleNumberWritten(value);
        if (!entries || number === null) {
            return null;
        }
        const matched = new Set<number>();
        entries.forEach((entry, ind) => {
            // an entry of a math's tree is a tree, of anything else a value
            const entryNumber =
                singleNumberWritten(entry) ?? numberOfTree(entry);
            if (
                entryNumber !== null &&
                writtenNumbersAgree(entryNumber, number)
            ) {
                matched.add(ind + 1);
            }
        });
        return matched.size > 0 ? matched : null;
    }
    return null;
}

/**
 * What of a write (`WriteNote`) to `place` is compared with the other
 * paths' writes there: the whole value; for a vector whose entries a path
 * carries (its own value, or that value written whole to what it reads),
 * the vector and the entries it sets; or nothing (`null`), when
 * which entries the write sets is not known, so it is taken to agree.
 */
function comparedPartOfWrite(
    place: string,
    note: WriteNote,
): { value: any; entriesCarried?: Set<number> } | null {
    const [placeComponent, variable] = place.split("|");
    let entriesCarried: Set<number> | undefined;
    for (const [carryingInd, carrying] of note.carrying.entries()) {
        const next = note.path[carrying.depth + 1];
        if (
            next !== undefined &&
            next !== carrying.componentIdx &&
            carrying.childrenWrittenOnlyWithEntriesSet
        ) {
            // written through a child, with an entry the inverse sets
            continue;
        }
        const tree = note.value instanceof me.class ? note.value.tree : null;
        const isVectorOfItsLength =
            Array.isArray(tree) &&
            (tree[0] === "tuple" || tree[0] === "vector") &&
            tree.length === carrying.numEntries + 1;
        if (
            isVectorOfItsLength &&
            // its own whole value
            ((String(carrying.componentIdx) === placeComponent &&
                carrying.ownVariables.includes(variable)) ||
                // or that value written whole to what it reads, as
                // `<math name="R">$P</math>` writes `P`; not when the
                // entries are those of the shape shown (`ownVariables`
                // empty)
                (String(carrying.componentIdx) !== placeComponent &&
                    carrying.ownVariables.length > 0))
        ) {
            entriesCarried ??= new Set();
            for (const entry of carrying.entries) {
                entriesCarried.add(entry);
            }
            continue;
        }
        // The vector split into its entries on the way, as a math reading a
        // point writes the point one coordinate at a time: an entry it only
        // carries isn't compared, and one it sets is.
        const split = note.entriesSplit[carryingInd];
        if (split && [...split].every((e) => !carrying.entries.includes(e))) {
            continue;
        }
        // Another form of the value (the text a math's string child holds,
        // written beside the whole value compared here), or a write whose
        // entries can't be told apart.
        return null;
    }
    return { value: note.value, entriesCarried };
}

/**
 * Whether two writes to one place (`comparedPartOfWrite`) agree: in the
 * entries both set, when either carries some.
 */
function comparedPartsAgree(
    a: { value: any; entriesCarried?: Set<number> },
    b: { value: any; entriesCarried?: Set<number> },
): boolean {
    if (!a.entriesCarried && !b.entriesCarried) {
        return writtenValuesAgree(a.value, b.value);
    }
    const treeA = a.value instanceof me.class ? a.value.tree : null;
    const treeB = b.value instanceof me.class ? b.value.tree : null;
    if (
        !Array.isArray(treeA) ||
        !Array.isArray(treeB) ||
        treeA.length !== treeB.length
    ) {
        return false;
    }
    for (let ind = 1; ind < treeA.length; ind++) {
        if (a.entriesCarried?.has(ind) || b.entriesCarried?.has(ind)) {
            continue;
        }
        if (
            !writtenValuesAgree(me.fromAst(treeA[ind]), me.fromAst(treeB[ind]))
        ) {
            return false;
        }
    }
    return true;
}

/**
 * Applies authored / interactive state-variable changes to the live
 * component tree:
 *
 *  - `processNewStateVariableValues` is the bulk path used at boot to
 *    re-apply persisted/restored state
 *  - `requestComponentChanges` is the per-update path that walks an
 *    update instruction's inverse-definition chain, threading desired
 *    values through dependencies until each lands on an essential or
 *    inverse-set target
 *  - `calculateEssentialVariableChanges` and
 *    `calculatePrimitiveChildChanges` produce the diff records that
 *    feed the persistence pipeline
 *  - `replacementChangesFromCompositesToUpdate` is the queued flush of
 *    composites whose replacements need recomputing after a value moved
 *
 * Writes directly to `comp.essentialState[*]`, `compStateObj.usedDefault`
 * / `usedDefaultByArrayKey`, and `parent.definingChildren[*]`. Reads (but
 * does not own) `cumulativeStateVariableChanges` (written by
 * `UpdateExecutor` and `DeletionEngine`) and
 * `essentialValuesSavedInDefinition` (written by
 * `StateVariableEvaluator`). Holds a back-reference to Core for the
 * rest of the hot state and the other extracted managers.
 *
 * Note: this is the essential-write engine. The save-to-localStorage /
 * database I/O it triggers lives in `StatePersistence`, instantiated
 * separately on Core.
 */
export class EssentialValueWriter {
    core: Core;

    /**
     * Whether, in the collection of writes (`newStateVariableValues`) of one
     * update, one value was written with different values by different
     * paths: the writes of one drag disagree, as a whole `<lineSegment
     * endpoints="($x, 1) (2$x, 3)"/>` dragged by (2, 0) asks `x` to be 3 and
     * 2. The first write wins (D65 decision 2); the update reads this to
     * learn that the move it made is not the one asked for (INTERACTION-1.4, #2781
     * decision 5). Each path is judged by the last value it wrote: a path
     * that writes a whole vector `<math name="P">(0.1, 1)</math>` with its
     * old entries before the one it changes, as `$P.x` does, agrees with
     * another that writes the same vector at once. Entries a path only
     * carries from the value before the update (`_carrying`) are not
     * compared: `$P ($P.x+0.1, 3)` dragged so that `P`'s `y` changes writes
     * `P`'s old `y` through `$P.x`, which is not a disagreement, while
     * `$P (3, $P.x)` dragged by (2, 0) writes `P`'s old `x` through `$P.x`
     * as the value it asks for, which is.
     */
    writesDisagreeIn(newStateVariableValues: NewStateVariableValues) {
        const places = this._writtenThrough.get(newStateVariableValues);
        if (!places) {
            return false;
        }
        for (const [place, byPath] of places) {
            const values = [...byPath.values()]
                .map((note) => comparedPartOfWrite(place, note))
                .filter((value) => value !== null);
            for (let i = 0; i < values.length; i++) {
                for (let j = i + 1; j < values.length; j++) {
                    if (!comparedPartsAgree(values[i], values[j])) {
                        return true;
                    }
                }
            }
        }
        return false;
    }

    constructor({ core }: { core: Core }) {
        this.core = core;
    }

    /**
     * While writes are tentative (`beginTentativeWrites`), what each place
     * written held before, so that `endTentativeWrites` can put it back.
     */
    _tentative: TentativeWrites | null = null;

    /**
     * Make the writes from now on tentative: `endTentativeWrites` keeps them
     * or puts back everything they changed. A `rigid` polyline's drag is
     * tried, then undone when it couldn't be rigid, leaving the values it
     * reads as they were, in the form they were written (#2781 decision 5).
     * Returns `null` while writes are already tentative.
     */
    beginTentativeWrites(): TentativeWrites | null {
        if (this._tentative) {
            return null;
        }
        this._tentative = {
            places: new Map(),
            cumulative: new Map(),
            readerTouchedStateIds: new Set(this.core.readerTouchedStateIds),
        };
        return this._tentative;
    }

    /** Whether writes are tentative now (`beginTentativeWrites`). */
    get writesAreTentative() {
        return this._tentative !== null;
    }

    /**
     * End the tentative writes `tentative` began, keeping them, or, with
     * `undo`, putting back what every place they wrote held before, and
     * what the saved state holds. The components whose values change back
     * are marked changed, and composites updated, as after a write; the
     * caller updates the renderers. The triggers held while the writes were
     * tentative (`UpdateExecutor.performUpdate`) are processed then: on
     * the values kept, or, after an undo, on the values as they were, so
     * that a drag undone sets nothing off.
     */
    async endTentativeWrites({
        tentative,
        undo,
    }: {
        tentative: TentativeWrites;
        undo: boolean;
    }) {
        if (this._tentative !== tentative) {
            return;
        }
        this._tentative = null;
        if (undo) {
            await this._putBack(tentative);
            this.core.readerTouchedStateIds = tentative.readerTouchedStateIds;
            await this.updateCompositesAfterWrites();
        }
        await this.core.processStateVariableTriggers();
    }

    /**
     * Put back what the tentative writes `tentative` began changed, as
     * `endTentativeWrites` with `undo` does, and keep the writes from now on
     * tentative, from the values as they were. A `rigid` polyline's drag
     * that couldn't be rigid tries other moves this way (#2781 decision 5).
     * The triggers are still held.
     */
    async undoTentativeWrites({ tentative }: { tentative: TentativeWrites }) {
        if (this._tentative !== tentative) {
            return;
        }
        await this._putBack(tentative);
        tentative.places.clear();
        tentative.cumulative.clear();
        this.core.readerTouchedStateIds = new Set(
            tentative.readerTouchedStateIds,
        );
        await this.updateCompositesAfterWrites();
    }

    /**
     * Put back what every place the tentative writes `tentative` wrote held
     * before, and what the saved state held, marking the components whose
     * values change back changed.
     */
    async _putBack(tentative: TentativeWrites) {
        for (const kept of tentative.places.values()) {
            const comp = kept.comp;
            if (this.core._components[comp.componentIdx] !== comp) {
                // deleted by the update
                continue;
            }
            if (kept.childInd !== undefined) {
                comp.definingChildren[kept.childInd] = kept.value;
                await processNewDefiningChildren({
                    core: this.core,
                    parent: comp,
                    expandComposites: false,
                });
                continue;
            }
            const varName = kept.varName!;
            const compStateObj = comp.state[varName];
            if (kept.had) {
                comp.essentialState[kept.essentialVarName!] = kept.value;
            } else {
                delete comp.essentialState[kept.essentialVarName!];
            }
            if (compStateObj.isArray) {
                const usedDefault = compStateObj.usedDefaultByArrayKey;
                for (const arrayKey of Object.keys(usedDefault)) {
                    delete usedDefault[arrayKey];
                }
                Object.assign(usedDefault, kept.usedDefault);
                for (const arrayKey of kept.arrayKeys!) {
                    for (const arrayEntryName of compStateObj
                        .varNamesIncludingArrayKeys[arrayKey] ?? []) {
                        await this.core.recordActualChangeInStateVariable({
                            componentIdx: comp.componentIdx,
                            varName: arrayEntryName,
                        });
                    }
                }
            } else if (kept.usedDefault === undefined) {
                delete compStateObj.usedDefault;
            } else {
                compStateObj.usedDefault = kept.usedDefault;
            }
            if (
                varName in
                this.core.rendererVariablesByComponentType[comp.componentType]
            ) {
                this.core.updateInfo.componentsToUpdateRenderers.add(
                    comp.componentIdx,
                );
            }
            await this.core.recordActualChangeInStateVariable({
                componentIdx: comp.componentIdx,
                varName,
            });
        }

        const cumulative = this.core.cumulativeStateVariableChanges;
        for (const [stateId, kept] of tentative.cumulative) {
            if (kept.had) {
                cumulative[stateId] = kept.entry;
            } else {
                delete cumulative[stateId];
            }
            if (cumulative.__componentTypes) {
                if (kept.componentType === undefined) {
                    delete cumulative.__componentTypes[stateId];
                } else {
                    cumulative.__componentTypes[stateId] = kept.componentType;
                }
            }
        }
    }

    /**
     * While writes are tentative, keep what a place about to be written
     * holds, the first time it is written: a primitive child of `comp`
     * (`childInd`), or an essential value (`varName`, and the array keys
     * written of an array). A new component's values are not kept: it is
     * the update's own.
     */
    _keepForUndo(
        comp: any,
        place: {
            childInd?: number;
            varName?: string;
            essentialVarName?: string;
            arrayKeys?: string[];
        },
        newComponent: boolean,
    ) {
        if (!this._tentative || newComponent) {
            return;
        }
        const key =
            place.childInd !== undefined
                ? `${comp.componentIdx}|child|${place.childInd}`
                : `${comp.componentIdx}|${place.varName}`;
        const already = this._tentative.places.get(key);
        if (already) {
            for (const arrayKey of place.arrayKeys ?? []) {
                if (arrayKey !== "mergeObject") {
                    already.arrayKeys!.add(arrayKey);
                }
            }
            return;
        }
        if (place.childInd !== undefined) {
            this._tentative.places.set(key, {
                comp,
                childInd: place.childInd,
                value: comp.definingChildren[place.childInd],
            });
            return;
        }
        const compStateObj = comp.state[place.varName!];
        const had = place.essentialVarName! in comp.essentialState;
        const value = comp.essentialState[place.essentialVarName!];
        this._tentative.places.set(key, {
            comp,
            varName: place.varName,
            essentialVarName: place.essentialVarName,
            had,
            // an array's entries are set in place
            value: compStateObj.isArray ? copyNestedArrays(value) : value,
            usedDefault: compStateObj.isArray
                ? { ...compStateObj.usedDefaultByArrayKey }
                : compStateObj.usedDefault,
            arrayKeys: new Set(
                (place.arrayKeys ?? []).filter((k) => k !== "mergeObject"),
            ),
        });
    }

    /**
     * The components an update's inverse definitions pass through, from the
     * component the update targets to the one being written, while
     * `requestComponentChanges` walks them.
     */
    _writePath: ComponentIdx[] = [];

    /**
     * The value each instruction on `_writePath` asks for, to tell which
     * entry of a carried vector a write is (`entriesOfSplitWrite`).
     */
    _writeValues: any[] = [];

    /**
     * For each value written in an update, the last value written to it by
     * each path (`_writePath`), so that a write through another path can be
     * told apart from an inverse writing its own targets again as it learns
     * more of one drag (a polyline's vertices, which accumulate in its
     * workspace).
     */
    _writtenThrough = new WeakMap<
        NewStateVariableValues,
        Map<string, Map<string, WriteNote>>
    >();

    /**
     * The inverse definitions on the current `_writePath` whose writes carry
     * some entries of a vector from the value before the update, rather than
     * set them (`entriesCarried` of `preprocessMathInverseDefinition`): the
     * `y` of `<math name="P">(0, 1)</math>` written by `$P.x`. Each is
     * dropped when `requestComponentChanges` leaves the component.
     */
    _carrying: CarryingInverse[] = [];

    /**
     * Record a write of `value` to `place` in `newStateVariableValues`
     * through the current `_writePath`.
     */
    _noteWrite({
        newStateVariableValues,
        place,
        value,
    }: {
        newStateVariableValues: NewStateVariableValues;
        place: string;
        value: any;
    }) {
        let places = this._writtenThrough.get(newStateVariableValues);
        if (!places) {
            places = new Map();
            this._writtenThrough.set(newStateVariableValues, places);
        }
        let byPath = places.get(place);
        if (!byPath) {
            byPath = new Map();
            places.set(place, byPath);
        }
        byPath.set(this._writePath.join(">"), {
            value,
            path: [...this._writePath],
            carrying: [...this._carrying],
            entriesSplit: this._carrying.map((carrying) =>
                entriesOfSplitWrite(
                    carrying.numEntries,
                    this._writeValues.slice(carrying.depth + 1),
                ),
            ),
        });
    }

    /**
     * Log a change refused because `componentIdx` (the component asked to
     * change, or a source it shadows) is `fixed` or has `fixLocation`, and
     * tell `core.onChangeRefused`, if set, unless the change was asked for
     * by an action another action set off (a triggered or chained action).
     */
    refuseChange(
        componentIdx: ComponentIdx,
        stateVariable: string,
        reason: "fixed" | "fixLocation",
        message: string,
    ) {
        reportInternalError(message);
        if (this.core.actionTriggerScheduler.triggeredActionDepth === 0) {
            this.core.onChangeRefused?.({
                componentIdx,
                stateVariable,
                reason,
            });
        }
    }

    /**
     * Public bulk-write entry point. Applies `newStateVariableValues` to the
     * live component tree, then flushes any composite-replacement work the
     * writes triggered:
     *   1. `processNewStateVariableValues` writes the values and records
     *      the changes back to upstream dependencies.
     *   2. `replacementChangesFromCompositesToUpdate` recomputes the
     *      replacements of every composite added to
     *      `updateInfo.compositesToUpdateReplacements` during step 1.
     *   3. If any composite produced new replacements, `expandAllComposites`
     *      runs (twice — once normally, once with the force flag) to
     *      catch composites that became expandable as a side effect, and
     *      any deferred state variables in
     *      `updateInfo.stateVariablesToEvaluate` are evaluated.
     *   4. A second `replacementChangesFromCompositesToUpdate` pass picks
     *      up composites scheduled by step 3.
     *
     * Note: this stops after one expand/flush cycle. If step 3 schedules
     * further composites, they will be picked up on the next call from
     * `UpdateExecutor.performUpdate` rather than looping here.
     */
    async executeUpdateStateVariables(
        newStateVariableValues: NewStateVariableValues,
    ) {
        await this.processNewStateVariableValues(newStateVariableValues);
        await this.updateCompositesAfterWrites();
    }

    /**
     * After values are written, give the composites that depend on them
     * their new replacements.
     */
    async updateCompositesAfterWrites() {
        // calculate any replacement changes on composites touched
        let replacementResult =
            await this.replacementChangesFromCompositesToUpdate();

        if (replacementResult.updatedComposites) {
            // make sure the new composite replacements didn't
            // create other composites that have to be expanded
            await expandAllComposites({
                core: this.core,
                component: this.core.document,
            });
            await expandAllComposites({
                core: this.core,
                component: this.core.document,
                force: true,
            });

            if (this.core.updateInfo.stateVariablesToEvaluate) {
                let stateVariablesToEvaluate =
                    this.core.updateInfo.stateVariablesToEvaluate;
                this.core.updateInfo.stateVariablesToEvaluate = [];
                for (let {
                    componentIdx,
                    stateVariable,
                } of stateVariablesToEvaluate) {
                    let comp = this.core._components[componentIdx];
                    if (comp && comp.state[stateVariable]) {
                        await this.core.getStateVariableValue({
                            component: comp,
                            stateVariable,
                        });
                    }
                }
            }
        }

        // calculate any replacement changes on composites touched again
        await this.replacementChangesFromCompositesToUpdate();

        // TODO: do we need to check again if update composites to expand again?
        // If so, how would we end the loop?
    }

    /**
     * A list component (`ValueListComponent`) is queued here when its values
     * change. Its `numEntries` stays fresh through such a change, so that
     * what depends on the number of entries is left where it is, and is
     * marked stale here only when the number of values did change.
     */
    async updateListEntryCount(list: any) {
        if (list.state.numEntries.shadowOfComponentIdx !== undefined) {
            // a reference's number is the list's, and follows it
            return;
        }
        const computedNumEntries = await list.stateValues.computedNumEntries;
        const previousNumEntries = await list.stateValues.numEntries;
        if (computedNumEntries === previousNumEntries) {
            return;
        }
        // A repeat made a list keeps them, as it kept the iterations it
        // withheld (`RepeatValueList`).
        if (
            computedNumEntries < previousNumEntries &&
            !list.constructor.listKeepsEntryWritesPastEnd
        ) {
            this.dropListEntryWritesFrom(list, computedNumEntries);
        }
        list.entryCountChanged = true;
        try {
            await this.core.markStateVariableAndUpstreamDependentsStale({
                component: list,
                varName: "numEntries",
            });
        } finally {
            list.entryCountChanged = false;
        }

        // A composite indexed by the entries of the list, or of a reference
        // to it, is indexed by their new number.
        const lists = [list];
        for (const changed of lists) {
            lists.push(...(changed.shadowedBy ?? []));
            if (changed.replacementOf) {
                await giveListEntriesToIndexParent({
                    core: this.core,
                    composite: changed.replacementOf,
                    changedOwnItems: true,
                });
            }
        }
    }

    /**
     * Drop the values written to the entries of `list` from `numEntries` on
     * (`ValueListComponent`'s `entryWrites`), when it has fewer entries
     * than before. An entry it gets back later shows the value the list
     * computes, as a composite gave a replacement it stopped withholding a
     * newly computed value (`<sequence fixed="false">` shortened and
     * lengthened again), and a saved state holds no write past the end.
     */
    dropListEntryWritesFrom(list: any, numEntries: number) {
        const writes = list.essentialState?.entryWrites;
        if (Array.isArray(writes) && writes.length > numEntries) {
            writes.length = numEntries;
        }
        const saved =
            this.core.cumulativeStateVariableChanges[list.stateId]?.entryWrites;
        if (Array.isArray(saved)) {
            saved.length = Math.min(saved.length, numEntries);
        } else if (typeof saved === "object" && saved !== null) {
            for (const key of Object.keys(saved)) {
                if (key !== "mergeObject" && Number(key) >= numEntries) {
                    delete saved[key];
                }
            }
        }
    }

    /**
     * The composites that keep queuing themselves or each other, judged from
     * the last `LOOP_WINDOW` passes: each one was queued in every pass, and
     * lies on a cycle of `queuedBy`, so it is among the causes of the loop.
     * A composite queued in every pass only because it copies one that loops
     * is downstream of the cycle, not on it, and is left out. If the cycle
     * cannot be traced (something outside these updates queued a member),
     * every composite queued in every pass is taken instead.
     *
     * Components that are not composites (a list whose entry count is
     * updated here) are left out: there is nothing to stop for them.
     *
     * @param recentQueues the queue of each of the last `LOOP_WINDOW` passes
     * @param queuedBy for each component updated in those passes, the
     * components its update queued
     */
    loopingComposites(
        recentQueues: Set<ComponentIdx>[],
        queuedBy: Map<ComponentIdx, Set<ComponentIdx>>,
    ): ComponentInstance[] {
        if (recentQueues.length < LOOP_WINDOW) {
            return [];
        }
        const [first, ...rest] = recentQueues;
        const queuedEveryPass: ComponentInstance[] = [];
        for (const cIdx of first) {
            const composite = this.core._components[cIdx];
            if (
                rest.every((queue) => queue.has(cIdx)) &&
                composite instanceof
                    this.core.componentInfoObjects.allComponentClasses
                        ._composite &&
                !composite.isInErrorState
            ) {
                queuedEveryPass.push(composite);
            }
        }

        // Whether `start`, by being updated, eventually queues itself again.
        const queuesItself = (start: ComponentIdx) => {
            const seen = new Set<ComponentIdx>();
            const toVisit = [...(queuedBy.get(start) ?? [])];
            while (toVisit.length > 0) {
                const cIdx = toVisit.pop()!;
                if (cIdx === start) {
                    return true;
                }
                if (!seen.has(cIdx)) {
                    seen.add(cIdx);
                    toVisit.push(...(queuedBy.get(cIdx) ?? []));
                }
            }
            return false;
        };
        const onCycle = queuedEveryPass.filter((composite) =>
            queuesItself(composite.componentIdx),
        );
        return onCycle.length > 0 ? onCycle : queuedEveryPass;
    }

    async replacementChangesFromCompositesToUpdate() {
        let compositesToUpdateReplacements = [
            ...this.core.updateInfo.compositesToUpdateReplacements,
        ];
        this.core.updateInfo.compositesToUpdateReplacements.clear();

        let compositesNotReady = new Set<ComponentIdx>();

        let nPasses = 0;
        // The queue of each of the last `LOOP_WINDOW` passes, and for each,
        // which components each update queued.
        let recentQueues: Set<ComponentIdx>[] = [];
        let recentQueuedBy: Map<ComponentIdx, Set<ComponentIdx>>[] = [];
        let nLoopReports = 0;

        let updatedComposites = false;

        let componentChanges: any[] = []; // TODO: what to do with componentChanges?
        while (compositesToUpdateReplacements.length > 0) {
            // Each update starts with an empty queue, so that what it queues
            // can be told apart from what was queued before it; this pass's
            // queue is gathered here instead, in the same order.
            const queuedThisPass = new Set<ComponentIdx>();
            const queuedByThisPass = new Map<ComponentIdx, Set<ComponentIdx>>();
            for (let cIdx of compositesToUpdateReplacements) {
                let composite = this.core._components[cIdx];
                if (
                    composite instanceof
                        this.core.componentInfoObjects.allComponentClasses
                            ._composite &&
                    composite.isExpanded &&
                    !composite.isInErrorState
                ) {
                    if (
                        composite.state.readyToExpandWhenResolved
                            .initiallyResolved
                    ) {
                        if (
                            await composite.stateValues
                                .isInactiveCompositeReplacement
                        ) {
                            this.core.updateInfo.inactiveCompositesToUpdateReplacements.add(
                                cIdx,
                            );
                        } else {
                            let result =
                                await this.core.updateCompositeReplacements({
                                    component: composite,
                                    componentChanges,
                                });

                            if (
                                Object.keys(result.addedComponents).length > 0
                            ) {
                                updatedComposites = true;
                            }
                            if (
                                Object.keys(result.deletedComponents).length > 0
                            ) {
                                updatedComposites = true;
                            }
                        }
                    } else {
                        compositesNotReady.add(cIdx);
                    }
                } else if (
                    composite?.constructor.listEntryComponentType !== undefined
                ) {
                    await this.updateListEntryCount(composite);
                }

                const queued =
                    this.core.updateInfo.compositesToUpdateReplacements;
                if (queued.size > 0) {
                    queuedByThisPass.set(cIdx, new Set(queued));
                    for (const queuedIdx of queued) {
                        queuedThisPass.add(queuedIdx);
                    }
                    queued.clear();
                }
            }
            // Note: have encountered cases where a composite must be updated twice
            // in this loop
            // Note 2: if we don't update a composite here, the state variable indicating
            // its replacements need processing may remain stale, which will
            // prevent futher changes from being triggered
            // A component deleted later in the pass was taken off the shared
            // queue (see `DeletionEngine`), but not off `queuedThisPass`, so
            // leave out components that are gone.
            compositesToUpdateReplacements = [...queuedThisPass].filter(
                (cIdx) => {
                    const component = this.core._components[cIdx];
                    return component && !component.isInErrorState;
                },
            );

            // Composites can keep queuing each other without end, through a
            // cycle the dependency graph does not see (Doenet/DoenetML#2405
            // was one). After `MAX_PASSES` passes, the composites that
            // `loopingComposites` finds in the last `LOOP_WINDOW` passes are
            // the ones looping: report them as circular and stop updating
            // them, so the rest of the document still loads.
            recentQueues.push(new Set(compositesToUpdateReplacements));
            recentQueuedBy.push(queuedByThisPass);
            if (recentQueues.length > LOOP_WINDOW) {
                recentQueues.shift();
                recentQueuedBy.shift();
            }
            nPasses++;
            if (nPasses > MAX_PASSES && compositesToUpdateReplacements.length) {
                const queuedBy = new Map<ComponentIdx, Set<ComponentIdx>>();
                for (const passQueuedBy of recentQueuedBy) {
                    for (const [cIdx, queued] of passQueuedBy) {
                        const all = queuedBy.get(cIdx) ?? new Set();
                        queued.forEach((queuedIdx) => all.add(queuedIdx));
                        queuedBy.set(cIdx, all);
                    }
                }
                const looping = this.loopingComposites(recentQueues, queuedBy);
                nLoopReports++;
                if (looping.length === 0 || nLoopReports > MAX_LOOP_REPORTS) {
                    // Nothing can be singled out, or stopping the ones that
                    // were did not end the loop: stop, naming what is left.
                    const stillQueued = compositesToUpdateReplacements
                        .map((cIdx) => this.core._components[cIdx])
                        .filter(Boolean);
                    const involved = stillQueued.length
                        ? ` ${this.core.dependencies.getCircularDependencyMessage(stillQueued)}`
                        : "";
                    const message = `Seem to have an infinite loop while calculating replacement changes.${involved}`;
                    if (!this.core.diagnosticsManager.loaded) {
                        // While the document loads, a loop is a cycle the
                        // load rebuilds around, blaming one of the
                        // composites still looping (DIAGNOSTICS-2.5, `blameLoadCycle`).
                        throw new CircularDependencyError(
                            message,
                            stillQueued.map(
                                (component: any) => component.componentIdx,
                            ),
                        );
                    }
                    throw Error(message);
                }
                for (const composite of looping) {
                    // The same code a copy inside its own source reports.
                    const circular = codedDiagnostic({
                        type: "error",
                        code: "doenet-e0005",
                        args: {
                            componentType:
                                composite.attributes?._createComponentOfType
                                    ?.primitive?.value ??
                                (composite.componentType.startsWith("_")
                                    ? "none"
                                    : composite.componentType),
                        },
                    });
                    this.core.compositeReplacementUpdater.markCompositeInError({
                        composite,
                        message: circular.message,
                        source: circular,
                    });
                }
                compositesToUpdateReplacements =
                    compositesToUpdateReplacements.filter(
                        (cIdx) => !this.core._components[cIdx]?.isInErrorState,
                    );
                nPasses = 0;
                recentQueues = [];
                recentQueuedBy = [];
            }
        }

        this.core.updateInfo.compositesToUpdateReplacements =
            compositesNotReady;

        // return { componentChanges };
        return { updatedComposites };
    }

    /**
     * Apply a bulk batch of `componentIdx → varName → newValue` updates to
     * the live component tree. Used at boot to re-apply persisted /
     * restored state and after `executeUpdate` instructions to flush
     * intermediate inverse-definition results.
     *
     * For each component:
     *   - Reports a broken invariant and skips it when the component is not
     *     in the tree. Every index in the batch was read off a live
     *     component, so there should be no such thing.
     *   - For each variable, calls `processNewStateVariableValueForVariable`,
     *     which dispatches into the array / scalar / essential / primitive-child
     *     branches and may recurse into shadowing variables.
     *   - Records actual changes back to upstream dependencies so the rest
     *     of the staleness machinery sees the write.
     *
     * The optional `newComponent` flag is set when the bulk apply is
     * happening as part of a fresh component initialization, which
     * suppresses some warnings that would otherwise fire for
     * not-yet-resolved variables.
     */
    async processNewStateVariableValues(
        newStateVariableValues: NewStateVariableValues,
        newComponent = false,
    ) {
        // console.log("process new state variable values");
        // console.log(JSON.parse(JSON.stringify(newStateVariableValues)));

        let nFailures = 0;

        let foundIgnore = false;

        for (const cIdxStr in newStateVariableValues) {
            const cIdx = Number(cIdxStr);
            let comp = this.core._components[cIdx];

            if (comp === undefined) {
                // This used to file the write onto
                // `updateInfo.stateVariableUpdatesForMissingComponents` against
                // `cIdx`, to be replayed when the component appeared. Nothing
                // replays it: that map is drained by `stateId`
                // (`checkForStateVariablesUpdatesForNewComponent`), and the two
                // key spaces only ever coincided while `stateId` fell back to
                // the component index, which it no longer does for anything.
                //
                // Nor is there a component for it to be replayed onto. Every
                // index in `newStateVariableValues` was read off a live
                // component -- the inverse-definition recursion walks
                // dependencies, `shadowedBy` and parents, all of them live
                // objects -- so "the component does not exist yet", which the
                // old comment claimed, is not a state this bag can be in.
                // Reaching here means something else is wrong, and it is worth
                // hearing about rather than quietly filing under a key no one
                // reads.
                reportInternalError(
                    `can't update state variables of component ${cIdx}, as it doesn't exist.`,
                );
                continue;
            }

            let newComponentStateVariables = newStateVariableValues[cIdx];

            for (let vName in newComponentStateVariables) {
                let compStateObj = comp.state[vName];
                if (compStateObj) {
                    // the writes below read materialized-only fields
                    // (`essentialVarName` overrides from shadow plans,
                    // array machinery like `setArrayValue` /
                    // `arraySizeStateVariable`)
                    await ensureStateVariableMaterialized({
                        core: this.core,
                        component: comp,
                        stateVariable: vName,
                    });
                }
                if (compStateObj === undefined) {
                    let match = vName.match(/^__def_primitive_(\d+)$/);

                    if (!match && newComponent) {
                        // if we have a newly created component, then we don't ignore primitive definitions
                        // (they are ignored as an optimization when changing variables dynamically
                        // so that child don't have to be reprocessed)
                        match = vName.match(/^__def_primitive_ignore_(\d+)$/);
                    }

                    if (match) {
                        let childInd = Number(match[1]);

                        this._keepForUndo(comp, { childInd }, newComponent);
                        recordAuthoredPrimitiveChild(comp, childInd);
                        comp.definingChildren[childInd] =
                            newComponentStateVariables[vName];

                        await processNewDefiningChildren({
                            core: this.core,
                            parent: comp,
                            expandComposites: false,
                        });

                        continue;
                    } else {
                        match = vName.match(/^__def_primitive_ignore_(\d+)$/);

                        if (match) {
                            let childInd = Number(match[1]);

                            this._keepForUndo(comp, { childInd }, newComponent);
                            recordAuthoredPrimitiveChild(comp, childInd);
                            replacePrimitiveActiveChild(
                                comp,
                                childInd,
                                newComponentStateVariables[vName],
                                this.core.dependencies.updateTriggers
                                    .childDependenciesByParent[cIdx] ?? [],
                            );
                            comp.definingChildren[childInd] =
                                newComponentStateVariables[vName];

                            foundIgnore = true;

                            // since marked to ignore, we don't process new defining children

                            continue;
                        }
                    }

                    reportInternalError(
                        `can't update state variable ${vName} of component ${cIdx}, as it doesn't exist.`,
                    );
                    continue;
                }

                if (!compStateObj.hasEssential) {
                    reportInternalError(
                        `can't update state variable ${vName} of component ${cIdx}, as it does not have an essential state variable.`,
                    );
                    continue;
                }

                let essentialVarName = vName;
                if (comp.state[vName].essentialVarName) {
                    essentialVarName = comp.state[vName].essentialVarName;
                }

                if (
                    vName in
                    this.core.rendererVariablesByComponentType[
                        comp.componentType
                    ]
                ) {
                    this.core.updateInfo.componentsToUpdateRenderers.add(
                        comp.componentIdx,
                    );
                }

                this._keepForUndo(
                    comp,
                    {
                        varName: vName,
                        essentialVarName,
                        arrayKeys: compStateObj.isArray
                            ? Object.keys(newComponentStateVariables[vName])
                            : undefined,
                    },
                    newComponent,
                );

                if (compStateObj.isArray) {
                    let essentialArray = comp.essentialState[essentialVarName];

                    if (!Array.isArray(essentialArray)) {
                        essentialArray = comp.essentialState[essentialVarName] =
                            [];
                    }

                    let arrayEntryNamesAffected = [];

                    // If array size state variable isn't initially resolved,
                    // arraySize will return an empty array.
                    // Call its value to resolve it
                    if (
                        !comp.state[compStateObj.arraySizeStateVariable]
                            .initiallyResolved
                    ) {
                        await comp.state[compStateObj.arraySizeStateVariable]
                            .value;
                    }

                    let arraySize = await compStateObj.arraySize;

                    // newComponentStateVariables[vName] must be an object keyed on arrayKeys
                    // except that it will have mergeObject=true
                    // to tell external functions new attributes of the object
                    // should be merged into the old object

                    for (let arrayKey in newComponentStateVariables[vName]) {
                        if (arrayKey === "mergeObject") {
                            continue;
                        }

                        // An entry's `set` is also told which entry it is and
                        // what else this write holds for the component, for
                        // an array whose entries differ in type (an
                        // `<answer>`'s `submittedResponses`).
                        let set = (x: any) => x;
                        if (compStateObj.set) {
                            const setContext = {
                                arrayKey,
                                newValues: newComponentStateVariables,
                                component: comp,
                            };
                            set = (x: any) => compStateObj.set(x, setContext);
                        }

                        // A saved entry is restored even when it is past
                        // the array's end, and is read once the array's size
                        // covers it. A new component's size can be smaller
                        // than it will be: a `<bezierControls>` is built
                        // before the `<curve>` it takes its number of
                        // controls from, so its size starts out as 0. A
                        // repeat made a list also keeps what was written to
                        // entries past its end (`listKeepsEntryWritesPastEnd`),
                        // and shows a saved one when it grows.
                        if (newComponent) {
                            const index = indexPastArraySize({
                                stateVarObj: compStateObj,
                                arrayKey,
                                arraySize,
                            });
                            if (index) {
                                setNestedArrayValue(
                                    essentialArray,
                                    index,
                                    set(
                                        newComponentStateVariables[vName][
                                            arrayKey
                                        ],
                                    ),
                                );
                                continue;
                            }
                        }

                        let setResult = compStateObj.setArrayValue({
                            value: set(
                                newComponentStateVariables[vName][arrayKey],
                            ),
                            arrayKey,
                            arraySize,
                            arrayValues: essentialArray,
                        });

                        compStateObj.usedDefaultByArrayKey[arrayKey] = false;

                        nFailures += setResult.nFailures;

                        // mark any array entry state variables containing arrayKey
                        // as affected

                        let varNamesContainingArrayKey =
                            compStateObj.varNamesIncludingArrayKeys[arrayKey];
                        if (varNamesContainingArrayKey) {
                            arrayEntryNamesAffected.push(
                                ...varNamesContainingArrayKey,
                            );
                        }
                    }

                    for (let arrayEntryName of arrayEntryNamesAffected) {
                        await this.core.recordActualChangeInStateVariable({
                            componentIdx: cIdx,
                            varName: arrayEntryName,
                        });
                    }
                } else {
                    // don't have array
                    if (compStateObj.set) {
                        comp.essentialState[essentialVarName] =
                            compStateObj.set(newComponentStateVariables[vName]);
                    } else {
                        comp.essentialState[essentialVarName] =
                            newComponentStateVariables[vName];
                    }

                    delete compStateObj.usedDefault;
                }

                await this.core.recordActualChangeInStateVariable({
                    componentIdx: cIdx,
                    varName: vName,
                });
            }
        }

        return { nFailures, foundIgnore };
    }

    /**
     * Walk one update instruction's inverse-definition chain, threading
     * desired values through dependencies until each lands on an essential
     * or inverse-set target. The instruction object describes a single
     * variable change; the function recursively expands it via the
     * variable's `inverseDefinition` (or `arrayInverseDefinition` for
     * arrays), calling itself on each downstream "set" instruction the
     * inverse returns.
     *
     * Result accumulators:
     *   - `newStateVariableValues[componentIdx][varName]` collects the
     *     final values to write — flushed by the caller via
     *     `executeUpdateStateVariables` / `processNewStateVariableValues`.
     *   - `workspace[componentIdx]` holds per-component scratch state
     *     shared across recursive calls so each variable is processed once.
     *
     * Termination: a chain ends at an essential variable, an inverse
     * definition returning `success: false`, or an instruction whose
     * `value` already matches the current value (per `_isUnchanged` checks
     * inside the inverse definitions). The `initialChange` flag is true
     * only for the top-level call so child recursions can suppress some
     * provenance bookkeeping.
     */
    async requestComponentChanges(args: {
        instruction: Record<string, any>;
        initialChange?: boolean;
        workspace: Record<string, any>;
        newStateVariableValues: NewStateVariableValues;
    }) {
        this._writePath.push(args.instruction.componentIdx);
        this._writeValues.push(args.instruction.value);
        const numCarrying = this._carrying.length;
        try {
            return await this._requestComponentChanges(args);
        } finally {
            this._writePath.pop();
            this._writeValues.pop();
            this._carrying.length = numCarrying;
        }
    }

    async _requestComponentChanges({
        instruction,
        initialChange = true,
        workspace,
        newStateVariableValues,
    }: {
        instruction: Record<string, any>;
        initialChange?: boolean;
        workspace: Record<string, any>;
        newStateVariableValues: NewStateVariableValues;
    }) {
        // console.log(`request component changes`);
        // console.log(instruction);
        // console.log('overall workspace')
        // console.log(JSON.parse(JSON.stringify(workspace)))

        let component = this.core._components[instruction.componentIdx];

        let stateVariable = this.core.substituteAliases({
            stateVariables: [instruction.stateVariable],
            componentClass: component.constructor,
        })[0];

        if (workspace[instruction.componentIdx] === undefined) {
            workspace[instruction.componentIdx] = {};
        }
        let componentWorkspace = workspace[instruction.componentIdx];

        let stateVarObj = component.state[stateVariable];

        // materialize before reading the definition group and the inverse
        // definition: pending shadow modifications can change both
        await ensureStateVariableMaterialized({
            core: this.core,
            component,
            stateVariable,
        });

        let additionalStateVariablesDefined =
            stateVarObj.additionalStateVariablesDefined;

        let allStateVariablesAffected = [stateVariable];
        if (additionalStateVariablesDefined) {
            allStateVariablesAffected.push(...additionalStateVariablesDefined);
        }

        for (let varName of allStateVariablesAffected) {
            if (!component.state[varName].isResolved) {
                let result = await this.core.dependencies.resolveItem({
                    componentIdx: component.componentIdx,
                    type: "stateVariable",
                    stateVariable: varName,
                    force: true,
                });

                if (!result.success) {
                    throw Error(
                        `Can't get value of ${stateVariable} of ${component.componentIdx} as ${varName} couldn't be resolved.`,
                    );
                }
            }
        }

        let inverseDefinitionArgs =
            await this.core.getStateVariableDefinitionArguments({
                component,
                stateVariable,
                excludeDependencyValues:
                    stateVarObj.excludeDependencyValuesInInverseDefinition,
                consumeChanges: false,
            });
        inverseDefinitionArgs.componentInfoObjects =
            this.core.componentInfoObjects;
        inverseDefinitionArgs.initialChange = initialChange;
        inverseDefinitionArgs.stateValues = component.stateValues;
        inverseDefinitionArgs.overrideFixed = instruction.overrideFixed;
        inverseDefinitionArgs.shadowedVariable = instruction.shadowedVariable;
        inverseDefinitionArgs.sourceDetails = instruction.sourceDetails;

        if (instruction.overrides) {
            inverseDefinitionArgs.overrides = instruction.overrides;
        }

        let stateVariableForWorkspace = stateVariable;

        if (stateVarObj.isArrayEntry) {
            let arrayStateVariable = stateVarObj.arrayStateVariable;
            stateVariableForWorkspace = arrayStateVariable;

            let arrayKeys: string[] = inverseDefinitionArgs.arrayKeys;
            let desiredValuesForArray: Record<string, any> = {};
            if (arrayKeys.length === 1) {
                if ("value" in instruction) {
                    desiredValuesForArray[arrayKeys[0]] = instruction.value;
                } else if ("valueOfStateVariable" in instruction) {
                    desiredValuesForArray[arrayKeys[0]] =
                        await this._resolveValueOfStateVariable(
                            instruction,
                            component,
                        );
                }
            } else if (Array.isArray(instruction.value)) {
                for (let [ind, arrayKey] of arrayKeys.entries()) {
                    desiredValuesForArray[arrayKey] = instruction.value[ind];
                }
            } else if (instruction.value instanceof me.class) {
                const value = locationValue(
                    component.state[arrayStateVariable],
                    instruction.value,
                );
                if (
                    stateVarObj.numDimensions === 1 &&
                    changesDimension(
                        component.state[arrayStateVariable],
                        value,
                        arrayKeys.length,
                    )
                ) {
                    return;
                }
                desiredValuesForArray = spreadMathOverArrayKeys(
                    value,
                    arrayKeys,
                );
            }
            inverseDefinitionArgs.desiredStateVariableValues = {
                [arrayStateVariable]: desiredValuesForArray,
            };
        } else if (
            "value" in instruction ||
            "valueOfStateVariable" in instruction
        ) {
            let desiredValue =
                "value" in instruction
                    ? instruction.value
                    : await this._resolveValueOfStateVariable(
                          instruction,
                          component,
                      );

            // An instruction targeting a whole array — e.g.
            // `<updateValue target="$v.tail" newValue="(7,8)" />` — carries one
            // math expression for the entire array, while the inverse
            // definition expects a value per array key. A one-dimensional
            // array maps the two unambiguously (component `ind` of the
            // expression belongs to array key `ind`), so spread the expression
            // over the keys; a multidimensional array is passed through whole.
            if (
                stateVarObj.isArray &&
                stateVarObj.numDimensions === 1 &&
                desiredValue instanceof me.class
            ) {
                const arrayKeys = stateVarObj.getAllArrayKeys(
                    inverseDefinitionArgs.arraySize,
                );
                desiredValue = locationValue(stateVarObj, desiredValue);
                if (
                    changesDimension(
                        stateVarObj,
                        desiredValue,
                        arrayKeys.length,
                    )
                ) {
                    return;
                }
                desiredValue = spreadMathOverArrayKeys(desiredValue, arrayKeys);
            }

            inverseDefinitionArgs.desiredStateVariableValues = {
                [stateVariable]: desiredValue,
            };
        }

        let stateVariableWorkspace =
            componentWorkspace[stateVariableForWorkspace];
        if (stateVariableWorkspace === undefined) {
            stateVariableWorkspace = componentWorkspace[
                stateVariableForWorkspace
            ] = {};
        }

        if (stateVarObj.additionalStateVariablesDefined) {
            // combine workspaces of additional state variables into one
            for (let varName2 of stateVarObj.additionalStateVariablesDefined) {
                let stateVariableForWorkspace2 = varName2;
                let stateVarObj2 = component.state[varName2];
                if (stateVarObj2.isArray) {
                    stateVariableForWorkspace2 = stateVarObj.arrayStateVariable;
                }
                let stateVariableWorkspace2 =
                    componentWorkspace[stateVariableForWorkspace2];
                if (stateVariableWorkspace2) {
                    Object.assign(
                        stateVariableWorkspace,
                        stateVariableWorkspace2,
                    );
                    componentWorkspace[stateVariableForWorkspace2] =
                        stateVariableWorkspace;
                }
            }
        }

        inverseDefinitionArgs.workspace = stateVariableWorkspace;

        if (instruction.additionalStateVariableValues) {
            for (let varName2 in instruction.additionalStateVariableValues) {
                if (
                    !stateVarObj.additionalStateVariablesDefined.includes(
                        varName2,
                    )
                ) {
                    reportInternalError(
                        `Can't invert ${varName2} at the same time as ${stateVariable}, as not an additional state variable defined`,
                    );
                    continue;
                }
                // Note: don't check if varName2 is an array
                // Haven't implemented changing an array as an additional state variable value
                inverseDefinitionArgs.desiredStateVariableValues[varName2] =
                    instruction.additionalStateVariableValues[varName2];
            }
        }

        if (!stateVarObj.inverseDefinition) {
            reportInternalError(
                `Cannot change state variable ${stateVariable} of ${component.componentIdx} as it doesn't have an inverse definition`,
            );
            return;
        }

        if (
            !instruction.overrideFixed &&
            !stateVarObj.ignoreFixed &&
            (await component.stateValues.fixed)
        ) {
            this.refuseChange(
                component.componentIdx,
                stateVariable,
                "fixed",
                `Changing ${stateVariable} of ${component.componentIdx} did not succeed because fixed is true.`,
            );
            return;
        }

        if (
            !instruction.overrideFixed &&
            stateVarObj.isLocation &&
            (await component.stateValues.fixLocation)
        ) {
            this.refuseChange(
                component.componentIdx,
                stateVariable,
                "fixLocation",
                `Changing ${stateVariable} of ${component.componentIdx} did not succeed because fixLocation is true.`,
            );
            return;
        }

        // A shadow's location is its source's, so the source's `fixLocation`
        // keeps it put even when the shadow's own is false, as on
        // `<point extend="$F" fixLocation="false"/>`. The change may reach
        // the source only through components whose values are not locations
        // (the coordinates of a point given as a `<math>`), so check here.
        if (!instruction.overrideFixed && stateVarObj.isLocation) {
            let source = component;
            while (
                source.shadows &&
                source.shadows.propVariable === undefined
            ) {
                source = this.core._components[source.shadows.componentIdx];
                if (!source) {
                    break;
                }
                if (await source.stateValues.fixLocation) {
                    this.refuseChange(
                        source.componentIdx,
                        stateVariable,
                        "fixLocation",
                        `Changing ${stateVariable} of ${component.componentIdx} did not succeed because fixLocation of ${source.componentIdx} is true.`,
                    );
                    return;
                }
            }
        }

        let inverseResult = await stateVarObj.inverseDefinition(
            inverseDefinitionArgs,
        );

        // Clear any change flags that were set during the inverse definition call
        // This ensures stale flags don't accumulate, even though we didn't consume during the call
        if (!stateVarObj.excludeDependencyValuesInInverseDefinition) {
            await this.core.dependencies.getStateVariableDependencyValues({
                component,
                stateVariable,
                consumeChanges: true,
            });
        }

        if (inverseResult.sendDiagnostics) {
            for (const diagnostic of inverseResult.sendDiagnostics) {
                this.core.addDiagnostic({
                    position: component.position,
                    sourceDoc: component.sourceDoc,
                    ...diagnostic,
                });
            }
        }

        if (!inverseResult.success) {
            // console.log(`Changing ${stateVariable} of ${component.componentIdx} did not succeed.`);
            return;
        }

        if (inverseResult.entriesCarried) {
            // the writes below carry these entries (`_carrying`)
            this._carrying.push({
                ...inverseResult.entriesCarried,
                componentIdx: component.componentIdx,
                depth: this._writePath.length - 1,
            });
        }

        // console.log("inverseResult");
        // console.log(inverseResult);

        let combinedInstructions: any[] = [];

        let arrayInstructionInProgress: any;

        for (let newInstruction of inverseResult.instructions) {
            let foundArrayInstruction = false;

            if (newInstruction.setDependency) {
                let dependencyName = newInstruction.setDependency;

                let dep =
                    this.core.dependencies.downstreamDependencies[
                        component.componentIdx
                    ][stateVariable][dependencyName];
                if (
                    ["stateVariable", "parentStateVariable"].includes(
                        dep.dependencyType,
                    ) &&
                    dep.downstreamComponentIndices.length === 1
                ) {
                    let dComponentIdx = dep.downstreamComponentIndices[0];
                    let dVarName =
                        dep.mappedDownstreamVariableNamesByComponent[0][0];

                    let depStateVarObj =
                        this.core._components[dComponentIdx].state[dVarName];

                    if (
                        (depStateVarObj.isArrayEntry ||
                            depStateVarObj.isArray) &&
                        !depStateVarObj.doNotCombineInverseArrayInstructions
                    ) {
                        let arrayStateVariable = depStateVarObj.isArrayEntry
                            ? depStateVarObj.arrayStateVariable
                            : dVarName;

                        if (
                            arrayInstructionInProgress &&
                            !(
                                arrayInstructionInProgress.componentIdx ===
                                    dComponentIdx &&
                                arrayInstructionInProgress.stateVariable ===
                                    arrayStateVariable &&
                                arrayInstructionInProgress.shadowedVariable ===
                                    newInstruction.shadowedVariable &&
                                arrayInstructionInProgress.treatAsInitialChange ===
                                    newInstruction.treatAsInitialChange
                            )
                        ) {
                            // arrayInstructionInProgress didn't match,
                            // so add it to combined instructions
                            combinedInstructions.push(
                                arrayInstructionInProgress,
                            );
                            arrayInstructionInProgress = undefined;
                        }

                        // haven't implemented combining when have additional dependency values
                        if (!(
                            newInstruction.additionalDependencyValues ||
                            depStateVarObj.basedOnArrayKeyStateVariables
                        )) {
                            foundArrayInstruction = true;

                            if (!arrayInstructionInProgress) {
                                arrayInstructionInProgress = {
                                    combinedArray: true,
                                    componentIdx: dComponentIdx,
                                    stateVariable: arrayStateVariable,
                                    shadowedVariable:
                                        newInstruction.shadowedVariable,
                                    treatAsInitialChange:
                                        newInstruction.treatAsInitialChange,
                                    desiredValue: {},
                                };
                            }

                            if (depStateVarObj.isArrayEntry) {
                                let arrayKeys = await depStateVarObj.arrayKeys;

                                if (arrayKeys.length === 0) {
                                    // To allow for the possibility of setting array components
                                    // that don't yet exist, we recompute the array keys
                                    // under the scenario that we ignore the array size.
                                    // Unless allowExtraArrayKeysInInverse is set, any extra keys will be
                                    // filtered out, so add them only in this case.
                                    let depArrayStateVarObj =
                                        this.core._components[dComponentIdx]
                                            .state[arrayStateVariable];
                                    if (
                                        depArrayStateVarObj.allowExtraArrayKeysInInverse
                                    ) {
                                        arrayKeys =
                                            depArrayStateVarObj.getArrayKeysFromVarName(
                                                {
                                                    arrayEntryPrefix:
                                                        depStateVarObj.entryPrefix,
                                                    varEnding:
                                                        depStateVarObj.varEnding,
                                                    numDimensions:
                                                        depArrayStateVarObj.numDimensions,
                                                },
                                            );
                                    }
                                }

                                if (arrayKeys.length === 1) {
                                    arrayInstructionInProgress.desiredValue[
                                        arrayKeys[0]
                                    ] = newInstruction.desiredValue;
                                } else {
                                    for (let [
                                        ind,
                                        arrayKey,
                                    ] of arrayKeys.entries()) {
                                        arrayInstructionInProgress.desiredValue[
                                            arrayKey
                                        ] = newInstruction.desiredValue[ind];
                                    }
                                }
                            } else {
                                if (
                                    depStateVarObj.numDimensions === 1 ||
                                    !Array.isArray(newInstruction.desiredValue)
                                ) {
                                    if (
                                        typeof newInstruction.desiredValue ===
                                            "object" &&
                                        !(
                                            newInstruction.desiredValue instanceof
                                            me.class
                                        )
                                    ) {
                                        Object.assign(
                                            arrayInstructionInProgress.desiredValue,
                                            newInstruction.desiredValue,
                                        );
                                    } else {
                                        // If the desired value isn't a non math-expression object,
                                        // then it is clearly not in the form {arrayKey:value}.
                                        // Since we don't have an arrayKey, just set the first array key in the array.
                                        let firstArrayKey = Array(
                                            depStateVarObj.numDimensions,
                                        )
                                            .fill("0")
                                            .join(",");
                                        arrayInstructionInProgress.desiredValue[
                                            firstArrayKey
                                        ] = newInstruction.desiredValue;
                                    }
                                } else {
                                    // need to convert multidimensional array (newInstruction.desiredValue)
                                    // to an object with multidimesional arrayKeys
                                    // where each array key is a concatenation of the array indices, joined by commas
                                    Object.assign(
                                        arrayInstructionInProgress.desiredValue,
                                        convertMultidimensionalArrayToKeyedObject(
                                            newInstruction.desiredValue,
                                            depStateVarObj.numDimensions,
                                        ),
                                    );
                                }
                            }
                        }
                    }
                }
            }

            if (!foundArrayInstruction) {
                if (arrayInstructionInProgress) {
                    combinedInstructions.push(arrayInstructionInProgress);
                    arrayInstructionInProgress = undefined;
                }
                combinedInstructions.push(newInstruction);
            }
        }

        if (arrayInstructionInProgress) {
            combinedInstructions.push(arrayInstructionInProgress);
            arrayInstructionInProgress = undefined;
        }

        for (let newInstruction of combinedInstructions) {
            if (newInstruction.setEssentialValue) {
                if (
                    !allStateVariablesAffected.includes(
                        newInstruction.setEssentialValue,
                    )
                ) {
                    let foundArrayMatch = false;
                    if (stateVarObj.isArrayEntry) {
                        let arrayStateVariables = [
                            stateVarObj.arrayStateVariable,
                        ];
                        if (stateVarObj.additionalStateVariablesDefined) {
                            for (let vName of stateVarObj.additionalStateVariablesDefined) {
                                let sObj = component.state[vName];
                                if (sObj.isArrayEntry) {
                                    arrayStateVariables.push(
                                        sObj.arrayStateVariable,
                                    );
                                }
                            }
                        }
                        foundArrayMatch = arrayStateVariables.includes(
                            newInstruction.setEssentialValue,
                        );
                    }
                    if (!foundArrayMatch) {
                        throw Error(
                            `Invalid inverse definition of ${stateVariable} of ${component.componentIdx}: specified changing value of ${newInstruction.setEssentialValue}, which is not a state variable defined with ${stateVariable}.`,
                        );
                    }
                }

                if (
                    !component.state[newInstruction.setEssentialValue]
                        .hasEssential
                ) {
                    throw Error(
                        `Invalid inverse definition of ${stateVariable} of ${component.componentIdx}: can't set essential value of ${newInstruction.setEssentialValue} if it is does not have an essential value.`,
                    );
                }

                if (!("value" in newInstruction)) {
                    throw Error(
                        `Invalid inverse definition of ${stateVariable} of ${component.componentIdx}: setEssentialValue must specify a value`,
                    );
                }

                let value = newInstruction.value;

                if (value instanceof me.class) {
                    let result = await preprocessMathInverseDefinition({
                        desiredValue: value,
                        stateValues: component.stateValues,
                        variableName: newInstruction.setEssentialValue,
                        workspace: stateVariableWorkspace,
                    });
                    value = result.desiredValue;
                }

                if (
                    component.state[newInstruction.setEssentialValue]
                        .notFromReferenceSource
                ) {
                    // The essential value of an attribute a reference does
                    // not take from its source (`fixed`) is kept in sync
                    // between a component and the components inside copies
                    // of it, but not given to the references to it
                    // (`isReferenceShadow`), as for them it would decide
                    // over where they sit.
                    let baseComponent = component;
                    while (
                        baseComponent.shadows &&
                        baseComponent.shadows.propVariable === undefined &&
                        !isReferenceShadow(baseComponent)
                    ) {
                        baseComponent =
                            this.core._components[
                                baseComponent.shadows.componentIdx
                            ];
                    }
                    this.calculateEssentialVariableChanges({
                        component: baseComponent,
                        varName: newInstruction.setEssentialValue,
                        value,
                        newStateVariableValues,
                        onlyInsideCopies: true,
                    });
                } else if (
                    component.state[newInstruction.setEssentialValue]
                        .doNotShadowEssential ||
                    component.state[newInstruction.setEssentialValue]
                        .shadowVariable
                ) {
                    // Note: if shadow state variable, then we don't shadow essential
                    // as the shadowed state variables will not use the essential value

                    this.calculateEssentialVariableChanges({
                        component,
                        varName: newInstruction.setEssentialValue,
                        value,
                        newStateVariableValues,
                        recurseToShadows: false,
                    });
                } else {
                    // For setting essential value, we keep the values for all
                    // shadowed components in sync.
                    // We find the original component and the recurse on all the components
                    // that shadow it.
                    // Don't include shadows due to propVariable
                    // unless it is a plain copy marked as returning the same type
                    let baseComponent = component;
                    while (
                        baseComponent.shadows &&
                        (baseComponent.shadows.propVariable === undefined ||
                            (baseComponent.doenetAttributes.fromImplicitProp &&
                                this.core._components[
                                    baseComponent.shadows.componentIdx
                                ].constructor.implicitPropReturnsSameType))
                    ) {
                        baseComponent =
                            this.core._components[
                                baseComponent.shadows.componentIdx
                            ];

                        // if any of the shadow sources are fixed, reject this change
                        if (
                            !instruction.overrideFixed &&
                            !stateVarObj.ignoreFixed &&
                            (await baseComponent.stateValues.fixed)
                        ) {
                            this.refuseChange(
                                baseComponent.componentIdx,
                                stateVariable,
                                "fixed",
                                `Changing ${stateVariable} of ${baseComponent.componentIdx} did not succeed because fixed is true.`,
                            );
                            return;
                        }

                        // if any of the shadow sources of a location are fixLocation, reject this change
                        if (
                            !instruction.overrideFixed &&
                            stateVarObj.isLocation &&
                            (await baseComponent.stateValues.fixLocation)
                        ) {
                            this.refuseChange(
                                baseComponent.componentIdx,
                                stateVariable,
                                "fixLocation",
                                `Changing ${stateVariable} of ${baseComponent.componentIdx} did not succeed because fixLocation is true.`,
                            );
                            return;
                        }
                    }

                    this.calculateEssentialVariableChanges({
                        component: baseComponent,
                        varName: newInstruction.setEssentialValue,
                        value,
                        newStateVariableValues,
                    });
                }
            } else if (newInstruction.setDependency) {
                let dependencyName = newInstruction.setDependency;

                let dep =
                    this.core.dependencies.downstreamDependencies[
                        component.componentIdx
                    ][stateVariable][dependencyName];

                if (dep.dependencyType === "child") {
                    if (newInstruction.childIndex === undefined) {
                        newInstruction.childIndex = 0;
                    }
                    if (newInstruction.variableIndex === undefined) {
                        newInstruction.variableIndex = 0;
                    }

                    let childInd = newInstruction.childIndex;

                    // With a list component among the children, child `k` of
                    // the dependency's value is counted after the list was
                    // expanded into its entries (`expandListChildren`).
                    const childSource = dep.expandedChildSources?.[childInd];
                    if (childSource?.primitiveInd !== undefined) {
                        childInd = childSource.primitiveInd;
                    }

                    if (
                        childSource?.primitiveInd === undefined &&
                        childSource !== undefined
                    ) {
                        // A list entry writes to the list's array, at the
                        // entry's index; any other child as below.
                        const downstreamInd = childSource.downstreamInd;
                        const cIdx =
                            dep.downstreamComponentIndices[downstreamInd];
                        const varName =
                            dep.mappedDownstreamVariableNamesByComponent[
                                downstreamInd
                            ][newInstruction.variableIndex];
                        if (cIdx == undefined || !varName) {
                            throw Error(
                                `Invalid inverse definition of ${stateVariable} of ${component.componentIdx}: ${dependencyName} child of index ${newInstruction.childIndex} does not exist.`,
                            );
                        }
                        let value = newInstruction.desiredValue;
                        const list = this.core._components[cIdx];
                        if (
                            childSource.entryIndex !== undefined &&
                            (list.state[varName]?.isArray ||
                                list.constructor.listPerEntryVariables.includes(
                                    varName,
                                ))
                        ) {
                            // An array of the list, or a variable holding a
                            // plain array of one value per entry, is written
                            // at the entry alone.
                            value = { [childSource.entryIndex]: value };
                        }
                        await this._recurseInto({
                            inst: {
                                componentIdx: cIdx,
                                stateVariable: varName,
                                value,
                                overrideFixed: instruction.overrideFixed,
                            },
                            newInstruction,
                            workspace,
                            newStateVariableValues,
                        });
                    } else if (dep.downstreamPrimitives[childInd] !== null) {
                        // have a primitive child
                        // if desiredValue is same type of primitive, set it as a state variable

                        // TODO: how to address case if string index could change

                        if (
                            typeof newInstruction.desiredValue ===
                            typeof dep.downstreamPrimitives[childInd]
                        ) {
                            let parent = this.core._components[dep.parentIdx];

                            let activeChildInd =
                                dep.activeChildrenIndices[childInd];

                            // TODO: if child is a replacement of a composite, determine what to do
                            if (parent.compositeReplacementActiveRange) {
                                for (let compositeObj of parent.compositeReplacementActiveRange) {
                                    if (
                                        compositeObj.firstInd <=
                                            activeChildInd &&
                                        compositeObj.lastInd >= activeChildInd
                                    ) {
                                        throw Error(
                                            `Need to implement changing primitive replacements from composite (parent ${parent.componentIdx}, activeChildInd ${activeChildInd})`,
                                        );
                                    }
                                }
                            }

                            const definingInd = definingIndexOfActiveChild(
                                parent,
                                activeChildInd,
                            );

                            // For primitive children, we keep the values for all
                            // shadowed parents in sync.
                            // We find the original parent and the recurse on all the parents
                            // that shadow it
                            let baseParent = parent;
                            while (
                                baseParent.shadows &&
                                baseParent.shadows.propVariable === undefined
                            ) {
                                baseParent =
                                    this.core._components[
                                        baseParent.shadows.componentIdx
                                    ];
                            }

                            let markToIgnoreForParent;

                            if (newInstruction.ignoreChildChangeForComponent) {
                                markToIgnoreForParent = parent.componentIdx;
                            }

                            this.calculatePrimitiveChildChanges({
                                parent: baseParent,
                                definingInd,
                                newValue: newInstruction.desiredValue,
                                newStateVariableValues,
                                markToIgnoreForParent,
                            });
                        }
                    } else {
                        // find downstream ind of childInd

                        let downstreamInd =
                            dep.downstreamPrimitives
                                .slice(0, childInd + 1)
                                .filter((x: unknown) => !x).length - 1;

                        let cIdx =
                            dep.downstreamComponentIndices[downstreamInd];
                        if (cIdx == undefined) {
                            throw Error(
                                `Invalid inverse definition of ${stateVariable} of ${component.componentIdx}: ${dependencyName} child of index ${newInstruction.childIndex} does not exist.`,
                            );
                        }
                        // `childIndex` counts the primitive children too;
                        // the variables are by downstream component.
                        let varName = (dep
                            .mappedDownstreamVariableNamesByComponent?.[
                            downstreamInd
                        ] ?? dep.originalDownstreamVariableNames)[
                            newInstruction.variableIndex
                        ];
                        if (!varName) {
                            throw Error(
                                `Invalid inverse definition of ${stateVariable} of ${component.componentIdx}: ${dependencyName} variable of index ${newInstruction.variableIndex} does not exist.`,
                            );
                        }
                        await this._recurseInto({
                            inst: {
                                componentIdx: cIdx,
                                stateVariable: varName,
                                value: newInstruction.desiredValue,
                                overrideFixed: instruction.overrideFixed,
                                arrayKey: newInstruction.arrayKey,
                            },
                            newInstruction,
                            workspace,
                            newStateVariableValues,
                        });
                    }
                } else if (
                    [
                        "attributeComponent",
                        "shadowSource",
                        "adapterSource",
                        "targetComponent",
                    ].includes(dep.dependencyType)
                ) {
                    let cIdx = dep.downstreamComponentIndices[0];
                    let varName =
                        dep.mappedDownstreamVariableNamesByComponent[0][
                            newInstruction.variableIndex
                        ];
                    if (!varName) {
                        throw Error(
                            `Invalid inverse definition of ${stateVariable} of ${component.componentIdx}: ${dependencyName} variable of index ${newInstruction.variableIndex} does not exist.`,
                        );
                    }
                    // A literal attribute (`literalAttribute.ts`) is written
                    // as an entry of its owner's `literalAttributeWrites`,
                    // unless the attribute component it stands for would
                    // have ignored the value.
                    const literal = dep.literal;
                    const literalValue = literal
                        ? literalWriteValue(
                              literal,
                              newInstruction.desiredValue,
                              dep.literalCurrentValue,
                          )
                        : undefined;
                    if (literal && literalValue === undefined) {
                        continue;
                    }
                    await this._recurseInto({
                        inst: {
                            componentIdx: cIdx,
                            stateVariable: varName,
                            value: literal
                                ? { [literal.name]: literalValue }
                                : newInstruction.desiredValue,
                            overrideFixed:
                                instruction.overrideFixed ||
                                (literal && dep.literalIgnoresFixed),
                            arrayKey: newInstruction.arrayKey,
                        },
                        newInstruction,
                        workspace,
                        newStateVariableValues,
                    });
                } else if (
                    [
                        "stateVariable",
                        // read through a path, as a repeat made a list reads
                        // a coordinate of an entry (`$l[2][1]`)
                        "stateVariableFromUnresolvedPath",
                        "parentStateVariable",
                        "adapterSourceStateVariable",
                        "sourceCompositeStateVariable",
                        "shadowSourceStateVariable",
                    ].includes(dep.dependencyType) &&
                    dep.downstreamComponentIndices.length === 1
                ) {
                    let dComponentIdx = dep.downstreamComponentIndices[0];
                    let dVarName =
                        dep.mappedDownstreamVariableNamesByComponent[0][0];

                    let inst: any = {
                        componentIdx: dComponentIdx,
                        stateVariable: dVarName,
                        value: newInstruction.desiredValue,
                        overrideFixed: instruction.overrideFixed,
                        shadowedVariable: newInstruction.shadowedVariable,
                    };
                    if (newInstruction.additionalDependencyValues) {
                        // it is possible to simultaneously set the values of multiple
                        // component state variables, if they share a definition
                        // i.e. are in additionalStateVariablesDefined

                        let stateVarObj =
                            this.core._components[dComponentIdx].state[
                                dVarName
                            ];
                        for (let dependencyName2 in newInstruction.additionalDependencyValues) {
                            let dep2 =
                                this.core.dependencies.downstreamDependencies[
                                    component.componentIdx
                                ][stateVariable][dependencyName2];
                            if (!(
                                [
                                    "stateVariable",
                                    "parentStateVariable",
                                ].includes(dep2.dependencyType) &&
                                dep2.downstreamComponentIndices.length === 1
                            )) {
                                reportInternalError(
                                    `Can't simultaneously set additional dependency value ${dependencyName2} if it isn't a state variable`,
                                );
                                continue;
                            }

                            let varName2 =
                                dep2
                                    .mappedDownstreamVariableNamesByComponent[0][0];
                            if (
                                dep2.downstreamComponentIndices[0] !==
                                    dComponentIdx ||
                                !stateVarObj.additionalStateVariablesDefined.includes(
                                    varName2,
                                )
                            ) {
                                reportInternalError(
                                    `Can't simultaneously set additional dependency value ${dependencyName2} if it doesn't correspond to additional state variable defined of ${dependencyName}'s state variable`,
                                );
                                continue;
                            }
                            if (!inst.additionalStateVariableValues) {
                                inst.additionalStateVariableValues = {};
                            }
                            inst.additionalStateVariableValues[varName2] =
                                newInstruction.additionalDependencyValues[
                                    dependencyName2
                                ];
                        }
                    }
                    await this._recurseInto({
                        inst,
                        newInstruction,
                        workspace,
                        newStateVariableValues,
                    });
                } else {
                    throw Error(
                        `unimplemented dependency type ${dep.dependencyType} in requestComponentChanges`,
                    );
                }
            } else if (newInstruction.combinedArray) {
                await this._recurseInto({
                    inst: {
                        componentIdx: newInstruction.componentIdx,
                        stateVariable: newInstruction.stateVariable,
                        value: newInstruction.desiredValue,
                        overrideFixed: instruction.overrideFixed,
                        shadowedVariable: newInstruction.shadowedVariable,
                    },
                    newInstruction,
                    workspace,
                    newStateVariableValues,
                });
            } else {
                throw Error(
                    `Unrecognized instruction in inverse definition of ${stateVariable} of ${component.componentIdx}: keys [${Object.keys(newInstruction).join(", ")}]`,
                );
            }
        }

        return;
    }

    calculateEssentialVariableChanges({
        component,
        varName,
        value,
        newStateVariableValues,
        recurseToShadows = true,
        onlyInsideCopies = false,
    }: {
        component: ComponentInstance;
        varName: string;
        value: any;
        newStateVariableValues: NewStateVariableValues;
        recurseToShadows?: boolean;
        onlyInsideCopies?: boolean;
    }) {
        if (!newStateVariableValues[component.componentIdx]) {
            newStateVariableValues[component.componentIdx] = {};
        }

        if (component.state[varName].isArray) {
            if (!newStateVariableValues[component.componentIdx][varName]) {
                // include key mergeObject to let external functions
                // know that new attributes of the object
                // should be merged into the old object
                newStateVariableValues[component.componentIdx][varName] = {
                    mergeObject: true,
                };
            }

            const written =
                newStateVariableValues[component.componentIdx][varName];
            for (const key in value) {
                if (key !== "mergeObject") {
                    this._noteWrite({
                        newStateVariableValues,
                        place: `${component.componentIdx}|${varName}|${key}`,
                        value: value[key],
                    });
                }
            }
            Object.assign(written, value);
        } else {
            const written = newStateVariableValues[component.componentIdx];
            this._noteWrite({
                newStateVariableValues,
                place: `${component.componentIdx}|${varName}`,
                value,
            });
            written[varName] = value;
        }

        if (recurseToShadows && component.shadowedBy) {
            for (let shadow of component.shadowedBy) {
                // A shadow without the variable has nothing to keep in step:
                // one a component has for an attribute it holds itself
                // (`expressionAttribute.js`), which a linked copy reads from
                // its source rather than holds.
                if (!(varName in shadow.state)) {
                    continue;
                }
                // Don't include shadows due to propVariable
                // unless it is a plain copy marked as returning the same type
                // (with `onlyInsideCopies`, only components inside copies)
                if (onlyInsideCopies) {
                    if (
                        shadow.shadows!.propVariable === undefined &&
                        !isReferenceShadow(shadow)
                    ) {
                        this.calculateEssentialVariableChanges({
                            component: shadow,
                            varName,
                            value,
                            newStateVariableValues,
                            onlyInsideCopies,
                        });
                    }
                } else if (
                    shadow.shadows!.propVariable === undefined ||
                    (shadow.doenetAttributes.fromImplicitProp &&
                        component.constructor.implicitPropReturnsSameType)
                ) {
                    this.calculateEssentialVariableChanges({
                        component: shadow,
                        varName,
                        value,
                        newStateVariableValues,
                    });
                }
            }
        }
    }

    calculatePrimitiveChildChanges({
        parent,
        definingInd,
        newValue,
        newStateVariableValues,
        markToIgnoreForParent,
    }: {
        parent: ComponentInstance;
        definingInd: number;
        newValue: any;
        newStateVariableValues: NewStateVariableValues;
        markToIgnoreForParent?: ComponentIdx;
    }) {
        if (!newStateVariableValues[parent.componentIdx]) {
            newStateVariableValues[parent.componentIdx] = {};
        }
        const key =
            parent.componentIdx === markToIgnoreForParent
                ? `__def_primitive_ignore_${definingInd}`
                : `__def_primitive_${definingInd}`;
        this._noteWrite({
            newStateVariableValues,
            place: `${parent.componentIdx}|${key}`,
            value: newValue,
        });
        newStateVariableValues[parent.componentIdx][key] = newValue;

        if (parent.shadowedBy) {
            for (let shadow of parent.shadowedBy) {
                if (shadow.shadows!.propVariable === undefined) {
                    this.calculatePrimitiveChildChanges({
                        parent: shadow,
                        definingInd,
                        newValue,
                        newStateVariableValues,
                        markToIgnoreForParent,
                    });
                }
            }
        }
    }

    /**
     * Merge `value` for a state variable into the `cumulativeStateVariableChanges`
     * bag at `[stateId][varName]`. If the existing entry is an object with
     * `mergeObject = true`, attributes are `Object.assign`ed in (rather than
     * replacing the whole entry). Function values inside `value` are stripped
     * via `removeFunctionsMathExpressionClass` before write.
     *
     * Lazily creates `cumulativeStateVariableChanges[stateId]` if absent.
     *
     * Records the `componentType` of the component with `stateId` too
     * (`__componentTypes`), so a reload applies what was saved only to a
     * component of the type it was saved from
     * (`checkForStateVariablesUpdatesForNewComponent`). A component of
     * another type that has the `stateId` now starts the entry afresh.
     */
    mergeIntoCumulative(stateId: string, varName: string, value: any): void {
        const cumulative = this.core.cumulativeStateVariableChanges;
        if (this._tentative && !this._tentative.cumulative.has(stateId)) {
            this._tentative.cumulative.set(stateId, {
                had: stateId in cumulative,
                entry: copyOfCumulativeEntry(cumulative[stateId]),
                componentType: cumulative.__componentTypes?.[stateId],
            });
        }
        const component =
            this.core._components?.[this.core.componentIdxByStateId?.[stateId]];
        if (component?.stateId === stateId) {
            const types = (cumulative.__componentTypes ??= {});
            if (
                types[stateId] !== undefined &&
                types[stateId] !== component.componentType
            ) {
                delete cumulative[stateId];
            }
            types[stateId] = component.componentType;
        }
        if (!cumulative[stateId]) {
            cumulative[stateId] = {};
        }
        const cumValues = cumulative[stateId][varName];
        const incoming = removeFunctionsMathExpressionClass(value);

        if (
            typeof cumValues === "object" &&
            cumValues !== null &&
            cumValues.mergeObject
        ) {
            Object.assign(cumValues, incoming);
        } else {
            cumulative[stateId][varName] = incoming;
        }
    }

    /**
     * Resolve `instruction.valueOfStateVariable` to its current value on
     * `component`: substitute aliases, look up the resolved state-variable
     * object, and `await` its `.value` getter. Throws a uniform
     * "value of state variable not found" error if the alias resolves to
     * a name that doesn't exist on the component's state.
     */
    async _resolveValueOfStateVariable(
        instruction: any,
        component: any,
    ): Promise<any> {
        const otherStateVariable = this.core.substituteAliases({
            stateVariables: [instruction.valueOfStateVariable],
            componentClass: component.constructor,
        })[0];
        const sObj = component.state[otherStateVariable];
        if (!sObj) {
            throw Error(
                `Invalid instruction to change ${instruction.stateVariable} of ${instruction.componentIdx}, value of state variable ${instruction.valueOfStateVariable} not found.`,
            );
        }
        return await sObj.value;
    }

    /**
     * Forward an inverse-definition recursion: invoke
     * `requestComponentChanges` with the prepared `inst` instruction,
     * propagating `treatAsInitialChange` from `newInstruction` and threading
     * the same `workspace` / `newStateVariableValues` bags through.
     */
    async _recurseInto({
        inst,
        newInstruction,
        workspace,
        newStateVariableValues,
    }: {
        inst: any;
        newInstruction: any;
        workspace: any;
        newStateVariableValues: any;
    }) {
        await this.requestComponentChanges({
            instruction: inst,
            initialChange: newInstruction.treatAsInitialChange === true,
            workspace,
            newStateVariableValues,
        });
    }
}

/**
 * Whether writing the math expression `value` over `numKeys` keys of the
 * location array `arrayStateVarObj` (a point's or vector's coordinates, one
 * vertex of a polygon, one point of a line) would give the object another
 * dimension. An edit can't (INTERACTION-1.1, D85 item 6): it snaps back, rather than
 * keeping the first coordinates or leaving the last ones as they were.
 */
function changesDimension(arrayStateVarObj: any, value: any, numKeys: number) {
    return (
        Boolean(arrayStateVarObj?.isLocation) &&
        numCoordinatesOf(value) !== numKeys
    );
}

/**
 * The math expression `value` written to the location array
 * `arrayStateVarObj` as the coordinates it evaluates to (`$V+(1,1)`,
 * `2(3,4)`, #2775), as the object's own coordinates are counted; `value`
 * itself for another array.
 */
function locationValue(arrayStateVarObj: any, value: any) {
    return arrayStateVarObj?.isLocation ? coordinatesValueOf(value) : value;
}

/**
 * Distribute the math expression `value` over `arrayKeys`, producing the
 * array-key-keyed object an array state variable's inverse definition expects.
 *
 * A single key takes the expression whole, so that a size-one array accepts
 * the same value its lone entry would; otherwise each key gets the
 * corresponding component of the expression.
 */
function spreadMathOverArrayKeys(
    value: any,
    arrayKeys: string[],
): Record<string, any> {
    if (arrayKeys.length === 1) {
        return { [arrayKeys[0]]: value };
    }

    const desiredValuesForArray: Record<string, any> = {};
    for (let [ind, arrayKey] of arrayKeys.entries()) {
        // `getComponent` yields `undefined` when the expression has no such
        // component — it is shorter than the array, is not a container at all,
        // or is not an expression at all — and we leave the slot unset so the
        // inverse definition keeps the current value for that key.
        //
        // This used to be a try/catch around `value.get_component(ind)`, reading
        // the throw as "no component". `me` still throws for both of those
        // cases, so the seam's `getComponent` is that try/catch, written once
        // and expressed as a value instead of as control flow.
        //
        // An `UNSPECIFIED_COMPONENT` marker is skipped for the same reason: it
        // is a component the producing inverse definition deliberately left
        // alone, and it reaches here as a symbol only because a hole cannot
        // survive the engine's JSON round trip.
        const component = getComponent(value, ind);
        if (!isUnspecifiedComponentValue(component)) {
            desiredValuesForArray[arrayKey] = component;
        }
    }
    return desiredValuesForArray;
}

/**
 * Flatten a multidimensional `array` of depth `nDim` into an object whose
 * keys are comma-joined indices (e.g. `"0,1"` for `array[0][1]`) and whose
 * values are the leaf entries. Used by `requestComponentChanges` to feed
 * a multidimensional desired-value into the array-keyed
 * `arrayInstructionInProgress.desiredValue` shape.
 */
function convertMultidimensionalArrayToKeyedObject(
    array: any,
    nDim: number,
): Record<string, any> {
    if (nDim === 1) {
        return Object.assign({}, array);
    }
    let newObj: Record<string, any> = {};
    for (let ind in array) {
        let subObj = convertMultidimensionalArrayToKeyedObject(
            array[ind],
            nDim - 1,
        );
        for (let key in subObj) {
            newObj[`${ind},${key}`] = subObj[key];
        }
    }
    return newObj;
}

/**
 * The index of `arrayKey` in an array of size `arraySize`, if it names a
 * single entry of the array that falls outside that size.
 *
 * A key with fewer indices than the array has dimensions names a sub-array,
 * and a key that is not made of non-negative integers names no entry; for
 * either, `undefined` is returned, and `setArrayValue` decides what to do
 * with it.
 */
function indexPastArraySize({
    stateVarObj,
    arrayKey,
    arraySize,
}: {
    stateVarObj: any;
    arrayKey: string;
    arraySize: number[];
}): number[] | undefined {
    const keyIndex = stateVarObj.keyToIndex(arrayKey);
    const index: number[] = Array.isArray(keyIndex) ? keyIndex : [keyIndex];
    if (
        index.length !== stateVarObj.numDimensions ||
        !index.every((ind) => Number.isInteger(ind) && ind >= 0)
    ) {
        return undefined;
    }
    if (index.every((ind, dim) => ind < (arraySize[dim] ?? 0))) {
        return undefined;
    }
    return index;
}

/**
 * Set the entry of the nested array `arrayValues` at `index` to `value`,
 * making any sub-array on the way that is not there yet.
 */
function setNestedArrayValue(arrayValues: any[], index: number[], value: any) {
    let drillDown = arrayValues;
    for (const ind of index.slice(0, -1)) {
        if (!Array.isArray(drillDown[ind])) {
            drillDown[ind] = [];
        }
        drillDown = drillDown[ind];
    }
    drillDown[index[index.length - 1]] = value;
}

/**
 * Before a write replaces the primitive defining child `childInd` of `comp`
 * (dragging `<point>(1,2)</point>` rewrites its text), keep the child as
 * authored, the first time only. A `copy` of `comp` takes it, as it carries
 * no reader state (`withoutReaderState` in `BaseComponent.serialize`, D33).
 */
function recordAuthoredPrimitiveChild(comp: any, childInd: number) {
    comp.authoredPrimitiveChildren ??= {};
    if (!(childInd in comp.authoredPrimitiveChildren)) {
        comp.authoredPrimitiveChildren[childInd] =
            comp.definingChildren[childInd];
    }
}

/**
 * The index among `parent`'s defining children of its active child
 * `activeChildInd`, a primitive that is not a composite's replacement: the
 * replacements of the composites before it are counted as their composite.
 */
function definingIndexOfActiveChild(parent: any, activeChildInd: number) {
    let definingInd = activeChildInd;
    for (const compositeObj of parent.compositeReplacementActiveRange ?? []) {
        if (compositeObj.lastInd < definingInd) {
            definingInd -= compositeObj.lastInd - compositeObj.firstInd;
        }
    }
    return definingInd;
}

/**
 * A write to the primitive defining child `definingInd` of `comp` that its
 * parent is told to ignore (`ignoreChildChangeForComponent`: the parent has
 * already taken the value, as a `<math>` typed into has) leaves its children
 * unprocessed, so neither its active child nor what its child dependencies
 * (`childDependencies`) hold of it is rebuilt from it. Replace both, or the
 * parent reads the old text again once it reads its children again for
 * another reason: `<math>(<sequence length="$n"/>, x)</math>` typed to end
 * in `y` went back to `x` when `n` changed (INTERACTION-1.1).
 */
function replacePrimitiveActiveChild(
    comp: any,
    definingInd: number,
    newValue: any,
    childDependencies: any[],
) {
    const oldValue = comp.definingChildren[definingInd];
    const activeChildren: any[] | undefined = comp.activeChildren;
    if (!activeChildren) {
        return;
    }
    const activeInd = [...activeChildren.keys()].find(
        (ind) =>
            typeof activeChildren[ind] !== "object" &&
            activeChildren[ind] === oldValue &&
            !(comp.compositeReplacementActiveRange ?? []).some(
                (compositeObj: any) =>
                    compositeObj.firstInd <= ind && compositeObj.lastInd >= ind,
            ) &&
            definingIndexOfActiveChild(comp, ind) === definingInd,
    );
    if (activeInd === undefined) {
        return;
    }
    activeChildren[activeInd] = newValue;
    for (const dep of childDependencies) {
        const pos = dep.activeChildrenIndices?.indexOf(activeInd) ?? -1;
        if (pos !== -1 && dep.downstreamPrimitives?.[pos] === oldValue) {
            dep.downstreamPrimitives[pos] = newValue;
            if (dep.previousDownstreamPrimitives?.[pos] === oldValue) {
                dep.previousDownstreamPrimitives[pos] = newValue;
            }
        }
    }
}
