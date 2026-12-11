// timber-verify as WebAssembly, built for size with no custom section
// (booms-webassembly-judge-is-built-for-size), held to the example exports
// in bun: each case's documents, trusted root and moment given to the
// module's verify, and its text compared with the case's answer.json,
// naming the case and the first line that differs
// (booms-webassembly-judge-is-held-to-the-examples-by-bun). The crate's
// own test program, verify, holds the machine's build to the same
// answers. crates/timber-verify/test-wasm.sh builds the module and names
// its folder in TIMBER_VERIFY_WASM.

import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";

const folder = process.env.TIMBER_VERIFY_WASM;
if (!folder) {
  throw new Error("TIMBER_VERIFY_WASM names no module: run crates/timber-verify/test-wasm.sh");
}
const module = await import(join(folder, "timber_verify.js"));
const bytes = readFileSync(join(folder, "timber_verify_bg.wasm"));
module.initSync({ module: bytes });

const casesFolder = join(import.meta.dir, "../tests/exports");
const cases = readdirSync(casesFolder)
  .filter((name) => statSync(join(casesFolder, name)).isDirectory())
  .sort();

/** A case's export as the module takes it: each document's file name and its text. */
function exportOf(caseFolder) {
  const exportFolder = join(caseFolder, "export");
  const documents = {};
  for (const file of readdirSync(exportFolder).sort()) {
    documents[file] = readFileSync(join(exportFolder, file), "utf8");
  }
  return JSON.stringify(documents);
}

/** The first line at which `text` and `written` differ, or none where they are the same. */
function firstDifference(text, written) {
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

/**
 * The name of each custom section of the module `bytes`, in order: each
 * section is its id, a byte, and its size, an unsigned LEB128, and a
 * custom section, of id 0, begins with its name.
 */
function customSections(bytes) {
  let at = 8;
  const number = () => {
    let value = 0;
    let shift = 0;
    let byte;
    do {
      byte = bytes[at++];
      value += (byte & 0x7f) * 2 ** shift;
      shift += 7;
    } while (byte & 0x80);
    return value;
  };
  const names = [];
  while (at < bytes.length) {
    const id = bytes[at++];
    const size = number();
    const end = at + size;
    if (id === 0) {
      const length = number();
      names.push(new TextDecoder().decode(bytes.subarray(at, at + length)));
    }
    at = end;
  }
  return names;
}

describe("timber-verify as WebAssembly", () => {
  test("exports verify", () => {
    expect(typeof module.verify).toBe("function");
  });

  test("holds no custom section: no debug data, no names, no producers and no target features", () => {
    expect(customSections(bytes)).toEqual([]);
  });

  test("finds the custom section of a module that holds one", () => {
    const header = [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    const types = [0x01, 0x01, 0x00];
    const name = [0x00, 0x05, 0x04, ...new TextEncoder().encode("name")];
    expect(customSections(Uint8Array.from([...header, ...types, ...name]))).toEqual(["name"]);
  });

  test("finds example exports", () => {
    expect(cases.length).toBeGreaterThan(1);
  });

  for (const name of cases) {
    test(`answers the example export ${name} as written`, () => {
      const caseFolder = join(casesFolder, name);
      const trust = readFileSync(join(caseFolder, "trust.toml"), "utf8");
      const at = readFileSync(join(caseFolder, "at"), "utf8").trimEnd();
      const written = readFileSync(join(caseFolder, "answer.json"), "utf8");
      const differ = firstDifference(module.verify(exportOf(caseFolder), trust, at), written);
      if (differ !== null) {
        throw new Error(`${name}: ${differ}`);
      }
    });
  }
});
