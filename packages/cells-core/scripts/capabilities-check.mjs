#!/usr/bin/env node
// Checks scripts/capabilities.mjs against the source: every entry names a
// file, a folder or a function that exists, and no file is in two
// capabilities. Part of `npm run lint`, so a rename cannot quietly empty a
// capability.

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import capabilities from "./capabilities.mjs";

const repo = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const src = path.join(repo, "crates/cells-core/src");
const problems = [];
const owner = new Map();

for (const cap of capabilities) {
    for (const entry of cap.entries) {
        const [where, fn] = entry.split("::");
        const full = path.join(src, where);
        const stat = fs.statSync(full, { throwIfNoEntry: false });
        if (!stat || stat.isDirectory() !== where.endsWith("/")) {
            problems.push(`${cap.name}: no ${where}`);
            continue;
        }
        if (fn) {
            const text = fs.readFileSync(full, "utf8");
            if (!new RegExp(`\\bfn ${fn}\\b`).test(text))
                problems.push(`${cap.name}: no fn ${fn} in ${where}`);
            continue;
        }
        const other = owner.get(where);
        if (other) problems.push(`${where} is in ${other} and ${cap.name}`);
        owner.set(where, cap.name);
    }
}
// A file under a folder another capability lists.
for (const [where, name] of owner)
    for (const [folder, other] of owner)
        if (
            folder.endsWith("/") &&
            where !== folder &&
            where.startsWith(folder)
        )
            problems.push(`${where} is in ${name} and ${other}`);

for (const p of problems) console.error(p);
if (problems.length) process.exit(1);
