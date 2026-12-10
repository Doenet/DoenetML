import { typeHasEntries } from "./listEntryReference";

/**
 * Deep property chains (D19, PROPERTIES-1.1, NAMES-1.3): each step after a property is a
 * property of the value so far. `$Q.x.latex` is `.latex` of the math `$Q.x`
 * gives, as `$m.latex` is; `$l.points[1].coords` is `.coords` of the point
 * `$l.points[1]` gives; `$pl[2].coords.latex` is `.latex` of the math
 * `$pl[2].coords` gives.
 *
 * A reference reads a path of one property, with an index and a coordinate
 * name after it (`$pg.vertices[3].x`), on its referent
 * (`stateVariableFromUnresolvedPath`). A longer path is read in two
 * references: one to the first step, made in a `<setup>`, and one to the
 * rest, read on what the first made. The rest is itself such a reference, so
 * a chain of any length is read one step at a time.
 */

/**
 * The effective property name (`effectivePropNameBySource`) of a copy that
 * reads a deep property chain on its source.
 */
export const PROPERTY_CHAIN = "__property_chain";

/**
 * The chain a copy reads on one source, when its whole path is not one
 * property: `{ prefix, rest }`, the first step and the steps after it, or
 * `undefined` when the path is one property, or its first step names
 * nothing (reported as it was).
 *
 * `prefix` is what the first step alone read on the source (the dependency
 * `chainPrefix`): a component object with the state variable it reads. The
 * first step is a property, or an index into a list and a property of that
 * entry (`chainPrefixLength`). A first step that gives a list
 * (`$l.points.x`, `$P.xs.text`, no index) is not a chain: a name or property
 * after a list is the list's own (D59, LISTS-2.3), decided at load
 * (`namesAfterCollectionsAtLoad.ts`) where it can be.
 */
export function propertyChainOf({
    prefix,
    unresolvedPath,
    componentInfoObjects,
}) {
    // A first step that names nothing now (`$l.points[3].coords` of a line
    // through two points) gives nothing to read the rest on: the reference
    // names nothing, as `$l.points[3]` does.
    const prefixValues = Object.values(prefix?.stateValues ?? {});
    if (
        prefixValues.length === 0 ||
        prefixValues[0] == undefined ||
        !(unresolvedPath?.length > 1)
    ) {
        return undefined;
    }
    const prefixLength = chainPrefixLength(unresolvedPath);
    if (!prefixLength) {
        return undefined;
    }
    const first = unresolvedPath.slice(0, prefixLength);
    const rest = unresolvedPath.slice(prefixLength);
    // A step read on an entry of a list (`$pl[2].xs.text`) gives a list
    // when its value is one: the type of the entries of a `<collect>` is
    // not its class's.
    if (
        prefixLength === 1
            ? stepGivesList({
                  componentType: prefix.componentType,
                  step: first[0],
                  componentInfoObjects,
              })
            : Array.isArray(prefixValues[0])
    ) {
        return undefined;
    }
    return chainOfParts(first, rest);
}

/**
 * The chain `{ prefix, rest }` of the steps `first` and `rest`, each index of
 * which is kept as the value it has now, or `undefined` when an index of the
 * rest is not one value.
 */
function chainOfParts(first, rest) {
    // An index of the rest is its value now (`$l.points[$pn].xs[$cn]`): a
    // copy whose index changes reads its path again, and so makes the chain
    // again.
    const restAsValues = [];
    for (const part of rest) {
        const index = [];
        for (const indexPart of part.index ?? []) {
            if (
                indexPart.value.length !== 1 ||
                typeof indexPart.value[0] === "object"
            ) {
                return undefined;
            }
            index.push({
                value: [String(indexPart.value[0])],
                position: indexPart.position,
                sourceDoc: indexPart.sourceDoc,
            });
        }
        restAsValues.push({
            name: part.name,
            index,
            position: part.position,
            sourceDoc: part.sourceDoc,
        });
    }
    return {
        prefix: first.map((part) => ({
            name: part.name,
            index: (part.index ?? []).map((indexPart) => ({
                value: indexPart.value.map(String),
                position: indexPart.position,
                sourceDoc: indexPart.sourceDoc,
            })),
            position: part.position,
            sourceDoc: part.sourceDoc,
        })),
        rest: restAsValues,
    };
}

/**
 * An index after a property (D80, generalizing D27): `$P.coords[1]` is entry
 * 1 of the math `$P.coords` gives, as `$m[1]` is of a `<math>`. The path
 * with the index after its first property moved to a step of its own:
 * `{ prefix, rest }`, the steps up to and including that property, without
 * its index, and the index with the steps after it. The property is the
 * first part (`coords[1]` of `$P.coords[1]`), or the second after an index
 * into a list (`[2].coords[1]` of `$pl[2].coords[1]`). `undefined` when that
 * property has no index.
 *
 * Read as a chain only when the property's value is a math or a list
 * (`indexAfterPropertyChainOf`); an array property (`$P.xs[1]`) takes the
 * index itself.
 */
export function indexAfterPropertySplit(unresolvedPath) {
    const [first, second] = unresolvedPath ?? [];
    let at;
    if (first?.name) {
        at = 0;
    } else if (first?.index?.length > 0 && second?.name) {
        at = 1;
    }
    const part = unresolvedPath?.[at];
    if (!(part?.index?.length > 0)) {
        return undefined;
    }
    return {
        prefix: [...unresolvedPath.slice(0, at), { ...part, index: [] }],
        rest: [
            {
                name: "",
                index: part.index,
                position: part.index[0]?.position ?? part.position,
                sourceDoc: part.sourceDoc,
            },
            ...unresolvedPath.slice(at + 1),
        ],
    };
}

/**
 * The chain a copy reads on one source for the path split by
 * `indexAfterPropertySplit`, given what its prefix alone read (`prefix`, a
 * component object with the state variable it reads) and the types the
 * source's properties were given at load (`propertyTypes`), or `undefined`.
 * It is a chain when the property's value has entries the index selects (a
 * math or a list, D80, D27 "Values with entries"), decided by the type, never
 * the value, as `arrayEntryNamesFromPropIndex` (`holdsEntries`) and
 * `listEntryPropertyPath` decide that the whole path names no variable: a
 * property that is not an array, whose type has entries (`typeHasEntries`),
 * declared or given at load, or a property of a list's entry that
 * `listEntryPropertyPath` leaves to be read so. An index past an array's
 * dimensions (`$P.xs[1][1]`, `$ss.row1[1][1]`) and an index into a value
 * with no entries (`$ch.feedbacks[1]`, a list typed as one feedback) were
 * reported where the whole path was read (`doenet-w0100`), and make no
 * chain. So were an index below 1, and one that is not a number
 * (`doenet-w0104`, `doenet-i0018`).
 */
export function indexAfterPropertyChainOf({
    prefix,
    split,
    propertyTypes,
    componentInfoObjects,
}) {
    const [varName, value] = Object.entries(prefix?.stateValues ?? {})[0] ?? [];
    if (!split || !prefix || !componentInfoObjects) {
        return undefined;
    }
    let hasEntries;
    if (split.prefix.length === 2) {
        // A property of a list's entry (`[2].coords`, read from a variable of
        // the list that is no property): `listEntryPropertyPath` decided it,
        // by the class of the list itself, which `prefix.componentType` does
        // not name for every list (a `_collectList` is one per entry type).
        hasEntries = true;
    } else {
        const info =
            componentInfoObjects.publicStateVariableInfo[prefix.componentType];
        const name = info?.aliases?.[varName]?.target ?? varName;
        const description = info?.stateVariableDescriptions[name];
        if (description) {
            hasEntries =
                description.isArray === false &&
                typeHasEntries(
                    description.createComponentOfType ??
                        propertyTypes?.[varName],
                    componentInfoObjects,
                );
        } else if (name !== undefined) {
            // An entry of an array with no dimensions left, named or through
            // an alias (`x` for `x1`, `selectedValue` for `selectedValue1`):
            // the array's type is its entries' (D80; #2518's record that
            // `$P.x[2]` is `x2` is superseded).
            const entryPrefix = Object.keys(info?.arrayEntryPrefixes ?? {})
                .filter(
                    (p) =>
                        name.startsWith(p) &&
                        /^[1-9]\d*(_[1-9]\d*)*$/.test(name.slice(p.length)),
                )
                .sort((a, b) => b.length - a.length)[0];
            const entry =
                entryPrefix !== undefined &&
                info.arrayEntryPrefixes[entryPrefix];
            const arrayName = entry?.arrayVariableName;
            hasEntries =
                Boolean(entry) &&
                entry.numDimensions === 0 &&
                typeHasEntries(
                    info.stateVariableDescriptions[arrayName]
                        ?.createComponentOfType ?? propertyTypes?.[arrayName],
                    componentInfoObjects,
                );
        }
    }
    // The value made is read by D27's rule for its type, which reports an
    // index into a value with no entries: a subset's (`$sri.subsetValue[1]`
    // of a `<subsetOfRealsInput>`, as `$s[1]` of a `<subsetOfReals>`). A
    // property with no value names nothing, silently.
    if (!hasEntries || value === null || value === undefined) {
        return undefined;
    }
    // Each index a number from 1, or it names nothing, as on any value
    const numbers = split.rest[0].index.every((indexPart) => {
        const index = Math.round(Number(indexPart.value?.[0]));
        return (
            indexPart.value?.length === 1 &&
            Number.isFinite(index) &&
            index >= 1
        );
    });
    if (!numbers) {
        return undefined;
    }
    return chainOfParts(split.prefix, split.rest);
}

/**
 * Whether the first step of a chain, read alone on a source (the dependency
 * `chainPrefix`), names no property of it now: an index from a value that is
 * not a number now (`xs[$n]` of `$P.xs[$n].latex`, `n` empty), or a property
 * an entry of a list lacks (`[2].bad` of `$pl[2].bad.latex`). One past an
 * end (`$l.points[3].coords`) names a property, which has no value now.
 */
export function firstStepNamesNoProperty(prefix) {
    // The dependency gives no component for such a step; for a property
    // the source lacks (`bad` of `$Q.bad.x`) it gives the source with no
    // state variable, and for one past an end, the source with that one.
    return prefix === null;
}

/**
 * How many parts of `unresolvedPath` are the first step of a chain read on
 * a source, or 0 when the path is not a chain: a property (`x` of
 * `$Q.x.latex`), or an index into a list and a property of that entry
 * (`[2].coords` of `$pl[2].coords.latex`), with more after it.
 */
export function chainPrefixLength(unresolvedPath) {
    const [first, second] = unresolvedPath ?? [];
    if (!(unresolvedPath?.length > 1)) {
        return 0;
    }
    if (first.name) {
        return 1;
    }
    if (first.index?.length > 0 && second.name && unresolvedPath.length > 2) {
        return 2;
    }
    return 0;
}

/**
 * Whether the step `step` (`{ name, index }`) of a path, read on a component
 * of type `componentType`, gives a list: an array with no index, unless
 * each of its dimensions is wrapped (a vector's `head` is one point; `xs`
 * and a line's `points` are lists of their entries). A name after a list is
 * the list's own (D59), so such a path is not a chain.
 */
export function stepGivesList({ componentType, step, componentInfoObjects }) {
    if (step.index?.length > 0) {
        return false;
    }
    const description =
        componentInfoObjects.publicStateVariableInfo[componentType]
            ?.stateVariableDescriptions[step.name];
    return Boolean(
        description?.isArray &&
        (description.wrappingComponents?.length ?? 0) <
            (description.numDimensions ?? 1),
    );
}

/**
 * The replacements of the copy `component` for a source it reads the chain
 * `chain` on (`propertyChainOf`): a `<setup>` holding a reference to the
 * first step, which makes the component with index `firstIdx`, and a
 * reference to the rest, read on that component. The copy's attributes
 * (`displayDigits`, a type it is written as, a name) pass to the second, as
 * to any replacement of a copy, which passes them to what it makes.
 */
export function propertyChainReplacements({
    component,
    sourceIdx,
    chain,
    originalPath,
    nComponents,
    stateIdInfo,
}) {
    const firstIdx = nComponents++;
    const writtenPath = writtenPathOf(originalPath);
    const sourceDoc = component.sourceDoc;
    const firstStep = {
        type: "serialized",
        componentType: "_copy",
        componentIdx: nComponents++,
        stateId: `${stateIdInfo.prefix}${stateIdInfo.num++}`,
        attributes: {
            _createComponentIdx: {
                type: "primitive",
                name: "_createComponentIdx",
                primitive: { type: "number", value: firstIdx },
            },
        },
        doenetAttributes: {
            pathStartsWithProperty: true,
            propertyChainWrittenPath: writtenPath,
        },
        children: [],
        state: {},
        position: component.position,
        sourceDoc,
        extending: {
            Ref: {
                nodeIdx: sourceIdx,
                originalPath: [{ name: "", index: [] }, ...chain.prefix],
                unresolvedPath: chain.prefix,
                nodesInResolvedPath: [sourceIdx],
            },
        },
    };
    const setup = {
        type: "serialized",
        componentType: "setup",
        componentIdx: nComponents++,
        stateId: `${stateIdInfo.prefix}${stateIdInfo.num++}`,
        attributes: {},
        doenetAttributes: { propertyChainSetup: true },
        children: [firstStep],
        state: {},
        position: component.position,
        sourceDoc,
    };
    const restStep = {
        type: "serialized",
        componentType: "_copy",
        componentIdx: nComponents++,
        stateId: `${stateIdInfo.prefix}${stateIdInfo.num++}`,
        attributes: {},
        doenetAttributes: {
            pathStartsWithProperty: true,
            propertyChainWrittenPath: writtenPath,
        },
        children: [],
        state: {},
        position: component.position,
        sourceDoc,
        extending: {
            Ref: {
                nodeIdx: firstIdx,
                originalPath: [{ name: "", index: [] }, ...chain.rest],
                unresolvedPath: chain.rest,
                nodesInResolvedPath: [firstIdx],
            },
        },
    };
    return {
        serializedReplacements: [setup, restStep],
        nComponents,
        // the steps read, which decide what is made
        chainKey: `${PROPERTY_CHAIN}:${JSON.stringify(
            [...chain.prefix, ...chain.rest].map((part) => [
                part.name,
                part.index.map((indexPart) => indexPart.value),
            ]),
        )}`,
    };
}

/**
 * Whether `replacements` are those a copy makes for a deep property chain
 * (`propertyChainReplacements`): the `<setup>` of its first step, then the
 * reference to the rest.
 */
export function isPropertyChainReplacements(replacements) {
    return (
        replacements?.length === 2 &&
        replacements[0]?.doenetAttributes?.propertyChainSetup === true &&
        replacements[1]?.componentType === "_copy"
    );
}

/**
 * The path `originalPath` with each index as the value it has now, to be kept
 * in a serialized component: what a step of a chain reports as the
 * reference the author wrote.
 */
function writtenPathOf(originalPath) {
    return (originalPath ?? []).map((part) => ({
        name: part.name,
        position: part.position,
        sourceDoc: part.sourceDoc,
        index: (part.index ?? []).map((indexPart) => ({
            position: indexPart.position,
            sourceDoc: indexPart.sourceDoc,
            value: indexPart.value.map((value) =>
                typeof value === "object" ? "" : String(value),
            ),
        })),
    }));
}
