// The faults of one built page of the site, read by Bun's HTMLRewriter:
//
// - address: a canonical link outside https://timber.dev/, an href or src
//   under /timber/, or the site's old address;
// - header: a header without Pricing, then Sign up, at the cloud's addresses;
// - hero: the start page's hero without Get started to the cloud's sign-up
//   and See pricing to its pricing among its actions;
// - price: an amount of money in the page's words outside its code.
//
// The site holds no price, plan or limit; it leads a reader to what timber
// costs only by its links to the cloud
// (each-products-site-holds-no-price-and-the-cloud-serves-its-pricing).
// pages.test.mjs runs it on small pages and on every page of dist/.

import { pricing, signUp } from "../src/app.ts";

const root = "https://timber.dev/";
const old = /boomdrivedev\.github\.io\/timber/;
const money = /[$€£]\d+(?:[.,]\d+)*/g;
// Text whose characters are code or markup, not the page's words.
const notWords = "code, pre, script, style";

const named = { amp: "&", dollar: "$", euro: "€", pound: "£", nbsp: " ", lt: "<", gt: ">" };
const decode = (text) =>
  text.replace(/&(?:#(\d+)|#x([0-9a-f]+)|([a-z]+));/gi, (whole, dec, hex, name) => {
    if (dec) return String.fromCodePoint(Number(dec));
    if (hex) return String.fromCodePoint(Number.parseInt(hex, 16));
    return named[name.toLowerCase()] ?? whole;
  });

const isPricing = (l) => l.text === "Pricing" && l.href === pricing;
const isSignUp = (l) => l.text === "Sign up" && l.href === signUp;
const isGetStarted = (l) => l.text === "Get started" && l.href === signUp;
const isSeePricing = (l) => l.text === "See pricing" && l.href === pricing;

// Whether links, in their order, hold Pricing and then Sign up.
const leads = (links) => {
  const first = links.findIndex(isPricing);
  return first >= 0 && links.slice(first + 1).some(isSignUp);
};

/**
 * Each fault of the built page at `path`, relative to dist/, whose HTML is
 * `html`: `{ kind, message }`, the message naming the page.
 */
export function faults(path, html) {
  const found = [];
  const fault = (kind, words) => found.push({ kind, message: `${path}: ${words}` });

  const headers = [];
  const actions = [];
  let headerCount = 0;
  let link = null;
  let hidden = 0;
  let words = "";

  // Opens a link whose words the document's text handler gathers until its
  // end tag.
  const gather = (into) => (el) => {
    link = { href: el.getAttribute("href"), text: "" };
    into.push(link);
    el.onEndTag(() => {
      link.text = decode(link.text).replace(/\s+/g, " ").trim();
      link = null;
    });
  };

  new HTMLRewriter()
    .on('link[rel="canonical"]', {
      element(el) {
        const href = el.getAttribute("href") ?? "";
        if (!href.startsWith(root)) fault("address", `a canonical link outside ${root}, ${href}`);
      },
    })
    .on("[href], [src]", {
      element(el) {
        for (const name of ["href", "src"]) {
          const value = el.getAttribute(name);
          if (value?.startsWith("/timber/")) fault("address", `${name} under /timber/, ${value}`);
        }
      },
    })
    .on("header", {
      element() {
        headerCount += 1;
      },
    })
    .on("header a[href]", { element: gather(headers) })
    .on(".actions a[href]", { element: gather(actions) })
    .on(notWords, {
      element(el) {
        hidden += 1;
        words += "\n";
        el.onEndTag(() => {
          hidden -= 1;
        });
      },
    })
    .onDocument({
      text(chunk) {
        if (link) link.text += chunk.text;
        if (!hidden) words += chunk.text;
      },
    })
    .transform(html);

  const oldAddress = html.match(old);
  if (oldAddress) fault("address", `the old address, ${oldAddress[0]}`);
  if (!headerCount) fault("header", "no header");
  else if (!leads(headers)) {
    fault("header", `a header without Pricing to ${pricing}, then Sign up to ${signUp}`);
  }
  if (path === "index.html" && !(actions.some(isGetStarted) && actions.some(isSeePricing))) {
    fault(
      "hero",
      `a hero whose actions lack Get started to ${signUp} or See pricing to ${pricing}`,
    );
  }
  for (const [amount] of decode(words).matchAll(money)) {
    fault("price", `an amount of money, ${amount}`);
  }
  return found;
}
