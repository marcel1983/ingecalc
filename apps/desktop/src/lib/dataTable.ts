import type { DataCell, Dataset } from "../types/document";

export const DATASET_NAME_PATTERN = /^[A-Za-z][A-Za-z0-9]*$/;

export const DATA_FILE_EXTENSIONS = [
  "csv",
  "tsv",
  "txt",
  "xlsx",
  "xlsm",
  "xlsb",
  "xls",
  "ods"
];

const SPREADSHEET_EXTENSIONS = new Set(["xlsx", "xlsm", "xlsb", "xls", "ods"]);

export type TablePreviewColumn = {
  header: string;
  /** Name used in formulas, or null when the column is not numeric. */
  variable: string | null;
  unit: string | null;
  numeric: boolean;
};

export type TablePreview = {
  columns: TablePreviewColumn[];
  rows: string[][];
  hiddenRows: number;
  totalRows: number;
};

/**
 * A column of numbers, which may have empty cells (missing data). It matches
 * `numeric_column_with_gaps` in Rust: any text makes the column non-numeric.
 */
export function isNumericColumn(dataset: Dataset, index: number): boolean {
  const cells = dataset.rows.map((row) => row[index]);
  return (
    cells.some((cell) => typeof cell === "number") &&
    cells.every((cell) => typeof cell === "number" || cell === null || cell === undefined)
  );
}

export function formatDataCell(cell: DataCell | undefined): string {
  if (typeof cell === "number") {
    return Number.isInteger(cell) ? String(cell) : String(Number(cell.toPrecision(12)));
  }
  return cell ?? "";
}

export function tablePreview(dataset: Dataset, maxRows: number): TablePreview {
  const shown = Math.max(0, Math.min(maxRows, dataset.rows.length));
  return {
    columns: dataset.columns.map((column, index) => {
      const numeric = isNumericColumn(dataset, index);
      return {
        header: column.header,
        variable: numeric ? `${dataset.name}_${column.key}` : null,
        unit: column.unit ?? null,
        numeric
      };
    }),
    rows: dataset.rows
      .slice(0, shown)
      .map((row) => dataset.columns.map((_, index) => formatDataCell(row[index]))),
    hiddenRows: dataset.rows.length - shown,
    totalRows: dataset.rows.length
  };
}

export function isSpreadsheetFile(path: string): boolean {
  return SPREADSHEET_EXTENSIONS.has(fileExtension(path));
}

export function fileExtension(path: string): string {
  const name = fileName(path);
  const dot = name.lastIndexOf(".");
  return dot < 0 ? "" : name.slice(dot + 1).toLowerCase();
}

export function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

/** Suggest a formula name from a file name: `Cargas de vigas.xlsx` → `cargasDeVigas`. */
export function suggestDatasetName(path: string, taken: string[] = []): string {
  const base = fileName(path).replace(/\.[^.]*$/, "");
  const words = base
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "")
    .split(/[^A-Za-z0-9]+/)
    .filter(Boolean);
  let name = words
    .map((word, index) =>
      index === 0
        ? word.charAt(0).toLowerCase() + word.slice(1)
        : word.charAt(0).toUpperCase() + word.slice(1)
    )
    .join("");
  if (!name || !/^[A-Za-z]/.test(name)) {
    name = `datos${name}`;
  }
  let candidate = name;
  let suffix = 2;
  while (taken.includes(candidate)) {
    candidate = `${name}${suffix}`;
    suffix += 1;
  }
  return candidate;
}
