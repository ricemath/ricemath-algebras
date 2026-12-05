import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
export function fromBits(text: string): number[] {
  if (text === "-") return [];
  const view = new DataView(new ArrayBuffer(8));
  return text.split(",").map((hex): number => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
export function toBits(values: number[]): string {
  const view = new DataView(new ArrayBuffer(8));
  return values.length === 0
    ? "-"
    : values
        .map((value): string => {
          view.setFloat64(0, value);
          return view.getBigUint64(0).toString(16).padStart(16, "0");
        })
        .join(",");
}
export async function fixtures(kind: string): Promise<string[][]> {
  const folder = ["exact", "values", "values_f32"].includes(kind) ? "fixtures" : "data";
  const url = new URL(`../../../tests/${folder}/${kind}.tsv`, import.meta.url);
  const text = await readFile(url, "utf8");
  return text
    .split(/\r?\n/)
    .filter(
      (line): boolean => line !== "" && !line.startsWith("#") && !line.startsWith("function\t"),
    )
    .map((line): string[] => line.split("\t"));
}
export async function results(path: string): Promise<string[][]> {
  const lines = (await readFile(path, "utf8")).trim().split(/\r?\n/);
  const end = lines.pop();
  assert.equal(end, `END ${String(lines.length)}`);
  return lines.map((line): string[] => {
    const fields = line.split("\t");
    assert.equal(fields.length, 9);
    assert.equal(fields[0], "R");
    return fields;
  });
}
