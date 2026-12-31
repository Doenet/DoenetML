import React from "react";
import { Button } from "./ui/button";
import { Modal } from "./ui/modal";
import { Tabs, Tab } from "./ui/tabs";
import { saveAs } from "file-saver";
import JSZip from "jszip";
import { VscCopy } from "react-icons/vsc";
import { useT } from "../../i18n";

/**
 * A popup window that allows the user to inspect or download files in `fileList`.
 */
export function DownloadInspector({
    fileList,
    show,
    setShow,
}: {
    fileList: Record<string, string>;
    show: boolean;
    setShow: (show: boolean) => void;
}) {
    const t = useT();
    const handleClose = () => setShow(false);

    function download() {
        if (Object.keys(fileList).length === 0) {
            return;
        }
        if (Object.keys(fileList).length === 1) {
            const [filename, content] = Object.entries(fileList)[0];
            const blob = new Blob([content], {
                type: "text/plain;charset=utf-8",
            });
            saveAs(blob, filename);
            return;
        }
        const archive = new JSZip();
        for (const [filename, content] of Object.entries(fileList)) {
            archive.file(filename, content);
        }
        archive.generateAsync({ type: "blob" }).then((blob) => {
            saveAs(blob, "exported.zip");
        });
    }

    return (
        <Modal
            show={show}
            onHide={handleClose}
            size="xl"
            dialogClassName="modal-full"
        >
            <Modal.Header closeButton>
                <Modal.Title>{t("editor-exported")}</Modal.Title>
            </Modal.Header>
            <Modal.Body>
                <Tabs>
                    {Object.entries(fileList).map(([filename, content]) => (
                        <Tab
                            eventKey={filename}
                            title={filename}
                            key={filename}
                        >
                            <div className="file-preview">
                                <CopyButton source={content} />
                                <pre>{content}</pre>
                            </div>
                        </Tab>
                    ))}
                </Tabs>
            </Modal.Body>
            <Modal.Footer>
                <Button variant="secondary" onClick={handleClose} size="sm">
                    {t("editor-close")}
                </Button>
                <Button
                    variant="primary"
                    onClick={() => {
                        download();
                        handleClose();
                    }}
                    size="sm"
                    disabled={Object.keys(fileList).length === 0}
                >
                    {Object.keys(fileList).length > 1
                        ? t("editor-download-all")
                        : t("editor-download")}
                </Button>
            </Modal.Footer>
        </Modal>
    );
}

function CopyButton({ source }: { source?: string }) {
    const t = useT();
    const handleCopy = () => {
        if (!source) {
            return;
        }
        navigator.clipboard
            .writeText(source)
            .catch((err) => console.error("Could not copy text: ", err));
    };

    if (!source) {
        return null;
    }

    return (
        <Button
            variant="light"
            onClick={handleCopy}
            title={t("editor-copy-to-clipboard")}
            className="copy-button"
        >
            <VscCopy />
        </Button>
    );
}
