/// <reference types="vite/client" />
import React, { useState } from "react";
import {
    DoenetML,
    DoenetEditor as PrototypeDoenetEditor,
} from "@doenet/doenetml-prototype";
// @ts-ignore
import doenetMLstring from "./testCode.doenet?raw";
import { Button } from "@doenet/ui-components";
import { DoenetEditor, DoenetViewer } from "@doenet/doenetml";
import "@doenet/virtual-keyboard/style.css";
import "@doenet/doenetml/style.css";

/** Whether the page opens on the prototype; see `usePrototype` below. */
function defaultUsePrototype(): boolean {
    const fromQuery = new URLSearchParams(window.location.search).get("viewer");
    if (fromQuery !== null) {
        return fromQuery === "prototype";
    }
    return import.meta.env.VITE_DOENET_VIEWER === "prototype";
}

export default function TestViewer() {
    const defaultTestSettings: {
        requestedVariantIndex: number;
        showCorrectness: boolean;
        readOnly: boolean;
        showFeedback: boolean;
        showHints: boolean;
        showEditor: boolean;
        viewerLocation: "start" | "end" | "bottom" | "top";
    } = {
        requestedVariantIndex: 1,
        showCorrectness: true,
        readOnly: false,
        showFeedback: true,
        showHints: true,
        showEditor: false,
        viewerLocation: "end",
    };

    const [controlsVisible, setControlsVisible] = useState(false);
    const [testSettings, setTestSettings] = useState(defaultTestSettings);
    const [updateNumber, setUpdateNumber] = useState(0);
    // The old viewer unless the page is opened with `?viewer=prototype` or
    // was built with `VITE_DOENET_VIEWER=prototype`; the checkbox switches.
    const [usePrototype, setUsePrototype] = useState(defaultUsePrototype);

    let {
        requestedVariantIndex,
        showCorrectness,
        readOnly,
        showFeedback,
        showHints,
        showEditor,
        viewerLocation,
    } = testSettings;

    let controls = null;
    let buttonText = "show";
    if (controlsVisible) {
        buttonText = "hide";
        controls = (
            <div style={{ padding: "8px" }}>
                <p>
                    The DoenetML is displayed is loaded from the file:{" "}
                    <code>src/test/testCode.doenet</code>.
                </p>
                <div>
                    <Button
                        onClick={() => {
                            setTestSettings(defaultTestSettings);
                            setUpdateNumber((was) => was + 1);
                        }}
                        value="Reset"
                    />
                </div>
                <hr />
                <div>
                    <label>
                        {" "}
                        <input
                            type="checkbox"
                            checked={showCorrectness}
                            onChange={() => {
                                setTestSettings((was) => {
                                    let newObj = { ...was };
                                    newObj.showCorrectness =
                                        !was.showCorrectness;
                                    return newObj;
                                });
                                setUpdateNumber((was) => was + 1);
                            }}
                        />
                        Show Correctness
                    </label>
                </div>
                <div>
                    <label>
                        {" "}
                        <input
                            type="checkbox"
                            checked={readOnly}
                            onChange={() => {
                                setTestSettings((was) => {
                                    let newObj = { ...was };
                                    newObj.readOnly = !was.readOnly;
                                    return newObj;
                                });
                                setUpdateNumber((was) => was + 1);
                            }}
                        />
                        Read Only
                    </label>
                </div>
                <div>
                    <label>
                        {" "}
                        <input
                            type="checkbox"
                            checked={showFeedback}
                            onChange={() => {
                                setTestSettings((was) => {
                                    let newObj = { ...was };
                                    newObj.showFeedback = !was.showFeedback;
                                    return newObj;
                                });
                                setUpdateNumber((was) => was + 1);
                            }}
                        />
                        Show Feedback
                    </label>
                </div>
                <div>
                    <label>
                        {" "}
                        <input
                            type="checkbox"
                            checked={showHints}
                            onChange={() => {
                                setTestSettings((was) => {
                                    let newObj = { ...was };
                                    newObj.showHints = !was.showHints;
                                    return newObj;
                                });
                                setUpdateNumber((was) => was + 1);
                            }}
                        />
                        Show Hints
                    </label>
                </div>
                <div>
                    <label>
                        {" "}
                        <input
                            type="checkbox"
                            checked={showEditor}
                            onChange={() => {
                                setTestSettings((was) => {
                                    let newObj = { ...was };
                                    newObj.showEditor = !was.showEditor;
                                    return newObj;
                                });
                            }}
                        />
                        Show Editor
                    </label>
                </div>
                <div>
                    <label>
                        Viewer location{" "}
                        <select
                            value={viewerLocation}
                            onChange={(e) => {
                                setTestSettings((was) => {
                                    let newObj = { ...was };
                                    //@ts-ignore
                                    newObj.viewerLocation = e.target.value;
                                    return newObj;
                                });
                            }}
                        >
                            <option value="end">end</option>
                            <option value="start">start</option>
                            <option value="top">top</option>
                            <option value="bottom">bottom</option>
                        </select>
                    </label>
                </div>
            </div>
        );
    }

    const EditorComponent = usePrototype ? PrototypeDoenetEditor : DoenetEditor;
    const editor = (
        <EditorComponent
            key={"doenetml" + updateNumber}
            doenetML={doenetMLstring}
            addVirtualKeyboard={true}
            height="calc(100vh - 94px)"
            width="100%"
            viewerLocation={viewerLocation}
        />
    );

    const viewerProps = {
        doenetML: doenetMLstring,
        flags: {
            showCorrectness,
            readOnly,
            showFeedback,
            showHints,
            solutionDisplayMode: "button" as const,
            messageParent: false,
            autoSubmit: false,
        },
        activityId: "",
        addVirtualKeyboard: true,
    };
    const viewer = usePrototype ? (
        <DoenetML key={"doenetml" + updateNumber} {...viewerProps} />
    ) : (
        <DoenetViewer key={"doenetml" + updateNumber} {...viewerProps} />
    );

    return (
        <div>
            <div
                style={{
                    backgroundColor: "#e3e3e3",
                    marginBottom: "12px",
                    padding: "8px",
                }}
            >
                <h3>
                    <div style={{ display: "flex" }}>
                        Test DoenetML
                        <div style={{ marginLeft: "12px" }}>
                            <Button
                                onClick={() =>
                                    setControlsVisible((was) => !was)
                                }
                                value={buttonText + " controls"}
                            />
                        </div>
                        <label style={{ marginLeft: "4px", fontSize: "18px" }}>
                            <input
                                type="checkbox"
                                checked={usePrototype}
                                onChange={() => {
                                    setUsePrototype((was) => !was);
                                    setUpdateNumber((was) => was + 1);
                                }}
                            />
                            Use DoenetML Prototype
                        </label>
                    </div>
                </h3>
                {controls}
            </div>
            {showEditor ? editor : viewer}
        </div>
    );
}
