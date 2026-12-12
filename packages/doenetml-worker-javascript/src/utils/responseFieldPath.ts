/**
 * The path of the source of an `<answer>`'s response, for the `submitted`
 * event (ANSWERS-1.2): what an author writes after `submittedResponses.` to
 * reach that response, resolved from the answer as the field is.
 */

/**
 * A path an author writes (`r[2].mi`) as the resolver's parts, or
 * `undefined` when it isn't one of names with literal indices.
 */
function parsePath(path: string) {
    const parts = [];
    for (const piece of path.split(".")) {
        const match = piece.match(/^([\w-]+)((?:\[\d+\])*)$/);
        if (!match) {
            return undefined;
        }
        parts.push({
            type: "flatPathPart" as const,
            name: match[1],
            index: [...match[2].matchAll(/\[(\d+)\]/g)].map((m) => ({
                value: [m[1]],
            })),
        });
    }
    return parts;
}

/**
 * The shortest end of the source's root name (the simplest path to it from
 * the document, `rootNames`) that reaches it from the answer
 * (`answerIdx`): `mi`, or `sec1.m` where `m` alone is ambiguous, or
 * `r[2].mi`. `null` for a source with no name, or one no such path reaches
 * from the answer.
 */
export function fieldPathOfResponseSource({
    rootNames,
    resolvePath,
    answerIdx,
    sourceIdx,
}: {
    rootNames: Record<number, string> | undefined;
    resolvePath: ((...args: any[]) => any) | undefined;
    answerIdx: number;
    sourceIdx: number;
}): string | null {
    const rootName = rootNames?.[sourceIdx];
    if (!rootName || !resolvePath) {
        return null;
    }
    // the resolver's form (`r:2.mi`) as an author writes it (`r[2].mi`)
    const parts = rootName.replace(/:(\d+)/g, "[$1]").split(".");
    for (let start = parts.length - 1; start >= 0; start--) {
        const candidate = parts.slice(start).join(".");
        const path = parsePath(candidate);
        if (!path) {
            return null;
        }
        try {
            const resolution = resolvePath({ path }, answerIdx, false);
            if (
                resolution.nodeIdx === sourceIdx &&
                (resolution.unresolvedPath ?? []).length === 0
            ) {
                return candidate;
            }
        } catch {
            // names nothing, or more than one component, from the answer
        }
    }
    return null;
}
