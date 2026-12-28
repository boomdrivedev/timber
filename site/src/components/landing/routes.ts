// The three routes a team can take timber by, each with what it gives, its
// first step and the links that take it, and the rule that names the one
// that fits a team's answers to three questions
// (timber-devs-sign-up-helps-a-team-choose-one-of-three-routes,
// timber-dev-names-a-route-by-the-cloud-then-the-family-then-the-hosts).
// Routes.astro renders the routes and the questions from here, its script
// asks the rule, and scripts/routes.test.mjs holds the rule to every
// answer. The addresses are src/app.ts's, and the words name no plan,
// tier, price or limit (nothing-commercial,
// each-products-site-holds-no-price-and-the-cloud-serves-its-pricing).
// Words between backticks are code.
import { boomdriveSignUp, download, signUp } from "../../app";

export type Hosts = "one" | "several";
export type YesNo = "yes" | "no";

/** A team's answers, each `undefined` until it is given. */
export interface Answers {
  hosts?: Hosts | undefined;
  family?: YesNo | undefined;
  cloud?: YesNo | undefined;
}

export type RouteId = "boomdrive" | "timber-cloud" | "open-source";

/** A link's words and its address. */
export interface Call {
  words: string;
  href: string;
}

export interface Route {
  id: RouteId;
  name: string;
  gives: string;
  step: string;
  calls: Call[];
  /** A command the route's first step runs, shown after its calls. */
  command?: string;
}

/** The route the rule names, and the line that says why. */
export interface Fit {
  route: RouteId;
  why: string;
}

export interface Question {
  name: keyof Answers;
  asks: string;
  line?: string;
  answers: { value: string; words: string }[];
}

export const routes: Route[] = [
  {
    id: "boomdrive",
    name: "Boomdrive",
    gives:
      "timber with the rest of the Boomdrive family, working together across your hosts: the drive's work, its releases and timber's records in one account.",
    step: "Sign up for Boomdrive.",
    calls: [{ words: "Sign up for Boomdrive", href: boomdriveSignUp }],
  },
  {
    id: "timber-cloud",
    name: "timber with timber's cloud",
    gives:
      "timber's tools with timber's cloud alone and no other tool of the family: one ledger for the organization, approvals and revocations from your phone, and a console of every channel and installation.",
    step: "Sign up for timber, then download timber.",
    calls: [
      { words: "Sign up for timber", href: signUp },
      { words: "Download timber", href: download },
    ],
  },
  {
    id: "open-source",
    name: "timber open source",
    gives:
      "timber on your own hosts with no cloud: `timber init --key` makes your trust domain, its first key your own security key.",
    step: "Download timber and run `timber init --key` with your security key's file.",
    calls: [{ words: "Download timber", href: download }],
    command: "timber init --key ~/.ssh/id_ed25519_sk",
  },
];

export const questions: Question[] = [
  {
    name: "hosts",
    asks: "Where does your team's work run?",
    answers: [
      { value: "one", words: "On one machine" },
      { value: "several", words: "Across several hosts" },
    ],
  },
  {
    name: "family",
    asks: "Do you want the rest of the Boomdrive family with timber?",
    line: "The merge queue, your agents' places and the runner, in one account.",
    answers: [
      { value: "yes", words: "Yes, the whole family" },
      { value: "no", words: "timber alone" },
    ],
  },
  {
    name: "cloud",
    asks: "May your records live in a cloud?",
    answers: [
      { value: "yes", words: "Yes" },
      { value: "no", words: "No, only on our own hosts" },
    ],
  },
];

/**
 * The route that fits `answers`, read in one order: no cloud names timber
 * open source; else the family names Boomdrive; else several hosts name
 * timber with timber's cloud; else timber open source. `undefined` while
 * any question is unanswered.
 */
export function routeFor({ hosts, family, cloud }: Answers): Fit | undefined {
  if (hosts === undefined || family === undefined || cloud === undefined) return undefined;
  if (cloud === "no") {
    return {
      route: "open-source",
      why: "Every record stays on your own hosts: timber needs no cloud.",
    };
  }
  if (family === "yes") {
    return {
      route: "boomdrive",
      why: "The family's tools work together across your hosts, in one account.",
    };
  }
  if (hosts === "several") {
    return {
      route: "timber-cloud",
      why: "One ledger for the team across your hosts, with timber alone.",
    };
  }
  return {
    route: "open-source",
    why: "Start on one machine with `timber init --key`, and add the team's cloud when you're ready.",
  };
}
