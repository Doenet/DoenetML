import React from "react";
import { DropdownItem } from "./ui/dropdown";
import { useAppSelector } from "../../state/hooks";
import { doenetSourceSelector } from "../../state/redux-slices/dast";
import { doenetToMarkdown } from "@doenet/lsp-tools";
import { VscMarkdown } from "react-icons/vsc";
import { useT } from "../../i18n";

/** The format's name, which is not translated. */
const MARKDOWN = "Markdown";

export function DownloadMarkdownDropdownItem({
    setFiles,
    setError,
}: {
    setFiles: (files: Record<string, string>) => void;
    setError: (error: string) => void;
}) {
    const t = useT();
    const source = useAppSelector(doenetSourceSelector);
    return (
        <DropdownItem
            className="icon-button"
            onClick={() => {
                try {
                    const fileList = {
                        "main.md": doenetToMarkdown(source),
                    };
                    setFiles(fileList);
                } catch (e) {
                    setError(t("editor-convert-failed", { format: MARKDOWN }));
                    console.error(e);
                }
            }}
        >
            <VscMarkdown /> {MARKDOWN}
        </DropdownItem>
    );
}
