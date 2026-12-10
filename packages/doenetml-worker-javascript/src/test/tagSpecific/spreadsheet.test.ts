import { describe, expect, it, vi } from "vitest";
import { createTestCore, ResolvePathToNodeIdx } from "../utils/test-core";
import { updateMathInputValue } from "../utils/actions";
import { PublicDoenetMLCore } from "../../CoreWorker";
import me from "math-expressions";

const Mock = vi.fn();
vi.stubGlobal("postMessage", Mock);
vi.mock("hyperformula");

async function changeSpreadsheetText({
    componentIdx,
    row,
    column,
    text = "",
    prevText = "",
    core,
}: {
    componentIdx: number;
    row: number;
    column: number;
    text?: string;
    prevText?: string;
    core: PublicDoenetMLCore;
}) {
    await core.requestAction({
        actionName: "onChange",
        componentIdx,
        args: { changes: [[row - 1, column - 1, prevText, text]] },
    });
}

describe("Spreadsheet tag tests @group1", async () => {
    it("empty spreadsheet", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <spreadsheet name="spreadsheet1" minNumRows="4" minNumColumns="4" />
  `,
        });

        // check have spreadsheet cells
        let stateVariables = await core.returnAllStateVariables(false, true);

        const ssIdx = await resolvePathToNodeIdx("spreadsheet1");
        expect(Array.isArray(stateVariables[ssIdx].stateValues.cells)).eq(true);

        // enter text in B3
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 3,
            column: 2,
            text: "hello",
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[ssIdx].stateValues.cells[2][1]).eq("hello");

        // delete text in B3
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 3,
            column: 2,
            text: "",
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[ssIdx].stateValues.cells[2][1]).eq("");

        // enter text in A1
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 1,
            column: 1,
            text: "first",
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[ssIdx].stateValues.cells[0][0]).eq("first");
        expect(stateVariables[ssIdx].stateValues.cells[2][1]).eq("");

        // enter text in D2
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 2,
            column: 4,
            text: "right",
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[ssIdx].stateValues.cells[0][0]).eq("first");
        expect(stateVariables[ssIdx].stateValues.cells[2][1]).eq("");
        expect(stateVariables[ssIdx].stateValues.cells[1][3]).eq("right");
    });

    it("spreadsheet with cell children", { tags: ["internal"] }, async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <spreadsheet name="spreadsheet1">
        <cell name="cell1">first</cell>
        <cell name="cell2" colNum="C" rowNum="3">hello</cell>
        <cell name="cell3">bye</cell>
        <cell name="cell4" colNum="B">before</cell>
        <cell name="cell5" rowNum="2">above</cell>
    </spreadsheet>
  `,
        });

        const ssIdx = await resolvePathToNodeIdx("spreadsheet1");

        async function check_items(A1: string, C1: string, C3: string) {
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(stateVariables[ssIdx].stateValues.cells[0][0]).eq(A1);
            expect(stateVariables[ssIdx].stateValues.cells[2][2]).eq(C3);
            expect(stateVariables[ssIdx].stateValues.cells[2][3]).eq("bye");
            expect(stateVariables[ssIdx].stateValues.cells[2][1]).eq("before");
            expect(stateVariables[ssIdx].stateValues.cells[1][1]).eq("above");
            expect(stateVariables[ssIdx].stateValues.cells[0][2]).eq(C1);
            expect(
                stateVariables[await resolvePathToNodeIdx("cell1")].stateValues
                    .text,
            ).eq(A1);
            expect(
                stateVariables[await resolvePathToNodeIdx("cell2")].stateValues
                    .text,
            ).eq(C3);
            expect(
                stateVariables[await resolvePathToNodeIdx("cell3")].stateValues
                    .text,
            ).eq("bye");
            expect(
                stateVariables[await resolvePathToNodeIdx("cell4")].stateValues
                    .text,
            ).eq("before");
            expect(
                stateVariables[await resolvePathToNodeIdx("cell5")].stateValues
                    .text,
            ).eq("above");
        }

        let A1 = "first";
        let C1 = "";
        let C3 = "hello";

        await check_items(A1, C1, C3);

        // overwrite text in A1
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 1,
            column: 1,
            prevText: A1,
            text: "new",
            core,
        });
        A1 = "new";
        await check_items(A1, C1, C3);

        // enter text in new cell C1
        C1 = "third";
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 1,
            column: 3,
            text: C1,
            core,
        });
        await check_items(A1, C1, C3);

        // delete text in C3
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 3,
            column: 3,
            prevText: C3,
            text: "",
            core,
        });
        C3 = "";
        await check_items(A1, C1, C3);
    });

    it(
        "copy individual cells into new spreadsheet",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
    <spreadsheet name="ss1">
        <cell name="c1">first</cell>
        <cell name="c2" colNum="C" rowNum="3">hello</cell>
        <cell name="c3">bye</cell>
        <cell name="c4" colNum="4" rowNum="4">last</cell>
        <cell name="c5" colNum="B" rowNum="A">mid</cell>
    </spreadsheet>

    <spreadsheet name="ss2">
        <cell extend="$c4" name="c4a" />
        <cell colNum="A" extend="$c2" name="c2a" />
        <cell extend="$c3" name="c3a" />
        <cell colNum="2" rowNum="4" extend="$c1" name="c1a" />
        <cell rowNum="2" extend="$c5" name="c5a" />
    </spreadsheet>

    <spreadsheet extend="$ss1" name="ss1a" />
    <spreadsheet extend="$ss2" name="ss2a" />
    <spreadsheet extend="$ss1a" name="ss1b" />
    <spreadsheet extend="$ss2a" name="ss2b" />
  `,
            });

            let cellLocations = {
                1: [
                    [1, 1],
                    [4, 2],
                ],
                2: [
                    [3, 3],
                    [3, 1],
                ],
                3: [
                    [3, 4],
                    [3, 2],
                ],
                4: [
                    [4, 4],
                    [4, 4],
                ],
                5: [
                    [1, 2],
                    [2, 2],
                ],
                6: [
                    [2, 2],
                    [1, 3],
                ],
            };

            let cellIndices = {
                1: ["c1", "c1a"],
                2: ["c2", "c2a"],
                3: ["c3", "c3a"],
                4: ["c4", "c4a"],
                5: ["c5", "c5a"],
            };

            let spreadsheetNames = {
                0: ["ss1", "ss1a", "ss1b"],
                1: ["ss2", "ss2a", "ss2b"],
            };

            async function check_items(cellValues: Record<string, string>) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                for (let cellNum in cellIndices) {
                    for (let ind in cellIndices[cellNum]) {
                        expect(
                            stateVariables[
                                await resolvePathToNodeIdx(
                                    cellIndices[cellNum][ind],
                                )
                            ].stateValues.text,
                        ).eq(cellValues[cellNum]);
                    }
                }

                for (let ssNum in spreadsheetNames) {
                    for (let ssInd in spreadsheetNames[ssNum]) {
                        let ssName = spreadsheetNames[ssNum][ssInd];
                        for (let cellNum in cellLocations) {
                            let cLoc = cellLocations[cellNum][ssNum];
                            let effectiveNum =
                                cellNum === "6" && ssNum === "1"
                                    ? "6b"
                                    : cellNum;
                            expect(
                                stateVariables[
                                    await resolvePathToNodeIdx(ssName)
                                ].stateValues.cells[cLoc[0] - 1][cLoc[1] - 1],
                            ).eq(cellValues[effectiveNum]);
                        }
                    }
                }
            }

            let cellValues: Record<string, string> = {
                1: "first",
                2: "hello",
                3: "bye",
                4: "last",
                5: "mid",
                6: "",
                "6b": "",
            };

            await check_items(cellValues);

            let allCellValues = {
                1: ["apple", "red", "up", "soft", "happy", "monday"],
                2: ["banana", "purple", "down", "hard", "sad", "tuesday"],
                3: ["grape", "black", "left", "smooth", "serious", "wednesday"],
                4: [
                    "orange",
                    "green",
                    "right",
                    "prickly",
                    "determined",
                    "thursday",
                ],
                5: [
                    "melon",
                    "yellow",
                    "middle",
                    "rough",
                    "impulsive",
                    "friday",
                ],
                6: ["pear", "brown", "back", "dimpled", "passive", "saturday"],
            };

            let valueInd = -1;
            for (let ssNumChange in spreadsheetNames) {
                for (let ssIndChange in spreadsheetNames[ssNumChange]) {
                    let ssNameChange =
                        spreadsheetNames[ssNumChange][ssIndChange];
                    valueInd++;

                    for (let cellNum in allCellValues) {
                        let cLoc = cellLocations[cellNum][ssNumChange];
                        let effectiveNum =
                            cellNum === "6" && ssNumChange === "1"
                                ? "6b"
                                : cellNum;
                        await changeSpreadsheetText({
                            componentIdx:
                                await resolvePathToNodeIdx(ssNameChange),
                            row: cLoc[0],
                            column: cLoc[1],
                            prevText: cellValues[effectiveNum],
                            text: allCellValues[cellNum][valueInd],
                            core,
                        });
                        cellValues[effectiveNum] =
                            allCellValues[cellNum][valueInd];
                    }

                    await check_items(cellValues);
                }
            }
        },
    );

    it(
        "copy spreadsheet cells into new spreadsheet",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <spreadsheet name="ss1">
    <cell name="c1">first</cell>
    <cell name="c2" colNum="C" rowNum="3">hello</cell>
    <cell name="c3">bye</cell>
    <cell name="c4" colNum="4" rowNum="4">last</cell>
    <cell name="c5" colNum="B" rowNum="A">mid</cell>
  </spreadsheet>

  <spreadsheet name="ss2">
    <cell colNum="D" rowNum="4" extend="$ss1.cellD4" name="c4a" />
    <cell colNum="A" rowNum="3" extend="$ss1.cellC3" name="c2a" />
    <cell extend="$ss1.cellD3" name="c3a" />
    <cell colNum="2" rowNum="4" extend="$ss1.cellA1" name="c1a" />
    <cell rowNum="2" colNum="b" extend="$ss1.cellb1" name="c5a" />
  </spreadsheet>

  <spreadsheet extend="$ss1" name="ss1a" />
  <spreadsheet extend="$ss2" name="ss2a" />
  <spreadsheet extend="$ss1a" name="ss1b" />
  <spreadsheet extend="$ss2a" name="ss2b" />
  `,
            });

            let cellLocations = {
                1: [
                    [1, 1],
                    [4, 2],
                ],
                2: [
                    [3, 3],
                    [3, 1],
                ],
                3: [
                    [3, 4],
                    [3, 2],
                ],
                4: [
                    [4, 4],
                    [4, 4],
                ],
                5: [
                    [1, 2],
                    [2, 2],
                ],
                6: [
                    [2, 2],
                    [1, 3],
                ],
            };

            let cellIndices = {
                1: ["c1", "c1a"],
                2: ["c2", "c2a"],
                3: ["c3", "c3a"],
                4: ["c4", "c4a"],
                5: ["c5", "c5a"],
            };

            let spreadsheetNames = {
                0: ["ss1", "ss1a", "ss1b"],
                1: ["ss2", "ss2a", "ss2b"],
            };

            async function check_items(cellValues: Record<string, string>) {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                for (let cellNum in cellIndices) {
                    for (let ind in cellIndices[cellNum]) {
                        expect(
                            stateVariables[
                                await resolvePathToNodeIdx(
                                    cellIndices[cellNum][ind],
                                )
                            ].stateValues.text,
                        ).eq(cellValues[cellNum]);
                    }
                }

                for (let ssNum in spreadsheetNames) {
                    for (let ssInd in spreadsheetNames[ssNum]) {
                        let ssName = spreadsheetNames[ssNum][ssInd];
                        for (let cellNum in cellLocations) {
                            let cLoc = cellLocations[cellNum][ssNum];
                            let effectiveNum =
                                cellNum === "6" && ssNum === "1"
                                    ? "6b"
                                    : cellNum;
                            expect(
                                stateVariables[
                                    await resolvePathToNodeIdx(ssName)
                                ].stateValues.cells[cLoc[0] - 1][cLoc[1] - 1],
                            ).eq(cellValues[effectiveNum]);
                        }
                    }
                }
            }

            let cellValues: Record<string, string> = {
                1: "first",
                2: "hello",
                3: "bye",
                4: "last",
                5: "mid",
                6: "",
                "6b": "",
            };

            await check_items(cellValues);

            let allCellValues = {
                1: ["apple", "red", "up", "soft", "happy", "monday"],
                2: ["banana", "purple", "down", "hard", "sad", "tuesday"],
                3: ["grape", "black", "left", "smooth", "serious", "wednesday"],
                4: [
                    "orange",
                    "green",
                    "right",
                    "prickly",
                    "determined",
                    "thursday",
                ],
                5: [
                    "melon",
                    "yellow",
                    "middle",
                    "rough",
                    "impulsive",
                    "friday",
                ],
                6: ["pear", "brown", "back", "dimpled", "passive", "saturday"],
            };

            let valueInd = -1;
            for (let ssNumChange in spreadsheetNames) {
                for (let ssIndChange in spreadsheetNames[ssNumChange]) {
                    let ssNameChange =
                        spreadsheetNames[ssNumChange][ssIndChange];
                    valueInd++;

                    for (let cellNum in allCellValues) {
                        let cLoc = cellLocations[cellNum][ssNumChange];
                        let effectiveNum =
                            cellNum === "6" && ssNumChange === "1"
                                ? "6b"
                                : cellNum;
                        await changeSpreadsheetText({
                            componentIdx:
                                await resolvePathToNodeIdx(ssNameChange),
                            row: cLoc[0],
                            column: cLoc[1],
                            prevText: cellValues[effectiveNum],
                            text: allCellValues[cellNum][valueInd],
                            core,
                        });
                        cellValues[effectiveNum] =
                            allCellValues[cellNum][valueInd];
                    }

                    await check_items(cellValues);
                }
            }
        },
    );

    it("build spreadsheet from cells and rows", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<spreadsheet name="spreadsheet1">
    <row><cell name="cell1">A1</cell><cell name="cell2">B1</cell><cell name="cell3" colNum="D">D1</cell></row>
    <row><cell name="cell4" colNum="2">B2</cell><cell name="cell5">C2</cell></row>
    <row rowNum="5"><cell name="cell6">A5</cell><cell name="cell7" colNum="F">F5</cell></row>
    <row><cell name="cell8" colNum="3">C6</cell><cell name="cell9">D6</cell></row>
    <cell name="cell10">A7</cell>
</spreadsheet>
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        const ssIdx = await resolvePathToNodeIdx("spreadsheet1");
        expect(stateVariables[ssIdx].stateValues.numRows).eq(7);
        expect(stateVariables[ssIdx].stateValues.numColumns).eq(6);
        expect(stateVariables[ssIdx].stateValues.cells[0][0]).eq("A1");
        expect(stateVariables[ssIdx].stateValues.cells[0][1]).eq("B1");
        expect(stateVariables[ssIdx].stateValues.cells[0][3]).eq("D1");
        expect(stateVariables[ssIdx].stateValues.cells[1][1]).eq("B2");
        expect(stateVariables[ssIdx].stateValues.cells[1][2]).eq("C2");
        expect(stateVariables[ssIdx].stateValues.cells[4][0]).eq("A5");
        expect(stateVariables[ssIdx].stateValues.cells[4][5]).eq("F5");
        expect(stateVariables[ssIdx].stateValues.cells[5][2]).eq("C6");
        expect(stateVariables[ssIdx].stateValues.cells[5][3]).eq("D6");
        expect(stateVariables[ssIdx].stateValues.cells[6][0]).eq("A7");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell1")].stateValues
                .text,
        ).eq("A1");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell2")].stateValues
                .text,
        ).eq("B1");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell3")].stateValues
                .text,
        ).eq("D1");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell4")].stateValues
                .text,
        ).eq("B2");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell5")].stateValues
                .text,
        ).eq("C2");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell6")].stateValues
                .text,
        ).eq("A5");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell7")].stateValues
                .text,
        ).eq("F5");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell8")].stateValues
                .text,
        ).eq("C6");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell9")].stateValues
                .text,
        ).eq("D6");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell10")].stateValues
                .text,
        ).eq("A7");

        for (let ind = 1; ind <= 7; ind++) {
            await changeSpreadsheetText({
                componentIdx: ssIdx,
                row: ind,
                column: 1,
                text: `row${ind}`,
                core,
            });
        }

        stateVariables = await core.returnAllStateVariables(false, true);
        for (let ind = 1; ind <= 7; ind++) {
            expect(stateVariables[ssIdx].stateValues.cells[ind - 1][0]).eq(
                `row${ind}`,
            );
        }
        expect(
            stateVariables[await resolvePathToNodeIdx("cell1")].stateValues
                .text,
        ).eq("row1");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell6")].stateValues
                .text,
        ).eq("row5");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell10")].stateValues
                .text,
        ).eq("row7");
    });

    it("build spreadsheet from cells and columns", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <spreadsheet name="spreadsheet1">
  <column><cell name="cell1">A1</cell><cell name="cell2">A2</cell><cell name="cell3" rowNum="D">A4</cell></column>
  <column><cell name="cell4" rowNum="2">B2</cell><cell name="cell5">B3</cell></column>
  <column colNum="5"><cell name="cell6">E1</cell><cell name="cell7" rowNum="F">E6</cell></column>
  <column><cell name="cell8" rowNum="3">F3</cell><cell name="cell9">F4</cell></column>
  <cell name="cell10">G1</cell>
  </spreadsheet>
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);

        const ssIdx = await resolvePathToNodeIdx("spreadsheet1");
        expect(stateVariables[ssIdx].stateValues.numRows).eq(6);
        expect(stateVariables[ssIdx].stateValues.numColumns).eq(7);
        expect(stateVariables[ssIdx].stateValues.cells[0][0]).eq("A1");
        expect(stateVariables[ssIdx].stateValues.cells[1][0]).eq("A2");
        expect(stateVariables[ssIdx].stateValues.cells[3][0]).eq("A4");
        expect(stateVariables[ssIdx].stateValues.cells[1][1]).eq("B2");
        expect(stateVariables[ssIdx].stateValues.cells[2][1]).eq("B3");
        expect(stateVariables[ssIdx].stateValues.cells[0][4]).eq("E1");
        expect(stateVariables[ssIdx].stateValues.cells[5][4]).eq("E6");
        expect(stateVariables[ssIdx].stateValues.cells[2][5]).eq("F3");
        expect(stateVariables[ssIdx].stateValues.cells[3][5]).eq("F4");
        expect(stateVariables[ssIdx].stateValues.cells[0][6]).eq("G1");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell1")].stateValues
                .text,
        ).eq("A1");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell2")].stateValues
                .text,
        ).eq("A2");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell3")].stateValues
                .text,
        ).eq("A4");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell4")].stateValues
                .text,
        ).eq("B2");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell5")].stateValues
                .text,
        ).eq("B3");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell6")].stateValues
                .text,
        ).eq("E1");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell7")].stateValues
                .text,
        ).eq("E6");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell8")].stateValues
                .text,
        ).eq("F3");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell9")].stateValues
                .text,
        ).eq("F4");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell10")].stateValues
                .text,
        ).eq("G1");

        for (let ind = 1; ind <= 7; ind++) {
            await changeSpreadsheetText({
                componentIdx: ssIdx,
                row: 1,
                column: ind,
                text: `column${ind}`,
                core,
            });
        }
        stateVariables = await core.returnAllStateVariables(false, true);
        for (let ind = 1; ind <= 7; ind++) {
            expect(stateVariables[ssIdx].stateValues.cells[0][ind - 1]).eq(
                `column${ind}`,
            );
        }
        expect(
            stateVariables[await resolvePathToNodeIdx("cell1")].stateValues
                .text,
        ).eq("column1");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell6")].stateValues
                .text,
        ).eq("column5");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell10")].stateValues
                .text,
        ).eq("column7");
    });

    it("build spreadsheet with cellBlocks", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <spreadsheet name="spreadsheet1">
    <cellBlock rowNum="2" colNum="3">
        <row rowNum="2"><cell name="cell1">C3</cell><cell name="cell2">D3</cell></row>
        <column colNum="3"><cell name="cell3">E2</cell><cell name="cell4">E3</cell></column>
    </cellBlock>
    <cell name="cell5">F2</cell>
    <cellBlock>
        <cell name="cell6">G2</cell>
        <cell name="cell7" rowNum="3">G4</cell>
    </cellBlock>
    <cellBlock rowNum="5">
        <cell name="cell8">G5</cell><cell name="cell9">H5</cell>
    </cellBlock>
    <cellBlock colNum="A">
        <cell name="cell10">A5</cell>
        <cell name="cell11" rowNum="2" colNum="2">B6</cell>
    </cellBlock>
    <cell name="cell12">C5</cell>
  </spreadsheet>
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        const ssIdx = await resolvePathToNodeIdx("spreadsheet1");
        expect(stateVariables[ssIdx].stateValues.numRows).eq(6);
        expect(stateVariables[ssIdx].stateValues.numColumns).eq(8);
        expect(stateVariables[ssIdx].stateValues.cells[2][2]).eq("C3");
        expect(stateVariables[ssIdx].stateValues.cells[2][3]).eq("D3");
        expect(stateVariables[ssIdx].stateValues.cells[1][4]).eq("E2");
        expect(stateVariables[ssIdx].stateValues.cells[2][4]).eq("E3");
        expect(stateVariables[ssIdx].stateValues.cells[1][5]).eq("F2");
        expect(stateVariables[ssIdx].stateValues.cells[1][6]).eq("G2");
        expect(stateVariables[ssIdx].stateValues.cells[3][6]).eq("G4");
        expect(stateVariables[ssIdx].stateValues.cells[4][6]).eq("G5");
        expect(stateVariables[ssIdx].stateValues.cells[4][7]).eq("H5");
        expect(stateVariables[ssIdx].stateValues.cells[4][0]).eq("A5");
        expect(stateVariables[ssIdx].stateValues.cells[5][1]).eq("B6");
        expect(stateVariables[ssIdx].stateValues.cells[4][2]).eq("C5");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell1")].stateValues
                .text,
        ).eq("C3");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell2")].stateValues
                .text,
        ).eq("D3");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell3")].stateValues
                .text,
        ).eq("E2");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell4")].stateValues
                .text,
        ).eq("E3");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell5")].stateValues
                .text,
        ).eq("F2");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell6")].stateValues
                .text,
        ).eq("G2");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell7")].stateValues
                .text,
        ).eq("G4");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell8")].stateValues
                .text,
        ).eq("G5");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell9")].stateValues
                .text,
        ).eq("H5");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell10")].stateValues
                .text,
        ).eq("A5");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell11")].stateValues
                .text,
        ).eq("B6");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell12")].stateValues
                .text,
        ).eq("C5");

        for (let ind = 1; ind <= 8; ind++) {
            await changeSpreadsheetText({
                componentIdx: ssIdx,
                row: 5,
                column: ind,
                text: `column${ind}`,
                core,
            });
        }

        stateVariables = await core.returnAllStateVariables(false, true);
        for (let ind = 1; ind <= 8; ind++) {
            expect(stateVariables[ssIdx].stateValues.cells[4][ind - 1]).eq(
                `column${ind}`,
            );
        }
        expect(
            stateVariables[await resolvePathToNodeIdx("cell8")].stateValues
                .text,
        ).eq("column7");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell9")].stateValues
                .text,
        ).eq("column8");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell10")].stateValues
                .text,
        ).eq("column1");
        expect(
            stateVariables[await resolvePathToNodeIdx("cell12")].stateValues
                .text,
        ).eq("column3");
    });

    it("copy spreadsheet with cellBlocks", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <spreadsheet name="spreadsheet1">
    <row><cell>A1</cell><cell>B1</cell><cell>C1</cell></row>
    <column><cell rowNum="2">A2</cell><cell>A3</cell><cell>A4</cell></column>
    <cellBlock rowNum="2">
        <cell>B2</cell><cell>C2</cell><cell>D2</cell>
        <row rowNum="2"><cell>B3</cell><cell>C3</cell><cell>D3</cell></row>
    </cellBlock>
    <cell rowNum="4">B4</cell><cell>C4</cell><cell>D4</cell>
    <cell rowNum="1">D1</cell>
  </spreadsheet>

  <spreadsheet name="spreadsheet2">
    $spreadsheet1.rangeC3D4
    $spreadsheet1.rangeA1B4
    <cellBlock rowNum="3" colNum="1" extend="$spreadsheet1.rangeD2C1" />
  </spreadsheet>
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        const ssIdx = await resolvePathToNodeIdx("spreadsheet1");
        expect(stateVariables[ssIdx].stateValues.numRows).eq(4);
        expect(stateVariables[ssIdx].stateValues.numColumns).eq(4);
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.numRows,
        ).eq(4);
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.numColumns,
        ).eq(4);
        for (let row = 1; row <= 4; row++) {
            for (let col = 1; col <= 4; col++) {
                expect(
                    stateVariables[ssIdx].stateValues.cells[row - 1][col - 1],
                ).eq(`${String.fromCharCode(64 + col)}${row}`);
            }
        }
        for (let row = 3; row <= 4; row++) {
            for (let col = 3; col <= 4; col++) {
                expect(
                    stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                        .stateValues.cells[row - 3][col - 3],
                ).eq(`${String.fromCharCode(64 + col)}${row}`);
            }
        }
        for (let row = 1; row <= 4; row++) {
            for (let col = 1; col <= 2; col++) {
                expect(
                    stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                        .stateValues.cells[row - 1][col + 1],
                ).eq(`${String.fromCharCode(64 + col)}${row}`);
            }
        }
        for (let row = 1; row <= 2; row++) {
            for (let col = 3; col <= 4; col++) {
                expect(
                    stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                        .stateValues.cells[row + 1][col - 3],
                ).eq(`${String.fromCharCode(64 + col)}${row}`);
            }
        }

        // enter text into third row of first spreadsheet
        for (let ind = 1; ind <= 4; ind++) {
            await changeSpreadsheetText({
                componentIdx: ssIdx,
                row: 3,
                column: ind,
                text: `column${ind}`,
                core,
            });
        }
        stateVariables = await core.returnAllStateVariables(false, true);
        for (let ind = 1; ind <= 4; ind++) {
            expect(stateVariables[ssIdx].stateValues.cells[2][ind - 1]).eq(
                `column${ind}`,
            );
        }
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.cells[2][2],
        ).eq(`column1`);
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.cells[2][3],
        ).eq(`column2`);
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.cells[0][0],
        ).eq(`column3`);
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.cells[0][1],
        ).eq(`column4`);

        // enter text into second column of second spreadsheet
        for (let ind = 1; ind <= 4; ind++) {
            await changeSpreadsheetText({
                componentIdx: await resolvePathToNodeIdx("spreadsheet2"),
                row: ind,
                column: 2,
                text: `row${ind}`,
                core,
            });
        }

        stateVariables = await core.returnAllStateVariables(false, true);
        for (let ind = 1; ind <= 4; ind++) {
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[ind - 1][1],
            ).eq(`row${ind}`);
        }
        expect(stateVariables[ssIdx].stateValues.cells[2][3]).eq(`row1`);
        expect(stateVariables[ssIdx].stateValues.cells[3][3]).eq(`row2`);
        expect(stateVariables[ssIdx].stateValues.cells[0][3]).eq(`row3`);
        expect(stateVariables[ssIdx].stateValues.cells[1][3]).eq(`row4`);
    });

    it("copy spreadsheet with rows and columns", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <spreadsheet name="spreadsheet1">
    <row><cell>A1</cell><cell>B1</cell><cell>C1</cell></row>
    <column><cell rowNum="2">A2</cell><cell>A3</cell><cell>A4</cell></column>
    <cellBlock rowNum="2">
        <cell>B2</cell><cell>C2</cell><cell>D2</cell>
        <row rowNum="2"><cell>B3</cell><cell>C3</cell><cell>D3</cell></row>
    </cellBlock>
    <cell rowNum="4">B4</cell><cell>C4</cell><cell>D4</cell>
    <cell rowNum="1">D1</cell>
  </spreadsheet>

  <spreadsheet name="spreadsheet2">
    <row extend="$spreadsheet1.row2" rowNum="3" />
    <column extend="$spreadsheet1.column3" colNum="5" />
    $spreadsheet1.rowA
    $spreadsheet1.columnB
  </spreadsheet>
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        const ssIdx = await resolvePathToNodeIdx("spreadsheet1");
        expect(stateVariables[ssIdx].stateValues.numRows).eq(4);
        expect(stateVariables[ssIdx].stateValues.numColumns).eq(4);
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.numRows,
        ).eq(4);
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.numColumns,
        ).eq(6);
        for (let row = 1; row <= 4; row++) {
            for (let col = 1; col <= 4; col++) {
                expect(
                    stateVariables[ssIdx].stateValues.cells[row - 1][col - 1],
                ).eq(`${String.fromCharCode(64 + col)}${row}`);
            }
        }
        for (let row = 1; row <= 2; row++) {
            for (let col = 1; col <= 4; col++) {
                expect(
                    stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                        .stateValues.cells[row - 1][col - 1],
                ).eq("");
            }
        }
        for (let col = 1; col <= 4; col++) {
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[2][col - 1],
            ).eq(`${String.fromCharCode(64 + col)}2`);
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[3][col - 1],
            ).eq(`${String.fromCharCode(64 + col)}1`);
        }
        for (let row = 1; row <= 4; row++) {
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[row - 1][4],
            ).eq(`C${row}`);
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[row - 1][5],
            ).eq(`B${row}`);
        }

        // enter text into second row of first spreadsheet
        for (let ind = 1; ind <= 4; ind++) {
            await changeSpreadsheetText({
                componentIdx: ssIdx,
                row: 2,
                column: ind,
                text: `column${ind}`,
                core,
            });
        }
        stateVariables = await core.returnAllStateVariables(false, true);
        for (let ind = 1; ind <= 4; ind++) {
            expect(stateVariables[ssIdx].stateValues.cells[1][ind - 1]).eq(
                `column${ind}`,
            );
        }
        // becomes third row of second spreadsheet
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.cells[2][0],
        ).eq(`column1`);
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.cells[2][1],
        ).eq(`column2`);
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.cells[2][2],
        ).eq(`column3`);
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.cells[2][3],
        ).eq(`column4`);

        // fifth and sixth column ref third and second column
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.cells[1][4],
        ).eq(`column3`);
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.cells[1][5],
        ).eq(`column2`);

        // enter text into fifth column of second spreadsheet
        for (let ind = 1; ind <= 4; ind++) {
            await changeSpreadsheetText({
                componentIdx: await resolvePathToNodeIdx("spreadsheet2"),
                row: ind,
                column: 5,
                text: `row${ind}`,
                core,
            });
        }

        stateVariables = await core.returnAllStateVariables(false, true);
        for (let ind = 1; ind <= 4; ind++) {
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[ind - 1][4],
            ).eq(`row${ind}`);
        }

        //comes third column of first spreadsheet
        expect(stateVariables[ssIdx].stateValues.cells[0][2]).eq(`row1`);
        expect(stateVariables[ssIdx].stateValues.cells[1][2]).eq(`row2`);
        expect(stateVariables[ssIdx].stateValues.cells[2][2]).eq(`row3`);
        expect(stateVariables[ssIdx].stateValues.cells[3][2]).eq(`row4`);

        // third and fourth row of second spreadsheet also change due
        // changes in second and first row of first spreadsheet
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.cells[2][2],
        ).eq(`row2`);
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.cells[3][2],
        ).eq(`row1`);
    });

    it("copy all spreadsheet cells shifted", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <spreadsheet name="spreadsheet1" minNumRows="3" minNumColumns="3">
    <cell>A1</cell><cell>B1</cell><cell>C1</cell>
    <cell rowNum="2" colNum="1">A2</cell><cell>B2</cell><cell>C2</cell>
    <cell rowNum="3" colNum="1">A3</cell><cell>B3</cell><cell>C3</cell>
  </spreadsheet>

  <spreadsheet name="spreadsheet2">
    <cellBlock extend="$spreadsheet1.cells" rowNum="3" colNum="2" />
  </spreadsheet>
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        const ssIdx = await resolvePathToNodeIdx("spreadsheet1");
        expect(stateVariables[ssIdx].stateValues.numRows).eq(3);
        expect(stateVariables[ssIdx].stateValues.numColumns).eq(3);
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.numRows,
        ).eq(5);
        expect(
            stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                .stateValues.numColumns,
        ).eq(4);
        for (let row = 1; row <= 3; row++) {
            for (let col = 1; col <= 3; col++) {
                expect(
                    stateVariables[ssIdx].stateValues.cells[row - 1][col - 1],
                ).eq(`${String.fromCharCode(64 + col)}${row}`);
            }
        }
        for (let row = 1; row <= 3; row++) {
            for (let col = 1; col <= 3; col++) {
                expect(
                    stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                        .stateValues.cells[row + 1][col],
                ).eq(`${String.fromCharCode(64 + col)}${row}`);
            }
        }

        // enter text into second row of first spreadsheet
        for (let ind = 1; ind <= 3; ind++) {
            await changeSpreadsheetText({
                componentIdx: ssIdx,
                row: 2,
                column: ind,
                text: `column${ind}`,
                core,
            });
        }

        stateVariables = await core.returnAllStateVariables(false, true);
        for (let ind = 1; ind <= 3; ind++) {
            expect(stateVariables[ssIdx].stateValues.cells[1][ind - 1]).eq(
                `column${ind}`,
            );
        }
        for (let ind = 1; ind <= 3; ind++) {
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[3][ind],
            ).eq(`column${ind}`);
        }

        // enter text into fourth column of second spreadsheet
        for (let ind = 1; ind <= 5; ind++) {
            await changeSpreadsheetText({
                componentIdx: await resolvePathToNodeIdx("spreadsheet2"),
                row: ind,
                column: 4,
                text: `row${ind}`,
                core,
            });
        }

        stateVariables = await core.returnAllStateVariables(false, true);
        for (let ind = 1; ind <= 5; ind++) {
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[ind - 1][3],
            ).eq(`row${ind}`);
        }

        //becomes third column of first spreadsheet
        expect(stateVariables[ssIdx].stateValues.cells[0][2]).eq(`row3`);
        expect(stateVariables[ssIdx].stateValues.cells[1][2]).eq(`row4`);
        expect(stateVariables[ssIdx].stateValues.cells[2][2]).eq(`row5`);
    });

    it("copy spreadsheet cells ignores cell col/row num", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <spreadsheet name="spreadsheet1">
    <cell colNum="5">alpha</cell>
    <cell>beta</cell>
    <cell rowNum="2">gamma</cell>
  </spreadsheet>
  
  <spreadsheet name="spreadsheet2">
    $spreadsheet1.rangeE1F2
    <cellBlock extend="$spreadsheet1.rangeE1F2" colNum="4" />
    <cellBlock extend="$spreadsheet1.rangeE1F2" rowNum="3" />
  </spreadsheet>  
  `,
        });

        let cellBlockUpperLefts = [
            [0, 0],
            [0, 3],
            [2, 3],
        ];

        let stateVariables = await core.returnAllStateVariables(false, true);
        const ssIdx = await resolvePathToNodeIdx("spreadsheet1");
        expect(stateVariables[ssIdx].stateValues.cells[0][4]).eq("alpha");
        expect(stateVariables[ssIdx].stateValues.cells[0][5]).eq("beta");
        expect(stateVariables[ssIdx].stateValues.cells[1][5]).eq("gamma");
        for (let inds of cellBlockUpperLefts) {
            let row = inds[0];
            let col = inds[1];
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[row][col],
            ).eq("alpha");
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[row][col + 1],
            ).eq("beta");
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[row + 1][col + 1],
            ).eq("gamma");
        }

        // enter text in first spreadsheet block
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 1,
            column: 5,
            text: `a`,
            core,
        });
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 1,
            column: 6,
            text: `b`,
            core,
        });
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 2,
            column: 5,
            text: `c`,
            core,
        });
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 2,
            column: 6,
            text: `d`,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[ssIdx].stateValues.cells[0][4]).eq("a");
        expect(stateVariables[ssIdx].stateValues.cells[0][5]).eq("b");
        expect(stateVariables[ssIdx].stateValues.cells[1][4]).eq("c");
        expect(stateVariables[ssIdx].stateValues.cells[1][5]).eq("d");
        for (let inds of cellBlockUpperLefts) {
            let row = inds[0];
            let col = inds[1];
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[row][col],
            ).eq("a");
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[row][col + 1],
            ).eq("b");
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[row + 1][col],
            ).eq("c");
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[row + 1][col + 1],
            ).eq("d");
        }

        // enter text in other spreadsheet blocks
        await changeSpreadsheetText({
            componentIdx: await resolvePathToNodeIdx("spreadsheet2"),
            row: 1,
            column: 1,
            text: `first`,
            core,
        });
        await changeSpreadsheetText({
            componentIdx: await resolvePathToNodeIdx("spreadsheet2"),
            row: 1,
            column: 5,
            text: `second`,
            core,
        });
        await changeSpreadsheetText({
            componentIdx: await resolvePathToNodeIdx("spreadsheet2"),
            row: 4,
            column: 4,
            text: `third`,
            core,
        });
        await changeSpreadsheetText({
            componentIdx: await resolvePathToNodeIdx("spreadsheet2"),
            row: 4,
            column: 5,
            text: `fourth`,
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(stateVariables[ssIdx].stateValues.cells[0][4]).eq("first");
        expect(stateVariables[ssIdx].stateValues.cells[0][5]).eq("second");
        expect(stateVariables[ssIdx].stateValues.cells[1][4]).eq("third");
        expect(stateVariables[ssIdx].stateValues.cells[1][5]).eq("fourth");
        for (let inds of cellBlockUpperLefts) {
            let row = inds[0];
            let col = inds[1];
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[row][col],
            ).eq("first");
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[row][col + 1],
            ).eq("second");
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[row + 1][col],
            ).eq("third");
            expect(
                stateVariables[await resolvePathToNodeIdx("spreadsheet2")]
                    .stateValues.cells[row + 1][col + 1],
            ).eq("fourth");
        }
    });

    it("spreadsheet prefill", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <math name="m1">x^2</math>
  <text name="t1">hello</text>
  <number name="n1">5</number>
  <boolean name="b1">true</boolean>

  <spreadsheet name="spreadsheet1" minNumRows="2" minNumColumns="4">
  <row>
    <cell prefill="$m1" />
    <cell prefill="$t1" />
    <cell prefill="$n1" />
    <cell prefill="$b1" />
  </row>
  </spreadsheet>
  `,
        });

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("m1")].stateValues.latex,
        ).eq("x^{2}");
        expect(
            stateVariables[await resolvePathToNodeIdx("t1")].stateValues.value,
        ).eq("hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n1")].stateValues.value,
        ).eq(5);
        expect(
            stateVariables[await resolvePathToNodeIdx("b1")].stateValues.value,
        ).eq(true);
        const ssIdx = await resolvePathToNodeIdx("spreadsheet1");
        expect(stateVariables[ssIdx].stateValues.cells[0][0]).eq("x²");
        expect(stateVariables[ssIdx].stateValues.cells[0][1]).eq("hello");
        expect(stateVariables[ssIdx].stateValues.cells[0][2]).eq("5");
        expect(stateVariables[ssIdx].stateValues.cells[0][3]).eq("true");

        // changing spreadsheet doesn't change prefill sources
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 1,
            column: 1,
            text: "3(-",
            core,
        });
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 1,
            column: 2,
            text: "bye",
            core,
        });
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 1,
            column: 3,
            text: "ab",
            core,
        });
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            row: 1,
            column: 4,
            text: "1+q",
            core,
        });

        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("m1")].stateValues.latex,
        ).eq("x^{2}");
        expect(
            stateVariables[await resolvePathToNodeIdx("t1")].stateValues.value,
        ).eq("hello");
        expect(
            stateVariables[await resolvePathToNodeIdx("n1")].stateValues.value,
        ).eq(5);
        expect(
            stateVariables[await resolvePathToNodeIdx("b1")].stateValues.value,
        ).eq(true);
        expect(stateVariables[ssIdx].stateValues.cells[0][0]).eq("3(-");
        expect(stateVariables[ssIdx].stateValues.cells[0][1]).eq("bye");
        expect(stateVariables[ssIdx].stateValues.cells[0][2]).eq("ab");
        expect(stateVariables[ssIdx].stateValues.cells[0][3]).eq("1+q");
    });

    it("references to cells, adapter to math, number, or text", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
<spreadsheet name="spreadsheet1" minNumRows="4" minNumColumns="4">
  <cell>1</cell>
</spreadsheet>

<p name="p1">$spreadsheet1.cellA1 A</p>

<p name="p2"><asList>
  <math name="math1" simplify>$spreadsheet1.cellA1+1</math>
  <number name="number1">$spreadsheet1.cellA1+1</number>
  <text name="text1">$spreadsheet1.cellA1 B</text>
</asList></p>

<p name="p3"><asList>
  <math name="math2" simplify>$spreadsheet1.cellA1+$spreadsheet1.cellA2</math>
  <number name="number2">$spreadsheet1.cellA1+$spreadsheet1.cellA2</number>
  <text name="text2">$spreadsheet1.cellA1 + $spreadsheet1.cellA2</text>
</asList></p>
  `,
        });
        const ssIdx = await resolvePathToNodeIdx("spreadsheet1");

        // check initial cell values

        async function check_values(A1 = "", A2 = "") {
            let A1tree, A2tree;
            try {
                A1tree = me.fromText(A1).tree;
            } catch (e) {
                A1tree = "\uff3f";
            }
            try {
                A2tree = me.fromText(A2).tree;
            } catch (e) {
                A2tree = "\uff3f";
            }
            let m1 = me.fromAst(["+", A1tree, 1]);
            let m2 = me.fromAst(["+", A1tree, A2tree]);
            // A `<number>` reports "not a number" as `NaN`. Its source here is
            // `evaluate_to_constant()`, which answers `NaN` for an expression
            // it cannot evaluate — an empty cell parses to a blank — but can
            // also answer a `Complex`, so the expectation makes the same
            // translation the component does.
            const asNumber = (m: any) => {
                const v = m.evaluate_to_constant();
                return typeof v === "number" ? v : NaN;
            };
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(
                stateVariables[await resolvePathToNodeIdx("p1")].stateValues
                    .text,
            ).eq(`${A1} A`);
            expect(
                stateVariables[await resolvePathToNodeIdx("math1")].stateValues
                    .value.tree,
            ).eqls(m1.simplify().tree);
            expect(
                stateVariables[await resolvePathToNodeIdx("number1")]
                    .stateValues.value,
            ).eqls(asNumber(m1));
            expect(
                stateVariables[await resolvePathToNodeIdx("text1")].stateValues
                    .value,
            ).eq(`${A1} B`);
            expect(
                stateVariables[await resolvePathToNodeIdx("math2")].stateValues
                    .value.tree,
            ).eqls(m2.simplify().tree);
            expect(
                stateVariables[await resolvePathToNodeIdx("number2")]
                    .stateValues.value,
            ).eqls(asNumber(m2));
            expect(
                stateVariables[await resolvePathToNodeIdx("text2")].stateValues
                    .value,
            ).eq(`${A1} + ${A2}`);
            expect(stateVariables[ssIdx].stateValues.cells[0][0]).eq(A1);
            expect(stateVariables[ssIdx].stateValues.cells[1][0]).eq(A2);
        }

        let A1 = "1";
        let A2 = "";

        await check_values(A1, A2);

        // different numbers in cells
        A1 = "5";
        A2 = "7";
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            column: 1,
            row: 1,
            text: A1,
            core,
        });
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            column: 1,
            row: 2,
            text: A2,
            core,
        });
        await check_values(A1, A2);

        // different variables in cells
        A1 = "x";
        A2 = "y";
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            column: 1,
            row: 1,
            text: A1,
            core,
        });
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            column: 1,
            row: 2,
            text: A2,
            core,
        });
        await check_values(A1, A2);

        // non-valid math in one cell
        A1 = "q(";
        A2 = "sin(w)";
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            column: 1,
            row: 1,
            text: A1,
            core,
        });
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            column: 1,
            row: 2,
            text: A2,
            core,
        });
        await check_values(A1, A2);

        // one cell is blank
        A1 = "";
        A2 = "5";
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            column: 1,
            row: 1,
            text: A1,
            core,
        });
        await changeSpreadsheetText({
            componentIdx: ssIdx,
            column: 1,
            row: 2,
            text: A2,
            core,
        });
        await check_values(A1, A2);
    });

    it(
        "references to cells are not adapted",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
<spreadsheet minNumRows="4" minNumColumns="4" name="s">
  <cell>1</cell><cell>2</cell>
</spreadsheet>

<cell extend="$s.cellB1" name="c1" />
<cell extend="$s.cellA1" name="c2" />

<tabular>
  <row name="row1">
    <cell extend="$s.cellB1" name="c11" />
    <cell name="c12">Hello</cell>
    <cell extend="$s.cellB2" name="c13" />
  </row>
  <row name="row2">
    <cell name="c21">Bye</cell>
    <cell extend="$s.cellA1" name="c22" />
  </row>
</tabular>

  `,
            });

            async function check_items(A1 = "", B1 = "", B2 = "") {
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("row1")
                    ].activeChildren.map((v) => v.componentIdx),
                ).eqls([
                    await resolvePathToNodeIdx("c11"),
                    await resolvePathToNodeIdx("c12"),
                    await resolvePathToNodeIdx("c13"),
                ]);
                expect(
                    stateVariables[
                        await resolvePathToNodeIdx("row2")
                    ].activeChildren.map((v) => v.componentIdx),
                ).eqls([
                    await resolvePathToNodeIdx("c21"),
                    await resolvePathToNodeIdx("c22"),
                ]);
                expect(
                    stateVariables[await resolvePathToNodeIdx("c1")].stateValues
                        .text,
                ).eq(B1);
                expect(
                    stateVariables[await resolvePathToNodeIdx("c2")].stateValues
                        .text,
                ).eq(A1);
                expect(
                    stateVariables[await resolvePathToNodeIdx("c11")]
                        .stateValues.text,
                ).eq(B1);
                expect(
                    stateVariables[await resolvePathToNodeIdx("c12")]
                        .stateValues.text,
                ).eq("Hello");
                expect(
                    stateVariables[await resolvePathToNodeIdx("c13")]
                        .stateValues.text,
                ).eq(B2);
                expect(
                    stateVariables[await resolvePathToNodeIdx("c21")]
                        .stateValues.text,
                ).eq("Bye");
                expect(
                    stateVariables[await resolvePathToNodeIdx("c22")]
                        .stateValues.text,
                ).eq(A1);
            }

            let A1 = "1",
                B1 = "2",
                B2 = "";

            await check_items(A1, B1, B2);

            // change cells
            A1 = "A";
            B1 = "B";
            B2 = "C";
            await changeSpreadsheetText({
                componentIdx: await resolvePathToNodeIdx("s"),
                column: 1,
                row: 1,
                text: A1,
                core,
            });
            await changeSpreadsheetText({
                componentIdx: await resolvePathToNodeIdx("s"),
                column: 2,
                row: 1,
                text: B1,
                core,
            });
            await changeSpreadsheetText({
                componentIdx: await resolvePathToNodeIdx("s"),
                column: 2,
                row: 2,
                text: B2,
                core,
            });

            await check_items(A1, B1, B2);
        },
    );

    async function test_merge_coordinates(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("coords")].stateValues
                .text,
        ).eq("(1, 2)");
        expect(
            stateVariables[await resolvePathToNodeIdx("t1")].stateValues.value,
        ).eq("(1, 2)");

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("x1"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("coords")].stateValues
                .text,
        ).eq("(3, 2)");
        expect(
            stateVariables[await resolvePathToNodeIdx("t1")].stateValues.value,
        ).eq("(3, 2)");

        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("x2"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("coords")].stateValues
                .text,
        ).eq("(3, 4)");
        expect(
            stateVariables[await resolvePathToNodeIdx("t1")].stateValues.value,
        ).eq("(3, 4)");
    }

    it("spreadsheet can merge coordinates", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <cell extend="$ss.cellA1" name="A1" />
  <text extend="$A1.text" name="t1" />
  <spreadsheet name="ss">
  <cell name="coords" prefill="(1, 2)" />
  </spreadsheet>
  <graph>
    <point name="P" coords="$(coords.math)" />
  </graph>
  <p>Change x-coordinate: <mathInput name="x1" bindValueTo="$(P.x1)" /></p>
  <p>Change y-coordinate: <mathInput name="x2" bindValueTo="$(P.x2)" /></p>
  `,
        });
        await test_merge_coordinates(core, resolvePathToNodeIdx);
    });

    it("spreadsheet can merge coordinates, with math child", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <cell extend="$ss.cellA1" name="A1" />
  <text extend="$A1.text" name="t1" />
  <spreadsheet name="ss">
  <cell name="coords" ><math>(1,2)</math></cell>
  </spreadsheet>
  <graph>
    <point name="P" coords="$(coords.math)" />
  </graph>
  <p>Change x-coordinate: <mathInput name="x1" bindValueTo="$(P.x1)" /></p>
  <p>Change y-coordinate: <mathInput name="x2" bindValueTo="$(P.x2)" /></p>
  `,
        });

        await test_merge_coordinates(core, resolvePathToNodeIdx);
    });

    async function test_copy_prop_index(
        core: PublicDoenetMLCore,
        resolvePathToNodeIdx: ResolvePathToNodeIdx,
    ) {
        let row = ["A", "B", "C"];
        let column = ["B", "E", "H"];

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("R1")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("R2")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("R3")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C1")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C2")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C3")].stateValues.text,
        ).eq("");

        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("R1")].stateValues.text,
        ).eq(row[0]);
        expect(
            stateVariables[await resolvePathToNodeIdx("R2")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("R3")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C1")].stateValues.text,
        ).eq(column[0]);
        expect(
            stateVariables[await resolvePathToNodeIdx("C2")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C3")].stateValues.text,
        ).eq("");

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("R1")].stateValues.text,
        ).eq(row[1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("R2")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("R3")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C1")].stateValues.text,
        ).eq(column[1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("C2")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C3")].stateValues.text,
        ).eq("");

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("R1")].stateValues.text,
        ).eq(row[2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("R2")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("R3")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C1")].stateValues.text,
        ).eq(column[2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("C2")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C3")].stateValues.text,
        ).eq("");

        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("R1")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("R2")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("R3")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C1")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C2")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C3")].stateValues.text,
        ).eq("");
    }

    it("copy propIndex of cells, dot and array notation", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <spreadsheet name="spreadsheet1" minNumRows="3" minNumColumns="3">
      <row><cell>A</cell><cell>B</cell><cell>C</cell></row>
      <row><cell>D</cell><cell>E</cell><cell>F</cell></row>
      <row><cell>G</cell><cell>H</cell><cell>I</cell></row>
    </spreadsheet>

    <p><mathInput name="n" /></p>

    <cell name="R1" extend="$spreadsheet2.cellA1" />
    <cell name="R2" extend="$spreadsheet2.cellB1" />
    <cell name="R3" extend="$spreadsheet2.cellC1" />
  
    <spreadsheet name="spreadsheet2" minNumRows="0" minNumColumns="0">
      <cell extend="$spreadsheet1.row1[$n]" />
    </spreadsheet>

    <cell name="C1" extend="$spreadsheet3.cellA1" />
    <cell name="C2" extend="$spreadsheet3.cellA2" />
    <cell name="C3" extend="$spreadsheet3.cellA3" />

    <spreadsheet name="spreadsheet3" minNumRows="0" minNumColumns="0">
      <cell extend="$spreadsheet1.column2[$n]" />
    </spreadsheet>
    `,
        });

        await test_copy_prop_index(core, resolvePathToNodeIdx);
    });

    it("copy multidimensional propIndex of cells, array notation", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <spreadsheet name="spreadsheet1" minNumRows="3" minNumColumns="3">
      <row><cell>A</cell><cell>B</cell><cell>C</cell></row>
      <row><cell>D</cell><cell>E</cell><cell>F</cell></row>
      <row><cell>G</cell><cell>H</cell><cell>I</cell></row>
    </spreadsheet>

    <p><mathInput name="n" /></p>

    <cell name="R1" extend="$spreadsheet2.cellA1" />
    <cell name="R2" extend="$spreadsheet2.cellB1" />
    <cell name="R3" extend="$spreadsheet2.cellC1" />
  
    <spreadsheet name="spreadsheet2" minNumRows="0" minNumColumns="0">
      <cell extend="$spreadsheet1.cells[1][$n]" />
    </spreadsheet>

    <cell name="C1" extend="$spreadsheet3.cellA1" />
    <cell name="C2" extend="$spreadsheet3.cellA2" />
    <cell name="C3" extend="$spreadsheet3.cellA3" />

    <spreadsheet name="spreadsheet3" minNumRows="0" minNumColumns="0">
      <cell extend="$spreadsheet1.cells[$n][2]" />
    </spreadsheet>
    `,
        });

        await test_copy_prop_index(core, resolvePathToNodeIdx);
    });

    it("copy multidimensional propIndex of rows and columns, dot and array notation", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <spreadsheet name="spreadsheet1" minNumRows="3" minNumColumns="3">
      <row><cell>A</cell><cell>B</cell><cell>C</cell></row>
      <row><cell>D</cell><cell>E</cell><cell>F</cell></row>
      <row><cell>G</cell><cell>H</cell><cell>I</cell></row>
    </spreadsheet>

    <p><mathInput name="n" /></p>

    <cell name="R1" extend="$spreadsheet2.cellA1" />
    <cell name="R2" extend="$spreadsheet2.cellB1" />
    <cell name="R3" extend="$spreadsheet2.cellC1" />
  
    <spreadsheet name="spreadsheet2" minNumRows="0" minNumColumns="0">
      <cell extend="$spreadsheet1.rows[1][$n]" />
    </spreadsheet>

    <cell name="C1" extend="$spreadsheet3.cellA1" />
    <cell name="C2" extend="$spreadsheet3.cellA2" />
    <cell name="C3" extend="$spreadsheet3.cellA3" />

    <spreadsheet name="spreadsheet3" minNumRows="0" minNumColumns="0">
      <cell extend="$spreadsheet1.columns[2][$n]" />
    </spreadsheet>
    `,
        });

        await test_copy_prop_index(core, resolvePathToNodeIdx);
    });

    it("copy single propIndex of rows and columns, dot and array notation", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
    <spreadsheet name="spreadsheet1" minNumRows="3" minNumColumns="3">
      <row><cell>A</cell><cell>B</cell><cell>C</cell></row>
      <row><cell>D</cell><cell>E</cell><cell>F</cell></row>
      <row><cell>G</cell><cell>H</cell><cell>I</cell></row>
    </spreadsheet>

    <p><mathInput name="n" /></p>

    <cell name="R1" extend="$spreadsheet2.cellA1" />
    <cell name="R2" extend="$spreadsheet2.cellB1" />
    <cell name="R3" extend="$spreadsheet2.cellC1" />
  
    <spreadsheet name="spreadsheet2" minNumRows="0" minNumColumns="0">
     $spreadsheet1.rows[$n]
    </spreadsheet>

    <cell name="C1" extend="$spreadsheet3.cellA1" />
    <cell name="C2" extend="$spreadsheet3.cellA2" />
    <cell name="C3" extend="$spreadsheet3.cellA3" />

    <spreadsheet name="spreadsheet3" minNumRows="0" minNumColumns="0">
      $spreadsheet1.columns[$n]
    </spreadsheet>
    `,
        });

        let rows = [
            ["A", "B", "C"],
            ["D", "E", "F"],
            ["G", "H", "I"],
        ];
        let columns = [
            ["A", "D", "G"],
            ["B", "E", "H"],
            ["C", "F", "I"],
        ];

        let stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("R1")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("R2")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("R3")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C1")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C2")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C3")].stateValues.text,
        ).eq("");

        await updateMathInputValue({
            latex: "1",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("R1")].stateValues.text,
        ).eq(rows[0][0]);
        expect(
            stateVariables[await resolvePathToNodeIdx("R2")].stateValues.text,
        ).eq(rows[0][1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("R3")].stateValues.text,
        ).eq(rows[0][2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("C1")].stateValues.text,
        ).eq(columns[0][0]);
        expect(
            stateVariables[await resolvePathToNodeIdx("C2")].stateValues.text,
        ).eq(columns[0][1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("C3")].stateValues.text,
        ).eq(columns[0][2]);

        await updateMathInputValue({
            latex: "2",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("R1")].stateValues.text,
        ).eq(rows[1][0]);
        expect(
            stateVariables[await resolvePathToNodeIdx("R2")].stateValues.text,
        ).eq(rows[1][1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("R3")].stateValues.text,
        ).eq(rows[1][2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("C1")].stateValues.text,
        ).eq(columns[1][0]);
        expect(
            stateVariables[await resolvePathToNodeIdx("C2")].stateValues.text,
        ).eq(columns[1][1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("C3")].stateValues.text,
        ).eq(columns[1][2]);

        await updateMathInputValue({
            latex: "3",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("R1")].stateValues.text,
        ).eq(rows[2][0]);
        expect(
            stateVariables[await resolvePathToNodeIdx("R2")].stateValues.text,
        ).eq(rows[2][1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("R3")].stateValues.text,
        ).eq(rows[2][2]);
        expect(
            stateVariables[await resolvePathToNodeIdx("C1")].stateValues.text,
        ).eq(columns[2][0]);
        expect(
            stateVariables[await resolvePathToNodeIdx("C2")].stateValues.text,
        ).eq(columns[2][1]);
        expect(
            stateVariables[await resolvePathToNodeIdx("C3")].stateValues.text,
        ).eq(columns[2][2]);

        await updateMathInputValue({
            latex: "4",
            componentIdx: await resolvePathToNodeIdx("n"),
            core,
        });
        stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("R1")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("R2")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("R3")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C1")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C2")].stateValues.text,
        ).eq("");
        expect(
            stateVariables[await resolvePathToNodeIdx("C3")].stateValues.text,
        ).eq("");
    });

    it(
        "fixed cells are marked read-only for the renderer",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <spreadsheet name="ss" minNumRows="3" minNumColumns="3">
    <row>
      <cell fixed>locked</cell>
      <cell>open</cell>
    </row>
    <row fixed>
      <cell>row locked</cell>
    </row>
  </spreadsheet>
  `,
            });

            const ssIdx = await resolvePathToNodeIdx("ss");
            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            // `fixed` is stated on one cell and inherited by the cells of a
            // `fixed` row; every other position is left editable.
            expect(stateVariables[ssIdx].stateValues.cellsFixed).eqls([
                [true, false, false],
                [true, false, false],
                [false, false, false],
            ]);

            // the flag describes the same cells that reject an edit
            await changeSpreadsheetText({
                componentIdx: ssIdx,
                row: 1,
                column: 1,
                text: "changed",
                prevText: "locked",
                core,
            });
            await changeSpreadsheetText({
                componentIdx: ssIdx,
                row: 1,
                column: 2,
                text: "changed",
                prevText: "open",
                core,
            });
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[ssIdx].stateValues.cells[0][0]).eq("locked");
            expect(stateVariables[ssIdx].stateValues.cells[0][1]).eq("changed");
        },
    );

    it(
        "cells of a header row are marked for the renderer",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <spreadsheet name="ss" minNumRows="3" minNumColumns="3">
    <row header>
      <cell>name</cell>
      <cell>value</cell>
    </row>
    <row>
      <cell>a</cell>
      <cell>1</cell>
    </row>
  </spreadsheet>
  `,
            });

            const ssIdx = await resolvePathToNodeIdx("ss");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            // only the positions an actual `<cell>` of the header row occupies:
            // the rest of the row is padding, with no cell to emphasize
            expect(stateVariables[ssIdx].stateValues.cellsInHeader).eqls([
                [true, true, false],
                [false, false, false],
                [false, false, false],
            ]);

            // a header row is emphasis only, not a restriction
            expect(stateVariables[ssIdx].stateValues.cellsFixed).eqls([
                [false, false, false],
                [false, false, false],
                [false, false, false],
            ]);
        },
    );

    it(
        "cell flags follow the cells when a spreadsheet is built from columns and blocks",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <spreadsheet name="ss" minNumRows="3" minNumColumns="3">
    <column colNum="2"><cell fixed>c</cell></column>
    <cellBlock rowNum="3" colNum="3"><row header><cell>b</cell></row></cellBlock>
  </spreadsheet>
  `,
            });

            const ssIdx = await resolvePathToNodeIdx("ss");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            expect(stateVariables[ssIdx].stateValues.cellsFixed).eqls([
                [false, true, false],
                [false, false, false],
                [false, false, false],
            ]);
            expect(stateVariables[ssIdx].stateValues.cellsInHeader).eqls([
                [false, false, false],
                [false, false, false],
                [false, false, true],
            ]);
        },
    );
    it(
        "a cell placed outside the grid does not take the document down with it",
        { tags: ["internal"] },
        async () => {
            // `rowNum` and `colNum` are free-form text, so they can name a
            // position that is not a grid position: `rowNum="0"` is one row above
            // the first row, and `rowNum="1.5"` is between two rows. Such a cell
            // is placed nowhere, the same way it contributes nothing to `cells`.
            for (const placement of [
                `rowNum="0" colNum="1"`,
                `rowNum="1" colNum="0"`,
                `rowNum="1.5" colNum="1"`,
                `rowNum="-2" colNum="1"`,
                `rowNum="!" colNum="1"`,
            ]) {
                let { core, resolvePathToNodeIdx } = await createTestCore({
                    doenetML: `
  <spreadsheet name="ss" minNumRows="2" minNumColumns="2">
    <cell ${placement} fixed>nowhere</cell>
  </spreadsheet>
  `,
                });

                const ssIdx = await resolvePathToNodeIdx("ss");
                const stateVariables = await core.returnAllStateVariables(
                    false,
                    true,
                );

                expect(stateVariables[ssIdx].stateValues.cells).eqls([
                    ["", ""],
                    ["", ""],
                ]);
                expect(stateVariables[ssIdx].stateValues.cellsFixed).eqls([
                    [false, false],
                    [false, false],
                ]);
                expect(stateVariables[ssIdx].stateValues.cellsInHeader).eqls([
                    [false, false],
                    [false, false],
                ]);
            }
        },
    );
    it(
        "cell flags follow cells created by a repeat and survive into an extended spreadsheet",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <setup><sequence name="s" from="1" to="2" /></setup>
  <spreadsheet name="ss" minNumRows="3" minNumColumns="3">
    <row header><repeat for="$s" valueName="v"><cell fixed>h$v</cell></repeat></row>
    <row><repeat for="$s" valueName="v"><cell>$v</cell></repeat></row>
  </spreadsheet>
  <spreadsheet name="ss2" extend="$ss" />
  `,
            });

            const ssIdx = await resolvePathToNodeIdx("ss");
            const ss2Idx = await resolvePathToNodeIdx("ss2");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            // cells that a `<repeat>` created are placed and flagged like any other
            expect(stateVariables[ssIdx].stateValues.cells).eqls([
                ["h1", "h2", ""],
                ["1", "2", ""],
                ["", "", ""],
            ]);
            expect(stateVariables[ssIdx].stateValues.cellsFixed).eqls([
                [true, true, false],
                [false, false, false],
                [false, false, false],
            ]);
            expect(stateVariables[ssIdx].stateValues.cellsInHeader).eqls([
                [true, true, false],
                [false, false, false],
                [false, false, false],
            ]);

            // an extended spreadsheet computes the flags from its own copies of
            // the cells, so the copy is drawn like the original
            expect(stateVariables[ss2Idx].stateValues.cellsFixed).eqls(
                stateVariables[ssIdx].stateValues.cellsFixed,
            );
            expect(stateVariables[ss2Idx].stateValues.cellsInHeader).eqls(
                stateVariables[ssIdx].stateValues.cellsInHeader,
            );
        },
    );

    it(
        "a fixed spreadsheet refuses an edit at a position no cell fills",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <section name="sec" fixed>
    <spreadsheet name="inherited" minNumRows="2" minNumColumns="2" />
  </section>
  <spreadsheet name="fixedSS" fixed minNumRows="2" minNumColumns="2" />
  <spreadsheet name="openSS" minNumRows="2" minNumColumns="2" />
  `,
            });

            const fixedIdx = await resolvePathToNodeIdx("fixedSS");
            const openIdx = await resolvePathToNodeIdx("openSS");
            const inheritedIdx = await resolvePathToNodeIdx("inherited");

            let stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            // `fixed` is inherited from an ancestor, which is why the renderer
            // reads the spreadsheet's own `fixed` rather than only its cells'
            expect(stateVariables[fixedIdx].stateValues.fixed).eq(true);
            expect(stateVariables[inheritedIdx].stateValues.fixed).eq(true);
            expect(stateVariables[openIdx].stateValues.fixed).eq(false);

            // no `<cell>` backs this position, so `cellsFixed` cannot speak for it
            expect(stateVariables[fixedIdx].stateValues.cellsFixed).eqls([
                [false, false],
                [false, false],
            ]);

            for (const componentIdx of [fixedIdx, inheritedIdx, openIdx]) {
                await changeSpreadsheetText({
                    componentIdx,
                    row: 2,
                    column: 2,
                    text: "typed",
                    core,
                });
            }
            stateVariables = await core.returnAllStateVariables(false, true);
            expect(stateVariables[fixedIdx].stateValues.cells[1][1]).eq("");
            expect(stateVariables[inheritedIdx].stateValues.cells[1][1]).eq("");
            expect(stateVariables[openIdx].stateValues.cells[1][1]).eq("typed");
        },
    );

    it(
        "cells that a data frame supplies are neither fixed nor in a header row",
        { tags: ["internal"] },
        async () => {
            // A `<dataFrame>` fills the grid without creating a `<cell>` for any
            // position, so there is nothing for either flag to describe and every
            // position comes back `false` — at the grid's own dimensions, so the
            // renderer can still index the arrays by row and column. A `<cell>`
            // written alongside one is placed as usual.
            const csv = encodeURIComponent("name,value\nalpha,1\nbeta,2\n");

            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <spreadsheet name="fromData" minNumRows="2" minNumColumns="2">
    <dataFrame source="data:text/csv,${csv}" />
  </spreadsheet>
  <spreadsheet name="mixed" minNumRows="2" minNumColumns="2">
    <dataFrame source="data:text/csv,${csv}" />
    <row header><cell>label</cell></row>
    <cell rowNum="2" colNum="2" fixed>held</cell>
  </spreadsheet>
  `,
            });

            const fromDataIdx = await resolvePathToNodeIdx("fromData");
            const mixedIdx = await resolvePathToNodeIdx("mixed");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );

            // the data frame really did supply the contents
            expect(stateVariables[fromDataIdx].stateValues.cells).eqls([
                ["alpha", 1],
                ["beta", 2],
            ]);
            expect(stateVariables[fromDataIdx].stateValues.cellsFixed).eqls([
                [false, false],
                [false, false],
            ]);
            expect(stateVariables[fromDataIdx].stateValues.cellsInHeader).eqls([
                [false, false],
                [false, false],
            ]);

            // an authored cell overrides the data frame's value at its position,
            // and its flags land at that same position
            expect(stateVariables[mixedIdx].stateValues.cells).eqls([
                ["label", 1],
                ["beta", "held"],
            ]);
            expect(stateVariables[mixedIdx].stateValues.cellsFixed).eqls([
                [false, false],
                [false, true],
            ]);
            expect(stateVariables[mixedIdx].stateValues.cellsInHeader).eqls([
                [true, false],
                [false, false],
            ]);
        },
    );

    it(
        "<column> children without cells set only column widths",
        { tags: ["internal"] },
        async () => {
            // Each `<column>` lands one past the previous one, as in a `<tabular>`;
            // an empty `<column />` holds a column's place without setting
            // anything, and no cells are added.
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <spreadsheet name="ss" minNumColumns="3">
    <column width="30%" />
    <column />
    <column width="120px" />
    <row><cell>a</cell><cell>b</cell></row>
  </spreadsheet>
  `,
            });

            const ssIdx = await resolvePathToNodeIdx("ss");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[ssIdx].stateValues.columnWidths).eqls([
                { size: 30, isAbsolute: false },
                null,
                { size: 120, isAbsolute: true },
            ]);
            expect(stateVariables[ssIdx].stateValues.numColumns).eq(3);
            expect(stateVariables[ssIdx].stateValues.cells).eqls([
                ["a", "b", ""],
                ["", "", ""],
                ["", "", ""],
                ["", "", ""],
            ]);
        },
    );

    it(
        "<column width> sets the width of the column it is placed in",
        { tags: ["internal"] },
        async () => {
            // A `<column>` is placed by `colNum` or, without one, one past the
            // previous `<column>`, whether or not it has cells; its width lands
            // at that position, which is where its cells land too.
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <spreadsheet name="ss" minNumColumns="2">
    <column width="10%" />
    <column width="20%" />
    <column width="40%"><cell>a</cell></column>
    <column colNum="D" width="50%"><cell>d</cell></column>
    <column width="60%"><cell>e</cell></column>
  </spreadsheet>
  `,
            });

            const ssIdx = await resolvePathToNodeIdx("ss");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[ssIdx].stateValues.columnWidths).eqls([
                { size: 10, isAbsolute: false },
                { size: 20, isAbsolute: false },
                { size: 40, isAbsolute: false },
                { size: 50, isAbsolute: false },
                { size: 60, isAbsolute: false },
            ]);
            expect(stateVariables[ssIdx].stateValues.numColumns).eq(5);
            expect(stateVariables[ssIdx].stateValues.cells[0]).eqls([
                "",
                "",
                "a",
                "d",
                "e",
            ]);
        },
    );

    it(
        "two <column>s on the same column merge, the later width winning",
        { tags: ["internal"] },
        async () => {
            // A later `<column>` with no width does not clear an earlier width.
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <spreadsheet name="ss" minNumColumns="1">
    <column width="10%" />
    <column colNum="1" width="30%"><cell>a</cell></column>
    <column colNum="1"><cell rowNum="2">b</cell></column>
    <column colNum="3" width="25%" />
    <column colNum="C" width="15%" />
  </spreadsheet>
  `,
            });

            const ssIdx = await resolvePathToNodeIdx("ss");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[ssIdx].stateValues.columnWidths).eqls([
                { size: 30, isAbsolute: false },
                null,
                { size: 15, isAbsolute: false },
            ]);
            expect(stateVariables[ssIdx].stateValues.numColumns).eq(3);
            expect(stateVariables[ssIdx].stateValues.cells[0][0]).eq("a");
            expect(stateVariables[ssIdx].stateValues.cells[1][0]).eq("b");
        },
    );

    it(
        "a <column> placeholder makes its column exist, with or without a width",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <spreadsheet name="ss" minNumColumns="1">
    <cell>a</cell>
    <column colNum="6" />
  </spreadsheet>
  `,
            });

            const ssIdx = await resolvePathToNodeIdx("ss");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[ssIdx].stateValues.columnWidths).eqls([
                null,
                null,
                null,
                null,
                null,
                null,
            ]);
            expect(stateVariables[ssIdx].stateValues.numColumns).eq(6);
        },
    );

    it(
        "a <column> past column 1000 sets no width and adds no columns",
        { tags: ["internal"] },
        async () => {
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <spreadsheet name="ss" minNumColumns="2">
    <column colNum="2000000" width="40%" />
    <column width="20%" />
    <column colNum="1" width="10%" />
  </spreadsheet>
  `,
            });

            const ssIdx = await resolvePathToNodeIdx("ss");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[ssIdx].stateValues.columnWidths).eqls([
                { size: 10, isAbsolute: false },
            ]);
            expect(stateVariables[ssIdx].stateValues.numColumns).eq(2);
        },
    );

    it("a column given a width exists even while it is empty", async () => {
        // The situation that prompted column widths: a label column and an
        // empty column for students to type in, which must still be drawn at
        // its width.
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <spreadsheet name="viaPlaceholders" minNumColumns="1">
    <column width="40%" />
    <column width="60%" />
    <row><cell fixed>Candidates:</cell></row>
  </spreadsheet>
  <spreadsheet name="viaColumn" minNumColumns="1">
    <row><cell fixed>Candidates:</cell></row>
    <column colNum="2" width="60%" />
  </spreadsheet>
  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        for (const name of ["viaPlaceholders", "viaColumn"]) {
            const idx = await resolvePathToNodeIdx(name);
            expect(stateVariables[idx].stateValues.numColumns).eq(2);
            expect(stateVariables[idx].stateValues.cells[0]).eqls([
                "Candidates:",
                "",
            ]);
        }
    });

    it(
        "a width that is not positive counts as no width",
        { tags: ["internal"] },
        async () => {
            // Handsontable cannot draw a zero or negative width at that size, so
            // such a column is sized automatically instead.
            let { core, resolvePathToNodeIdx } = await createTestCore({
                doenetML: `
  <spreadsheet name="ss" minNumColumns="4">
    <column width="0" />
    <column width="-10%" />
    <column width="0%" />
    <column width="20%" />
    <column colNum="4" width="-5px" />
  </spreadsheet>
  `,
            });

            const ssIdx = await resolvePathToNodeIdx("ss");
            const stateVariables = await core.returnAllStateVariables(
                false,
                true,
            );
            expect(stateVariables[ssIdx].stateValues.columnWidths).eqls([
                null,
                null,
                null,
                { size: 20, isAbsolute: false },
            ]);
        },
    );

    it("a column's width is available as a property", async () => {
        let { core, resolvePathToNodeIdx } = await createTestCore({
            doenetML: `
  <spreadsheet>
    <column name="c" width="35%"><cell>x</cell></column>
  </spreadsheet>
  <p name="p">$c.width</p>
  `,
        });

        const stateVariables = await core.returnAllStateVariables(false, true);
        expect(
            stateVariables[await resolvePathToNodeIdx("p")].stateValues.text,
        ).eq("35%");
    });
});
