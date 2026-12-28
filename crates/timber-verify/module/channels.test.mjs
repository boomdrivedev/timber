// timber-verify as WebAssembly, held to the example channels in bun: each
// case's records, Sigstore trusted root and moment given to the module's
// moves, and its text compared with the case's answer.json, naming the
// case and the first line that differs
// (booms-webassembly-judge-is-held-to-the-examples-by-bun). The crate's
// own test program, verify, holds the machine's build to the same answers.

import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { casesOf, firstDifference, module } from "./examples.mjs";

const cases = casesOf("channels");

describe("timber-verify's moves as WebAssembly", () => {
  test("exports moves", () => {
    expect(typeof module.moves).toBe("function");
  });

  test("finds example channels", () => {
    expect(cases.length).toBeGreaterThan(1);
  });

  test("answers an input of no form, and throws no error", () => {
    const at = "2026-12-22T00:00:00Z";
    for (const [records, sigstore, moment, named] of [
      ["[]", "", at, "records"],
      ["{}", "{", at, "sigstore"],
      ["{}", "", "yesterday", "at"],
    ]) {
      const answer = JSON.parse(module.moves(records, sigstore, moment));
      expect(answer.answer).toBe("unreadable");
      expect(answer.unreadable.what).toBe(named);
    }
  });

  for (const { name, caseFolder } of cases) {
    test(`answers the example channel ${name} as written`, () => {
      const text = (file) => readFileSync(join(caseFolder, file), "utf8");
      const answer = module.moves(
        text("records.json"),
        text("sigstore.json"),
        text("at").trimEnd(),
      );
      const differ = firstDifference(answer, text("answer.json"));
      if (differ !== null) {
        throw new Error(`${name}: ${differ}`);
      }
    });
  }
});
