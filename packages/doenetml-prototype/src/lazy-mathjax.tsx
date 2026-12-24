/**
 * The document's MathJax, loaded only for a document that typesets: the
 * context `@doenet/utils/mathjax`'s `MathJaxContext` provides, with the same
 * loader (`loadMathJax`, which shares one MathJax with the page and its other
 * viewers and keyboard trays), started at once when the source may typeset
 * (`eager`, `mayTypesetMath`), as that context starts it, and otherwise by the
 * first `<MathJax>` that waits on it. A page whose documents never typeset
 * fetches no MathJax; one the source's tags don't foretell still typesets,
 * once MathJax has loaded.
 */
import React from "react";
import { MathJaxBaseContext } from "better-react-mathjax";
import type { MathJaxSubscriberProps } from "better-react-mathjax";
import { loadMathJax } from "@doenet/utils/mathjax";
import type { LoadMathJaxOptions } from "@doenet/utils/mathjax";

type Engine = Awaited<ReturnType<typeof loadMathJax>>;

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
    if (eager) engine.start();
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
