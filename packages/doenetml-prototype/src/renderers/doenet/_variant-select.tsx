/**
 * The variant picker beside a `codeEditor` viewer's Update button: a copy
 * of the current viewer's `VariantSelect`, its text the English it falls
 * back to (`./_english`), its stylesheet a copy of `variant-select.css`.
 */
import * as Ariakit from "@ariakit/react";
import React, { useEffect, useState } from "react";
import { BsCaretDownFill, BsCaretUpFill } from "react-icons/bs";
import { useT } from "./_english";
import "./code-editor-variant-select.css";

export default function VariantSelect({
    darkMode = "light",
    array = [],
    onChange = () => {},
    syncIndex, //Optional attribute to keep several variant selects in sync
}: {
    darkMode?: "light" | "dark";
    array: string[];
    onChange: (index: number) => void;
    syncIndex?: number;
}) {
    const t = useT();
    const [index, setIndex] = useState(0);
    const [inputValue, setInputValue] = useState("");
    const value = array[index] ?? "";

    function selectIndex(nextIndex: number) {
        setIndex(nextIndex);
        setInputValue("");
        onChange(nextIndex);
    }

    useEffect(() => {
        if (syncIndex != undefined && index != syncIndex - 1) {
            setIndex(syncIndex - 1);
            setInputValue("");
        }
    }, [index, syncIndex, array]);

    const filteredArray = array.filter((string) =>
        inputValue === "" ? true : string.includes(inputValue),
    );
    const matches = filteredArray.length > 0 ? filteredArray : array;
    return (
        <div className="variant-select">
            <div className="wrapper">
                <Ariakit.ComboboxProvider
                    resetValueOnHide
                    setValue={(value) => {
                        React.startTransition(() => {
                            setInputValue(value);
                        });
                    }}
                >
                    <Ariakit.SelectProvider
                        value={value}
                        setValue={(val) => {
                            const nextIndex = array.indexOf(val);
                            if (nextIndex !== -1) {
                                selectIndex(nextIndex);
                            }
                        }}
                    >
                        <Ariakit.Select
                            className="doenet-ui-button button select-button"
                            title={t("editor-variant", undefined, "Variant")}
                        />
                        <Ariakit.SelectPopover
                            gutter={4}
                            sameWidth
                            data-theme={darkMode}
                            className="popover"
                        >
                            <div className="combobox-wrapper">
                                <Ariakit.Combobox
                                    autoSelect
                                    placeholder={t(
                                        "editor-variant-filter",
                                        undefined,
                                        "Filter...",
                                    )}
                                    className="combobox"
                                />
                            </div>
                            <Ariakit.ComboboxList>
                                {matches.map((value) => (
                                    <Ariakit.SelectItem
                                        key={value}
                                        value={value}
                                        className="select-item"
                                        render={<Ariakit.ComboboxItem />}
                                    />
                                ))}
                            </Ariakit.ComboboxList>
                        </Ariakit.SelectPopover>
                    </Ariakit.SelectProvider>
                </Ariakit.ComboboxProvider>
            </div>
            <Ariakit.Button
                title={t(
                    "editor-variant-next",
                    undefined,
                    "Select next variant",
                )}
                data-test="Next Variant"
                className="doenet-ui-button button prev-next-button"
                disabled={index == array.length - 1}
                onClick={() => {
                    if (index == array.length - 1) {
                        return;
                    }
                    selectIndex(index + 1);
                }}
            >
                <BsCaretDownFill />
            </Ariakit.Button>
            <Ariakit.Button
                title={t(
                    "editor-variant-previous",
                    undefined,
                    "Select previous variant",
                )}
                data-test="Previous Variant"
                className="doenet-ui-button button prev-next-button"
                disabled={index < 1}
                onClick={() => {
                    if (index < 1) {
                        return;
                    }
                    selectIndex(index - 1);
                }}
            >
                <BsCaretUpFill />
            </Ariakit.Button>
        </div>
    );
}
