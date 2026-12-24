// What bun's tests of the module share: the module that TIMBER_VERIFY_WASM
// names, instantiated once, its bytes, the folder of each case, and the
// comparison of an answer with the one written.

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

const folder = process.env.TIMBER_VERIFY_WASM;
if (!folder) {
  throw new Error("TIMBER_VERIFY_WASM names no module: run crates/timber-verify/test-wasm.sh");
}
export const module = await import(join(folder, "timber_verify.js"));
export const bytes = readFileSync(join(folder, "timber_verify_bg.wasm"));
module.initSync({ module: bytes });

/** The folder of each case under tests/`examples`, by its name, in order. */
export function casesOf(examples) {
  const folder = join(import.meta.dir, "../tests", examples);
  return readdirSync(folder)
    .filter((name) => statSync(join(folder, name)).isDirectory())
    .sort()
    .map((name) => ({ name, caseFolder: join(folder, name) }));
}

/** The first line at which `text` and `written` differ, or none where they are the same. */
export function firstDifference(text, written) {
  if (text === written) {
    return null;
  }
  const ours = text.split("\n");
  const theirs = written.split("\n");
  for (let n = 0; n < Math.max(ours.length, theirs.length); n++) {
    if (ours[n] !== theirs[n]) {
      return `line ${n + 1}: answered ${JSON.stringify(ours[n] ?? "(no line)")}, written ${JSON.stringify(theirs[n] ?? "(no line)")}`;
    }
  }
  return "the texts differ";
}
