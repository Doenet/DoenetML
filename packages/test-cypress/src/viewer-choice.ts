/// <reference types="vite/client" />
/**
 * Which viewer the page draws a document with before a spec's message
 * names one (`usePrototype`): the old viewer (`@doenet/doenetml`'s
 * `DoenetViewer`) unless the page is opened with `?viewer=prototype` or the
 * build was made with `VITE_DOENET_VIEWER=prototype`, which runs every spec
 * on the prototype (the switch's dry run,
 * `packages/doenetml-prototype/docs/switch-plan.md`). A message's
 * `usePrototype` still wins.
 */
export function defaultUsePrototype(): boolean {
    const fromQuery =
        typeof window === "undefined"
            ? null
            : new URLSearchParams(window.location.search).get("viewer");
    if (fromQuery !== null) {
        return fromQuery === "prototype";
    }
    return import.meta.env.VITE_DOENET_VIEWER === "prototype";
}
