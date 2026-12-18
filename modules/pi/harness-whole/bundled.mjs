// The harness's extensions built into few files, as the harness is built
// (package.nix) rather than read one source file at a time at every
// start. pi's loader reads an extension through jiti, which resolves,
// reads, checks and runs each file an extension reaches by itself: over
// two thousand of them at a start, most of a start's time by the clock.
// Run by node with rolldown's folder and the harness's folder as a
// session will read it, it builds every extension pi would find under
// `extensions/` and every file `exports` names into `built/`, in one
// build, so a module two of them reach is in one file of it and is one
// instance for all of them, and then points `pi.extensions` and
// `exports` in the folder's package.json at what it built. The source
// stays where it was, for what is found by its path: a script run by
// node, a file read as data, a worker started on its own file.
//
// A built file lies where its source does, under `built/`: an
// extension's entry at `built/extensions/NAME/index.js`, and a file
// built of several modules under `chunks/` in the folder that is the
// one owner of them all, an extension's or a pack's own or a top folder
// of the harness, or under `built/chunks/` where they have several or,
// lying loose in `extensions`, `packs` or the top folder, none. So
// whatever reads whose code a path is, a thrown trace's frame or a
// profile's, reads a built file's as it reads its source's: an
// extension's by its folder.
//
// A module that asks where it is, with `import.meta.url`, `.filename` or
// `.dirname`, is answered with where its source is, worked out from the
// built file it ended in, so the folder can stand anywhere and what the
// module finds beside itself is still found. `import.meta.main` is
// false: no built module is the program node was started on. One that
// hands `import.meta` on whole hands on those four answers.
//
// Every bare import stays as written, for the loader to resolve as it
// does today: pi's own packages, which it gives an extension itself,
// and the dependencies under node_modules.
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, posix, relative, sep } from "node:path";
import { pathToFileURL } from "node:url";

// The folder under the harness's that holds what is built.
const BUILT = "built";
// What a module's question of where it is becomes until the file it ends
// in is known, and so how far that file is from its source.
const ASKED = "__HARNESS_BUILT_FROM__";
const ASKED_AGAIN = new RegExp(`${ASKED}\\("(url|filename|dirname|whole)", "([^"]*)"\\)`, "gu");
// How a file of TypeScript's name ends, which its built name drops, and
// how one the bundler reads as TypeScript does.
const TYPESCRIPT_END = /\.m?ts$/u;
const READ_AS_TYPESCRIPT = /\.[cm]?ts$/u;
// A file that would be an extension by itself.
const ONE_FILE = /\.[jt]s$/u;
// What `exports` may name: a TypeScript file of the harness's own.
const OWN_TYPESCRIPT = /^\.\/.*\.ts$/u;
// What a command ends with when it was given the wrong words.
const WRONG_WORDS = 64;

const says = (line) => process.stderr.write(`harness-bundled: ${line}\n`);
const fails = (line) => {
  says(line);
  process.exit(1);
};

const [, , rolldownDir, root] = process.argv;
if (!(rolldownDir && root)) {
  says("wants rolldown's folder and the harness's");
  process.exit(WRONG_WORDS);
}
const { rolldown } = await import(pathToFileURL(join(rolldownDir, "dist/index.mjs")).href);
const { parseAst } = await import(
  pathToFileURL(join(rolldownDir, "dist/parse-ast-index.mjs")).href
);

if (existsSync(join(root, BUILT))) {
  // What lay there would be read as built, though no build here made it
  // and no source names it.
  fails(
    `${join(root, BUILT)} is already there, and holds what this build didn't make: to build ` +
      `again, take it away and give ${join(root, "package.json")} back the names of its source`,
  );
}
const manifestPath = join(root, "package.json");
const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));

// A path under the harness's folder, as a URL writes it.
const under = (file) => relative(root, file).split(sep).join("/");
// The name a source file is built under: its own path, less `.ts`.
const builtAs = (file) => under(file).replace(TYPESCRIPT_END, "");

// Each extension pi would find under `extensions/`, by its loader's own
// rules (dist/core/extensions/loader.js, discoverExtensionsInDir): a
// folder's index.ts. The two other shapes it takes, a file of its own
// and a folder whose manifest names its extensions, are refused rather
// than left unbuilt, since pi would no longer find them once
// `pi.extensions` names what is built.
const namesItsOwn = (folder) => {
  try {
    const named = JSON.parse(readFileSync(join(folder, "package.json"), "utf8"))?.pi?.extensions;
    return Array.isArray(named) && named.length > 0;
  } catch {
    // No manifest there, or none pi reads.
    return false;
  }
};
const input = {};
const extensions = join(root, "extensions");
for (const name of readdirSync(extensions).sort()) {
  const path = join(extensions, name);
  if (!statSync(path).isDirectory()) {
    if (ONE_FILE.test(name)) {
      fails(`${under(path)} is an extension of one file, which is not built`);
    }
  } else if (namesItsOwn(path)) {
    fails(`${under(path)} names its extensions in a manifest of its own, which is not built`);
  } else if (existsSync(join(path, "index.ts"))) {
    input[builtAs(join(path, "index.ts"))] = join(path, "index.ts");
  } else if (existsSync(join(path, "index.js"))) {
    fails(`${under(path)}/index.js is not TypeScript, which is not built`);
  }
}
const found = Object.keys(input).length;
if (found === 0) {
  fails(`no extension was found under ${extensions}`);
}

// Each file `exports` names, which another package imports by the
// harness's name. Two names may give one file.
const exported = new Map();
for (const [name, target] of Object.entries(manifest.exports ?? {})) {
  if (typeof target !== "string" || !OWN_TYPESCRIPT.test(target)) {
    fails(
      `exports names ${name} as ${JSON.stringify(target)}, which is no TypeScript file of the harness`,
    );
  }
  const file = join(root, target);
  if (!existsSync(file)) {
    fails(`exports names ${name} as ${target}, which is not there`);
  }
  exported.set(name, builtAs(file));
  input[builtAs(file)] = file;
}

// The folders that are each one owner's, an extension's or a pack's by
// its name; elsewhere a file's owner is its top folder.
const OWNED_BY_NAME = new Set(["extensions", "packs"]);
// The folder whose code a source file is: `extensions/NAME`, `lib`. A
// file lying loose in the harness's top folder, or in `extensions` or
// `packs` and so in no extension's or pack's own, has none: laid under
// `extensions/chunks/`, it would read as an extension named `chunks`.
const ownerOf = (file) => {
  const [top, next, ...rest] = under(file).split("/");
  if (next === undefined) {
    return "";
  }
  if (!OWNED_BY_NAME.has(top)) {
    return top;
  }
  return rest.length > 0 ? `${top}/${next}` : "";
};
// Where a file built of several modules goes: under the one owner all
// of them have, or under none where they have several.
const sharedUnder = ({ moduleIds }) => {
  const owners = new Set(
    moduleIds.filter((id) => !id.startsWith("\0")).map((id) => ownerOf(id.split("?")[0])),
  );
  const [owner] = owners;
  const folder = owners.size === 1 && owner !== "" && !owner.startsWith("..") ? `${owner}/` : "";
  return `${folder}chunks/[name]-[hash].js`;
};

const isImportMeta = (node) =>
  node?.type === "MetaProperty" && node.meta?.name === "import" && node.property?.name === "meta";

// Each use of `import.meta` in `node`, with where it starts and ends in
// the source: a member of it by the member's name, and `import.meta`
// itself, handed on or read by a name worked out as it runs, as `whole`.
const asked = (node, into = []) => {
  if (Array.isArray(node)) {
    for (const each of node) {
      asked(each, into);
    }
  } else if (node !== null && typeof node === "object") {
    if (node.type === "MemberExpression" && !node.computed && isImportMeta(node.object)) {
      into.push({ start: node.start, end: node.end, name: node.property.name });
    } else if (isImportMeta(node)) {
      into.push({ start: node.start, end: node.end, name: "whole" });
    } else {
      for (const value of Object.values(node)) {
        asked(value, into);
      }
    }
  }
  return into;
};

const whereItIs = {
  name: "harness-where-a-module-is",
  transform(code, id) {
    // The bundler's own modules, named from a NUL, are no file anywhere.
    if (id.startsWith("\0") || !code.includes("import.meta")) {
      return null;
    }
    const [file] = id.split("?");
    const from = under(file);
    if (from.startsWith("..")) {
      fails(`${file} is built from outside the harness`);
    }
    const lang = READ_AS_TYPESCRIPT.test(file) ? "ts" : "js";
    // What each question becomes, and none for one left as written:
    // `import.meta.resolve` resolves a bare name from the harness's own
    // dependencies wherever under the harness it is asked from.
    const answerTo = (name) => {
      if (name === "main") {
        return ["false"];
      }
      if (name === "url" || name === "filename" || name === "whole") {
        return [`${ASKED}("${name}", "${from}")`];
      }
      return name === "dirname" ? [`${ASKED}("dirname", "${posix.dirname(from)}")`] : [];
    };
    const answers = asked(parseAst(code, { lang, sourceType: "module" }).body)
      .flatMap(({ start, end, name }) => answerTo(name).map((text) => ({ start, end, text })))
      .sort((a, b) => b.start - a.start);
    let answered = code;
    for (const { start, end, text } of answers) {
      answered = answered.slice(0, start) + text + answered.slice(end);
    }
    return answers.length === 0 ? null : { code: answered, map: null };
  },
  renderChunk(code, chunk) {
    if (!code.includes(ASKED)) {
      return null;
    }
    const here = posix.dirname(`${BUILT}/${chunk.fileName}`);
    const url = (target) =>
      `new URL(${JSON.stringify(posix.relative(here, target))}, import.meta.url)`;
    const path = (target) => `process.getBuiltinModule("node:url").fileURLToPath(${url(target)})`;
    const rendered = code.replace(ASKED_AGAIN, (_, name, target) => {
      if (name === "url") {
        return `${url(target)}.href`;
      }
      if (name !== "whole") {
        return path(target);
      }
      const whole = [
        `url: ${url(target)}.href`,
        `filename: ${path(target)}`,
        `dirname: ${path(posix.dirname(target))}`,
        "main: false",
      ];
      return `({ ${whole.join(", ")} })`;
    });
    if (rendered.includes(ASKED)) {
      fails(`${chunk.fileName} still asks where a module is`);
    }
    return { code: rendered, map: null };
  },
};

const build = await rolldown({
  input,
  platform: "node",
  // Anything not named by a path: pi's packages, the dependencies and
  // node's own.
  external: (id) => !(id.startsWith(".") || id.startsWith("/")),
  plugins: [whereItIs],
  logLevel: "warn",
});
const { output } = await build.write({
  dir: join(root, BUILT),
  format: "esm",
  // The source beside it keeps its comments, and a start reads a third
  // less without them.
  comments: false,
  // A map beside each built file that holds code of a source file, a
  // file that only hands others' names on having none, naming the
  // source by its path from there and holding none of its text, which
  // lies beside it. No built
  // file names its map, so nothing reads one at a start: it is for
  // whoever maps a thrown trace or a profile's frame back by hand.
  sourcemap: "hidden",
  sourcemapExcludeSources: true,
  entryFileNames: "[name].js",
  chunkFileNames: sharedUnder,
});
await build.close();

// One instance of each module, whichever extension or name it is
// reached from: no source file may be in two built files, since each
// would then run it, and what it keeps, apart.
const builtIn = new Map();
const chunks = output.filter((each) => each.type === "chunk");
for (const other of output.filter((each) => each.type !== "chunk")) {
  if (!other.fileName.endsWith(".js.map")) {
    fails(`${other.fileName} was built and is neither code nor its map`);
  }
}
for (const chunk of chunks) {
  for (const id of chunk.moduleIds.filter((each) => !each.startsWith("\0"))) {
    if (builtIn.has(id)) {
      fails(`${id} is built into both ${builtIn.get(id)} and ${chunk.fileName}`);
    }
    builtIn.set(id, chunk.fileName);
  }
}
for (const name of Object.keys(input)) {
  if (!existsSync(join(root, BUILT, `${name}.js`))) {
    fails(`${BUILT}/${name}.js was not built`);
  }
}

manifest.pi.extensions = [`./${BUILT}/extensions`];
for (const [name, built] of exported) {
  manifest.exports[name] = `./${BUILT}/${built}.js`;
}
writeFileSync(manifestPath, `${JSON.stringify(manifest, null, "\t")}\n`);
says(
  `${found} extensions and ${exported.size} exported names built from ${builtIn.size} files into ${chunks.length}, under ${join(root, BUILT)}`,
);
