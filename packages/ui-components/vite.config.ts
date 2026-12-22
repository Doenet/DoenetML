import { defineConfig } from "vite";
import dts from "vite-plugin-dts";
import { viteStaticCopy } from "vite-plugin-static-copy";
import { ignoreWireitCachesPlugin } from "../../scripts/vite-plugins";

// https://vitejs.dev/config/
export default defineConfig({
    base: "./",
    plugins: [
        ignoreWireitCachesPlugin(),
        dts({ rollupTypes: true }),
        // MathQuill's stylesheet ships as written, beside its fonts, so a
        // consumer's bundler resolves the fonts' urls as it did when the
        // stylesheet was in `@doenet/doenetml`'s source.
        //
        // Copied at `closeBundle`, after every `writeBundle` hook has run:
        // `dts` with `rollupTypes` removes every empty directory under
        // `dist` in its `writeBundle`, which Rollup runs alongside this
        // plugin's, so `dist/mathquill/fonts` was removed while it was
        // still empty and the copy of its first font failed (ENOENT).
        viteStaticCopy({
            hook: "closeBundle",
            targets: [
                {
                    src: ["src/mathquill/mathquill.css", "src/mathquill/fonts"],
                    dest: "mathquill/",
                },
            ],
        }),
    ],
    build: {
        minify: false,
        sourcemap: true,
        lib: {
            entry: {
                index: "./src/index.ts",
                mathquill: "./src/mathquill/index.ts",
            },
            formats: ["es"],
            cssFileName: "style",
        },
        rollupOptions: {
            external: [
                "ariakit",
                "classnames",
                "react",
                "react-dom",
                "@fortawesome/free-solid-svg-icons",
                "@fortawesome/react-fontawesome",
                "better-react-mathjax",
            ],
        },
    },
});
