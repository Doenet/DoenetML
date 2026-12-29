/**
 * What an `<orbitalDiagram>` draws, as the cases check it (`renders` in
 * `docs/principles/README.md`): one row per sublevel, each with its label at
 * the left and its boxes, in the order written. The renderer
 * (`orbitalDiagram.tsx`) draws the first row written at the bottom, as the
 * lowest sublevel, so `orbitals` lists the rows from the bottom up. Both cores
 * send the rows as a list (`value`).
 */
import type { HeadlessFlatDastElement } from "@doenet/utils";

/** One row: its label, and what each box holds, its arrows from left to right
 * as `U` and `D` (`UD`), `""` for an empty one. */
export type OrbitalRow = { label: string; boxes: string[] };

export type OrbitalDiagramDescription = {
    kind: "orbitalDiagram";
    /** Its rows from the bottom up, `undefined` when a core sends none. */
    orbitals: OrbitalRow[] | undefined;
};

/** The fields a `renders` check may name for an orbital diagram. */
export const ORBITAL_FIELDS = new Set(["kind", "orbitals"]);

/** What an orbital diagram's element draws; `null` for any other element. */
export function describeOrbitalDiagram(
    element: HeadlessFlatDastElement,
): OrbitalDiagramDescription | null {
    if (element.name !== "orbitalDiagram") return null;
    const sent = (element.data?.props as Record<string, unknown> | undefined)
        ?.value;
    return {
        kind: "orbitalDiagram",
        orbitals: Array.isArray(sent)
            ? sent.map((row) => ({
                  label: String(row?.orbitalText ?? ""),
                  boxes: Array.isArray(row?.boxes) ? row.boxes.map(String) : [],
              }))
            : undefined,
    };
}

/** A row as a message writes it: `1s [UD]`, `2p [U][U][]`. */
function written({ label, boxes }: OrbitalRow): string {
    return `${label === "" ? "(no label)" : label} ${boxes.map((box) => `[${box}]`).join("")}`;
}

/** How a diagram drawn differs from the `orbitals` a check gives, whole: its
 * rows from the bottom up, each its label and its boxes. */
export function orbitalDiagramDifferences(
    want: Record<string, unknown>,
    got: OrbitalDiagramDescription,
): string[] {
    const differences: string[] = [];
    for (const [field, value] of Object.entries(want)) {
        if (!ORBITAL_FIELDS.has(field)) {
            differences.push(
                `it is drawn as an orbitalDiagram, which has no ${field}`,
            );
        } else if (field === "kind") {
            if (value !== got.kind) {
                differences.push(
                    `it is drawn as an orbitalDiagram, expected a ${value}`,
                );
            }
        } else {
            const expected = (value as OrbitalRow[]).map(written).join(", ");
            const drawn = got.orbitals?.map(written).join(", ");
            if (drawn !== expected) {
                differences.push(
                    `orbitals: ${drawn === undefined ? "not sent" : JSON.stringify(drawn)}, expected ${JSON.stringify(expected)}`,
                );
            }
        }
    }
    return differences;
}

/** What is wrong with a check's `orbitals`, each the end of a sentence. */
export function orbitalsProblems(orbitals: unknown): string[] {
    const isRow = (row: any) =>
        typeof row === "object" &&
        row !== null &&
        Object.keys(row).every((key) => key === "label" || key === "boxes") &&
        typeof row.label === "string" &&
        Array.isArray(row.boxes) &&
        row.boxes.every((box: unknown) => typeof box === "string");
    return Array.isArray(orbitals) && orbitals.every(isRow)
        ? []
        : [
              'orbitals is not a list of rows { label, boxes }, each box a text of U and D ("" for an empty one)',
          ];
}
