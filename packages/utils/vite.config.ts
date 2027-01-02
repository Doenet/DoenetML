import { defineConfig } from "vite";
import dts from "vite-plugin-dts";
import { ignoreWireitCachesPlugin } from "../../scripts/vite-plugins";

// https://vitejs.dev/config/
export default defineConfig({
    base: "./",
    plugins: [
        ignoreWireitCachesPlugin(),
        dts({ rollupTypes: true, pathsToAliases: false }),
    ],
    build: {
        minify: false,
        sourcemap: true,
        lib: {
            entry: {
                index: "./src/index.ts",
                diagnosticMarkdown:
                    "./src/diagnostics/renderDiagnosticMarkdownHtml.ts",
                parseInlineMarkdown: "./src/markdown/parseInlineMarkdown.ts",
                style: "./src/style/index.ts",
                // The descriptions alone, without the palettes and the contrast
                // checks beside them: the cells core's worker renders them,
                // and is held to a size (`check-cells-size.mjs`).
                styleDescriptions: "./src/style/styleDescriptions.ts",
                // Its own entry, paired with the matching `exports` subpath in
                // package.json, so the language server can reach it without
                // the root barrel. See
                // `packages/lsp-tools/test/no-root-utils-import.test.ts`.
                mathInputFunctionNames:
                    "./src/components/mathInputFunctionNames.ts",
                mathjax: "./src/math/MathJaxContext.tsx",
                // The PreFigure conversion of a graph (#2925), shared by the
                // JS core, the viewer and the PreTeXt export.
                prefigure: "./src/prefigure/index.ts",
                // The PreFigure runtime loader, sanitizing and diagcess, for
                // every viewer that draws a diagram. An entry apart from
                // `prefigure`, which the worker and Node load: this one needs
                // a DOM (src/prefigure/runtime/index.ts).
                prefigureRuntime: "./src/prefigure/runtime/index.ts",
            },
            formats: ["es"],
        },
        rollupOptions: {
            external: [
                "react",
                "react-dom",
                "@fortawesome/free-solid-svg-icons",
                "@fortawesome/react-fontawesome",
                "better-react-mathjax",
                "math-expressions",
                // Resolved by the viewer that bundles the PreFigure runtime
                // entry, so a page has one copy.
                "dompurify",
                // Left as a bare import rather than inlined. Consumers of this
                // package overwhelmingly depend on `@doenet/i18n` themselves —
                // the viewer formats diagnostics with it, the worker raises
                // them — and inlining a second copy here would put two Fluent
                // bundles, two message catalogs and two parsers in the same
                // application. Externalized, the consumer's bundler resolves
                // one. See `packages/lsp/scripts/check-server-bundle.mjs` for
                // the check that it also stays out of the language server.
                "@doenet/i18n",
            ],
        },
    },
});
