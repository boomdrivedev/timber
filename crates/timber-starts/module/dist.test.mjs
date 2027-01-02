// crates/timber-starts/dist-wasm.sh, held to packing the module that passed its
// test and no other
// (each-file-is-built-once-and-taken-everywhere-by-its-digest). Each case runs
// a copy of the script in a scratch tree of its own that holds an earlier
// archive, beside a stand-in for the module's test, which leaves the files that
// the case names, and one for cargo, which names the target folder.

import { afterEach, expect, test } from "bun:test";
import {
  chmodSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const crate = "crates/timber-starts";
const archive = `${crate}/dist/timber-starts-wasm.tar.gz`;
const packed = [
  "timber_starts_bg.wasm",
  "timber_starts_bg.wasm.d.ts",
  "timber_starts.js",
  "timber_starts.d.ts",
];

let tree;
afterEach(() => rmSync(tree, { recursive: true, force: true }));

/** Runs the script where the module's test is `sh` text; its exit, its words and what the archive holds. */
function dist(tested) {
  tree = mkdtempSync(join(process.env.SLUICE_TMP || tmpdir(), "dist-wasm-"));
  mkdirSync(join(tree, crate, "dist"), { recursive: true });
  mkdirSync(join(tree, "bin"));
  copyFileSync(join(import.meta.dir, "../dist-wasm.sh"), join(tree, crate, "dist-wasm.sh"));
  writeFileSync(join(tree, archive), "earlier");
  writeFileSync(join(tree, crate, "test-wasm.sh"), tested);
  writeFileSync(
    join(tree, "bin/cargo"),
    `#!/bin/sh\necho '{"target_directory":"${tree}/target","version":1}'\n`,
  );
  chmodSync(join(tree, "bin/cargo"), 0o755);
  const ran = Bun.spawnSync(["sh", join(tree, crate, "dist-wasm.sh")], {
    env: { PATH: `${join(tree, "bin")}:${process.env.PATH}` },
    stdout: "pipe",
    stderr: "pipe",
  });
  const holds = existsSync(join(tree, archive))
    ? Bun.spawnSync(["tar", "-tzf", join(tree, archive)])
        .stdout.toString()
        .trim()
        .split("\n")
    : null;
  return { exit: ran.exitCode, words: ran.stderr.toString(), holds };
}

/** A test of the module that passes and leaves `files`. */
const leaves = (files) =>
  `mkdir -p target/wasm/timber-starts && cd target/wasm/timber-starts && touch ${files.join(" ")}\n`;

test("packs the module, its bindings and their types alone", () => {
  expect(dist(leaves([...packed, "package.json"]))).toMatchObject({ exit: 0, holds: packed });
});

test("packs nothing where a case fails, and leaves no earlier archive", () => {
  const { exit, words, holds } = dist("exit 1\n");
  expect({ exit, holds }).toEqual({ exit: 1, holds: null });
  expect(words).toContain("the module's test failed");
});

test("packs nothing where the build left a file out, and names it", () => {
  const { exit, words, holds } = dist(leaves(packed.filter((file) => file !== "timber_starts.js")));
  expect({ exit, holds }).toEqual({ exit: 1, holds: null });
  expect(words).toContain("the build left no timber_starts.js");
});
