import { describe, expect, it } from "vitest";
import type { Dataset, Document } from "../types/document";
import {
  fileExtension,
  isSpreadsheetFile,
  suggestDatasetName,
  tablePreview
} from "./dataTable";
import { buildMathCompletions } from "./mathCompletions";

const vigas: Dataset = {
  name: "vigas",
  source: { path: "datos/vigas.csv", kind: "csv" },
  columns: [
    { header: "Viga", key: "Viga" },
    { header: "Luz (m)", key: "Luz", unit: "m" },
    { header: "Carga (kN/m)", key: "Carga", unit: "kN/m" }
  ],
  rows: [
    ["V-101", 4.5, 12.5],
    ["V-102", 6, 18],
    ["V-103", 5.25, 0.1 + 0.2]
  ]
};

describe("data tables", () => {
  it("builds a preview with variable names for numeric columns", () => {
    const preview = tablePreview(vigas, 2);
    expect(preview.columns.map((column) => column.variable)).toEqual([
      null,
      "vigas_Luz",
      "vigas_Carga"
    ]);
    expect(preview.rows).toEqual([
      ["V-101", "4.5", "12.5"],
      ["V-102", "6", "18"]
    ]);
    expect(preview.hiddenRows).toBe(1);
    expect(tablePreview(vigas, 10).rows[2][2]).toBe("0.3");
  });

  it("keeps columns of numbers with empty cells usable in formulas", () => {
    const gaps: Dataset = {
      ...vigas,
      rows: [
        ["V-101", 4.5, 12.5],
        ["V-102", 6, null],
        [null, null, null]
      ]
    };
    expect(tablePreview(gaps, 10).columns.map((column) => column.variable)).toEqual([
      null,
      "vigas_Luz",
      "vigas_Carga"
    ]);
    const empty: Dataset = { ...vigas, rows: [["V-101", null, 1]] };
    expect(tablePreview(empty, 10).columns[1].variable).toBeNull();
  });

  it("suggests valid, unique names from file names", () => {
    expect(suggestDatasetName("C:\\obra\\Cargas de vigas.xlsx")).toBe("cargasDeVigas");
    expect(suggestDatasetName("/tmp/2024 sección.csv")).toBe("datos2024Seccion");
    expect(suggestDatasetName("vigas.csv", ["vigas"])).toBe("vigas2");
  });

  it("recognises spreadsheet files", () => {
    expect(fileExtension("a/b/Libro.XLSX")).toBe("xlsx");
    expect(isSpreadsheetFile("libro.ods")).toBe(true);
    expect(isSpreadsheetFile("datos.csv")).toBe(false);
  });

  it("offers imported columns in autocompletion", () => {
    const document = {
      format: "ingecalc-json",
      version: 1,
      metadata: { title: "", author: "", language: "es" },
      settings: {
        units: "metric",
        unitOverrides: {},
        customConstants: [],
        personalDictionary: [],
        precision: 4,
        fractions: "auto",
        notation: "auto",
        trimZeros: true,
        page: {
          marginTop: 48,
          marginRight: 48,
          marginBottom: 48,
          marginLeft: 48,
          header: "",
          footer: ""
        }
      },
      pages: [],
      datasets: [vigas]
    } as unknown as Document;
    const names = buildMathCompletions(document).map((item) => item.name);
    expect(names).toContain("vigas");
    expect(names).toContain("vigas_Luz");
    expect(names).not.toContain("vigas_Viga");
  });
});
