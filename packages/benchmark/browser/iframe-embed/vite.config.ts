// Builds the host page of @doenet/doenetml-iframe (main.tsx) into dist/.
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
    root: __dirname,
    base: "./",
    plugins: [react()],
    build: { outDir: "dist", emptyOutDir: true },
});
