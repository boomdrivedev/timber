// The one recipe of timber's WebAssembly modules, build-wasm.sh, held to its
// tools' pins (tools-at-their-pinned-versions). Each case runs a copy of it in
// a scratch tree whose pins the case writes, with stand-ins first on PATH for
// cargo, wasm-bindgen and wasm-opt. The one for cargo fails a build, and says
// that it was asked for one.

import { afterEach, expect, test } from "bun:test";
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

let tree;
afterEach(() => rmSync(tree, { recursive: true, force: true }));

/** What the recipe says on its way, with wasm-bindgen and wasm-opt at these releases. */
function build({ bindgen = "0.2.127", wasmOpt = "132" }) {
  tree = mkdtempSync(join(process.env.SLUICE_TMP || tmpdir(), "recipe-"));
  mkdirSync(join(tree, "crates/timber-verify/wasm-opt"), { recursive: true });
  mkdirSync(join(tree, "bin"));
  const recipe = join(tree, "crates/timber-verify/build-wasm.sh");
  copyFileSync(join(import.meta.dir, "../build-wasm.sh"), recipe);
  writeFileSync(
    join(tree, "Cargo.lock"),
    '[[package]]\nname = "wasm-bindgen"\nversion = "0.2.127"\n',
  );
  writeFileSync(
    join(tree, "crates/timber-verify/wasm-opt/bun.lock"),
    '{\n  "packages": {\n    "binaryen": ["binaryen@132.0.0", "", {}, "sha512-AA=="],\n  }\n}\n',
  );
  const standIns = {
    cargo: `case $1 in metadata) echo '{"target_directory":"target"}' ;; *) echo "asked to build" >&2 && exit 1 ;; esac`,
    "wasm-bindgen": `echo "wasm-bindgen ${bindgen}"`,
    "wasm-opt": `echo "wasm-opt version ${wasmOpt} (version_${wasmOpt})"`,
  };
  for (const [name, text] of Object.entries(standIns)) {
    writeFileSync(join(tree, "bin", name), `#!/bin/sh\n${text}\n`);
    chmodSync(join(tree, "bin", name), 0o755);
  }
  const ran = Bun.spawnSync(["sh", recipe, "timber-starts", "module"], {
    cwd: tree,
    env: { PATH: `${join(tree, "bin")}:${process.env.PATH}` },
    stdout: "pipe",
    stderr: "pipe",
  });
  expect(ran.exitCode).toBe(1);
  return ran.stderr.toString().trim();
}

test("builds with each tool at its pin", () => {
  expect(build({})).toBe("asked to build");
});

test("builds nothing with wasm-bindgen at another release", () => {
  expect(build({ bindgen: "0.2.126" })).toBe(
    "build-wasm: wasm-bindgen is 0.2.126, where Cargo.lock pins 0.2.127",
  );
});

test("builds nothing with wasm-opt at another release", () => {
  expect(build({ wasmOpt: "131" })).toBe(
    "build-wasm: wasm-opt is 131 (version_131), where crates/timber-verify/wasm-opt/bun.lock pins 132.0.0",
  );
});
