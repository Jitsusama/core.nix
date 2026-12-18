// What pi's loader keeps of the harness once it has read it, made as
// the harness is built (package.nix) rather than at every start. pi
// loads a .ts file through jiti, which turns it into JavaScript and
// keeps the result in a folder of the temporary folder, named for the
// file's whole path and ending on a line that names the source it came
// from. Where a session's temporary folder is its own, each start turns
// the whole harness again, and that is most of a start by the clock. Run
// by node with the jiti pi carries, the harness's folder as a session
// will read it, and the folder to fill: it turns every .ts of the
// harness but its dependencies', and every .js of what bundled.mjs
// built of it, which jiti turns as well for being written as a module,
// and runs none of it. Whatever starts a
// session copies the folder in before pi starts. jiti takes a kept file
// only where its name says the same path and its last line the same
// source, under the one number jiti gives its way of keeping: a file
// made for another path or source, or by a jiti of another such number,
// is passed over and pi turns that file as it did, and a jiti of another
// release that keeps the number takes it as it takes its own from an
// earlier start. jiti keeps nothing of a file it can't turn, and gives
// back code that says the error where pi would run it, so such a file
// is said here and left to pi.
import { readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join, sep } from "node:path";

const TYPESCRIPT = /\.m?ts$/u;
const DECLARATION = /\.d\.m?ts$/u;
const JAVASCRIPT = /\.js$/u;
// The folder under the harness's that holds what bundled.mjs built.
const BUILT = "built";
// The folders it reads past: the dependencies', and its own.
const PASSED = new Set(["node_modules", ".jiti"]);
// What jiti writes into the code it gives back of a file it can't turn.
const NOT_TURNED = "__JITI_ERROR__";
// What a command ends with when it was given the wrong words.
const WRONG_WORDS = 64;

const says = (line) => process.stderr.write(`harness-made-ahead: ${line}\n`);

const [, , jitiDir, root, out] = process.argv;
if (!(jitiDir && root && out)) {
  says("wants jiti's folder, the harness's and the one to fill");
  process.exit(WRONG_WORDS);
}
const { createJiti } = await import(join(jitiDir, "lib/jiti.mjs"));
// As pi's loader makes its own (dist/core/extensions/loader.js), but for
// where it keeps what it turns.
const jiti = createJiti(import.meta.url, { moduleCache: false, fsCache: out });

const built = join(root, BUILT) + sep;
const files = [];
const walk = (dir) => {
  for (const name of readdirSync(dir).sort()) {
    const path = join(dir, name);
    if (PASSED.has(name)) {
      // Read past.
    } else if (statSync(path).isDirectory()) {
      walk(path);
    } else if (TYPESCRIPT.test(name) && !DECLARATION.test(name)) {
      files.push(path);
    } else if (path.startsWith(built) && JAVASCRIPT.test(name)) {
      files.push(path);
    }
  }
};
walk(root);

for (const filename of files) {
  try {
    const turned = jiti.transform({
      source: readFileSync(filename, "utf8"),
      filename,
      ts: TYPESCRIPT.test(filename),
      async: true,
    });
    if (String(turned).includes(NOT_TURNED)) {
      says(`${filename} is left to pi: jiti could not turn it`);
    }
  } catch (error) {
    says(`${filename} is left to pi: ${String(error).split("\n")[0]}`);
  }
}
const made = readdirSync(out).length;
if (made === 0) {
  says(`nothing was made of ${files.length} files under ${root}`);
  process.exit(1);
}
// The folder's own mark, which jiti reads past: a session's check finds
// by it that the folder was copied in, since pi would write the same
// names itself.
writeFileSync(join(out, "made-ahead"), `${root}\n`);
says(`${made} made of ${files.length} files, ${files.length - made} left to pi`);
