/** @type {import('tailwindcss').Config} */
export default {
    mode: "jit",
    darkMode: "class",
    content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}", "./src/**/*.css"],
    theme: {
        extend: {},
    },
    plugins: [],
    // The preflight comes from `@scoped-preflight` (postcss.config.js),
    // kept out of the document.
    corePlugins: { preflight: false },
};
