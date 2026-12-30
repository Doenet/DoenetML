import * as fs from "node:fs/promises";
import * as path from "node:path";
import ts from "typescript";

/**
 * Fail a package's build on a declaration in `dir` that imports a package the
 * published one doesn't bring: to whoever installs it, those types would be
 * `any`. For the `afterBuild` of `vite-plugin-dts`, whose `bundledPackages`
 * lists the packages whose types are written into the declarations instead.
 */
export async function checkDeclarations(
    dir: string,
    /** Whether whoever installs the package has this import. */
    isInstalled: (id: string) => boolean,
) {
    const problems: string[] = [];
    for (const name of await fs.readdir(dir)) {
        if (!name.endsWith(".d.ts")) continue;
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
