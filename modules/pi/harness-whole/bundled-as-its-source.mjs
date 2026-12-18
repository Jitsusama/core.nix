// Holds bundled.mjs, which builds the harness's extensions into few
// files, to what the harness's own build can't tell of it by building
// the harness alone: that a built module asking where it is gets its
// source's place, by each way of asking; that a module two extensions
// and an exported name reach runs once for all three; that a file built
// of one extension's modules lies under that extension's folder, one
// of the library's under the library's, and one of several owners'
// modules, or of a file lying loose in `packs`, under no owner's; that
// the manifest then
// names what was built, with a map beside each built file that no built
// file names; and that it refuses what it would otherwise leave unbuilt
// or build over. Run by node with bundled.mjs, rolldown's folder and a
// folder to work in, it lays a small harness there, builds it, and runs
// the built files and their source side by side under node itself.
// Ends 1, saying each thing that didn't hold.
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";

// What a command ends with when it was given the wrong words.
const WRONG_WORDS = 64;
// How a file built of several modules is named, after its first's name.
const SHARED = /^[a-z]+-[\w-]+\.js$/u;
// How long one build of the small harness may take, which takes under
// a second: past it the bundler hangs, and is ended and said.
const BUILD_MS = 120_000;

const [, , bundled, rolldown, work] = process.argv;
if (!(bundled && rolldown && work)) {
  process.stderr.write(
    "bundled-as-its-source: wants bundled.mjs, rolldown's folder and a folder\n",
  );
  process.exit(WRONG_WORDS);
}

const wrong = [];
const holds = (what, held) => {
  if (!held) {
    wrong.push(what);
  }
};

// A module that says where it is each way a module can ask, and counts
// how often it ran, under the name it is given to count by.
const WHERE = `const runs = (globalThis.fixtureRuns ??= []);
runs.push(import.meta.url);
const whole = (meta) => ({ url: meta.url, filename: meta.filename, dirname: meta.dirname });
export const where = {
  url: import.meta.url,
  filename: import.meta.filename,
  dirname: import.meta.dirname,
  whole: whole(import.meta),
};
export const main = import.meta.main;
`;
const FILES = {
  "lib/where.ts": WHERE,
  "lib/told.ts": 'export { where } from "./where.ts";\n',
  // Reached by both extensions and by no exported name, so the two are
  // built into one file, of an extension's module and the library's.
  "lib/both.ts": 'export const both = "the library\'s";\n',
  "extensions/a/both.ts": 'export const both = "an extension\'s";\n',
  "packs/loose.ts": "export const place = import.meta.url;\n",
  "extensions/a/index.ts": `import { where, main } from "../../lib/where.ts";
import { both as ofLib } from "../../lib/both.ts";
import { both as ofA } from "./both.ts";
export { where, main, ofLib, ofA };
export const here = import.meta.dirname;
export const later = () => import("./later.ts");
export const loose = () => import("../../packs/loose.ts");
export default function a() {}
`,
  "extensions/a/later.ts": "export const place = import.meta.url;\n",
  "extensions/b/index.ts": `import { where } from "../../lib/where.ts";
import { both as ofLib } from "../../lib/both.ts";
import { both as ofA } from "../a/both.ts";
export { where, ofLib, ofA };
export default function b() {}
`,
};

// lays NAME MANIFEST MORE: a small harness in a folder of that name
// under the work folder, and the folder.
const lays = (name, itsManifest, more = {}) => {
  const folder = join(work, name);
  for (const [file, text] of Object.entries({ ...FILES, ...more })) {
    mkdirSync(dirname(join(folder, file)), { recursive: true });
    writeFileSync(join(folder, file), text);
  }
  writeFileSync(join(folder, "package.json"), JSON.stringify(itsManifest));
  return folder;
};
const MANIFEST = {
  name: "fixture",
  pi: { extensions: ["./extensions"] },
  exports: { "./told": "./lib/told.ts" },
};
// builds FOLDER: what bundled.mjs ended with there, and what it said,
// or how it was ended where it didn't end by itself.
const builds = (folder) => {
  const { status, stderr, signal, error } = spawnSync(
    process.execPath,
    [bundled, rolldown, folder],
    { encoding: "utf8", timeout: BUILD_MS },
  );
  const ended = error ?? signal;
  return { status, said: ended ? `${stderr} (ended by ${ended})` : stderr };
};
const loads = (folder, file) => import(pathToFileURL(join(folder, file)).href);
const filesIn = (folder) => (existsSync(folder) ? readdirSync(folder).sort() : []);

const root = lays("whole", MANIFEST);
const built = builds(root);
holds(`the small harness builds, where bundled.mjs said: ${built.said}`, built.status === 0);
if (built.status !== 0) {
  process.stderr.write(`bundled-as-its-source: ${wrong.join("\n")}\n`);
  process.exit(1);
}

const builtA = await loads(root, "built/extensions/a/index.js");
const builtB = await loads(root, "built/extensions/b/index.js");
const builtTold = await loads(root, "built/lib/told.js");
const ranBuilt = globalThis.fixtureRuns.length;
const sourceA = await loads(root, "extensions/a/index.ts");

holds(
  `a module two extensions and an exported name reach runs once as built: ran ${ranBuilt} times`,
  ranBuilt === 1 && builtA.where === builtB.where && builtA.where === builtTold.where,
);
holds(
  `a built module asking where it is gets its source's place, by each way of asking: ` +
    `${JSON.stringify(builtA.where)} against ${JSON.stringify(sourceA.where)}`,
  JSON.stringify(builtA.where) === JSON.stringify(sourceA.where) &&
    builtA.where.url === pathToFileURL(join(root, "lib/where.ts")).href &&
    builtA.where.whole.dirname === join(root, "lib"),
);
holds(
  `an extension's built entry asking its folder gets its source's: ${builtA.here}`,
  builtA.here === join(root, "extensions/a"),
);
holds(`no built module is the program node started on: ${builtA.main}`, builtA.main === false);
const [builtLater, sourceLater] = await Promise.all([builtA.later(), sourceA.later()]);
holds(
  `a module an extension reaches only later gets its source's place too: ${builtLater.place}`,
  builtLater.place === sourceLater.place &&
    builtLater.place === pathToFileURL(join(root, "extensions/a/later.ts")).href,
);

const ofA = filesIn(join(root, "built/extensions/a/chunks")).filter((file) => SHARED.test(file));
const ofLib = filesIn(join(root, "built/lib/chunks")).filter((file) => SHARED.test(file));
holds(
  `a file built of one extension's modules lies under its folder: ${ofA.join()}`,
  ofA.length === 1 && ofA[0].startsWith("later-"),
);
holds(
  `a file built of the library's modules lies under the library's: ${ofLib.join()}`,
  ofLib.length === 1 && ofLib[0].startsWith("where-"),
);
const ofNone = filesIn(join(root, "built/chunks")).filter((file) => SHARED.test(file));
holds(
  `a file built of an extension's module and the library's, and one of a file lying loose in ` +
    `packs, lie under no owner's folder: ${ofNone.join()}`,
  ofNone.length === 2 &&
    ofNone.some((file) => file.startsWith("loose-")) &&
    ofNone.some((file) => file.startsWith("both-")) &&
    !existsSync(join(root, "built/packs")) &&
    !existsSync(join(root, "built/extensions/chunks")),
);
const [builtLoose, sourceLoose] = await Promise.all([builtA.loose(), sourceA.loose()]);
holds(
  `a module built under no owner's folder gets its source's place and runs as its source: ` +
    `${builtLoose.place}, ${builtA.ofLib}, ${builtB.ofA}`,
  builtLoose.place === sourceLoose.place &&
    builtA.ofLib === sourceA.ofLib &&
    builtB.ofA === sourceA.ofA,
);

const manifest = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
holds(
  `the manifest names what was built: ${JSON.stringify(manifest)}`,
  JSON.stringify(manifest.pi.extensions) === '["./built/extensions"]' &&
    manifest.exports["./told"] === "./built/lib/told.js" &&
    manifest.name === MANIFEST.name,
);
const entry = readFileSync(join(root, "built/extensions/a/index.js"), "utf8");
const map = JSON.parse(readFileSync(join(root, "built/extensions/a/index.js.map"), "utf8"));
holds(
  "a map lies beside a built file, naming its source and holding none of its text, and the " +
    `file doesn't name it: ${JSON.stringify(map.sources)}`,
  map.sources.includes("../../../extensions/a/index.ts") &&
    !("sourcesContent" in map) &&
    !entry.includes("sourceMappingURL"),
);

const again = builds(root);
holds(
  `a folder that already holds built files is refused, where bundled.mjs said: ${again.said}`,
  again.status === 1 && again.said.includes("is already there"),
);
const REFUSED = [
  [
    "an extension of one file",
    MANIFEST,
    { "extensions/c.ts": "export default function c() {}\n" },
    "is an extension of one file",
  ],
  [
    "an extension naming its own in a manifest",
    MANIFEST,
    { "extensions/a/package.json": '{ "pi": { "extensions": ["./index.ts"] } }' },
    "names its extensions in a manifest of its own",
  ],
  [
    "an exported name that is no TypeScript file",
    { ...MANIFEST, exports: { "./told": "./lib/told.js" } },
    {},
    "is no TypeScript file of the harness",
  ],
  [
    "an exported name whose file is not there",
    { ...MANIFEST, exports: { "./gone": "./lib/gone.ts" } },
    {},
    "is not there",
  ],
];
for (const [at, [what, manifestOf, more, words]] of REFUSED.entries()) {
  const folder = lays(`refused-${at}`, manifestOf, more);
  const refused = builds(folder);
  holds(
    `${what} is refused, where bundled.mjs ended ${refused.status} saying: ${refused.said}`,
    refused.status === 1 && refused.said.includes(words) && !existsSync(join(folder, "built")),
  );
}

if (wrong.length > 0) {
  process.stderr.write(`bundled-as-its-source: these did not hold:\n${wrong.join("\n")}\n`);
  process.exit(1);
}
process.stderr.write("bundled-as-its-source: the small harness is built as its source\n");
