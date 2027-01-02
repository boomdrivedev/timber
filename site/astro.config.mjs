// The site, built by Astro with Starlight for the root of
// https://timber.dev and deployed to the Worker timber-site by timber's
// apply of the installation `live` (site/wrangler.jsonc).

import starlight from "@astrojs/starlight";
import { defineConfig } from "astro/config";
import starlightLinksValidator from "starlight-links-validator";

// Each address that a claim gives leads to its section of the claims page.
const claims = Object.fromEntries(
  ["promotion", "report", "layout_policy", "policy_change", "policy_landing", "fetch"].map(
    (kind) => [`/claim/${kind}/v1`, `/claims/#${kind}`],
  ),
);

export default defineConfig({
  site: "https://timber.dev",
  redirects: {
    ...claims,
    "/build/output/v1": "/claims/#an-outputs-build-type",
    "/build/notes/v1": "/claims/#the-notes-build-type",
    "/publish/v1": "/claims/#the-builder",
    "/rebuild/v1": "/claims/#the-rebuilds-policy",
  },
  integrations: [
    starlight({
      title: "timber",
      description: "Build once, sign everything, promote with proof, in your own account.",
      logo: {
        light: "./src/assets/mark-light.svg",
        dark: "./src/assets/mark-dark.svg",
        alt: "timber",
      },
      favicon: "/favicon.svg",
      // The family's header, status banner and footer from
      // @agentplot/site-theme, which find timber by the title above, the
      // header through a file that leaves eddy unlinked; the
      // start page's hero, with the pipeline drawn under it, where every
      // other page keeps Starlight's; and the header's links to timber's
      // pricing and sign-up in the cloud, before the GitHub icon.
      components: {
        Header: "./src/components/Header.astro",
        Banner: "@agentplot/site-theme/starlight/Banner.astro",
        Footer: "@agentplot/site-theme/starlight/Footer.astro",
        Hero: "./src/components/Hero.astro",
        SocialIcons: "./src/components/SocialIcons.astro",
      },
      // The family's type, layout and accent, then the diagram's palette.
      customCss: [
        "@agentplot/site-theme/starlight.css",
        "./src/styles/diagrams.css",
        "./src/styles/screenshots.css",
      ],
      social: [{ icon: "github", label: "GitHub", href: "https://github.com/boomdrivedev/timber" }],
      editLink: { baseUrl: "https://github.com/boomdrivedev/timber/edit/main/site/" },
      plugins: [starlightLinksValidator()],
      // The documentation starts at its overview, what timber is and does;
      // the start page, which the header's mark leads to, speaks to a team's
      // lead and is no page of the sidebar.
      sidebar: [
        { label: "Overview", link: "/overview/" },
        { label: "How it works", link: "/how-it-works/" },
        { label: "How it fits", link: "/how-it-fits/" },
        {
          label: "Guides",
          items: [
            { label: "The Claude Code plugin", link: "/guides/claude-code/" },
            { label: "The herdr plugin", link: "/guides/herdr/" },
            { label: "Self-hosting", link: "/guides/self-hosting/" },
            {
              label: "Integrations",
              items: [{ autogenerate: { directory: "guides/integrations" } }],
            },
          ],
        },
        { label: "Claims", link: "/claims/" },
        {
          label: "Reference",
          items: [{ label: "Errors and exit codes", link: "/reference/errors/" }],
        },
        { label: "Design", link: "/design/" },
        { label: "Roadmap", link: "/roadmap/" },
      ],
    }),
  ],
});
