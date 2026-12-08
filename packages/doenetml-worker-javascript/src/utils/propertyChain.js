/**
 * Deep property chains (D19, VAL-1, NAME-2): each step after a property is a
 * property of the value so far. `$Q.x.latex` is `.latex` of the math `$Q.x`
 * gives, as `$m.latex` is; `$l.points[1].coords` is `.coords` of the point
 * `$l.points[1]` gives.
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
 * `chainPrefix`): a component object with the state variable it reads. A
 * first step that gives a list (`$l.points.x`, `$P.xs.text`, no index) is
 * not a chain: a name or property after a list is the list's own (D59,
 * COLL-2), decided at load (`namesAfterCollectionsAtLoad.ts`).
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
    const [first, ...rest] = unresolvedPath;
    if (!first.name) {
        return undefined;
    }
    if (
        stepGivesList({
            componentType: prefix.componentType,
            step: first,
            componentInfoObjects,
        })
    ) {
        return undefined;
    }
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
        prefix: [
            {
                name: first.name,
                index: first.index.map((indexPart) => ({
                    value: indexPart.value.map(String),
                    position: indexPart.position,
                    sourceDoc: indexPart.sourceDoc,
                })),
                position: first.position,
                sourceDoc: first.sourceDoc,
            },
        ],
        rest: restAsValues,
    };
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
