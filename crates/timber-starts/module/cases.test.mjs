// timber's rule of when as WebAssembly, built for size with no custom section,
// held in bun to every case file of the crate, tests/cases: each ask given to
// the module's judge, and its answer compared with the one that the file
// holds, naming the case and the ask that differ. The crate's own tests hold
// the machine's build to the same files
// (a-tools-webassembly-module-has-one-recipe-built-for-size).
// crates/timber-starts/test-wasm.sh builds the module and names its folder in
// TIMBER_STARTS_WASM.

import { describe, expect, test } from "bun:test";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { customSections } from "../../timber-verify/module/sections.mjs";

const folder = process.env.TIMBER_STARTS_WASM;
if (!folder) {
  throw new Error("TIMBER_STARTS_WASM names no module: run crates/timber-starts/test-wasm.sh");
}
const rule = await import(join(folder, "timber_starts.js"));
const bytes = readFileSync(join(folder, "timber_starts_bg.wasm"));
rule.initSync({ module: bytes });

const cases = join(import.meta.dir, "../tests/cases");
const files = readdirSync(cases).sort();

/** What the module is given: a text that does not read as it is, and any other value as its JSON. */
const textOf = (given) => (typeof given === "string" ? given : JSON.stringify(given));

test("the module holds no custom section", () => {
  expect(customSections(bytes)).toEqual([]);
});

test("the module takes no clock, no file and no network from its host", () => {
  const taken = WebAssembly.Module.imports(new WebAssembly.Module(bytes)).map(({ name }) => name);
  expect(taken.filter((name) => name !== "__wbindgen_init_externref_table")).toEqual([]);
});

test("there are case files", () => {
  expect(files.length).toBeGreaterThan(1);
});

for (const file of files) {
  describe(file, () => {
    for (const [n, { given, answer }] of JSON.parse(
      readFileSync(join(cases, file), "utf8"),
    ).entries()) {
      test(`ask ${n + 1}`, () => {
        expect(JSON.parse(rule.judge(textOf(given)))).toEqual(answer);
      });
    }
  });
}
