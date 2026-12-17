import { RootState } from "../../state/store";
import { elementsArraySelector } from "../../state/redux-slices/dast";

/** An element of the flat DAST as the layout reads it: its name, the ids
 * of its element children and its props. */
type Stored = {
    name?: string;
    children?: (string | { id: number })[];
    data?: { props?: Record<string, unknown> };
};

/** The element `id` of the store, if there is one. */
export function storedElement(state: RootState, id: number) {
    return elementsArraySelector(state)[id] as Stored | undefined;
}

/** The ids of the element children of `element`. */
export function elementChildren(element: Stored | undefined): number[] {
    return (element?.children ?? []).flatMap((child) =>
        typeof child === "string" ? [] : [child.id],
    );
}

/** The props of the children of `ids` named `name`, in order. */
export function childPropsNamed(
    state: RootState,
    ids: number[],
    name: string,
): Record<string, unknown>[] {
    return ids.flatMap((id) => {
        const child = storedElement(state, id);
        return child?.name === name ? [child.data?.props ?? {}] : [];
    });
}
