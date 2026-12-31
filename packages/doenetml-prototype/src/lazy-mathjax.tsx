/**
 * The document's MathJax, loaded only for a document that typesets: the
 * context `@doenet/utils/mathjax`'s `MathJaxContext` provides, with the same
 * loader (`loadMathJax`, which shares one MathJax with the page and its other
 * viewers and keyboard trays), started at once when the source may typeset
 * (`eager`, `mayTypesetMath`), as that context starts it, and otherwise by the
 * first `<MathJax>` that waits on it. A page whose documents never typeset
 * fetches no MathJax; one the source's tags don't foretell still typesets,
 * once MathJax has loaded. An expanded DAST that may typeset, as one with
 * an external document's math, starts it too (`preloadMathJaxForDast`).
 */
import React from "react";
import { MathJaxBaseContext } from "better-react-mathjax";
import type { MathJaxSubscriberProps } from "better-react-mathjax";
import { loadMathJax } from "@doenet/utils/mathjax";
import type { LoadMathJaxOptions } from "@doenet/utils/mathjax";
import type { DastRoot, DastRootContent } from "@doenet/parser";

type Engine = Awaited<ReturnType<typeof loadMathJax>>;

let mayTypesetPattern: RegExp | undefined;
let mayTypesetTags = new Set<string>();
let typesetOnlyWith = new Map<string, string>();

const escape = (word: string) => word.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

/** The tags of a source that may typeset, in any case: the renderer map's
 * (`MAY_TYPESET_TAGS`, which registers them). A tag of `onlyWith` may
 * typeset only with the attribute it names written on it, as a `<number>`
 * typesets only with `renderAsMath` (`number.render-as-math`), so a source
 * whose numbers are all text loads no MathJax up front for them. */
export function setMayTypesetTags(
    tags: readonly string[],
    onlyWith: Readonly<Record<string, string>> = {},
) {
    mayTypesetTags = new Set(tags.map((tag) => tag.toLowerCase()));
    typesetOnlyWith = new Map(
        Object.entries(onlyWith).map(([tag, attribute]) => [
            tag.toLowerCase(),
            attribute.toLowerCase(),
        ]),
    );
    const plain = tags.filter((tag) => !typesetOnlyWith.has(tag.toLowerCase()));
    const gated = Object.entries(onlyWith).map(
        ([tag, attribute]) =>
            `<${escape(tag)}\\b[^>]*\\s${escape(attribute)}\\b`,
    );
    mayTypesetPattern = new RegExp(
        [`<(?:${plain.map(escape).join("|")})\\b`, ...gated].join("|"),
        "i",
    );
}

/** Whether `source` names a tag that may typeset. */
export function mayTypesetMath(source: string): boolean {
    return mayTypesetPattern?.test(source) ?? false;
}

/** Whether a DAST element may typeset: its tag is listed and, for one that
 * typesets only with an attribute, has that attribute. */
function elementMayTypeset(
    name: string,
    attributes: Record<string, unknown> | undefined,
): boolean {
    const tag = name.toLowerCase();
    if (!mayTypesetTags.has(tag)) return false;
    const needs = typesetOnlyWith.get(tag);
    return (
        needs === undefined ||
        Object.keys(attributes ?? {}).some((a) => a.toLowerCase() === needs)
    );
}

/** The engines of the contexts drawn, which an expanded DAST that may
 * typeset starts. */
const engines = new Set<{ start: () => unknown }>();
/** Whether an expanded DAST asked for MathJax before a context was drawn. */
let wanted = false;

/** Whether `dast` holds an element that may typeset. */
export function dastMayTypeset(dast: DastRoot): boolean {
    const has = (nodes: DastRootContent[]): boolean =>
        nodes.some(
            (node) =>
                node.type === "element" &&
                (elementMayTypeset(node.name, node.attributes) ||
                    has(node.children)),
        );
    return has(dast.children);
}

/**
 * Start loading MathJax if `dast` holds an element that may typeset: the
 * expanded DAST of a source, which holds what `copySource` and external
 * documents bring and the source itself doesn't name.
 */
export function preloadMathJaxForDast(dast: DastRoot) {
    if (!dastMayTypeset(dast)) return;
    wanted = true;
    for (const engine of engines) engine.start();
}

/** A promise of the engine that starts loading it when first waited on, or
 * at `start()`. */
function lazyEngine(options: LoadMathJaxOptions) {
    let loading: Promise<Engine> | undefined;
    const start = () => (loading ??= loadMathJax(options));
    const promise = {
        then: (...args: Parameters<Promise<Engine>["then"]>) =>
            start().then(...args),
        catch: (...args: Parameters<Promise<Engine>["catch"]>) =>
            start().catch(...args),
        finally: (...args: Parameters<Promise<Engine>["finally"]>) =>
            start().finally(...args),
        [Symbol.toStringTag]: "Promise",
    } as Promise<Engine>;
    return { promise, start };
}

export function LazyMathJaxContext({
    config,
    src,
    useExistingMathJax,
    eager,
    children,
}: Omit<LoadMathJaxOptions, "timeoutMs"> & {
    /** Load it now, as the source may typeset. */
    eager: boolean;
    children?: React.ReactNode;
}) {
    const engine = React.useMemo(
        () => lazyEngine({ config, src, useExistingMathJax }),
        [config, src, useExistingMathJax],
    );
    // During the render, as `MathJaxContext` starts its load, so a document
    // that typesets fetches MathJax no later than it did.
    if (eager || wanted) engine.start();
    React.useEffect(() => {
        engines.add(engine);
        return () => {
            engines.delete(engine);
        };
    }, [engine]);
    const value = React.useMemo(
        // As `MathJaxContext`: untyped, and cast, for `better-react-mathjax`'s
        // literal version discriminant.
        () =>
            ({
                version: 4,
                promise: engine.promise,
            }) as unknown as MathJaxSubscriberProps,
        [engine],
    );
    return (
        <MathJaxBaseContext.Provider value={value}>
            {children}
        </MathJaxBaseContext.Provider>
    );
}
