import React from "react";
import {
    hasCoarsePrimaryPointer,
    subscribeToPrimaryPointerType,
} from "@doenet/utils";

/** Whether the primary pointer is coarse (a touch screen). */
export function useHasCoarsePrimaryPointer(): boolean {
    return React.useSyncExternalStore(
        subscribeToPrimaryPointerType,
        hasCoarsePrimaryPointer,
        () => false,
    );
}
