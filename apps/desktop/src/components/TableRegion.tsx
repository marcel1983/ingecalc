import { useState } from "react";
import { useTranslation } from "react-i18next";
import { refreshDataset } from "../lib/api";
import { tablePreview } from "../lib/dataTable";
import { useDocumentStore } from "../stores/document";
import type { TableRegion as TableRegionModel } from "../types/document";

type Props = {
  region: TableRegionModel;
  onChange: (patch: Partial<TableRegionModel>) => void;
};

export function TableRegion({ region, onChange }: Props) {
  const { t } = useTranslation();
  const dataset = useDocumentStore((state) =>
    state.doc.datasets?.find((item) => item.name === region.dataset)
  );
  const changed = useDocumentStore((state) =>
    state.changedDatasets.includes(region.dataset)
  );
  const docPath = useDocumentStore((state) => state.docPath);
  const upsertDataset = useDocumentStore((state) => state.upsertDataset);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  if (!dataset) {
    return (
      <div className="data-table-region missing">
        {t("dataTable.missing", { name: region.dataset })}
      </div>
    );
  }

  const preview = tablePreview(dataset, region.maxRows);
  const source = [dataset.source.path, dataset.source.sheet, dataset.source.range]
    .filter(Boolean)
    .join(" · ");

  const handleRefresh = async () => {
    setBusy(true);
    setError("");
    try {
      upsertDataset(await refreshDataset(dataset, docPath ?? undefined));
    } catch (refreshError) {
      setError(String(refreshError));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="data-table-region">
      <div
        className="data-table-caption"
        onPointerDown={(event) => event.stopPropagation()}
      >
        <strong>{dataset.name}</strong>
        <span className="data-table-source" title={source}>
          {source}
        </span>
        {changed && <span className="data-table-changed">{t("dataTable.changed")}</span>}
        <button
          type="button"
          className="secondary data-table-refresh"
          onClick={handleRefresh}
          disabled={busy}
          title={dataset.source.path}
        >
          {t("dataTable.refresh")}
        </button>
        <label className="data-table-rows">
          {t("dataTable.rowsShown")}
          <input
            type="number"
            min={1}
            max={Math.max(1, preview.totalRows)}
            value={region.maxRows}
            onChange={(event) => {
              const value = Math.round(Number(event.target.value));
              if (Number.isFinite(value) && value >= 1) {
                onChange({ maxRows: value });
              }
            }}
          />
        </label>
      </div>
      {error && <div className="data-table-error">{error}</div>}
      <div className="data-table-scroll">
        <table className="data-table">
          <thead>
            <tr>
              {preview.columns.map((column, index) => (
                <th key={index} className={column.numeric ? "numeric" : "text"}>
                  <span className="data-table-header">{column.header}</span>
                  {column.variable && (
                    <code className="data-table-variable">{column.variable}</code>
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
    </div>
  );
}
