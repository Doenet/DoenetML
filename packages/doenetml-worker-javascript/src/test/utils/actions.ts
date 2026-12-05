import { PublicDoenetMLCore } from "../../CoreWorker";

export async function submitAnswer({
    componentIdx,
    core,
}: {
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "submitAnswer",
        args: {},
    });
}

export async function callAction({
    componentIdx,
    core,
}: {
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "callAction",
        args: {},
    });
}

export async function updateValue({
    componentIdx,
    core,
}: {
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "updateValue",
        args: {},
    });
}

export async function triggerActions({
    componentIdx,
    core,
}: {
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "triggerActions",
        args: {},
    });
}

export async function updateTextInputValue({
    text,
    componentIdx,
    core,
}: {
    text: string;
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "updateImmediateValue",
        args: { text },
    });
    await core.requestAction({
        componentIdx,
        actionName: "updateValue",
        args: {},
    });
}

export async function updateTextInputImmediateValue({
    text,
    componentIdx,
    core,
}: {
    text: string;
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "updateImmediateValue",
        args: { text },
    });
}

export async function updateTextInputValueToImmediateValue({
    componentIdx,
    core,
}: {
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "updateValue",
        args: {},
    });
}

export async function updateMathInputValue({
    latex,
    componentIdx,
    core,
}: {
    latex: string;
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "updateRawValue",
        args: { rawRendererValue: latex },
    });
    await core.requestAction({
        componentIdx,
        actionName: "updateValue",
        args: {},
    });
}

export async function updateMathInputImmediateValue({
    latex,
    componentIdx,
    core,
}: {
    latex: string;
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "updateRawValue",
        args: { rawRendererValue: latex },
    });
}

export async function updateMathInputValueToImmediateValue({
    componentIdx,
    core,
}: {
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "updateValue",
        args: {},
    });
}

export async function updateBooleanInputValue({
    boolean,
    componentIdx,
    core,
}: {
    boolean: boolean;
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "updateBoolean",
        args: { boolean },
    });
}

export async function updateMatrixInputValue({
    latex,
    componentIdx,
    rowInd,
    colInd,
    core,
    stateVariables,
}: {
    latex: string;
    componentIdx: number;
    rowInd: number;
    colInd: number;
    core: PublicDoenetMLCore;
    stateVariables?: any;
}) {
    if (stateVariables === undefined) {
        stateVariables = await core.returnAllStateVariables(false, true);
    }

    let matrixInput = stateVariables[componentIdx];
    let numColumns = matrixInput.stateValues.numColumns;
    let childInd = colInd + numColumns * rowInd;

    let matrixInputCellIdx = matrixInput.activeChildren[childInd]?.componentIdx;

    if (matrixInputCellIdx) {
        await core.requestAction({
            componentIdx: matrixInputCellIdx,
            actionName: "updateRawValue",
            args: { rawRendererValue: latex },
        });

        stateVariables = await core.returnAllStateVariables(false, true);

        await core.requestAction({
            componentIdx: matrixInputCellIdx,
            actionName: "updateValue",
            args: {},
        });

        stateVariables = await core.returnAllStateVariables(false, true);
    }
}

export async function updateMatrixInputImmediateValue({
    latex,
    componentIdx,
    rowInd,
    colInd,
    core,
    stateVariables,
}: {
    latex: string;
    componentIdx: number;
    rowInd: number;
    colInd: number;
    core: PublicDoenetMLCore;
    stateVariables?: any;
}) {
    if (stateVariables === undefined) {
        stateVariables = await core.returnAllStateVariables(false, true);
    }

    let matrixInput = stateVariables[componentIdx];
    let numColumns = matrixInput.stateValues.numColumns;
    let childInd = colInd + numColumns * rowInd;

    let matrixInputCellIdx = matrixInput.activeChildren[childInd]?.componentIdx;

    if (matrixInputCellIdx) {
        await core.requestAction({
            componentIdx: matrixInputCellIdx,
            actionName: "updateRawValue",
            args: { rawRendererValue: latex },
        });
    }
}

export async function updateMatrixInputValueToImmediateValue({
    componentIdx,
    rowInd,
    colInd,
    core,
    stateVariables,
}: {
    componentIdx: number;
    rowInd: number;
    colInd: number;
    core: PublicDoenetMLCore;
    stateVariables?: any;
}) {
    if (stateVariables === undefined) {
        stateVariables = await core.returnAllStateVariables(false, true);
    }

    let matrixInput = stateVariables[componentIdx];
    let numColumns = matrixInput.stateValues.numColumns;
    let childInd = colInd + numColumns * rowInd;

    let matrixInputCellIdx = matrixInput.activeChildren[childInd]?.componentIdx;

    if (matrixInputCellIdx) {
        await core.requestAction({
            componentIdx: matrixInputCellIdx,
            actionName: "updateValue",
            args: {},
        });
    }
}

async function fractionInputPartIdx({
    componentIdx,
    part,
    core,
    stateVariables,
}: {
    componentIdx: number;
    part: "numerator" | "denominator";
    core: PublicDoenetMLCore;
    stateVariables?: any;
}) {
    if (stateVariables === undefined) {
        stateVariables = await core.returnAllStateVariables(false, true);
    }
    let fractionInput = stateVariables[componentIdx];
    let childInd = part === "denominator" ? 1 : 0;
    return fractionInput.activeChildren[childInd]?.componentIdx;
}

export async function updateFractionInputValue({
    latex,
    componentIdx,
    part,
    core,
}: {
    latex: string;
    componentIdx: number;
    part: "numerator" | "denominator";
    core: PublicDoenetMLCore;
}) {
    let partIdx = await fractionInputPartIdx({ componentIdx, part, core });

    if (partIdx !== undefined) {
        await core.requestAction({
            componentIdx: partIdx,
            actionName: "updateRawValue",
            args: { rawRendererValue: latex },
        });
        await core.requestAction({
            componentIdx: partIdx,
            actionName: "updateValue",
            args: {},
        });
    }
}

export async function updateFractionInputImmediateValue({
    latex,
    componentIdx,
    part,
    core,
}: {
    latex: string;
    componentIdx: number;
    part: "numerator" | "denominator";
    core: PublicDoenetMLCore;
}) {
    let partIdx = await fractionInputPartIdx({ componentIdx, part, core });

    if (partIdx !== undefined) {
        await core.requestAction({
            componentIdx: partIdx,
            actionName: "updateRawValue",
            args: { rawRendererValue: latex },
        });
    }
}

export async function updateFractionInputValueToImmediateValue({
    componentIdx,
    part,
    core,
}: {
    componentIdx: number;
    part: "numerator" | "denominator";
    core: PublicDoenetMLCore;
}) {
    let partIdx = await fractionInputPartIdx({ componentIdx, part, core });

    if (partIdx !== undefined) {
        await core.requestAction({
            componentIdx: partIdx,
            actionName: "updateValue",
            args: {},
        });
    }
}

export async function updateMatrixInputNumRows({
    numRows,
    componentIdx,
    core,
}: {
    numRows: number;
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "updateNumRows",
        args: { numRows },
    });
}

export async function updateMatrixInputNumColumns({
    numColumns,
    componentIdx,
    core,
}: {
    numColumns: number;
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "updateNumColumns",
        args: { numColumns },
    });
}

export async function focusPoint({
    componentIdx,
    core,
}: {
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "pointFocused",
        args: { componentIdx },
    });
}

export async function clickPoint({
    componentIdx,
    core,
}: {
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "pointClicked",
        args: { componentIdx },
    });
}

/**
 * Click a component that has a `*Clicked` action, such as a `<text>`
 * (`textClicked`) or an `<image>` (`imageClicked`).
 */
export async function clickComponent({
    componentIdx,
    actionName,
    core,
}: {
    componentIdx: number;
    actionName: string;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName,
        args: { componentIdx },
    });
}

export async function movePoint({
    componentIdx,
    x,
    y,
    z,
    core,
}: {
    componentIdx: number;
    x?: number;
    y?: number;
    z?: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "movePoint",
        args: { x, y, z },
    });
}

export async function moveVector({
    componentIdx,
    headcoords,
    tailcoords,
    core,
}: {
    componentIdx: number;
    headcoords?: number[];
    tailcoords?: number[];
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "moveVector",
        args: { headcoords, tailcoords },
    });
}

export async function moveRay({
    componentIdx,
    endpointcoords,
    throughcoords,
    core,
}: {
    componentIdx: number;
    endpointcoords?: number[];
    throughcoords?: number[];
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "moveRay",
        args: { endpointcoords, throughcoords },
    });
}

export async function moveLine({
    componentIdx,
    point1coords,
    point2coords,
    core,
}: {
    componentIdx: number;
    point1coords: number[];
    point2coords: number[];
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "moveLine",
        args: { point1coords, point2coords },
    });
}

export async function moveLineSegment({
    componentIdx,
    point1coords,
    point2coords,
    core,
}: {
    componentIdx: number;
    point1coords?: number[];
    point2coords?: number[];
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "moveLineSegment",
        args: { point1coords, point2coords },
    });
}

export async function movePolyline({
    componentIdx,
    pointCoords,
    core,
}: {
    componentIdx: number;
    pointCoords: Record<number, number[]>;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "movePolyline",
        args: { pointCoords },
    });
}

export async function movePolygon({
    componentIdx,
    pointCoords,
    core,
}: {
    componentIdx: number;
    pointCoords: Record<number, number[]>;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "movePolygon",
        args: { pointCoords },
    });
}

export async function moveCircle({
    componentIdx,
    cx,
    cy,
    core,
}: {
    componentIdx: number;
    cx: number;
    cy: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "moveCircle",
        args: { center: [cx, cy] },
    });
}

export async function moveControlVector({
    componentIdx,
    controlVectorInds,
    controlVector,
    core,
}: {
    componentIdx: number;
    controlVectorInds: number[];
    controlVector: number[];
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "moveControlVector",
        args: { controlVectorInds, controlVector },
    });
}

export async function moveThroughPoint({
    componentIdx,
    throughPointInd,
    throughPoint,
    core,
}: {
    componentIdx: number;
    throughPointInd: number;
    throughPoint: number[];
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "moveThroughPoint",
        args: { throughPointInd, throughPoint },
    });
}

export async function moveButton({
    componentIdx,
    x,
    y,
    core,
}: {
    componentIdx: number;
    x: number;
    y: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "moveButton",
        args: { x, y },
    });
}

export async function moveInput({
    componentIdx,
    x,
    y,
    core,
}: {
    componentIdx: number;
    x: number;
    y: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "moveInput",
        args: { x, y },
    });
}

export async function moveText({
    componentIdx,
    x,
    y,
    core,
}: {
    componentIdx: number;
    x: number;
    y: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "moveText",
        args: { x, y },
    });
}

export async function moveMath({
    componentIdx,
    x,
    y,
    core,
}: {
    componentIdx: number;
    x: number;
    y: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "moveMath",
        args: { x, y },
    });
}

export async function moveNumber({
    componentIdx,
    x,
    y,
    core,
}: {
    componentIdx: number;
    x: number;
    y: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "moveNumber",
        args: { x, y },
    });
}

export async function moveLabel({
    componentIdx,
    x,
    y,
    core,
}: {
    componentIdx: number;
    x: number;
    y: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "moveLabel",
        args: { x, y },
    });
}

export async function updateSelectedIndices({
    componentIdx,
    selectedIndices,
    core,
}: {
    componentIdx: number;
    selectedIndices: number[];
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "updateSelectedIndices",
        args: { selectedIndices },
    });
}

/**
 * Match (or unmatch) the premise and response written `premise`-th and
 * `response`-th. The action knows items only by display slot, so this
 * translates through the matching's `premiseOrder` and `responseOrder`, as
 * the renderer's slots do.
 */
export async function setMatch({
    componentIdx,
    premise,
    response,
    matched = true,
    core,
}: {
    componentIdx: number;
    premise: number;
    response: number;
    matched?: boolean;
    core: PublicDoenetMLCore;
}) {
    const { premiseOrder, responseOrder } = (
        await core.returnAllStateVariables(false, true)
    )[componentIdx].stateValues;
    await core.requestAction({
        componentIdx,
        actionName: "setMatch",
        args: {
            premiseSlot: premiseOrder.indexOf(premise) + 1,
            responseSlot: responseOrder.indexOf(response) + 1,
            matched,
        },
    });
}

export async function clearMatches({
    componentIdx,
    core,
}: {
    componentIdx: number;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "clearMatches",
        args: {},
    });
}

/**
 * Move the block written `blockIndex`-th. The action knows blocks only by
 * pile slot, so this translates through the parsons' `blockOrder`, as the
 * renderer's slots do.
 */
export async function moveParsonsBlock({
    componentIdx,
    blockIndex,
    toArea,
    toPosition,
    core,
}: {
    componentIdx: number;
    blockIndex: number;
    toArea: "solution" | "unused";
    toPosition?: number;
    core: PublicDoenetMLCore;
}) {
    const blockOrder: number[] = (
        await core.returnAllStateVariables(false, true)
    )[componentIdx].stateValues.blockOrder;
    await core.requestAction({
        componentIdx,
        actionName: "moveBlock",
        args: { slot: blockOrder.indexOf(blockIndex) + 1, toArea, toPosition },
    });
}

export async function focusChanged({
    componentIdx,
    focused,
    core,
}: {
    componentIdx: number;
    focused: boolean;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "focusChanged",
        args: { focused },
    });
}

export async function movePolygonCenter({
    componentIdx,
    center,
    core,
}: {
    componentIdx: number;
    center: [number, number];
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        componentIdx,
        actionName: "movePolygonCenter",
        args: { center },
    });
}
