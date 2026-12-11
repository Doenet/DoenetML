/**
 * A `<collect>` with no `componentType` collects nothing (`Collect.js`
 * collects components of the type it names, and it names none). That is a
 * warning at the `<collect>`, decided from the DoenetML when the document
 * loads (`doenet-w0252`, DIAGNOSTICS-2.1, DIAGNOSTICS-2.2: what is written decides it),
 * suggesting a `componentType`: the tag of the components its `from` holds,
 * when they are all of one tag written there (or a list's entry tag), else
 * an example.
 *
 * It is the one diagnostic of that cause (DIAGNOSTICS-2.4): the checks at load that
 * would otherwise say they can't read what the `<collect>` holds
 * (`doenet-w0213` in `listTypesAtLoad.ts`, `doenet-w0224` in
 * `typeChangeAtLoad.ts`, `doenet-w0221` in `answerTypesAtLoad.ts`) skip a
 * collection whose only unreadable part is such a `<collect>`
 * (`collectsNoComponentType`).
 *
 * A `<collect>` made with `extend` or `copy` takes the `componentType` of
 * the one it is made from, so it is not reported here.
 */
import type { ComponentInfoObjects } from "../componentInfoObjects";
import type { SerializedComponent } from "./types";
import { documentReferents } from "./valueReferences";
import { collectionDescriber } from "./collectionsAtLoad";
import { codedDiagnostic } from "../diagnostics";
import { allComponents } from "./copiedAwards";
import { attributeOf } from "./oneShownAtLoad";
import { unwrapSource } from "./convertNormalizedDast";

/** The example `componentType` when what `from` holds can't be told. */
const EXAMPLE_COMPONENT_TYPE = "point";

/**
 * Whether `node` is a `<collect>` written with no `componentType`, and not
 * made with `extend` or `copy`, so that it collects nothing.
 */
export function collectsNoComponentType(
    node: SerializedComponent | undefined,
): boolean {
    return (
        node !== undefined &&
        node.componentType === "collect" &&
        node.extending === undefined &&
        attributeOf(node, "copy") === undefined &&
        attributeOf(node, "extend") === undefined &&
        attributeOf(node, "componentType") === undefined
    );
}

/** The warnings for each `<collect>` with no `componentType`. */
export function checkCollectComponentTypesAtLoad({
    serializedComponents,
    componentInfoObjects,
}: {
    serializedComponents: (SerializedComponent | string)[];
    componentInfoObjects: ComponentInfoObjects;
}) {
    const diagnostics: ReturnType<typeof codedDiagnostic>[] = [];
    const collects = allComponents(serializedComponents).filter((node) =>
        collectsNoComponentType(node),
    );
    if (collects.length === 0) {
        return diagnostics;
    }
    const referents = documentReferents({
        serializedComponents,
        componentInfoObjects,
    });
    const collections = collectionDescriber({
        componentInfoObjects,
        referents,
    });

    /**
     * The tag of what `collect`'s `from` holds: the entry tag of a list it
     * names, or the one tag of every component written in what it names
     * (a `<repeat>`'s template), when that tag is not a composite; else
     * `undefined`.
     */
    function heldTag(collect: SerializedComponent): string | undefined {
        const from: any = attributeOf(collect, "from");
        const references: any[] = (from?.references ?? []).filter(
            (reference: any) => typeof reference === "object",
        );
        if (references.length !== 1 || !references[0].extending) {
            return undefined;
        }
        const ref: any = unwrapSource(references[0].extending);
        if (!ref || ref.nodeIdx < 0 || (ref.unresolvedPath ?? []).length) {
            return undefined;
        }
        const referent = referents.componentsByIdx.get(ref.nodeIdx);
        if (!referent || referent.componentType === "_copy") {
            return undefined;
        }
        const entryTag = collections.entryTagOf(referent);
        if (entryTag !== undefined) {
            return entryTag;
        }
        const tags = new Set<string>();
        for (const child of referent.children ?? []) {
            if (
                typeof child === "object" &&
                (child.componentType === "_repeatSetup" ||
                    child.componentType === "setup")
            ) {
                // a repeat's setup, or a `<setup>`, shows nothing: the
                // template is the rest
                continue;
            }
            if (typeof child === "string") {
                if (child.trim() !== "") {
                    return undefined;
                }
                continue;
            }
            tags.add(child.componentType);
        }
        if (tags.size !== 1) {
            return undefined;
        }
        const [tag] = [...tags];
        if (
            tag.startsWith("_") ||
            componentInfoObjects.isCompositeComponent({
                componentType: tag,
                includeNonStandard: true,
            })
        ) {
            return undefined;
        }
        return tag;
    }

    for (const collect of collects) {
        diagnostics.push(
            codedDiagnostic({
                type: "warning",
                code: "doenet-w0252",
                args: {
                    suggestion: heldTag(collect) ?? EXAMPLE_COMPONENT_TYPE,
                },
                position: collect.position,
                sourceDoc: collect.sourceDoc,
            }),
        );
    }
    return diagnostics;
}
