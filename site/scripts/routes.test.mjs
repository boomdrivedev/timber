// The rule that names a team's route, held to every answer
// (timber-dev-names-a-route-by-the-cloud-then-the-family-then-the-hosts),
// and the routes' calls, with their words and addresses written out
// rather than read from src/app.ts, so a wrong address there fails too.

import { describe, expect, test } from "bun:test";
import { routeFor, routes } from "../src/components/landing/routes.ts";

const hostsAnswers = ["one", "several"];
const yesNo = ["yes", "no"];

// Every set of answers, each question answered.
const everyAnswer = hostsAnswers.flatMap((hosts) =>
  yesNo.flatMap((family) => yesNo.map((cloud) => ({ hosts, family, cloud }))),
);

const named = (answers) => routeFor(answers)?.route;

describe("routeFor", () => {
  test("no cloud names timber open source", () => {
    for (const hosts of hostsAnswers) {
      for (const family of yesNo) {
        expect(named({ hosts, family, cloud: "no" })).toBe("open-source");
      }
    }
  });

  test("the family names Boomdrive", () => {
    for (const hosts of hostsAnswers) {
      expect(named({ hosts, family: "yes", cloud: "yes" })).toBe("boomdrive");
    }
  });

  test("several hosts with timber alone name timber's cloud", () => {
    expect(named({ hosts: "several", family: "no", cloud: "yes" })).toBe("timber-cloud");
  });

  test("one machine with timber alone names timber open source", () => {
    expect(named({ hosts: "one", family: "no", cloud: "yes" })).toBe("open-source");
  });

  test("an unanswered question names no route", () => {
    const all = { hosts: "several", family: "no", cloud: "yes" };
    for (const left of ["hosts", "family", "cloud"]) {
      expect(routeFor({ ...all, [left]: undefined })).toBeUndefined();
    }
  });

  test("every answer names a route with a reason", () => {
    const ids = routes.map((r) => r.id);
    for (const answers of everyAnswer) {
      const fit = routeFor(answers);
      expect(ids).toContain(fit?.route);
      expect(typeof fit?.why).toBe("string");
      expect(fit?.why.trim()).not.toBe("");
    }
  });
});

describe("routes", () => {
  test("each route's calls lead to their addresses", () => {
    const release = "https://github.com/boomdrivedev/timber/releases/latest";
    expect(routes.map((r) => ({ id: r.id, calls: r.calls }))).toEqual([
      {
        id: "boomdrive",
        calls: [
          {
            words: "Sign up for Boomdrive",
            href: "https://app.boomdrive.dev/auth/sign-in?product=boomdrive",
          },
        ],
      },
      {
        id: "timber-cloud",
        calls: [
          { words: "Sign up for timber", href: "https://app.timber.dev/auth/sign-in" },
          { words: "Download timber", href: release },
        ],
      },
      { id: "open-source", calls: [{ words: "Download timber", href: release }] },
    ]);
  });
});
