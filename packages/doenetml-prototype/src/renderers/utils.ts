import React from "react";
import { ElementRefAnnotation, FlatDastElement } from "@doenet/doenetml-worker";

/**
 * What a document's html ids start with: empty, except in a document
 * drawn inside another (a code editor's results), whose ids would else
 * repeat its host's (`DoenetViewer`'s `prefixForIds`).
 */
export const IdPrefixContext = React.createContext("");

/**
 * A list of ancestors of a specific node, with the closest ancestor first.
 * In addition to the id of the ancestor, we also store the annotation of the ancestor.
 * This type is a string so that it can be compared during memoization (since a component's ancestor chain is created
 * dynamically).
 */
export type AncestorChain = string;

declare module "@doenet/doenetml-worker" {
    interface ElementData {
        /**
         * The element's html id as `DoenetViewer` builds it, from the
         * author's name (#3352). A core that sends none gets
         * `doenet-id-<id>`.
         */
        htmlId?: string;
    }
}

/**
 * Generate a unique html id for a given node if `annotation` is `"original"` and the ancestor chain
 * only includes `"original"` elements, otherwise return `undefined`: the
 * flat DAST's `htmlId` when it has one, else `doenet-id-<id>`.
 *
 * Items annotated with `"duplicate"` should not be given an html id at all (since there is another item on the page
 * that "claims" that id).
 */
export function generateHtmlId(
    node: FlatDastElement,
    annotation: ElementRefAnnotation | undefined,
    ancestorChain: AncestorChain | undefined,
): string | undefined {
    const shouldSkip =
        annotation === "duplicate" ||
        (ancestorChain != null && ancestorChainHasDuplicate(ancestorChain));
    if (!shouldSkip) {
        // Read through the augmentation's own type: the test project sees
        // `ElementData` by another path, where the augmentation does not
        // merge.
        const { htmlId } = node.data as { htmlId?: string };
        return htmlId ?? defaultHtmlId(node.data.id);
    }
    return undefined;
}

/** The html id of an element the core names none for: `doenet-id-<id>`.
 * The one form, for its own id and for an id pointing at it. */
export function defaultHtmlId(id: number): string {
    return `doenet-id-${id}`;
}

/**
 * The id a renderer builds its parts' ids from (`<id>_input`, `<id>-label`):
 * its `htmlId`, else one of this instance's own. A renderer has no
 * `htmlId` when it is drawn a second time (a duplicate, which claims no id)
 * or outside an `Element`, and its parts' ids must not then repeat the
 * original's, or another instance's: an `aria-labelledby` would name the
 * other's label.
 */
export function useElementId(htmlId: string | undefined): string {
    const instance = React.useId();
    return (
        htmlId ?? `doenet-instance-${instance.replace(/[^A-Za-z0-9_-]/g, "")}`
    );
}

/**
 * The id of a part of an element, as `DoenetViewer` names it: the element's
 * id with a suffix (`_input` for an input's field, `_button` for a button).
 */
export function suffixedId(
    htmlId: string | undefined,
    suffix: string,
): string | undefined {
    return htmlId == null ? undefined : `${htmlId}${suffix}`;
}

/**
 * Extend a list of `AncestorChain` with a new node.
 */
export function extendAncestorChain(
    chain: AncestorChain,
    id: number,
    annotation?: ElementRefAnnotation,
): AncestorChain {
    return `${id}(${annotation})-${chain}`;
}

/**
 * Returns whether or not there is a duplicate element somewhere in the ancestor chain.
 */
export function ancestorChainHasDuplicate(chain: AncestorChain): boolean {
    return chain.includes("(duplicate)");
}
