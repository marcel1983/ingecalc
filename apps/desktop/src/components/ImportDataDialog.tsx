import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { open } from "@tauri-apps/plugin-dialog";
import { importDataset, type ImportDatasetResult } from "../lib/api";
import {
  DATA_FILE_EXTENSIONS,
  DATASET_NAME_PATTERN,
  fileName,
  isSpreadsheetFile,
  suggestDatasetName,
  tablePreview
} from "../lib/dataTable";
import type { Dataset } from "../types/document";

type Props = {
  /** Names already used by datasets in the document. */
  existingNames: string[];
  /** Path of the open document, when it has one. */
  documentPath: string | null;
  onInsert: (dataset: Dataset) => void;
  onClose: () => void;
};

const PREVIEW_ROWS = 6;

export function ImportDataDialog({
  existingNames,
  documentPath,
  onInsert,
  onClose
}: Props) {
  const { t } = useTranslation();
  const [file, setFile] = useState("");
  const [name, setName] = useState("");
  const [sheet, setSheet] = useState("");
  const [range, setRange] = useState("");
  const [result, setResult] = useState<ImportDatasetResult | null>(null);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        onClose();
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [onClose]);

  const spreadsheet = isSpreadsheetFile(file);

  const read = async (
    path = file,
    datasetName = name,
    sheetName = sheet,
    cellRange = range
  ) => {
    setResult(null);
    setError("");
    if (!path) {
      setError(t("dataTable.choose"));
      return;
    }
    if (!DATASET_NAME_PATTERN.test(datasetName)) {
      setError(
        "El nombre debe empezar por una letra y llevar solo letras y números (sin espacios ni _)."
      );
      return;
    }
    setBusy(true);
    try {
      setResult(
        await importDataset({
          file: path,
          name: datasetName,
          sheet: isSpreadsheetFile(path) && sheetName.trim() ? sheetName.trim() : undefined,
          range: isSpreadsheetFile(path) && cellRange.trim() ? cellRange.trim() : undefined,
          documentPath: documentPath ?? undefined
        })
      );
    } catch (importError) {
      setError(String(importError));
    } finally {
      setBusy(false);
    }
  };

  const chooseFile = async () => {
    const selection = await open({
      multiple: false,
      filters: [{ name: "CSV / Excel", extensions: DATA_FILE_EXTENSIONS }]
    });
    if (!selection || Array.isArray(selection)) {
      return;
    }
    const suggested = name || suggestDatasetName(selection, existingNames);
    setFile(selection);
    setName(suggested);
    await read(selection, suggested, sheet, range);
  };

  const preview = result ? tablePreview(result.dataset, PREVIEW_ROWS) : null;
  const replacing = existingNames.includes(name);

  return (
    <div
      className="dialog-backdrop"
      onPointerDown={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <form
        className="dialog import-data-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="import-data-title"
        onSubmit={(event) => {
          event.preventDefault();
          if (result) {
            onInsert(result.dataset);
          } else {
            void read();
          }
        }}
      >
        <h2 id="import-data-title">{t("dataTable.importTitle")}</h2>
        <p className="dialog-hint">{t("dataTable.importHint")}</p>

        <div className="import-data-file">
          <button type="button" className="secondary" onClick={chooseFile}>
            {t("dataTable.choose")}
          </button>
          <span title={file}>{file ? fileName(file) : "—"}</span>
        </div>

        <div className="import-data-grid">
          <label>
            {t("dataTable.name")}
            <input
              value={name}
              onChange={(event) => {
                setName(event.target.value);
                setResult(null);
              }}
              placeholder="vigas"
            />
          </label>
          {spreadsheet && (
            <>
              <label>
                {t("dataTable.sheet")}
                <input
                  value={sheet}
                  onChange={(event) => {
                    setSheet(event.target.value);
                    setResult(null);
                  }}
                  placeholder="Hoja1"
                />
              </label>
              <label>
                {t("dataTable.range")}
                <input
                  value={range}
                  onChange={(event) => {
                    setRange(event.target.value);
                    setResult(null);
                  }}
                  placeholder="A1:D20"
                />
              </label>
            </>
          )}
        </div>

        {preview && result && (
          <div className="import-data-preview">
            <div className="constants-section-title">
              {t("dataTable.preview")} · {preview.totalRows} ×{" "}
              {preview.columns.length}
              {result.dataset.source.sheet
                ? ` · ${result.dataset.source.sheet}`
                : ""}
            </div>
            <div className="data-table-scroll">
              <table className="data-table">
                <thead>
                  <tr>
                    {preview.columns.map((column, index) => (
                      <th key={index} className={column.numeric ? "numeric" : "text"}>
                        <span className="data-table-header">{column.header}</span>
                        {column.variable && (
                          <code className="data-table-variable">
                            {column.variable}
                          </code>
                        )}
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {preview.rows.map((row, rowIndex) => (
                    <tr key={rowIndex}>
                      {row.map((cell, index) => (
                        <td
                          key={index}
                          className={preview.columns[index]?.numeric ? "numeric" : "text"}
                        >
                          {cell}
                        </td>
                      ))}
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
            {preview.hiddenRows > 0 && (
              <div className="data-table-more">
                {t("dataTable.moreRows", {
                  count: preview.hiddenRows,
                  total: preview.totalRows
                })}
              </div>
            )}
            {result.nonNumericColumns.length > 0 && (
              <p className="dialog-hint">
                {t("dataTable.textColumns", {
                  columns: result.nonNumericColumns.join(", ")
                })}
              </p>
            )}
          </div>
        )}

        {error && <p className="dialog-error">{error}</p>}

        <div className="dialog-actions">
          <button type="button" className="secondary" onClick={onClose}>
            {t("dialog.actions.cancel")}
          </button>
          {!result && (
            <button type="button" className="secondary" disabled={busy || !file} onClick={() => void read()}>
              {t("dataTable.read")}
            </button>
          )}
          <button type="submit" disabled={busy || !result}>
            {replacing ? t("dataTable.replace") : t("dataTable.insert")}
          </button>
        </div>
      </form>
    </div>
  );
}
