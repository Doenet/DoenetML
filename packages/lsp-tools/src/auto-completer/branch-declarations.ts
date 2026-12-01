/**
 * Names declared in the branches of a branch container, as seen from outside
 * it (D13, D22; issue #2455).
 *
 * A `<conditionalContent>` shows one of its `<case>`s or its `<else>`, and a
 * `<select>` that picks one shows one of its `<option>`s. The names declared
 * in those branches are visible outside the container, as a `<group>`'s are,
 * and the same name declared in several branches is not ambiguous, since
 * only one branch is active. The core resolver records such a name as the
 * container's branches (`Ref::Branches` in
 * `lib-doenetml-core/src/dast/ref_resolve/`), so resolving `$x` from outside
 * returns the container with `x` left unresolved, as for `$cc.x`.
 *
 * Whether the name then resolves is decided at load by the every-branch,
 * same-tag rule (`branchDeclaration` in
 * `doenetml-worker-javascript/src/utils/dast/typeChangeAtLoad.ts`): every
 * branch must declare it, once, with the same tag, and collections with
 * the same item type, whatever their tags (D74's amendment). Otherwise it
 * is an error (D74): `doenet-e0093` when a branch lacks it or
 * `doenet-e0094` when the tags or item types differ. This module mirrors
 * that rule on the raw DAST the language server has, so autocomplete offers
 * the names that resolve (leaving out collections of different tags whose
 * item types it can't read from what is written).
 *
 * The mirror is deliberately conservative: anything the language server
 * cannot decide from the DoenetML as written (a branch written with `copy`
 * or `extend`, a container written with them, a name declared twice in one
 * branch) is treated as not resolving, since offering a reference the
 * runtime then reports is worse than leaving one out.
 */

import type { DastElement, DastNodes } from "@doenet/parser";
import {
    findAttributeKey,
    getElementAttributeValue,
} from "./dast-attribute-utils";

/** The kind of branches a branch container has. */
export type BranchKind = "case" | "option";

/**
 * The literal `name` of `element`, if it is written as plain text. Mirrors
 * `getElementNameAttributeValue` in `rust-resolver-adapter.ts`, which this
 * module cannot import without a cycle.
 */
function literalName(element: DastElement): string | null {
    const nameAttr = element.attributes?.name;
    if (
        nameAttr &&
        nameAttr.children?.length === 1 &&
        nameAttr.children[0].type === "text"
    ) {
        return nameAttr.children[0].value;
    }
    return null;
}

/** Whether `element` is written with `copy` or `extend`. */
export function isWrittenAsCopy(element: DastElement): boolean {
    return (
        findAttributeKey(element, "copy") !== undefined ||
        findAttributeKey(element, "extend") !== undefined
    );
}

/**
 * The kind of branch container `element` is, if any, mirroring the core's
 * `branch_container_kind` (`ref_resolve/resolve.rs`):
 *
 * - a `<conditionalContent>`, whose branches are its `<case>`s and `<else>`;
 * - a `<select>` that picks one, whose branches are its `<option>`s:
 *   `numToSelect` written as exactly `1` (trimmed), or left out on a select
 *   not written with `copy` or `extend` (a copy picks as many as what it
 *   copies).
 *
 * With `indexed`, for a name after an index into a select's picks
 * (`$s[2].x`), a `<select>` of any number of picks shows one option there,
 * as `branchKind` in `typeChangeAtLoad.ts` has it.
 *
 * Tags are matched exactly, as the core matches branches `case`, `else`
 * and `option` (`BranchContainerKind::is_branch`) and the containers
 * `conditionalContent` and `select`. The core also takes
 * `conditionalcontent`, but the runtime knows no component written so,
 * nor in any other case (`doenet-e0002`), and a reference into it names
 * nothing.
 */
export function branchContainerKind(
    element: DastElement,
    indexed = false,
): BranchKind | undefined {
    const tag = element.name;
    if (tag === "conditionalContent") {
        return "case";
    }
    if (tag !== "select") {
        return undefined;
    }
    if (indexed) {
        return "option";
    }
    if (findAttributeKey(element, "numToSelect") === undefined) {
        return isWrittenAsCopy(element) ? undefined : "option";
    }
    return getElementAttributeValue(element, "numToSelect") === "1"
        ? "option"
        : undefined;
}

/**
 * The children of each branch of `container`, or `undefined` when what a
 * branch holds cannot be read from the DoenetML as written: the container
 * or a branch is written with `copy` or `extend`.
 *
 * A `<conditionalContent>` with no `<case>` or `<else>` is, after its sugar
 * (`conditionalContentSugar` in the parser), one case holding all its
 * children.
 */
function branchesOf(
    container: DastElement,
    kind: BranchKind,
): DastNodes[][] | undefined {
    return branchesAndStrays(container, kind)?.branches;
}

/**
 * The children of each branch of `container` (`branchesOf`), and the
 * children written beside the branches (`strays`), which are not
 * branches. The runtime reports those as invalid (`doenet-w0107`) but
 * still lets a reference see a name in them, so a name they declare is
 * ambiguous with the branches' (`doenet-w0105`).
 */
function branchesAndStrays(
    container: DastElement,
    kind: BranchKind,
): { branches: DastNodes[][]; strays: DastNodes[] } | undefined {
    if (isWrittenAsCopy(container)) {
        return undefined;
    }
    const branchTags = kind === "case" ? ["case", "else"] : ["option"];
    const branches: DastNodes[][] = [];
    const strays: DastNodes[] = [];
    for (const child of container.children) {
        if (child.type !== "element") continue;
        if (!branchTags.includes(child.name)) {
            strays.push(child);
            continue;
        }
        if (isWrittenAsCopy(child)) {
            return undefined;
        }
        branches.push(child.children as DastNodes[]);
    }
    if (branches.length === 0 && kind === "case") {
        return { branches: [container.children as DastNodes[]], strays: [] };
    }
    return { branches, strays };
}

/**
 * What the components among `nodes` declare by `name`, where a reference
 * from outside them would see it (`visibleDeclarations` in
 * `typeChangeAtLoad.ts`): written there or in a component written there,
 * but not in a repeat or a `<select>`'s options (private, or decided as a
 * nested branch container), nor below a component with the name (which
 * hides any of that name in it). Each entry is one declaration, as the
 * declaring elements (several for a nested branch container, one per
 * branch), or `null` for a nested branch container whose branches do not
 * satisfy the rule.
 */
function visibleDeclarations(
    nodes: DastNodes[],
    name: string,
    found: (DastElement[] | null)[],
): void {
    for (const node of nodes) {
        if (node.type !== "element") continue;
        if (literalName(node) === name) {
            found.push([node]);
            continue;
        }
        if (branchContainerKind(node)) {
            const declared = branchDeclarations(node, [name]);
            if (declared !== "none") {
                found.push(declared);
            }
            continue;
        }
        const tag = node.name.toLowerCase();
        if (
            tag === "repeat" ||
            tag === "repeatforsequence" ||
            tag === "select" ||
            tag === "option"
        ) {
            continue;
        }
        visibleDeclarations(node.children as DastNodes[], name, found);
    }
}

/**
 * How many declarations of `name` a reference sees among `nodes` and their
 * descendants (`visibleDeclarations`): a branch container whose branches
 * declare it counts once. More than one makes a reference to it from
 * where all of `nodes` are visible ambiguous.
 */
export function countVisibleDeclarations(
    nodes: DastNodes[],
    name: string,
): number {
    const found: (DastElement[] | null)[] = [];
    visibleDeclarations(nodes, name, found);
    return found.length;
}

/**
 * The elements `nodes` declare by the path `names` (`$h.x` as
 * `["h", "x"]`), one per branch passed through, or `null` when they do not
 * declare it exactly once, or `"none"` when they do not declare
 * `names[0]` at all. `namesIndexed` says which of `names` are written with
 * an index (`$s[1].x` as `[true, false]`); an index on the last is for the
 * caller to check.
 */
function declarationsIn(
    nodes: DastNodes[],
    names: string[],
    namesIndexed: boolean[] = [],
): DastElement[] | null | "none" {
    const found: (DastElement[] | null)[] = [];
    visibleDeclarations(nodes, names[0], found);
    if (found.length === 0) {
        return "none";
    }
    if (found.length > 1 || found[0] === null) {
        // Declared twice (ambiguous, reported by the run time) or in a
        // nested container whose branches do not satisfy the rule.
        return null;
    }
    if (names.length === 1) {
        return found[0];
    }
    const result: DastElement[] = [];
    for (const declaration of found[0]) {
        const below = declarationsBelow(
            declaration,
            names.slice(1),
            namesIndexed[0] ?? false,
            namesIndexed.slice(1),
        );
        if (below === null) {
            return null;
        }
        result.push(...below);
    }
    return result;
}

/**
 * The elements `element`, declared by a name, declares by the names after
 * it (`names`), or `null` when it does not declare them so that a
 * reference could see them. `indexed` when the name declaring `element` is
 * written with an index (`$s[1].x`), which only a `<select>`'s picks are
 * read through here: an index into what takes none names nothing
 * (`doenet-w0180`), and a repeat's instances are not read.
 */
function declarationsBelow(
    element: DastElement,
    names: string[],
    indexed = false,
    namesIndexed: boolean[] = [],
): DastElement[] | null {
    if (indexed && element.name !== "select") {
        return null;
    }
    if (branchContainerKind(element, indexed)) {
        const declared = branchDeclarations(
            element,
            names,
            indexed,
            namesIndexed,
        );
        return declared === "none" ? null : declared;
    }
    const tag = element.name.toLowerCase();
    if (
        tag === "repeat" ||
        tag === "repeatforsequence" ||
        tag === "select" ||
        isWrittenAsCopy(element)
    ) {
        // Reached through an index, or what a copy holds, which is not
        // read here.
        return null;
    }
    const declared = declarationsIn(
        element.children as DastNodes[],
        names,
        namesIndexed,
    );
    return declared === "none" ? null : declared;
}

/**
 * What the branches of the branch container `container` declare by the
 * path `names` (`$x` as `["x"]`, `$x.y` as `["x", "y"]`), mirroring
 * `branchDeclaration` in `typeChangeAtLoad.ts`:
 *
 * - `"none"`: no branch declares `names[0]`;
 * - the declaring elements, one per branch (more for a nested branch
 *   container), when every branch declares the path once and the last
 *   name with the same tag, or as collections of one item type
 *   (`collectionItemType`, D74's amendment), so that the reference
 *   resolves to the active branch's;
 * - `null` otherwise: a branch lacks it (`doenet-e0093`), the tags differ
 *   or collections' known item types do (`doenet-e0094`), a branch declares it twice, a child beside the
 *   branches declares it (`doenet-w0105` with the branches'), the
 *   container has no branches, or what a branch holds is not read here
 *   and is written with an element named `names[0]`.
 *
 * Content a copy brings (`copy`, `extend`) declares no name a reference
 * from outside it sees, so a container or branch written with them that
 * names nothing `names[0]` itself declares `"none"`, not an unknown.
 *
 * With `indexed`, for a name after an index into a select's picks
 * (`$s[2].x`), `container` may be a `<select>` of any number of picks.
 * `namesIndexed` says which of `names` are written with an index
 * (`declarationsIn`).
 */
export function branchDeclarations(
    container: DastElement,
    names: string[],
    indexed = false,
    namesIndexed: boolean[] = [],
): DastElement[] | null | "none" {
    const kind = branchContainerKind(container, indexed);
    if (!kind || names.length === 0) {
        return null;
    }
    const read = branchesAndStrays(container, kind);
    if (!read) {
        return namesElement(container.children as DastNodes[], names[0])
            ? null
            : "none";
    }
    const perBranch = read.branches.map((nodes) =>
        declarationsIn(nodes, names, namesIndexed),
    );
    if (countVisibleDeclarations(read.strays, names[0]) > 0) {
        // Declared beside the branches, which a reference also sees: with
        // the branches' it is ambiguous (`doenet-w0105`), and alone it is
        // not a branch name. Not `"none"`, so that a container nested in a
        // branch still counts it against the branch's own (`$cc.x` for
        // an `x` in a case and beside the cases of a container in it).
        return null;
    }
    if (perBranch.every((declared) => declared === "none")) {
        return "none";
    }
    const result: DastElement[] = [];
    for (const declared of perBranch) {
        if (declared === "none" || declared === null) {
            return null;
        }
        result.push(...declared);
    }
    const tag = result[0].name;
    const itemTypes = result.map(collectionItemType);
    if (
        itemTypes.every((type) => type !== undefined) &&
        itemTypes.some((type) => type !== itemTypes[0])
    ) {
        // collections whose items are known to be of different types,
        // whatever their tags (`doenet-e0094`)
        return null;
    }
    if (result.some((element) => element.name !== tag)) {
        // A collection is compared as "a collection of T", not by its tag
        // (D74's amendment): a `<repeat>` of maths in one branch and a
        // `<select>` of maths in another declare the name alike.
        const itemType = collectionItemType(result[0]);
        if (
            itemType === undefined ||
            result.some((element) => collectionItemType(element) !== itemType)
        ) {
            return null;
        }
    }
    return result;
}

/**
 * Tags that make their content themselves or hold any number of
 * components, so that an item written as one is not one value of a known
 * type (`collectionItemType`).
 */
const COMPOSITE_TAGS = new Set([
    "group",
    "repeat",
    "repeatForSequence",
    "select",
    "selectFromSequence",
    "selectRandomNumbers",
    "selectPrimeNumbers",
    "sampleRandomNumbers",
    "samplePrimeNumbers",
    "conditionalContent",
    "case",
    "else",
    "option",
    "collect",
    "sort",
    "shuffle",
    "module",
    "setup",
    "sequence",
    "list",
]);

/**
 * The one tag of the components among `nodes`, when they are only elements
 * (blank text aside), each of one tag that is no composite and is not
 * written with `copy` or `extend`; otherwise `undefined`.
 */
function oneTagOf(nodes: DastNodes[]): string | undefined {
    let tag: string | undefined;
    for (const node of nodes) {
        if (node.type === "text" && node.value.trim() === "") continue;
        if (node.type !== "element") return undefined;
        if (
            COMPOSITE_TAGS.has(node.name) ||
            node.name.endsWith("List") ||
            isWrittenAsCopy(node) ||
            (tag !== undefined && node.name !== tag)
        ) {
            return undefined;
        }
        tag = node.name;
    }
    return tag;
}

/**
 * The type of the items of the collection `element`, when the DoenetML
 * says it plainly, mirroring `collectionItemType` in
 * `typeChangeAtLoad.ts`, conservatively: a `<repeat>` (or
 * `<repeatForSequence>`) whose template is components of one tag, or a
 * `<select>` that picks several whose options each hold components of one
 * tag, the same for every option. `undefined` otherwise (also when not
 * known from what is written, as for a bare `$v` in a repeat), so the name
 * is not offered.
 */
export function collectionItemType(element: DastElement): string | undefined {
    if (isWrittenAsCopy(element)) {
        return undefined;
    }
    if (element.name === "repeat" || element.name === "repeatForSequence") {
        return oneTagOf(element.children as DastNodes[]);
    }
    if (
        element.name === "select" &&
        branchContainerKind(element) === undefined
    ) {
        let tag: string | undefined;
        for (const child of element.children) {
            if (child.type === "text" && child.value.trim() === "") continue;
            if (child.type !== "element" || child.name !== "option") {
                return undefined;
            }
            if (isWrittenAsCopy(child)) {
                return undefined;
            }
            const held = oneTagOf(child.children as DastNodes[]);
            if (held === undefined || (tag !== undefined && held !== tag)) {
                return undefined;
            }
            tag = held;
        }
        return tag;
    }
    return undefined;
}

/**
 * The element a reference from `container` to its descendant `name`
 * (`$sec.x`) names when `name` is declared in the branches of a branch
 * container below it (`$sec.x` for an `x` in every case of a
 * `<conditionalContent>` in `sec`): the first branch's declaration, which
 * shares its tag with the others. `null` when `container`'s descendants do
 * not declare `name` exactly once so (`declarationsIn`).
 */
export function branchDeclarationBelow(
    container: DastElement,
    name: string,
): DastElement | null {
    const declared = declarationsIn(container.children as DastNodes[], [name]);
    return Array.isArray(declared) ? declared[0] : null;
}

/**
 * The names a reference through `container` (`$cc.x`, or `$s[2].x` with
 * `indexed`) resolves to the active branch's: those every branch declares
 * once with the same tag (`branchDeclarations`). With `prefix`, the names
 * after it instead (`$cc.h.x` or `$h.x` for `h` declared in the branches,
 * with `prefix` `["h"]`): those that what every branch declares by
 * `prefix` declares in turn, with `prefixIndexed` saying which of `prefix`
 * are written with an index (`$s[1].x` for a select `s` in every
 * branch). Empty when `container` is not a branch container or `prefix`
 * does not resolve through it.
 */
export function sharedBranchNames(
    container: DastElement,
    indexed = false,
    prefix: string[] = [],
    prefixIndexed: boolean[] = [],
): string[] {
    const kind = branchContainerKind(container, indexed);
    if (!kind) {
        return [];
    }
    // Every shared name is declared in the first branch, or, with
    // `prefix`, below what the first branch declares by it.
    let firstNodes: DastNodes[];
    if (prefix.length === 0) {
        const branches = branchesOf(container, kind);
        if (!branches || branches.length === 0) {
            return [];
        }
        firstNodes = branches[0];
    } else {
        const declared = branchDeclarations(
            container,
            prefix,
            indexed,
            prefixIndexed,
        );
        if (declared === null || declared === "none") {
            return [];
        }
        firstNodes = declared[0].children as DastNodes[];
    }
    const candidates = new Set<string>();
    collectNames(firstNodes, candidates);
    return [...candidates].filter((name) => {
        const declared = branchDeclarations(
            container,
            [...prefix, name],
            indexed,
            [...prefixIndexed, false],
        );
        return declared !== null && declared !== "none";
    });
}

/**
 * The names an element in some branch declares where `sharedBranchNames`
 * (same arguments) leaves them out: below the container, or with `prefix`
 * below what some branch declares by it. A reference through the
 * container by one of them names nothing (`doenet-e0093`), not a property
 * of the container or of the declarations by `prefix`, so neither is
 * offered for it. Read conservatively: every literal name in a branch,
 * hidden or not.
 */
export function unsharedBranchNames(
    container: DastElement,
    indexed = false,
    prefix: string[] = [],
    prefixIndexed: boolean[] = [],
): string[] {
    const kind = branchContainerKind(container, indexed);
    if (!kind) {
        return [];
    }
    const names = new Set<string>();
    if (prefix.length === 0) {
        for (const nodes of branchesOf(container, kind) ?? []) {
            collectNames(nodes, names);
        }
    } else {
        const declared = branchDeclarations(
            container,
            prefix,
            indexed,
            prefixIndexed,
        );
        if (Array.isArray(declared)) {
            for (const declaration of declared) {
                collectNames(declaration.children as DastNodes[], names);
            }
        }
    }
    const shared = new Set(
        sharedBranchNames(container, indexed, prefix, prefixIndexed),
    );
    return [...names].filter((name) => !shared.has(name));
}

/** Whether an element among `nodes` or their descendants is named `name`. */
export function namesElement(nodes: DastNodes[], name: string): boolean {
    return nodes.some(
        (node) =>
            node.type === "element" &&
            (literalName(node) === name ||
                namesElement(node.children as DastNodes[], name)),
    );
}

/** Every literal `name` among `nodes` and their descendants. */
function collectNames(nodes: DastNodes[], names: Set<string>): void {
    for (const node of nodes) {
        if (node.type !== "element") continue;
        const name = literalName(node);
        if (name) {
            names.add(name);
        }
        collectNames(node.children as DastNodes[], names);
    }
}

/**
 * The names shared by the branches (`sharedBranchNames`) of every branch
 * container in `root`'s subtree. These are the candidates for a bare `$x`
 * that the core resolves through a container; whether one is reachable
 * from a given cursor is still for the resolver to say.
 */
export function namesSharedByBranchesIn(root: {
    children: unknown[];
}): string[] {
    const names = new Set<string>();
    function walk(nodes: DastNodes[]) {
        for (const node of nodes) {
            if (node.type !== "element") continue;
            if (branchContainerKind(node)) {
                for (const name of sharedBranchNames(node)) {
                    names.add(name);
                }
            }
            walk(node.children as DastNodes[]);
        }
    }
    walk(root.children as DastNodes[]);
    return [...names];
}
