import React from "react";
import { DropdownItem } from "./ui/dropdown";
import { useAppSelector } from "../../state/hooks";
import {
    errorsSelector,
    flatDastSelector,
} from "../../state/redux-slices/dast";
import {
    renderFlatDastToPretext,
    extractImages,
} from "@doenet/doenetml-to-pretext/pretext-xml";
import { VscCode } from "react-icons/vsc";
import { useT } from "../../i18n";
import type { FlatDastRoot } from "@doenet/doenetml-worker-rust";

/** The format's name, which is not translated. */
const PRETEXT = "PreTeXt";

export function DownloadPretextDropdownItem({
    setFiles,
    setError,
}: {
    setFiles: (files: Record<string, string>) => void;
    setError: (error: string) => void;
}) {
    const t = useT();
    const { elements, ...rest } = useAppSelector(flatDastSelector);
    const errors = useAppSelector(errorsSelector);
    const flatDast = {
        ...rest,
        elements: elements.filter((e) => e.type === "element"),
    } as FlatDastRoot;
    return (
        <DropdownItem
            className="icon-button"
            onClick={() => {
                if (errors.length > 0) {
                    setError(errors.map((e) => e.message).join(";\n"));
                    return;
                }
                try {
                    const rendered = renderFlatDastToPretext(flatDast);
                    const fileList = extractImages(rendered);
                    setFiles(fileList);
                } catch (e) {
                    setError(t("editor-convert-failed", { format: PRETEXT }));
                    console.error(e);
                }
            }}
        >
            <VscCode /> {PRETEXT}
        </DropdownItem>
    );
}
