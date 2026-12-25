// No README of the repository names an address of the family's old sites at
// github.io (a-family-site-links-another-only-at-site-themes-address-for-it).

import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { oldAddresses } from "./pages.mjs";

const root = resolve(import.meta.dir, "../..");

test("no README names an old address", () => {
  const listed = Bun.spawnSync(["git", "ls-files", "-z", "--", "README.md", "**/README.md"], {
    cwd: root,
  });
  expect(listed.exitCode).toBe(0);
  const readmes = listed.stdout.toString().split("\0").filter(Boolean);
  expect(readmes).toContain("README.md");
  expect(readmes).toContain("site/README.md");
  const found = readmes.flatMap((path) =>
    oldAddresses(readFileSync(join(root, path), "utf8")).map((address) => `${path}: ${address}`),
  );
  expect(found).toEqual([]);
});
