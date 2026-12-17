import { createSlice, original } from "@reduxjs/toolkit";
import type { PayloadAction } from "@reduxjs/toolkit";
import type { RootState } from "../../store";
import { DastError, DastRoot } from "@doenet/parser";
import type {
    ActionResponse,
    FlatDastRootWithErrors,
} from "@doenet/doenetml-worker";

type ElementUpdates = ActionResponse["payload"];
type ElementUpdateWithNewElement = {
    newFlatDastElement?: FlatDastRootWithErrors["elements"][number];
};

// Define a type for the slice state
export interface DastState {
    /**
     * The DoenetML source string.
     */
    source: string;
    /**
     * The DAST tree derived from the source string.
     */
    dastFromSource: DastRoot;
    dastErrors: DastError[];
    flatDastRoot: FlatDastRootWithErrors;
}

// Define the initial state using that type
const initialState: DastState = {
    source: "",
    dastFromSource: { type: "root", children: [], sources: [] },
    dastErrors: [],
    flatDastRoot: { type: "root", children: [], elements: [], warnings: [] },
};

const dastSlice = createSlice({
    name: "dast",
    initialState,
    reducers: {
        _setSource: (state, action: PayloadAction<string>) => {
            state.source = action.payload;
        },
        _setDastFromSource: (state, action: PayloadAction<DastRoot>) => {
            state.dastFromSource = action.payload;
        },
        _setDastErrors: (state, action: PayloadAction<DastError[]>) => {
            state.dastErrors = action.payload;
        },
        _setFlatDastRoot: (
            state,
            action: PayloadAction<FlatDastRootWithErrors>,
        ) => {
            state.flatDastRoot = action.payload;
        },
        /** The root's children, as a reply's diff gives them when they
         * changed (ADR 0120). */
        _setRootChildren: (
            state,
            action: PayloadAction<FlatDastRootWithErrors["children"]>,
        ) => {
            state.flatDastRoot.children = action.payload;
        },
        /**
         * Upsert elements in flatDastRoot. Payload should be an array of
         * pairs [id, newElement].
         */
        updateElements: (
            state,
            action: PayloadAction<
                [number, FlatDastRootWithErrors["elements"][number]][]
            >,
        ) => {
            for (const [index, element] of action.payload) {
                state.flatDastRoot.elements[index] = element;
            }
        },
        /**
         * Process an `elementUpdate` coming from Core.
         */
        processElementUpdates: (state, action: PayloadAction<ElementUpdates>) =>
            applyElementUpdates(original(state) as DastState, action.payload),
    },
});

/**
 * The state after `updates`, built from `before` without Immer (#2931): a
 * drag that changes 10,000 elements took 80 ms in a draft's proxies and its
 * freezing. The elements array is copied once, and only an element an
 * update names is new, so every other element keeps its identity and its
 * `Element` does not render.
 */
function applyElementUpdates(
    before: DastState,
    updates: ElementUpdates,
): DastState {
    const elements = before.flatDastRoot.elements.slice();
    for (const [id, update] of Object.entries(updates)) {
        const index = Number(id);
        const updateWithNewElement = update as typeof update &
            ElementUpdateWithNewElement;
        // A JS-bridge synthetic wrapper (`<asList>`/`<_fragment>`) may
        // not yet exist in `elements`; the bridge ships the whole
        // element so we can upsert it before any parent references it.
        if (updateWithNewElement.newFlatDastElement) {
            elements[index] = updateWithNewElement.newFlatDastElement;
            continue;
        }

        const elm = elements[index];
        if (elm == null) {
            console.error(
                "Failed to find element in FlatDast with id =",
                id,
                "during element update request.",
            );
            continue;
        }

        // XXX The serializer in Core plays a trick where it treats errors and elements
        // as elements. Then at serialization time, it changes the type of an error to `"error"`.
        // The Typescript type exporting doesn't understand this trick, so we special case it manually.
        // @ts-ignore
        if (elm.type === "error") {
            throw new Error("Updating errors is not yet implemented");
        }
        const next: any = { ...elm };
        // XXX: Check the types to see if this is even possible
        if ((update as any).changedState) {
            const data: any = next.data ?? { id: index, props: {} };
            next.data = {
                ...data,
                props: {
                    ...(data.props ?? {}),
                    ...(update as any).changedState,
                },
            };
        }
        // XXX: Check the types to see if this is even possible
        if ((update as any).changedAttributes) {
            console.warn("Updating attributes is not yet implemented");
        }
        if (update.newChildren) {
            next.children = update.newChildren;
        }
        elements[index] = next;
    }
    return {
        ...before,
        flatDastRoot: { ...before.flatDastRoot, elements },
    };
}

/** The slice's reducer, but `processElementUpdates` bypasses Immer
 * (`applyElementUpdates`). */
export const dastReducer: typeof dastSlice.reducer = (state, action) =>
    state !== undefined && dastSlice.actions.processElementUpdates.match(action)
        ? applyElementUpdates(state, action.payload)
        : dastSlice.reducer(state, action);

/**
 * Synchronous actions that directly manipulate data in the store.
 */
export const _dastReducerActions = { ...dastSlice.actions };

const selfSelector = (state: RootState) => state.dast;
export const dastSelector = (state: RootState) =>
    selfSelector(state).dastFromSource;
export const flatDastSelector = (state: RootState) =>
    selfSelector(state).flatDastRoot;
export const doenetSourceSelector = (state: RootState) =>
    selfSelector(state).source;
export const errorsSelector = (state: RootState) =>
    selfSelector(state).dastErrors;

export const elementsArraySelector = (state: RootState) =>
    selfSelector(state).flatDastRoot.elements;
