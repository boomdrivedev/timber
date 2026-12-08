// The check of the site's built pages: `faults` on small pages written
// here, with the cloud's addresses written out rather than read from
// src/app.ts, so a wrong address there fails too.

import { describe, expect, test } from "bun:test";
import { faults } from "./pages.mjs";

const pricing = '<a href="https://app.timber.dev/pricing">Pricing</a>';
const signUp = '<a href="https://app.timber.dev/auth/sign-in">Sign up</a>';
const github = '<a href="https://github.com/boomdrivedev/timber"><span>GitHub</span></a>';

// A built page with no fault but what its parts put there.
const page = ({
  canonical = "https://timber.dev/",
  header = `${pricing}${signUp}${github}`,
  actions = `<a href="/how-it-works/">How it works</a>${pricing}${signUp}`,
  body = "<p>Build once, sign everything.</p>",
} = {}) =>
  `<!doctype html><html><head><link rel="canonical" href="${canonical}"/></head><body>` +
  `<header class="header">${header}</header>` +
  `<main><div class="actions">${actions}</div>${body}</main></body></html>`;

const kinds = (found) => found.map((f) => f.kind);

describe("faults", () => {
  test("a page with no fault has none", () => {
    expect(faults("index.html", page())).toEqual([]);
    expect(faults("how-it-works/index.html", page({ actions: "" }))).toEqual([]);
  });

  test("a canonical link outside timber.dev is an address", () => {
    const found = faults("index.html", page({ canonical: "https://example.com/timber/" }));
    expect(kinds(found)).toEqual(["address"]);
    expect(found[0].message).toContain("index.html");
  });

  test("a link or a source under /timber/ is an address", () => {
    const body = '<a href="/timber/how-it-works/">x</a><img src="/timber/favicon.svg"/>';
    expect(kinds(faults("index.html", page({ body })))).toEqual(["address", "address"]);
  });

  test("the old address is an address", () => {
    const body = "<p>See boomdrivedev.github.io/timber for more.</p>";
    expect(kinds(faults("index.html", page({ body })))).toEqual(["address"]);
  });

  test("a header without Pricing is a header", () => {
    const found = faults("design/index.html", page({ header: `${signUp}${github}` }));
    expect(kinds(found)).toEqual(["header"]);
    expect(found[0].message).toContain("design/index.html");
  });

  test("a header without Sign up is a header", () => {
    expect(kinds(faults("design/index.html", page({ header: pricing })))).toEqual(["header"]);
  });

  test("a header with Sign up before Pricing is a header", () => {
    const header = `${signUp}${pricing}`;
    expect(kinds(faults("design/index.html", page({ header })))).toEqual(["header"]);
  });

  test("a header with Pricing at another address is a header", () => {
    const header = `<a href="https://app.timber.dev/plans">Pricing</a>${signUp}`;
    expect(kinds(faults("design/index.html", page({ header })))).toEqual(["header"]);
  });

  test("a page with no header is a header", () => {
    const html = page().replace(/<header.*<\/header>/, "");
    expect(kinds(faults("design/index.html", html))).toEqual(["header"]);
  });

  test("the start page's hero without Pricing or Sign up is a hero", () => {
    const actions = '<a href="/how-it-works/">How it works</a>';
    const found = faults("index.html", page({ actions }));
    expect(kinds(found)).toEqual(["hero"]);
    expect(found[0].message).toContain("index.html");
    expect(kinds(faults("index.html", page({ actions: pricing })))).toEqual(["hero"]);
    expect(kinds(faults("index.html", page({ actions: signUp })))).toEqual(["hero"]);
  });

  test("another page's actions are no hero", () => {
    expect(faults("guides/herdr/index.html", page({ actions: "" }))).toEqual([]);
  });

  test("an amount of money in a page's words is a price, naming the page and the amount", () => {
    const body = "<p>Each runner costs $9 a seat a month.</p>";
    expect(faults("pricing/index.html", page({ body }))).toEqual([
      { kind: "price", message: "pricing/index.html: an amount of money, $9" },
    ]);
  });

  test("euros and pounds, written as entities too, are prices", () => {
    const body = "<p>€12</p><p>&pound;3.50</p><p>&#36;1,000</p>";
    const found = faults("index.html", page({ body }));
    expect(found.map((f) => f.message)).toEqual([
      "index.html: an amount of money, €12",
      "index.html: an amount of money, £3.50",
      "index.html: an amount of money, $1,000",
    ]);
  });

  test("an amount only inside code is no price", () => {
    const body =
      "<p>Run <code>echo $9</code> to see it.</p><pre><code>cost=$9</code></pre>" +
      "<script>const a = `$9`;</script><style>a::after{content:'$9'}</style>";
    expect(faults("index.html", page({ body }))).toEqual([]);
  });

  test("a dollar sign with no digit after it is no price", () => {
    const body = "<p>Set $HOME, then read $PATH.</p>";
    expect(faults("index.html", page({ body }))).toEqual([]);
  });
});
