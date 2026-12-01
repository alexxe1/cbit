// Prints one version's section of CHANGELOG.md, used as the release text (and the notes the
// in-app update dialog shows). Fails when the section is missing, so no release goes out without.
//
//   node scripts/release-notes.mjs 0.9.4

import { readFileSync } from "node:fs";

const version = process.argv[2]?.replace(/^v/, "");
const changelog = readFileSync(new URL("../CHANGELOG.md", import.meta.url), "utf8");
const sections = changelog.split(/^## /m).slice(1);
const section = sections.find((text) => text.split("\n")[0].trim() === version);

if (!version || !section) {
  console.error(`CHANGELOG.md has no "## ${version}" section.`);
  process.exit(1);
}
console.log(section.slice(section.indexOf("\n") + 1).trim());
