/** @type {import('tailwindcss').Config} */
export default {
    mode: "jit",
    // `dark:` follows the theme of the viewer an element is in, which its
    // frame names (`document.tsx`), not a class of the host's page.
    // `:where` keeps the rule as specific as one class would.
    darkMode: [
        "variant",
        '&:is(.doenet-viewer *):where([data-theme="dark"] > .doenet-viewer *)',
    ],
    content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}", "./src/**/*.css"],
    theme: {
        extend: {},
    },
    // The prototype's own component classes, which its CSS files `@apply`
    // across files (`graph.css` applies `dn-button-transparent`, which
    // applies `dn-button`, which applies `dn-outline`). Declared here, each
    // is known to every file; written in a file's `@layer components`, it
    // was known only to files Tailwind happened to process after that one,
    // so the build failed or passed by module order ("The
    // `dn-button-transparent` class does not exist").
    plugins: [
        ({ addComponents }) =>
            addComponents({
                ".dn-outline": {
                    "@apply outline-dotted outline-2 z-50": {},
                    outlineColor: "var(--dn-primary-accent)",
                },
                ".dn-button": {
                    "@apply px-4 py-2 text-sm font-medium transition-colors active:translate-y-[-1px]":
                        {},
                    "@apply focus-within:dn-outline": {},
                    "@apply active:drop-shadow-md active:shadow-md": {},
                    "@apply bg-white border border-gray-200 rounded-s-lg hover:bg-gray-100 hover:text-blue-700":
                        {},
                    "@apply hover:focus:ring-0": {},
                    "@apply dark:bg-gray-700 dark:border-gray-600 dark:text-white dark:hover:text-white dark:hover:bg-gray-700 dark:focus:text-white":
                        {},
                },
                ".dn-button-transparent": {
                    "@apply dn-button": {},
                    "@apply bg-transparent border border-transparent hover:bg-opacity-80":
                        {},
                    "@apply dark:bg-transparent dark:border-transparent dark:hover:bg-opacity-80":
                        {},
                },
                ".secondary": {
                    "@apply hover:bg-blue-500 hover:text-white": {},
                },
            }),
    ],
    // The preflight comes from `@editor-preflight` (postcss.config.js),
    // for the editor alone.
    corePlugins: { preflight: false },
};
