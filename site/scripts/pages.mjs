// The faults of one built page of the site, read by Bun's HTMLRewriter:
//
// - errors: the page of the errors whose tables lack a row of one of the
//   three kinds with its exit code, or of one of the five exit codes;
// - names: the page of the stores whose tables lack a name that timber
//   writes in a registry, or hold one that it does not write;
// - address: a canonical link outside https://timber.dev/, an href or src
//   under /timber/, an address of the family's old sites at github.io, or a
//   link to eddy's site, which does not answer yet;
// - header: a header without Pricing, then Sign up, at the cloud's addresses.
//   A page that only sends its reader on at once to another page of the site
//   needs none: nobody stays on it, and the page it leads to has the header;
// - hero: the start page's hero without Get started to the cloud's sign-up
//   and See pricing to its pricing among its actions;
// - price: an amount of money in the page's words outside its code;
// - routes: a start page whose section #routes lacks, in order, one of the
//   three routes, a route's call at its address, or one of the three
//   questions with both its answers;
// - story: a start page whose one h1 is not the promise, or whose h2s do
//   not hold the six things it solves, in order, among others.
//
// The site holds no price, plan or limit; it leads a reader to what timber
// costs only by its links to the cloud
// (each-products-site-holds-no-price-and-the-cloud-serves-its-pricing).
// The start page speaks to the lead who answers for every release
// (timber-dev-speaks-to-the-lead-who-answers-for-every-release): the
// promise and the six headings are written out here, as the decision gives
// them, and read from no component, so the page cannot stray from them.
// The start page helps a team choose one of three routes
// (timber-devs-sign-up-helps-a-team-choose-one-of-three-routes): the
// routes, their calls' words and the questions are written out here too,
// and read from no component, with the addresses from src/app.ts.
// pages.test.mjs runs it on small pages and on every page of dist/.

import { readFileSync } from "node:fs";
import { boomdriveSignUp, download, pricing, signUp } from "../src/app.ts";

const root = "https://timber.dev/";
// The family's old sites and design books were at these two hosts.
const old = /(?:boomdrivedev|agentplot)\.github\.io[^\s"'<>()[\]`\\&]*/gi;
// The type of a claim that timber or sluice signs: a name, never a page.
const claimType = /^agentplot\.github\.io\/(?:timber\/claim\/\w+|sluice\/run)\/v1$/;

// eddy's site does not answer yet, so a page names eddy with no link.
const silent = /^https?:\/\/eddy\.boomdrive\.dev(?:[/?#]|$)/i;

/** Each old address that `text` holds, a claim's type being none. */
const oldAddresses = (text) =>
  [...text.matchAll(old)]
    .map(([address]) => address.replace(/[.,;:]+$/, ""))
    .filter((address) => !claimType.test(address));

// What a page that sends its reader on at once to a page of the site says.
const onward = /^0;\s*url=\/(?!\/)/i;
const money = /[$€£]\d+(?:[.,]\d+)*/g;
// Text whose characters are code or markup, not the page's words.
const notWords = "code, pre, script, style";

const named = {
  amp: "&",
  dollar: "$",
  euro: "€",
  pound: "£",
  nbsp: " ",
  lt: "<",
  gt: ">",
  apos: "'",
  rsquo: "\u2019",
};
const decode = (text) =>
  text.replace(/&(?:#(\d+)|#x([0-9a-f]+)|([a-z]+));/gi, (whole, dec, hex, name) => {
    if (dec) return String.fromCodePoint(Number(dec));
    if (hex) return String.fromCodePoint(Number.parseInt(hex, 16));
    return named[name.toLowerCase()] ?? whole;
  });

const promise = "Own release safety without watching every merge.";
const six = [
  "Know what runs where, and who let it out.",
  "Agents write code now. Releases still need a person.",
  "Fast by default. Careful where it counts.",
  "Audit questions, answered with an export.",
  "Someone leaves. A laptop goes missing. Revoke once.",
  "No lock-in. Your history stays yours.",
];

// The start page's routes, in order, each with the calls it holds, and
// the questions above them, each with its two answers.
const routes = [
  { id: "boomdrive", calls: [{ words: "Sign up for Boomdrive", href: boomdriveSignUp }] },
  {
    id: "timber-cloud",
    calls: [
      { words: "Sign up for timber", href: signUp },
      { words: "Download timber", href: download },
    ],
  },
  { id: "open-source", calls: [{ words: "Download timber", href: download }] },
];
const questions = [
  { name: "hosts", answers: ["one", "several"] },
  { name: "family", answers: ["yes", "no"] },
  { name: "cloud", answers: ["yes", "no"] },
];

// The page that lists each kind of error with its exit code, and then each
// exit code (every-tool-prints-an-error-in-one-json-form).
const errorsPage = "reference/errors/index.html";
const kinds = { absent: "4", refused: "1", unreadable: "3" };
const codes = ["0", "1", "2", "3", "4"];

// The page that lists each name that timber writes in a registry, and the
// names, read from the one place in the code that spells them.
const storesPage = "guides/integrations/stores/index.html";
const spelled = new URL("../../crates/timber-verify/src/index.rs", import.meta.url);
const timbers = /^(?:application\/vnd\.timber\.|dev\.timber\.)/;

/**
 * Each name that the module `names` of the Rust text `code` gives a constant,
 * the artifact's type with `<ecosystem>` where its ecosystem stands.
 */
export function namesOf(code) {
  const held = code.match(/^pub mod names \{\n([\s\S]*?)^\}/m)?.[1] ?? "";
  const constants = held.matchAll(/\bconst \w+: ([^=]+?) =\s*([^;]+);/g);
  return [...constants].map(([, , value]) =>
    [...value.matchAll(/"([^"]*)"/g)].map(([, text]) => text).join("<ecosystem>"),
  );
}

const names = namesOf(readFileSync(spelled, "utf8"));

// A heading's or a link's words: entities read, spaces collapsed.
const wordsOf = (text) => decode(text).replace(/\s+/g, " ").trim();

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
  const h1s = [];
  const h2s = [];
  const routed = [];
  const radios = [];
  const rows = [];
  let cell = null;
  let route = null;
  let heading = null;
  let headerCount = 0;
  let sendsOn = false;
  let link = null;
  let hidden = 0;
  let words = "";

  // Opens a link whose words the document's text handler gathers until its
  // end tag.
  const gather = (into) => (el) => {
    link = { href: el.getAttribute("href"), text: "" };
    into.push(link);
    el.onEndTag(() => {
      link.text = wordsOf(link.text);
      link = null;
    });
  };

  // Opens a heading whose words the document's text handler gathers until
  // its end tag, with ’ read as '.
  const title = (into) => (el) => {
    heading = { text: "" };
    const open = heading;
    el.onEndTag(() => {
      into.push(wordsOf(open.text).replaceAll("\u2019", "'"));
      heading = null;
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
          if (value && silent.test(value)) fault("address", `${name} at eddy's site, ${value}`);
          // Any other old address is found in the whole page below.
          if (value && claimType.test(value.replace(/^https?:\/\//, ""))) {
            fault("address", `${name} at a claim's type, ${value}`);
          }
        }
      },
    })
    .on('meta[http-equiv="refresh"]', {
      element(el) {
        sendsOn ||= onward.test(el.getAttribute("content") ?? "");
      },
    })
    .on("header", {
      element() {
        headerCount += 1;
      },
    })
    .on("header a[href]", { element: gather(headers) })
    .on(".actions a[href]", { element: gather(actions) })
    .on("#routes [data-route]", {
      element(el) {
        route = { id: el.getAttribute("data-route"), links: [] };
        routed.push(route);
        const open = route;
        el.onEndTag(() => {
          if (route === open) route = null;
        });
      },
    })
    .on("#routes [data-route] a[href]", {
      element(el) {
        if (route) gather(route.links)(el);
      },
    })
    .on('#routes input[type="radio"]', {
      element(el) {
        radios.push({ name: el.getAttribute("name"), value: el.getAttribute("value") });
      },
    })
    .on("tr", {
      element() {
        rows.push([]);
      },
    })
    .on("tr > td", {
      element(el) {
        cell = { text: "" };
        const open = cell;
        el.onEndTag(() => {
          rows.at(-1).push(wordsOf(open.text));
          cell = null;
        });
      },
    })
    .on("h1", { element: title(h1s) })
    .on("h2", { element: title(h2s) })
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
        if (heading) heading.text += chunk.text;
        if (cell) cell.text += chunk.text;
        if (!hidden) words += chunk.text;
      },
    })
    .transform(html);

  for (const address of oldAddresses(html)) fault("address", `an old address, ${address}`);
  if (!headerCount) {
    if (!sendsOn) fault("header", "no header");
  } else if (!leads(headers)) {
    fault("header", `a header without Pricing to ${pricing}, then Sign up to ${signUp}`);
  }
  if (path === "index.html" && !(actions.some(isGetStarted) && actions.some(isSeePricing))) {
    fault(
      "hero",
      `a hero whose actions lack Get started to ${signUp} or See pricing to ${pricing}`,
    );
  }
  if (path === "index.html") {
    if (!(h1s.length === 1 && h1s[0] === promise)) {
      fault("story", `a start page whose one h1 is not the promise, ${promise}`);
    }
    let at = 0;
    for (const want of six) {
      const found = h2s.indexOf(want, at);
      if (found < 0) {
        fault("story", `a start page whose h2s lack, in order, ${want}`);
        break;
      }
      at = found + 1;
    }
  }
  if (path === "index.html") {
    const ids = routed.map((r) => r.id);
    let at = 0;
    for (const { id } of routes) {
      const held = ids.indexOf(id, at);
      if (held < 0) {
        fault("routes", `a start page whose routes lack, in order, ${id}`);
        break;
      }
      at = held + 1;
    }
    for (const { id, calls } of routes) {
      const held = routed.find((r) => r.id === id);
      if (!held) continue;
      for (const call of calls) {
        if (!held.links.some((l) => l.text === call.words && l.href === call.href)) {
          fault("routes", `a start page whose route ${id} lacks ${call.words} to ${call.href}`);
        }
      }
    }
    for (const { name, answers } of questions) {
      const lacking = answers.filter(
        (value) => !radios.some((r) => r.name === name && r.value === value),
      );
      if (lacking.length) {
        fault(
          "routes",
          `a start page whose question ${name} lacks the answers ${lacking.join(", ")}`,
        );
      }
    }
  }
  if (path === errorsPage) {
    for (const [kind, code] of Object.entries(kinds)) {
      if (!rows.some((row) => row[0] === kind && row.at(-1) === code)) {
        fault("errors", `tables that hold no row of the kind ${kind} with its exit code, ${code}`);
      }
    }
    for (const code of codes) {
      if (!rows.some((row) => row[0] === code)) {
        fault("errors", `tables that hold no row of the exit code ${code}`);
      }
    }
  }
  if (path === storesPage) {
    const listed = rows.map((row) => row[0]);
    for (const name of names) {
      if (!listed.includes(name)) fault("names", `tables that hold no row of the name ${name}`);
    }
    for (const name of listed) {
      if (timbers.test(name) && !names.includes(name)) {
        fault("names", `a row of the name ${name}, which timber does not write`);
      }
    }
  }
  for (const [amount] of decode(words).matchAll(money)) {
    fault("price", `an amount of money, ${amount}`);
  }
  return found;
}
