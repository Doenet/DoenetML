//import { PluginOption, defineConfig } from "vite";
import { defineConfig } from "vitest/config";
import dts from "vite-plugin-dts";
import { version } from "./package.json";
import {
    cellsWasmNotInlinedPlugin,
    ignoreWireitCachesPlugin,
} from "../../scripts/vite-plugins";
import { noJsCorePlugin } from "../../scripts/published-build-guard";

// These are the dependencies that will not be bundled into the library.
const EXTERNAL_DEPS = ["react", "react-dom"];

/**
 * Whether the `pretext-xml` build (`--mode pretext-xml`) leaves an import
 * to its consumer: every package it imports by a bare name, so a consumer
 * that bundles it, such as `@doenet/doenetml`, takes the
 * parser, Redux and the xast tools once, not once of its own and once
 * again inside this library's chunk. An asset import (`?raw`,
 * `?url&inline`) stays bundled. The main build keeps `index` whole, as the
 * Python package runs it under Deno with only React mapped
 * (`doenetml-to-pretext-python/doenetml_to_pretext/import_map.json`).
 */
function isExternal(id: string): boolean {
    return (
        !id.includes("?") &&
        !id.startsWith("\0") &&
        !id.startsWith(".") &&
        !id.startsWith("/") &&
        !/^[a-zA-Z]:/.test(id)
    );
}

// https://vitejs.dev/config/
export default defineConfig(({ mode }) => {
    // If we call vite build --mode="development", we want to deactivate `lib` mode so that html assets get built.
    // This is so we can copy them into our `demos` package for inclusion in the website.
    const devBuild = mode === "development";
    // The second pass of `build`: `pretext-xml` again, over the first
    // pass's, with its packages left to the consumer (`isExternal`).
    const pretextXmlBuild = mode === "pretext-xml";
    return {
        base: "./",
        plugins: [
            ignoreWireitCachesPlugin(),
            // The cells glue's own default URL for its WASM would inline it
            // a second time; `src/cells-core.ts` always hands it the bytes.
            cellsWasmNotInlinedPlugin(),
            // The Python package publishes this build to PyPI.
            noJsCorePlugin(),
            ...(pretextXmlBuild ? [] : [dts({ rollupTypes: true })]),
        ],
        server: {
            host: "0.0.0.0",
            port: 8012,
        },
        define: {
            DOENETML_VERSION: JSON.stringify(version),
        },
        build: {
            minify: false,
            emptyOutDir: !pretextXmlBuild,
            lib: !devBuild && {
                entry: pretextXmlBuild
                    ? { "pretext-xml": "./src/pretext-xml.ts" }
                    : {
                          index: "./src/index.ts",
                          "pretext-xml": "./src/pretext-xml.ts",
                      },
                formats: ["es"],
                cssFileName: "style",
            },
            rollupOptions: devBuild
                ? undefined
                : {
                      external: pretextXmlBuild ? isExternal : EXTERNAL_DEPS,
                      output: {
                          globals: Object.fromEntries(
                              EXTERNAL_DEPS.map((dep) => [dep, dep]),
                          ),
                      },
                  },
        },
        test: {
            // The export's tests start a browser, whose startup alone can take
            // longer than vitest's 5 s default; a wedged session costs its
            // round-trip budget plus one retry (`test/utils/run-through-core.ts`).
            testTimeout: 60000,
        },
    };
});
