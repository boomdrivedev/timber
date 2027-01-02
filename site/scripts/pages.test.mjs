// The check of the site's built pages: `faults` on small pages written
// here, with the cloud's addresses written out rather than read from
// src/app.ts, so a wrong address there fails too; then on every page that
// `moon run site:build` wrote to dist/, which each test reads itself, so
// the tests of `faults` alone need no build.

import { describe, expect, test } from "bun:test";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { faults, namesOf } from "./pages.mjs";

const pricing = '<a href="https://app.timber.dev/pricing">Pricing</a>';
const signUp = '<a href="https://app.timber.dev/auth/sign-in">Sign up</a>';
const getStarted = '<a href="https://app.timber.dev/auth/sign-in">Get started</a>';
const seePricing = '<a href="https://app.timber.dev/pricing">See pricing</a>';
const github = '<a href="https://github.com/boomdrivedev/timber"><span>GitHub</span></a>';

// The start page's promise and the six things it solves, in order, as the
// decision gives them.
const promise = "Own release safety without watching every merge.";
const six = [
  "Know what runs where, and who let it out.",
  "Agents write code now. Releases still need a person.",
  "Fast by default. Careful where it counts.",
  "Audit questions, answered with an export.",
  "Someone leaves. A laptop goes missing. Revoke once.",
  "No lock-in. Your history stays yours.",
];
const h2 = (words) => `<h2>${words}</h2>`;

// The start page's three questions and three routes, each route with its
// calls at the cloud's and the download's addresses.
const radio = (name) => (value) =>
  `<label><input type="radio" name="${name}" value="${value}"/>${value}</label>`;
const question = (name, ...answers) =>
  `<fieldset><legend>${name}</legend>${answers.map(radio(name)).join("")}</fieldset>`;
const hosts = question("hosts", "one", "several");
const family = question("family", "yes", "no");
const cloud = question("cloud", "yes", "no");
const boomdriveSignUp =
  '<a href="https://app.boomdrive.dev/auth/sign-in?product=boomdrive">Sign up for Boomdrive</a>';
const timberSignUp = '<a href="https://app.timber.dev/auth/sign-in">Sign up for timber</a>';
const download =
  '<a href="https://github.com/boomdrivedev/timber/releases/latest">Download timber</a>';
const route = (id, calls) =>
  `<li data-route="${id}"><h3>${id}</h3><div class="calls">${calls}</div></li>`;
const boomdrive = route("boomdrive", boomdriveSignUp);
const timberCloud = route("timber-cloud", `${timberSignUp}${download}`);
const openSource = route(
  "open-source",
  `${download}<code>timber init --key ~/.ssh/id_ed25519_sk</code>`,
);
const routesOf = ({
  questions = `${hosts}${family}${cloud}`,
  held = `${boomdrive}${timberCloud}${openSource}`,
} = {}) =>
  `<section id="routes"><form class="questions">${questions}</form><ol class="routes">${held}</ol></section>`;

// A built page with no fault but what its parts put there.
const page = ({
  canonical = "https://timber.dev/",
  header = `${pricing}${signUp}${github}`,
  actions = `${getStarted}${seePricing}`,
  headings = `<h1>${promise}</h1>${six.map(h2).join("")}`,
  routes = routesOf(),
  body = "<p>Build once, sign everything.</p>",
} = {}) =>
  `<!doctype html><html><head><link rel="canonical" href="${canonical}"/></head><body>` +
  `<header class="header">${header}</header>` +
  `<main><div class="actions">${actions}</div>${headings}${routes}${body}</main></body></html>`;

const kinds = (found) => found.map((f) => f.kind);

// The errors page with one table of `kindRows` and one of `codeRows`.
const errorsPath = "reference/errors/index.html";
const kindRows = [
  ["absent", "nothing there", "4"],
  ["refused", "a rule said no", "1"],
  ["unreadable", "nobody knows yet", "3"],
];
const codeRows = ["0", "1", "2", "3", "4"].map((code) => [code, "what it says"]);
const table = (rows) =>
  `<table><thead><tr><th>word</th></tr></thead><tbody>${rows
    .map(([first, ...rest]) => {
      const cells = [`<code>${first}</code>`, ...rest].map((words) => `<td>${words}</td>`);
      return `<tr>${cells.join("")}</tr>`;
    })
    .join("")}</tbody></table>`;
const errorsPage = (kindRows, codeRows) =>
  page({ actions: "", body: `${table(kindRows)}${table(codeRows)}` });

// The page of the stores, and the names that timber writes in a registry,
// written out here.
const storesPath = "guides/integrations/stores/index.html";
const names = [
  "application/vnd.timber.index.v1",
  "application/vnd.timber.artifact.&lt;ecosystem&gt;.v1",
  "application/vnd.timber.meta.v1+json",
  "application/vnd.dsse.envelope.v1+json",
  "application/vnd.timber.claim.v1",
  "application/vnd.timber.cache.v1",
  "dev.timber.component",
  "dev.timber.ecosystem",
  "dev.timber.name",
  "dev.timber.repository",
  "dev.timber.mark",
  "dev.timber.previous",
  "dev.timber.causes",
  "dev.timber.private",
  "dev.timber.breaking",
  "dev.timber.subject",
  "dev.timber.store-name",
];
const storesPage = (names) =>
  page({ actions: "", body: table(names.map((name) => [name, "what it is for"])) });

describe("namesOf", () => {
  test("reads each constant of the module, and none outside it", () => {
    const code = [
      'pub const OTHER: &str = "org.example.other";',
      "pub mod names {",
      "    /// A type; its ecosystem stands in the middle.",
      '    const TYPE: (&str, &str) = ("a.", ".v1");',
      "    pub const LONG: &str =",
      '        "b.v1";',
      "    pub fn made() -> String {",
      '        String::from("c")',
      "    }",
      "}",
      'pub const AFTER: &str = "org.example.after";',
    ].join("\n");
    expect(namesOf(code)).toEqual(["a.<ecosystem>.v1", "b.v1"]);
  });
});

describe("faults", () => {
  test("a page with no fault has none", () => {
    expect(faults("index.html", page())).toEqual([]);
    expect(faults("how-it-works/index.html", page({ actions: "" }))).toEqual([]);
  });

  test("a page that sends its reader on at once to a page of the site needs no header", () => {
    const sends = (content) =>
      kinds(faults("claim/x/v1/index.html", `<meta http-equiv="refresh" content="${content}">`));
    expect(sends("0;url=/claims/#x")).toEqual([]);
    expect(sends("5;url=/claims/#x")).toEqual(["header"]);
    expect(sends("0;url=https://example.com/")).toEqual(["header"]);
    expect(sends("0;url=//example.com/")).toEqual(["header"]);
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

  test("an old address is an address, in a link or in words", () => {
    // Each in two parts, so that a search of the repository for an old
    // address finds only the files that still name it.
    for (const owner of ["boomdrivedev", "agentplot"]) {
      const old = [`${owner}.github.io`, "sluice/"].join("/");
      for (const body of [`<a href="https://${old}">sluice</a>`, `<p>See https://${old}.</p>`]) {
        expect(faults("index.html", page({ body }))).toEqual([
          { kind: "address", message: `index.html: an old address, ${old}` },
        ]);
      }
    }
  });

  test("a claim's type is a name, and no address until a link leads to it", () => {
    for (const type of ["timber/claim/policy_change/v1", "sluice/run/v1"]) {
      const name = `https://agentplot.github.io/${type}`;
      expect(faults("index.html", page({ body: `<code>"${name}"</code>` }))).toEqual([]);
      expect(kinds(faults("index.html", page({ body: `<a href="${name}">x</a>` })))).toEqual([
        "address",
      ]);
    }
  });

  test("eddy is named with no link", () => {
    expect(faults("index.html", page({ body: "<span>eddy</span>" }))).toEqual([]);
    const body = '<a href="https://eddy.boomdrive.dev/">eddy</a>';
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

  test("the start page's hero without Get started or See pricing is a hero", () => {
    const actions = '<a href="/how-it-works/">How it works</a>';
    const found = faults("index.html", page({ actions }));
    expect(kinds(found)).toEqual(["hero"]);
    expect(found[0].message).toContain("index.html");
    expect(kinds(faults("index.html", page({ actions: getStarted })))).toEqual(["hero"]);
    expect(kinds(faults("index.html", page({ actions: seePricing })))).toEqual(["hero"]);
  });

  test("a hero with the header's words is a hero", () => {
    const found = faults("index.html", page({ actions: `${pricing}${signUp}` }));
    expect(kinds(found)).toEqual(["hero"]);
    expect(found[0].message).toContain("index.html");
  });

  test("another page's actions are no hero", () => {
    expect(faults("guides/herdr/index.html", page({ actions: "" }))).toEqual([]);
  });

  test("a start page whose h1 is not the promise is a story", () => {
    const headings = `<h1>timber</h1>${six.map(h2).join("")}`;
    expect(faults("index.html", page({ headings }))).toEqual([
      {
        kind: "story",
        message: `index.html: a start page whose one h1 is not the promise, ${promise}`,
      },
    ]);
  });

  test("a start page that lacks one of the six is a story, naming it", () => {
    const lacking = "Audit questions, answered with an export.";
    const headings = `<h1>${promise}</h1>${six
      .filter((w) => w !== lacking)
      .map(h2)
      .join("")}`;
    const found = faults("index.html", page({ headings }));
    expect(kinds(found)).toEqual(["story"]);
    expect(found[0].message).toContain("index.html");
    expect(found[0].message).toContain(lacking);
  });

  test("a start page with the six out of order is a story", () => {
    const last = "No lock-in. Your history stays yours.";
    const order = [last, ...six.filter((w) => w !== last)];
    const headings = `<h1>${promise}</h1>${order.map(h2).join("")}`;
    const found = faults("index.html", page({ headings }));
    expect(kinds(found)).toEqual(["story"]);
    expect(found[0].message).toContain("index.html");
  });

  test("the six with other headings between them, in spans and with ’, are no story", () => {
    const headings =
      `<h1>\n  Own release safety\n  without watching every merge.\n</h1>` +
      h2("You answer for every release. You can’t read every pull request.") +
      h2(six[0]) +
      h2("<span>Agents write code now.</span> <span>Releases still need a person.</span>") +
      h2("<span>Fast by default.</span>\n  <span>Careful where it counts.</span>") +
      h2(six[3]) +
      "<h3>Without it, every quarter</h3>" +
      h2(
        "<span>Someone leaves.</span> <span>A laptop goes missing.</span> <span>Revoke once.</span>",
      ) +
      h2(six[5]) +
      h2("Start on one machine. Add the team when you&rsquo;re ready.") +
      h2("Let your teams ship. Keep the proof.");
    expect(faults("index.html", page({ headings }))).toEqual([]);
  });

  test("another page's headings are no story", () => {
    const headings = "<h1>How it works</h1><h2>One store</h2>";
    expect(faults("how-it-works/index.html", page({ actions: "", headings }))).toEqual([]);
  });

  test("a start page that lacks a route is routes, naming it", () => {
    const routes = routesOf({ held: `${boomdrive}${timberCloud}` });
    const found = faults("index.html", page({ routes }));
    expect(kinds(found)).toEqual(["routes"]);
    expect(found[0].message).toContain("index.html");
    expect(found[0].message).toContain("open-source");
  });

  test("a route whose first step leads elsewhere is routes, naming the call", () => {
    const elsewhere = route(
      "boomdrive",
      '<a href="https://app.timber.dev/auth/sign-in">Sign up for Boomdrive</a>',
    );
    const routes = routesOf({ held: `${elsewhere}${timberCloud}${openSource}` });
    const found = faults("index.html", page({ routes }));
    expect(kinds(found)).toEqual(["routes"]);
    expect(found[0].message).toContain("index.html");
    expect(found[0].message).toContain("Sign up for Boomdrive");
  });

  test("a start page with the routes out of order is routes", () => {
    const routes = routesOf({ held: `${openSource}${boomdrive}${timberCloud}` });
    const found = faults("index.html", page({ routes }));
    expect(kinds(found)).toEqual(["routes"]);
    expect(found[0].message).toContain("index.html");
  });

  test("a start page that lacks a question is routes, naming it", () => {
    const routes = routesOf({ questions: `${hosts}${family}` });
    const found = faults("index.html", page({ routes }));
    expect(kinds(found)).toEqual(["routes"]);
    expect(found[0].message).toContain("index.html");
    expect(found[0].message).toContain("cloud");
  });

  test("another page has no routes", () => {
    expect(faults("how-it-works/index.html", page({ actions: "", routes: "" }))).toEqual([]);
  });

  test("the errors page with each kind and each code has no fault", () => {
    expect(faults(errorsPath, errorsPage(kindRows, codeRows))).toEqual([]);
  });

  test("an errors page that lacks a kind is errors, naming the page and the kind", () => {
    const found = faults(errorsPath, errorsPage(kindRows.slice(0, 2), codeRows));
    expect(kinds(found)).toEqual(["errors"]);
    expect(found[0].message).toContain(errorsPath);
    expect(found[0].message).toContain("unreadable");
  });

  test("an errors page whose kind has another code is errors", () => {
    const wrong = [["absent", "nothing there", "3"], ...kindRows.slice(1)];
    const found = faults(errorsPath, errorsPage(wrong, codeRows));
    expect(kinds(found)).toEqual(["errors"]);
    expect(found[0].message).toContain("absent");
  });

  test("an errors page that lacks a code is errors, naming it", () => {
    const found = faults(
      errorsPath,
      errorsPage(
        kindRows,
        codeRows.filter(([code]) => code !== "2"),
      ),
    );
    expect(kinds(found)).toEqual(["errors"]);
    expect(found[0].message).toContain("exit code 2");
  });

  test("another page has no errors", () => {
    expect(faults("design/index.html", errorsPage([], []))).toEqual([]);
  });

  test("the stores page with each name that timber writes has no fault", () => {
    expect(faults(storesPath, storesPage(names))).toEqual([]);
  });

  test("a stores page that lacks a name is names, naming the page and the name", () => {
    for (const name of ["dev.timber.causes", "application/vnd.dsse.envelope.v1+json"]) {
      const found = faults(storesPath, storesPage(names.filter((held) => held !== name)));
      expect(kinds(found)).toEqual(["names"]);
      expect(found[0].message).toContain(storesPath);
      expect(found[0].message).toContain(name);
    }
  });

  test("a stores page with a name that timber does not write is names, naming it", () => {
    const found = faults(storesPath, storesPage([...names, "dev.timber.colour"]));
    expect(kinds(found)).toEqual(["names"]);
    expect(found[0].message).toContain("dev.timber.colour");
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

const dist = resolve(import.meta.dir, "../dist");

// Every file under dist/, by its path relative to dist/.
const built = () => readdirSync(dist, { recursive: true }).map(String);

// The faults of the given kind across every page under dist/.
const builtFaults = (kind) =>
  built()
    .filter((path) => path.endsWith(".html"))
    .flatMap((path) => faults(path, readFileSync(join(dist, path), "utf8")))
    .filter((f) => f.kind === kind)
    .map((f) => f.message);

// The href of each link that `selector` matches in the built page at
// `path`, relative to dist/, in the page's order.
const hrefs = (path, selector) => {
  const found = [];
  new HTMLRewriter()
    .on(selector, {
      element(el) {
        found.push(el.getAttribute("href"));
      },
    })
    .transform(readFileSync(join(dist, path), "utf8"));
  return found;
};

// The addresses that a signed claim gives, whose pages only send a reader on.
const claimAddresses = [
  "claim/promotion/v1",
  "claim/report/v1",
  "claim/layout_policy/v1",
  "claim/policy_change/v1",
  "claim/policy_landing/v1",
  "claim/fetch/v1",
  "build/output/v1",
  "build/notes/v1",
  "publish/v1",
  "rebuild/v1",
];

describe("the built site", () => {
  test("holds a start page and no CNAME", () => {
    expect(existsSync(join(dist, "index.html"))).toBe(true);
    expect(built().filter((path) => basename(path) === "CNAME")).toEqual([]);
  });

  test("is at the root of timber.dev", () => {
    expect(builtFaults("address")).toEqual([]);
  });

  test("links Pricing and Sign up in every header", () => {
    expect(builtFaults("header")).toEqual([]);
  });

  // Each such page has no header, so what it leads to has to be there.
  test("leads each address that a claim gives to its section of the claims page", () => {
    const sections = new Set();
    new HTMLRewriter()
      .on("[id]", {
        element(el) {
          sections.add(`/claims/#${el.getAttribute("id")}`);
        },
      })
      .transform(readFileSync(join(dist, "claims/index.html"), "utf8"));
    for (const address of claimAddresses) {
      const path = `${address}/index.html`;
      const [to] = hrefs(path, "a[href]");
      expect(sections).toContain(to);
      expect(readFileSync(join(dist, path), "utf8")).toContain(`content="0;url=${to}"`);
    }
  });

  test("links Get started and See pricing in the start page's hero", () => {
    expect(builtFaults("hero")).toEqual([]);
  });

  test("holds no amount of money", () => {
    expect(builtFaults("price")).toEqual([]);
  });

  test("holds the start page's story", () => {
    expect(builtFaults("story")).toEqual([]);
  });

  test("holds the start page's routes", () => {
    expect(builtFaults("routes")).toEqual([]);
  });

  test("holds each kind of error and each exit code", () => {
    expect(existsSync(join(dist, errorsPath))).toBe(true);
    expect(builtFaults("errors")).toEqual([]);
    expect(hrefs("overview/index.html", "nav.sidebar a[href]")).toContain("/reference/errors/");
  });

  test("holds each name that timber writes in a registry", () => {
    expect(existsSync(join(dist, storesPath))).toBe(true);
    expect(builtFaults("names")).toEqual([]);
  });

  // The program is the deploy, so no check of timber's can say this for the reader.
  test("says who can use an Alchemy stage's key, and advises one for each installation", () => {
    const html = readFileSync(join(dist, "guides/integrations/targets/index.html"), "utf8");
    const from = html.indexOf('id="who-can-use-a-stages-key"');
    expect(from).toBeGreaterThan(-1);
    const section = html.slice(from, html.indexOf("<h3", from)).replace(/<[^>]+>/g, "");
    const words = section.replace(/\s+/g, " ");
    for (const said of [
      "The program is the deploy",
      "merged code can use the installation’s key while it deploys",
      "what the key opens",
      "who may merge",
      "an account or a key of its own",
    ]) {
      expect(words).toContain(said);
    }
  });

  test("links the overview from the start page", () => {
    expect(hrefs("index.html", "a[href]")).toContain("/overview/");
  });

  test("starts the documentation at its overview", () => {
    expect(existsSync(join(dist, "overview/index.html"))).toBe(true);
    expect(hrefs("how-it-works/index.html", "nav.sidebar a[href]")[0]).toBe("/overview/");
  });
});
