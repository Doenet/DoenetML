import {
    importRendererWithRetry,
    RendererLoadFailed,
} from "@doenet/doenetml-editor/viewer-utils.js";
export {
    ChunkLoadErrorBoundary,
    importRendererWithRetry,
    isTransientDynamicImportError,
    RendererLoadFailed,
} from "@doenet/doenetml-editor/viewer-utils.js";

export type RenderersLoadResult = {
    rendererClasses: Record<string, any>;
    /** Names of renderers whose loader rejected (a placeholder was substituted). */
    failedRenderers: string[];
};

/**
 * Resolve each loader factory into its module's default export, retrying
 * transient dynamic-import failures and substituting a placeholder when a
 * loader ultimately rejects. Loaders settle in parallel with handlers
 * attached up-front, so a late rejection from one renderer can't surface as
 * an unhandled promise rejection while we are still awaiting an earlier one.
 *
 * Loaders are factories (`() => import(...)`) rather than pre-started
 * promises so each `import()` call happens *inside* `importRendererWithRetry`,
 * where its rejection is caught by the surrounding try/catch on the same
 * microtask the import would settle. See issue #1190.
 */
export async function renderersLoadComponent(
    loaders: Array<() => Promise<any>>,
    rendererClassNames: string[],
): Promise<RenderersLoadResult> {
    const settled = await Promise.all(
        loaders.map((loader, index) => {
            const name = rendererClassNames[index];
            return importRendererWithRetry(loader, name).then(
                (module) => ({ name, component: module.default }),
                (error) => {
                    console.error(
                        `Failed to load renderer "${name}" after retries:`,
                        error,
                    );
                    return { name, component: RendererLoadFailed };
                },
            );
        }),
    );
    // Derive `failedRenderers` from the settled array in loader order rather
    // than mutating from inside the parallel handlers — order is deterministic
    // and matches `rendererClassNames` regardless of resolution timing.
    const rendererClasses: Record<string, any> = {};
    const failedRenderers: string[] = [];
    for (const { name, component } of settled) {
        rendererClasses[name] = component;
        if (component === RendererLoadFailed) {
            failedRenderers.push(name);
        }
    }
    return { rendererClasses, failedRenderers };
}
