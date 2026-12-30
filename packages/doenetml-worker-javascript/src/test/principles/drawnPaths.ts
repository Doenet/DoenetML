/**
 * A step's or a check's name that goes on from a graph to what is drawn in
 * it, `g/point[2]`: the second point drawn in the graph `g`, in the order
 * drawn. It names what has no name of its own: an entry a list, a
 * `<collect>` or a `<sort>` draws, a point an action adds, and what a bare
 * reference draws.
 *
 * What is counted is what the graph is sent to draw (`drawnInGraph`,
 * `./graphics.ts`), in document order, by the kinds `shows` lists
 * (`kindOf`), the same on both cores: each element drawn as that kind, named
 * or not, those of a group, a repeat, a list or a `<stickyGroup>` each on its
 * own. What is hidden isn't counted, nor an error box, nor what a drawn
 * component draws of its own (a polygon's vertices and their handles, the
 * graph's axes and its description).
 */
import type { HeadlessCore, HeadlessFlatDast } from "@doenet/utils";
import { elementDrawn } from "./correctness";
import { drawnInGraph, kindOf } from "./graphics";

/** What a name comes to: a component, or why it names none. */
export type NamedComponent =
    | {
          status: "resolved";
          component: { componentIdx: number; componentType: string };
          /** The graph it was reached through, for `g/point[2]`. */
          graphIdx?: number;
      }
    | { status: "failed"; why: string };

/** The parts of `g/point[2]`; `null` for a path from the root alone. */
export function drawnPathParts(
    name: string,
): { graph: string; kind: string; place: number } | null {
    if (!name.includes("/")) return null;
    const m = name.match(/^([^/]+)\/([A-Za-z]\w*)\[([1-9]\d*)\]$/);
    if (!m) {
        throw Error(
            `"${name}" is not a path to what a graph draws: write the graph, "/", a kind and its place from 1, such as "g/point[2]"`,
        );
    }
    return { graph: m[1], kind: m[2], place: Number(m[3]) };
}

/** The element `place`, from 1, of those drawn as a `kind` in the graph
 * `graphIdx`, or why there is none. `graph` is the graph's name. */
export function drawnAt(
    flatDast: HeadlessFlatDast,
    graphIdx: number,
    { graph, kind, place }: { graph: string; kind: string; place: number },
): { componentIdx: number; componentType: string } | string {
    const element = elementDrawn(flatDast, graphIdx);
    if (element === null) return `"${graph}" isn't drawn`;
    if (element.name !== "graph") {
        return `"${graph}" is drawn as a ${element.name}, not a graph`;
    }
    // A graph's description is drawn apart from it, as `shows` has it.
    const drawn = drawnInGraph(flatDast, element).filter(
        (el) => el.name !== "description",
    );
    const ofKind = drawn.filter((el) => kindOf(el) === kind);
    const found = ofKind[place - 1];
    if (!found) {
        const kinds = drawn.map(kindOf).join(", ") || "nothing";
        return `"${graph}" draws ${ofKind.length} of kind ${kind} (it draws ${kinds})`;
    }
    const componentIdx = found.data?.id;
    if (typeof componentIdx !== "number") {
        return `the ${kind} drawn there is sent with no id`;
    }
    // The type an action is chosen by: the component's own (an `endpoint` or
    // an `equilibriumPoint`, not the `point` it is drawn as), which the cells
    // core sends beside the name of the element where the two differ.
    const sent = found.data?.props?.componentType;
    return {
        componentIdx,
        componentType: typeof sent === "string" ? sent : found.name,
    };
}

/** What `name` names on `core`: a path from the document's root (a leading
 * `$` left out), or `g/point[2]`. */
export async function resolveName(
    core: HeadlessCore,
    name: string,
): Promise<NamedComponent> {
    const bare = name.startsWith("$") ? name.slice(1) : name;
    const parts = drawnPathParts(bare);
    const resolved = await core.resolvePath(parts?.graph ?? bare);
    if (resolved.status !== "resolved") {
        return {
            status: "failed",
            why: parts
                ? `"${parts.graph}" does not resolve (${resolved.status})`
                : `it does not resolve (${resolved.status})`,
        };
    }
    if (!parts) return resolved;
    const graphIdx = resolved.component.componentIdx;
    const found = drawnAt(await core.getFlatDast(), graphIdx, parts);
    return typeof found === "string"
        ? { status: "failed", why: found }
        : { status: "resolved", component: found, graphIdx };
}
