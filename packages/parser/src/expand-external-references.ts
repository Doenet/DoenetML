import {
    DastAttribute,
    DastElement,
    DastError,
    DastNodes,
    DastRoot,
} from "./types";
import { codedDastError } from "./coded-dast-error";
import {
    visit,
    visitIncludingPathIndices,
} from "./pretty-printer/normalize/utils/visit";
import { isDastElement } from "./types-util";
import { toXml } from "./dast-to-xml/dast-util-to-xml";
import { lezerToDast } from "./lezer-to-dast";
import { correctAttributes } from "./dast-normalize/attribute-name-case";

type RemoteSource = {
    /** Which reference this is, in the order they were found. */
    id: number;
    sourceUri: string;
    parent: DastElement;
    sourceAttribute: DastAttribute;
    recursionLevel: number;
};

/**
 * The attributes that make an element from what they reference. Matched
 * exactly, as every attribute is (NAMES-1.1). This runs before
 * normalization gives an attribute written in another case its component's
 * spelling (`dast-normalize/attribute-name-case.ts`), which, for one release,
 * still applies it with a warning (`doenet-w0197`), so an element with one of
 * these in another case (`Copy="doenet:…"`) is given its attributes'
 * spellings here first, by the same rule.
 */
const EXTEND_OR_COPY_ATTRIBUTES = ["extend", "copy", "copyWithState"];

/** A step of an expansion: a reference found, which an async expansion
 * starts fetching at once, or a reference whose DoenetML is needed now. */
type ExpansionStep =
    | { kind: "found"; id: number; uri: string }
    | { kind: "need"; id: number; uri: string };

/** What an expansion is told of a reference it needs: its DoenetML, the
 * error its fetch raised, or that it is missing (a synchronous expansion was
 * not given it). */
type ExpansionAnswer =
    { source: string } | { error: unknown } | { missing: true };

/** An external reference a synchronous expansion was not given. */
export type MissingExternalReference = {
    uri: string;
    position?: DastAttribute["position"];
};

/**
 * Find any `extend`, `copy` or `copyWithState` attribute that begins with `doenet:`.
 * Attempt to look up its associated DoenetML by passing its value to `fetchExternalDoenetML`.
 * If the returned DoenetML matches the type of the parent,
 * - add the DoenetML to the `sources` of the `dast`, setting `source_doc` to its index in the `sources` array,
 * - set the `source_doc` of the new components to the `source_doc` of the retrieved DoenetML, and
 * - and add the new dast children parsed from the retrieved DoenetML to the parent.
 *
 * Each reference is fetched as soon as it is found, so the fetches run
 * together.
 */
export async function expandExternalReferences(
    dast: DastRoot,
    fetchExternalDoenetML: (arg: string) => Promise<string>,
): Promise<DastRoot> {
    const fetches = new Map<number, Promise<string>>();
    const steps = expansionSteps(dast);
    let step = steps.next();
    while (!step.done) {
        const { kind, id, uri } = step.value;
        if (kind === "found") {
            const fetched = fetchExternalDoenetML(uri);
            // Awaited when it is needed; until then, a failure is not
            // unhandled.
            fetched.catch(() => {});
            fetches.set(id, fetched);
            step = steps.next({ missing: true });
        } else {
            let answer: ExpansionAnswer;
            try {
                answer = { source: await fetches.get(id)! };
            } catch (error) {
                answer = { error };
            }
            step = steps.next(answer);
        }
    }
    return dast;
}

/**
 * `expandExternalReferences` without fetching: each reference's DoenetML is
 * looked up in `sources`, by its URI. A reference not there is left as it is
 * and listed in `missing`, for the caller to fetch and expand again with.
 */
export function expandExternalReferencesSync(
    dast: DastRoot,
    sources: Readonly<Record<string, string>>,
): { dast: DastRoot; missing: MissingExternalReference[] } {
    const missing: MissingExternalReference[] = [];
    const steps = expansionSteps(dast);
    let step = steps.next();
    while (!step.done) {
        const { kind, uri } = step.value;
        step = steps.next(
            kind === "need" &&
                Object.prototype.hasOwnProperty.call(sources, uri)
                ? { source: sources[uri] }
                : { missing: true },
        );
    }
    for (const reference of step.value) {
        if (!missing.some((m) => m.uri === reference.uri)) {
            missing.push(reference);
        }
    }
    return { dast, missing };
}

/**
 * The expansion itself, as steps: it yields each reference as it finds it,
 * and again when it needs its DoenetML, which the driver answers with.
 * Returns the references it was told are missing.
 */
function* expansionSteps(
    dast: DastRoot,
): Generator<ExpansionStep, MissingExternalReference[], ExpansionAnswer> {
    const tree = dast;
    const missing: MissingExternalReference[] = [];
    /** References found and not yet yielded. */
    const found: RemoteSource[] = [];
    let nextId = 0;
    const promiseStack: RemoteSource[] = [];
    const uriWithStateWarnings: DastError[] = [];
    // `doenet-w0197`, for attributes given their spelling here
    const attributeCaseWarnings: DastError[] = [];

    let maxRecursion = 10;
    let counter = 0;

    /**
     * If `node` has an `extend` or `copy` attribute that begins with `doenet:`,
     * then look up the attribute value via `fetchExternalDoenetML`,
     * adding the resulting promise and meta-data to `promiseStack`
     */
    const findExternalReferenceAttribute = (node: DastNodes) => {
        if (!isDastElement(node)) {
            return;
        }

        if (
            Object.keys(node.attributes).some(
                (attrName) =>
                    !EXTEND_OR_COPY_ATTRIBUTES.includes(attrName) &&
                    EXTEND_OR_COPY_ATTRIBUTES.some(
                        (name) => name.toLowerCase() === attrName.toLowerCase(),
                    ),
            )
        ) {
            // One in another case (`Copy`): give the element's
            // attributes their spellings now, as normalization
            // would, so that it is read as normalization will.
            correctAttributes(node, attributeCaseWarnings);
        }

        const sourceAttributeName = Object.keys(node.attributes).find(
            (attrName) => EXTEND_OR_COPY_ATTRIBUTES.includes(attrName),
        );
        if (sourceAttributeName === undefined) {
            return;
        }

        const sourceAttribute = node.attributes[sourceAttributeName];

        const sourceUri = toXml(sourceAttribute.children);

        // If attribute does not begin with "doenet", skip
        if (!sourceUri.startsWith("doenet:")) {
            return;
        }

        // A document loaded from a URI has no reader state, so a
        // `copyWithState` of it is made as a `copy` (COPIES-1.2). The warning
        // is collected and placed at the top of the document below,
        // not among the element's children: those are content, and
        // sugar that reads them (e.g. `<select>` splitting text into
        // options) rejects a diagnostic mixed in.
        if (sourceAttributeName === "copyWithState") {
            uriWithStateWarnings.push(
                codedDastError({
                    code: "doenet-w0185",
                    message: `\`copyWithState\` of \`${sourceUri}\` carries nothing more than \`copy\`, since a document loaded from a URI has no state. Write \`copy\`.`,
                    args: { uri: sourceUri },
                    error_type: "warning",
                    position: sourceAttribute.position,
                    source_doc: sourceAttribute.source_doc,
                }),
            );
        }

        const remote: RemoteSource = {
            id: nextId++,
            sourceUri,
            parent: node,
            sourceAttribute,
            recursionLevel: counter,
        };
        promiseStack.push(remote);
        found.push(remote);
    };

    // Find any `extend`, `copy` or `copyWithState` attributes that begin with `doenet:` in the dast and append the results to `promiseStack`.
    // Index contents are included: an element written between a
    // reference's brackets is nobody's child, so a plain `visit` walks
    // straight past `$list[<number copy="doenet:abc" />]` and the
    // document it names is never fetched.
    visitIncludingPathIndices(tree, findExternalReferenceAttribute);
    for (const remote of found.splice(0)) {
        yield { kind: "found", id: remote.id, uri: remote.sourceUri };
    }

    // Process any DoenetML returned by the promises in `promiseStack`,
    // add any matching results to to the parent,
    // and recurse on the result
    let unresolved: RemoteSource | undefined;
    while ((unresolved = promiseStack.pop())) {
        const parent = unresolved.parent;

        if (unresolved.recursionLevel > maxRecursion) {
            const dastError: DastError = codedDastError({
                code: "doenet-e0029",
                message: `Unable to retrieve external DoenetML due to too many levels of recursion. Is there a circular reference?`,
                position: unresolved.sourceAttribute.position,
            });

            parent.children.unshift(dastError);

            continue;
        }

        const answer: ExpansionAnswer = yield {
            kind: "need",
            id: unresolved.id,
            uri: unresolved.sourceUri,
        };
        if ("missing" in answer) {
            // Left as it is, for the caller to supply.
            missing.push({
                uri: unresolved.sourceUri,
                position: unresolved.sourceAttribute.position,
            });
            continue;
        }
        const externalDoenetML = "source" in answer ? answer.source : undefined;
        if (externalDoenetML === undefined) {
            console.error("error" in answer ? answer.error : answer);
            const dastError: DastError = codedDastError({
                code: "doenet-e0030",
                message: `Unable to retrieve DoenetML from ${unresolved.sourceAttribute.name}="${unresolved.sourceUri}"`,
                args: {
                    attribute: unresolved.sourceAttribute.name,
                    uri: unresolved.sourceUri,
                },
                position: unresolved.sourceAttribute.position,
            });
            parent.children.unshift(dastError);

            continue;
        }

        const externalDast = lezerToDast(externalDoenetML);

        // For `externalDast` to be extended by `parent`, it must be a single element of the same type as `parent`.
        // Alternatively, it could be a `<document>` tag with a single child that matches the type `parent`.
        // (We ignore any blank text elements.)
        const matchResult = findMatchingChild(externalDast, parent.name);

        if (!matchResult.success) {
            const dastError: DastError = codedDastError({
                code: "doenet-e0031",
                message: `Invalid DoenetML retrieved from ${unresolved.sourceAttribute.name}="${unresolved.sourceUri}": it did not match the component type "${parent.name}"`,
                args: {
                    attribute: unresolved.sourceAttribute.name,
                    uri: unresolved.sourceUri,
                    componentType: parent.name,
                },
                position: unresolved.sourceAttribute.position,
            });
            parent.children.unshift(dastError);

            continue;
        }

        const child = matchResult.child;

        // Add a `doenetMLSource` for future lookup of DoenetML content from positions calculated when parsing
        if (!dast.sources) {
            dast.sources = [""];
        }
        const source_doc = dast.sources.length;
        dast.sources.push(externalDoenetML);

        // Delete all `extend`, `copy` or `copyWithState` attributes from the parent.
        // (The external reference supersedes any others.)
        for (const attrName in parent.attributes) {
            if (EXTEND_OR_COPY_ATTRIBUTES.includes(attrName)) {
                delete parent.attributes[attrName];
            }
        }

        // add another level of recursion to the counter
        counter = unresolved.recursionLevel + 1;

        mergeExternalChildIntoParent(
            parent,
            child,
            source_doc,
            findExternalReferenceAttribute,
            attributeCaseWarnings,
        );
        for (const remote of found.splice(0)) {
            yield {
                kind: "found",
                id: remote.id,
                uri: remote.sourceUri,
            };
        }
    }

    // Like deprecation warnings, these go in the `<document>` (or at
    // the root, which normalization wraps in one), where no sugar
    // reads them as content.
    const documentWarnings = [
        ...attributeCaseWarnings,
        ...uriWithStateWarnings,
    ];
    if (documentWarnings.length > 0) {
        const documentElement = tree.children.find(
            (child): child is DastElement =>
                isDastElement(child) && child.name === "document",
        );
        (documentElement ?? tree).children.push(...documentWarnings);
    }
    return missing;
}

/**
 * Merge `child` retrieved from external `source_doc` into `parent`.
 *
 * The children of `children` are marked with `source_doc` and prepended
 * to the children of `parent`.
 *
 * `parent` is assigned the attributes of both `parent` and `child`,
 * with attributes from `parent` taking precedence. Names are matched exactly
 * (NAMES-1.1), so each is first given its component's spelling where it
 * was written in another case (`doenet-w0197`, pushed onto `warnings`), as
 * normalization would give it: `<math Simplify="none" copy="doenet:…"/>`
 * takes precedence over the external `<math simplify="full">`, and an
 * external `Name` is the external document's `name`.
 *
 * If `child` has a `name` attribute, it is recorded as the name of `parent`
 * that is valid in the context of `source_doc`. To accomplish this,
 * the new name is stored in the attribute `source-${source_doc}:name`.
 *
 * The algorithm assumes that `child` is the same element type as `parent`,
 * though it is not verified.
 */
function mergeExternalChildIntoParent(
    parent: DastElement,
    child: DastElement,
    source_doc: number,
    findExternalReferenceAttribute: (node: DastNodes) => void,
    warnings: DastError[],
) {
    // Step 1: annotate `child` and descendants with `source_doc`
    const addDocSource = (node: DastNodes) => {
        node.source_doc = source_doc;

        switch (node.type) {
            case "element":
                // need to also visit the attributes
                for (const attrName in node.attributes) {
                    const attribute = node.attributes[attrName];
                    attribute.source_doc = source_doc;
                    for (const attrChild of attribute.children) {
                        visit(attrChild, addDocSource);
                    }
                }
                break;
            case "macro":
            case "function":
                for (const path of node.path) {
                    path.source_doc = source_doc;
                    for (const index of path.index) {
                        index.source_doc = source_doc;
                        for (const value of index.value) {
                            visit(value, addDocSource);
                        }
                    }
                }
                break;
        }
    };

    visit(child, addDocSource);

    // Step 2: merge in the attributes of `child` into `parent`, each in its
    // component's spelling. (`child`'s positions are in `source_doc` now.)
    correctAttributes(parent, warnings);
    correctAttributes(child, warnings);

    // copy the child attributes to the parent
    const parentAttributes = { ...child.attributes };

    // If the child had an attribute `name`,
    // then that name is valid only in the context of the external document, i.e., in `source_doc`.
    // We annotate the name as `source-${source_doc}:name` to indicate it is for `source_doc`.
    if (parentAttributes.name) {
        const annotated_name = `source-${source_doc}:name`;
        parentAttributes[annotated_name] = parentAttributes.name;
        parentAttributes[annotated_name].name = annotated_name;
        delete parentAttributes.name;
    }

    // The original attributes from the parent take precedence
    Object.assign(parentAttributes, parent.attributes);
    parent.attributes = parentAttributes;

    // The attribute `source:sequence` is used to indicate the different `source_doc`s
    // from which elements have been merged into `parent`.
    // It should begin with `parent`'s original `source_doc`,
    // followed by any `source_doc` that it extended.
    // The attribute `source:sequence` is used to allow references that originate
    // from `parent`'s original `source_doc` to reach into names from the subsequent external document,
    // if the names are prepended by the parent's name.
    //
    // For example, if in this DoenetML from source document `0`
    // ```
    // <section extend="doenet:abc" name="s" />$s.foo
    // ```
    // the `<section/>` extends this external DoenetML from source document `1`:
    // ```
    // <section><text name="foo" /></section>
    // ```
    // then `source:sequence` of the `<section>` will be `[0, 1]`.
    // When resolving the reference `$s.foo` from source document `0`,
    // `$s` will match the original `<section>`,
    // but `foo` will not match any descendants of `s` in source document `0`.
    // But, because source document `1` follows `0` in `source:sequence`,
    // the name `foo` will be searched in source document `1`,
    // returning the match to `<text name="foo" />`.
    if (!parent.attributes[`source:sequence`]) {
        parent.attributes[`source:sequence`] = {
            type: "attribute",
            name: "source:sequence",
            children: [
                {
                    type: "text",
                    value: parent.source_doc?.toString() ?? "0",
                },
            ],
        };
    }
    parent.attributes["source:sequence"].children.push({
        type: "text",
        value: source_doc.toString(),
    });

    // Step 3: recurse to `child` and its `children`.

    // If `child` itself extended another external reference,
    // then its `extend` or `copy` attribute was copied to be an attribute of `parent`, above.
    // To find that reference, we check just `parent`.
    // Note: we don't use the `visit` function because we don't want to check the parent's original children
    // which have already have been visited and so might already be in the queue.
    findExternalReferenceAttribute(parent);

    // We haven't yet checked the children of `child`, so check those elements (and their descendants) now.
    // Index contents again, for the same reason as the first scan: fetched
    // content can itself hold `$list[<number copy="doenet:…" />]`.
    for (const newChild of child.children) {
        visitIncludingPathIndices(newChild, findExternalReferenceAttribute);
    }

    // Step 4. merge in the new children coming from `child`
    parent.children.unshift(...child.children);
}

/**
 * If `dastRoot` has a child that is an element with name `elementName`, return that child.
 * Alternatively, if it has a single `<document>` child that, in turn,
 * has a child that is an element with name `elementName`, return that child.
 *
 * Blank text children are ignored.
 *
 * Returns:
 * - `success`: `true` if matching child was found, else `false`.
 * - `child`: the `child` found
 */
function findMatchingChild(
    dastRoot: DastRoot,
    elementName: string,
): { success: true; child: DastElement } | { success: false } {
    // Filter out any blank text children
    const rootChildren = dastRoot.children.filter(
        (node) => node.type !== "text" || node.value.trim() !== "",
    );

    if (rootChildren.length === 1 && isDastElement(rootChildren[0])) {
        // Check if the single root child matches `elementName`
        let child = rootChildren[0];
        if (child.name === elementName) {
            return { success: true, child };
        }
        if (child.name === "document") {
            // if child is a document, check if it has one non-blank child that matches`elementName`
            const documentChildren = child.children.filter(
                (node) => node.type !== "text" || node.value.trim() !== "",
            );
            if (
                documentChildren.length === 1 &&
                isDastElement(documentChildren[0])
            ) {
                child = documentChildren[0];
                if (child.name === elementName) {
                    return { success: true, child };
                }
            }
        }
    }

    return { success: false };
}
