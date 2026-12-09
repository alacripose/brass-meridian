// One table of fault words for the whole page. The strings come from the core,
// so the label on the board and the line in the city sheet cannot disagree.
import type { Sim } from "./sim";

let WORDS: string[] = [];
let ROWS: Row[] = [];

export type Row = {
  name: string;
  input: string;
  output: string;
  level: number;
  crew: number;
  buffer: number;
  cap: number;
  state: string;
};

export function loadWords(sim: Sim): void {
  const words: string[] = [];
  for (let i = 0; i < sim.faultCount(); i++) words.push(sim.faultName(i));
  WORDS = words;
}

export function faultWord(code: number): string {
  return WORDS[code] ?? "unknown";
}

export function setRows(rows: Row[]): void {
  ROWS = rows;
}

export function rows(): Row[] {
  return ROWS;
}
