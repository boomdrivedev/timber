// The live check of the site: what a reader of timber.dev gets. It is of
// the live tier: it reaches GitHub's Pages, timber's GitHub releases and
// the cloud over the network, so no gate runs it, and a person or an agent
// runs it by hand with `moon run site:live`
// (a-bolts-gate-runs-the-unit-and-seam-tiers-and-mains-gate-adds-the-binary-tier).
// It asks public addresses alone and needs no credential.

import { expect, test } from "bun:test";
import { faults } from "../scripts/pages.mjs";
import { pricing, signUp } from "../src/app.ts";

const apex = "https://timber.dev/";
const www = "https://www.timber.dev/";

// bun test's default of 5 seconds is too short for a request over the
// network.
const timeout = 30_000;

// What `address` answered, or the error that kept it from answering, both
// naming the address.
const ask = async (address, init) => {
  try {
    return await fetch(address, init);
  } catch (error) {
    throw new Error(`${address}: no answer, ${error.message}`);
  }
};

const answered = (address, response) =>
  `${address}: ${response.status}${
    response.headers.has("location") ? ` to ${response.headers.get("location")}` : ""
  }`;

// The `href` of each stylesheet that the page `html` links, resolved
// against the page's `address`.
const stylesheets = (address, html) => {
  const found = [];
  new HTMLRewriter()
    .on('link[rel="stylesheet"]', {
      element(el) {
        const href = el.getAttribute("href");
        if (href) found.push(new URL(href, address).href);
      },
    })
    .transform(html);
  return found;
};

// The `href` of each link inside the section #routes of `html`, by the
// link's words, the first of each.
const routeLinks = (html) => {
  const found = {};
  let link = null;
  new HTMLRewriter()
    .on("#routes a[href]", {
      element(el) {
        const open = { href: el.getAttribute("href"), text: "" };
        link = open;
        el.onEndTag(() => {
          found[open.text.replace(/\s+/g, " ").trim()] ??= open.href;
          link = null;
        });
      },
      text(chunk) {
        if (link) link.text += chunk.text;
      },
    })
    .transform(html);
  return found;
};

test.each([apex, www])(
  "%s serves the start page",
  async (address) => {
    const response = await ask(address, { redirect: "manual" });
    expect(answered(address, response)).toBe(`${address}: 200`);
    const html = await response.text();
    expect(faults("index.html", html).map((f) => f.message)).toEqual([]);

    const sheets = stylesheets(address, html);
    expect(sheets).not.toEqual([]);
    const answers = await Promise.all(
      sheets.map(async (sheet) => answered(sheet, await ask(sheet))),
    );
    expect(answers).toEqual(sheets.map((sheet) => `${sheet}: 200`));
  },
  timeout,
);

test(
  "every other address leads to timber.dev",
  async () => {
    const others = ["http://timber.dev/", "https://boomdrivedev.github.io/timber/"];
    const answers = await Promise.all(
      others.map(async (address) => answered(address, await ask(address, { redirect: "manual" }))),
    );
    expect(answers).toEqual(others.map((address) => `${address}: 301 to ${apex}`));
  },
  timeout,
);

test(
  "Pricing and Sign up reach the cloud",
  async () => {
    const priced = await ask(pricing, { redirect: "manual" });
    expect(answered(pricing, priced)).toBe(`${pricing}: 200`);

    const signed = await ask(signUp, { redirect: "manual" });
    if (signed.status >= 400) throw new Error(`${answered(signUp, signed)}, an error`);
  },
  timeout,
);

test(
  "each route's first step answers",
  async () => {
    const response = await ask(apex);
    expect(answered(apex, response)).toBe(`${apex}: 200`);
    const links = routeLinks(await response.text());
    for (const words of ["Sign up for Boomdrive", "Download timber"]) {
      const address = links[words];
      if (!address) throw new Error(`${apex}: no ${words} in its routes`);
      const reached = await ask(address, { redirect: "manual" });
      if (reached.status >= 400) throw new Error(`${answered(address, reached)}, an error`);
    }
  },
  timeout,
);
