import path from "node:path";
import { fileURLToPath } from "node:url";
import type { Plugin } from "vite";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

/** What runs only documents of DoenetML 0.7, by path in this repository. */
const JS_CORE_PATHS = [
    "packages/doenetml-legacy/",
    "packages/doenetml-worker-javascript/",
    "packages/doenetml-worker-rust/",
    // The built worker that hosts the JavaScript core. The cells core's is in
    // `dist-cells/`.
    "packages/doenetml-worker/dist/index.js",
    "packages/doenetml-worker/dist/lib_doenetml_worker_bg.wasm",
];

/** The part of the JavaScript core that the module `id` is, if any. */
export function jsCorePathOf(id: string): string | undefined {
    const file = id.replace(/^\0/, "").replace(/[?#].*$/, "");
    const relative = path.relative(ROOT, file).split(path.sep).join("/");
    return JS_CORE_PATHS.find((start) => relative.startsWith(start));
}

/**
 * Fail a published package's build that reaches the JavaScript core: its
 * source, its built worker, its Rust half, or the viewer that draws its
 * documents. A type import is erased before the build sees it, so only code
 * counts.
 *
 * `scripts/check-published-files.mjs` checks the files a package publishes,
 * for what arrives by a copy rather than an import.
 */
export function noJsCorePlugin(): Plugin {
    return {
        name: "no-js-core",
        apply: "build",
        buildEnd(error) {
            if (error) return;
            const found = [...this.getModuleIds()].filter(jsCorePathOf);
            if (found.length === 0) return;
            const importers = (id: string) =>
                this.getModuleInfo(id)?.importers.join(", ") || "an entry";
            this.error(
                "This package is published, and only the cells core may be in it. " +
                    "Its build reaches the JavaScript core:\n" +
                    found
                        .map((id) => `  ${id}\n    from ${importers(id)}`)
                        .join("\n"),
            );
        },
    };
}

/**
 * Fail a build in which a module loaded with `import()` is also in the chunks
 * an entry loads at once: something imports it statically, and the split saves
 * nothing.
 *
 * @param entries the names of the entries to check.
 * @param within only `import()`s written in this directory count.
 * @param allowed modules, relative to the package, that are imported lazily for
 *   another reason.
 */
export function lazyModulesStayLazyPlugin({
    entries,
    within,
    allowed = [],
}: {
    entries: string[];
    within: string;
    allowed?: string[];
}): Plugin {
    let packageRoot = "";
    return {
        name: "lazy-modules-stay-lazy",
        apply: "build",
        configResolved(config) {
            packageRoot = config.root;
        },
        generateBundle(_options, bundle) {
            const directory = path.resolve(packageRoot, within) + path.sep;
            const lazy = new Map<string, string>();
            for (const id of this.getModuleIds()) {
                if (!id.startsWith(directory)) continue;
                for (const target of this.getModuleInfo(id)
                    ?.dynamicallyImportedIds ?? []) {
                    lazy.set(target, id);
                }
            }
            for (const file of allowed) {
                const id = path.resolve(packageRoot, file);
                if (!lazy.delete(id)) {
                    this.error(
                        `${file} may be loaded at once, but nothing loads it with import()`,
                    );
                }
            }
            if (lazy.size === 0) {
                this.error(`nothing in ${within}/ is loaded with import()`);
            }
            for (const name of entries) {
                const entry = Object.values(bundle).find(
                    (chunk) =>
                        chunk.type === "chunk" &&
                        chunk.isEntry &&
                        chunk.name === name,
                );
                if (!entry) this.error(`there is no entry called ${name}`);
                const seen = new Set([entry.fileName]);
                for (const file of seen) {
                    const chunk = bundle[file];
                    if (chunk?.type !== "chunk") continue;
                    chunk.imports.forEach((imported) => seen.add(imported));
                    for (const id of Object.keys(chunk.modules)) {
                        if (
                            chunk.modules[id].renderedLength > 0 &&
                            lazy.has(id)
                        )
                            this.error(
                                `${id} is loaded with import() from ${lazy.get(id)}, ` +
                                    `but is in ${file}, which ${name} loads at once`,
                            );
                    }
                }
            }
        },
    };
}
