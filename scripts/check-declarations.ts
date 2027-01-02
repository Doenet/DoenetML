import * as fs from "node:fs/promises";
import * as path from "node:path";
import ts from "typescript";

// The private packages whose types `@doenet/doenetml`'s own name, directly or
// through one another. By name: a pattern would match `package.json`'s dependencies
// only. The build fails on one that is missing (`checkDeclarations`).
export const BUNDLED_TYPES = [
    "@doenet/codemirror",
    "@doenet/doenetml-editor",
    "@doenet/doenetml-worker",
    "@doenet/doenetml-worker-javascript",
    "@doenet/doenetml-worker-rust",
    "@doenet/i18n",
    "@doenet/lsp-tools",
    "@doenet/parser",
    "@doenet/static-assets",
    "@doenet/utils",
    "@doenet/virtual-keyboard",
    "@types/unist",
    "@codemirror/autocomplete",
    "@codemirror/state",
    "@codemirror/view",
    "@uiw/react-codemirror",
    "style-mod",
    "vscode-jsonrpc",
    "vscode-languageserver-protocol",
    "vscode-languageserver-types",
];

/**
 * Fail a package's build on a declaration in `dir` that imports a package the
 * published one doesn't bring, or a file beside it that the rollup left out: to
 * whoever installs it, those types would be `any`. Fail it too when there is no
 * declaration at all. For the `afterBuild` of `vite-plugin-dts`, whose `bundledPackages`
 * lists the packages whose types are written into the declarations instead.
 */
export async function checkDeclarations(
    dir: string,
    /** Whether whoever installs the package has this import. */
    isInstalled: (id: string) => boolean,
) {
    const problems: string[] = [];
    const names = (await fs.readdir(dir)).filter((name) =>
        name.endsWith(".d.ts"),
    );
    if (names.length === 0) {
        throw new Error(`No declarations in ${dir}.`);
    }
    for (const name of names) {
        const file = path.join(dir, name);
        const { importedFiles, typeReferenceDirectives } = ts.preProcessFile(
            await fs.readFile(file, "utf-8"),
        );
        for (const { fileName } of [
            ...importedFiles,
            ...typeReferenceDirectives,
        ]) {
            if (!isInstalled(fileName)) {
                problems.push(`${file} imports ${fileName}`);
            }
        }
    }
    if (problems.length > 0) {
        throw new Error(
            `Types not in the package (add them to bundledPackages):\n${problems.join("\n")}`,
        );
    }
}
