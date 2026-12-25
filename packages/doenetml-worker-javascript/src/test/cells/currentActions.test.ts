/**
 * The cells core's table of the actions each tag has in this core
 * (`cells-core/src/components/current_actions.rs`): every component class's
 * own and those it inherits, as a component of it is made with them. What the
 * table says decides which components report how long they are on screen and
 * which actions a `<callAction>` may name.
 *
 * To write the table again after an action or a class changes:
 * `UPDATE_CELLS_ACTIONS=1 npx vitest run src/test/cells/currentActions.test.ts`,
 * then `cargo fmt` in `packages/cells-core`.
 */
import { describe, expect, it } from "vitest";
import fs from "node:fs";
import path from "node:path";
import { allComponentClasses } from "../../ComponentTypes";

const TABLE = path.resolve(
    __dirname,
    "../../../../cells-core/crates/cells-core/src/components/current_actions.rs",
);
const BEGIN = "pub(crate) const BY_TAGS: &[(&str, &str)] = &[\n";
const END = "];\n";

/** The actions a component of class `cls` is made with. */
function actionsOf(cls: any): string[] {
    const made = new cls({
        serializedComponent: {},
        // The ones a constructor changes (`_ref`'s).
        stateVariableDefinitions: Object.fromEntries(
            [
                "value",
                "hidden",
                "extendIdx",
                "unresolvedPath",
                "originalPath",
            ].map((name) => [name, {}]),
        ),
        componentInfoObjects: {},
        coreFunctions: {},
        attributes: {},
        flags: {},
        ancestors: [],
    });
    return Object.keys(made.actions);
}

/** Every tag's actions, sorted, but those every component has. A class no
 * tag names (`_input`) is left out. */
function current(): Record<string, string[]> {
    const classes = allComponentClasses() as Record<string, any>;
    const every = new Set(actionsOf(classes._base));
    return Object.fromEntries(
        Object.keys(classes)
            .filter((tag) => !tag.startsWith("_"))
            .sort()
            .map((tag) => [
                tag,
                actionsOf(classes[tag])
                    .filter((a) => !every.has(a))
                    .sort(),
            ])
            .filter(([, actions]) => actions.length > 0),
    );
}

/** `words` as a Rust string, broken over lines of 80. */
function rustWords(words: string[]): string {
    const lines = [""];
    for (const word of words) {
        if (lines[lines.length - 1].length + word.length > 80) lines.push("");
        lines[lines.length - 1] += `${word} `;
    }
    return `"${lines.join("\\\n         ").trimEnd()}"`;
}

/** The table's rows for `actions`: tags with the same actions share one. */
function table(actions: Record<string, string[]>): string {
    const tags = new Map<string, string[]>();
    for (const [tag, acts] of Object.entries(actions)) {
        const key = acts.join(" ");
        tags.set(key, [...(tags.get(key) ?? []), tag]);
    }
    return [...tags]
        .map(
            ([acts, same]) =>
                `    (\n        ${rustWords(same)},\n        ${rustWords(acts.split(" "))},\n    ),\n`,
        )
        .join("");
}

/** The table `source` holds, by tag. */
function read(source: string): Record<string, string[]> {
    const begin = source.indexOf(BEGIN) + BEGIN.length;
    const body = source
        .slice(begin, source.indexOf(END, begin))
        .replace(/\\\n\s*/g, "");
    return Object.fromEntries(
        [...body.matchAll(/\(\s*"([^"]+)",\s*"([^"]+)",?\s*\)/g)].flatMap((m) =>
            m[1].split(" ").map((tag) => [tag, m[2].split(" ")]),
        ),
    );
}

describe("the cells core's table of this core's actions", () => {
    it("has every tag's actions, inherited ones too", () => {
        const want = current();
        let source = fs.readFileSync(TABLE, "utf8");
        if (process.env.UPDATE_CELLS_ACTIONS) {
            const begin = source.indexOf(BEGIN) + BEGIN.length;
            source =
                source.slice(0, begin) +
                table(want) +
                source.slice(source.indexOf(END, begin));
            fs.writeFileSync(TABLE, source);
        }
        expect(read(source)).toEqual(want);
    });

    it("reads an action a parent class assigns", () => {
        const want = current();
        for (const tag of ["p", "section", "ol", "sbsGroup"]) {
            expect(want[tag], tag).toContain("recordVisibilityChange");
        }
    });
});
