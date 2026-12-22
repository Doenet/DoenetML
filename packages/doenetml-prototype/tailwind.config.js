/** @type {import('tailwindcss').Config} */
export default {
    mode: "jit",
    darkMode: "class",
    content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}", "./src/**/*.css"],
    theme: {
        extend: {},
    },
    plugins: [],
    // The preflight comes from `@editor-preflight` (postcss.config.js),
    // for the editor alone.
    corePlugins: { preflight: false },
};
