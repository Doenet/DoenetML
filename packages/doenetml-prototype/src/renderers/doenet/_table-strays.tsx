import React from "react";
import { shallowEqual } from "react-redux";
import type { FlatDastElementContent } from "@doenet/doenetml-worker";
import { useAppSelector } from "../../state/hooks";
import { elementsArraySelector } from "../../state/redux-slices/dast/slice";

/**
 * A table part's children with what it doesn't hold given a place of its
 * own, so the markup stays a table's: text, a value or an error box
 * written in a `<row>` among its cells (warning w0107) is drawn in a cell
 * of its own, and so is one written in a `<tabular>` among its rows, in a
 * row of its own. A `<div>`, a `<span>` or text directly in a `<tr>` or a
 * `<tbody>` is no table: a browser moves it out of the table, and React
 * warns. Each run of such children shares one place; text that is only
 * white space between them is dropped, as a table drops it.
 *
 * `children` are the part's children drawn (`passthroughChildren`), one per
 * entry of `node.children`; `holds` is the tag it holds (`cell`, `row`);
 * `place` draws a run of the rest, each with its tag (null for text or an
 * error).
 */
/** A child a table part doesn't hold: drawn, and its tag. */
export type Stray = { drawn: React.ReactNode; name: string | null };

export function useTableChildren(
    nodeChildren: FlatDastElementContent[],
    children: React.ReactNode,
    holds: string,
    place: (key: string, strays: Stray[]) => React.ReactNode,
): React.ReactNode {
    const names = useAppSelector(
        (state) =>
            nodeChildren.map((child) => {
                if (typeof child === "string") return null;
                const element = elementsArraySelector(state)[child.id] as
                    { type?: string; name?: string } | undefined;
                return element?.type === "element" ? element.name : null;
            }),
        shallowEqual,
    );
    const drawn = React.Children.toArray(children);
    if (
        drawn.length !== nodeChildren.length ||
        names.every((name) => name === holds)
    ) {
        return children;
    }
    const out: React.ReactNode[] = [];
    let strays: Stray[] = [];
    const flush = () => {
        if (strays.length > 0) {
            out.push(place(`stray-${out.length}`, strays));
            strays = [];
        }
    };
    nodeChildren.forEach((child, i) => {
        if (names[i] === holds) {
            flush();
            out.push(drawn[i]);
        } else if (typeof child !== "string" || child.trim() !== "") {
            strays.push({ drawn: drawn[i], name: names[i] ?? null });
        }
    });
    flush();
    return out;
}

/** `strays` as a row's content: a cell as it is, each run of the rest in a
 * cell of its own. */
export function inCells(strays: Stray[]): React.ReactNode[] {
    const out: React.ReactNode[] = [];
    let run: React.ReactNode[] = [];
    const flush = () => {
        if (run.length > 0) {
            out.push(<td key={`run-${out.length}`}>{run}</td>);
            run = [];
        }
    };
    for (const { drawn, name } of strays) {
        if (name === "cell") {
            flush();
            out.push(drawn);
        } else {
            run.push(drawn);
        }
    }
    flush();
    return out;
}
