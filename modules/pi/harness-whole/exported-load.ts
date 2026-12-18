// An extension the build of the harness (package.nix) has pi load, to
// hold that each name the harness's manifest exports loads under pi's
// own loader as another package imports it, by the harness's name, and
// hands on the names its source does. The bundler ending well says
// neither: the loader runs what was built in its own order, which is
// not the bundler's where modules import each other in a ring, and a
// name left out of what was built is found only by the package that
// asks for it, on a machine. It reads the harness's folder from
// HARNESS_EXPORTED_OF, takes the source of a name's built file to lie
// where bundled.mjs built it from, and says on pi's errors how many
// names it held; one that fails throws, which pi says as an extension
// it could not load.
import { readFileSync } from "node:fs";
import { join } from "node:path";

// Where a built file's path begins, and how its source's is made of it.
const BUILT = /^\.\/built\/(.*)\.js$/u;

const namesOf = (module: object): string[] =>
  Object.keys(module).sort((a, b) => a.localeCompare(b));

export default async function exportedLoad(): Promise<void> {
  const root = process.env.HARNESS_EXPORTED_OF;
  if (!root) {
    throw new Error("HARNESS_EXPORTED_OF names no harness");
  }
  const manifest = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
  const exported: [string, string][] = Object.entries(manifest.exports);
  for (const [name, target] of exported) {
    const from = BUILT.exec(target)?.[1];
    if (from === undefined) {
      throw new Error(`${name} is exported as ${target}, which was not built`);
    }
    const built = namesOf(await import(`${manifest.name}/${name.slice("./".length)}`));
    const source = namesOf(await import(join(root, `${from}.ts`)));
    if (built.length === 0) {
      throw new Error(`${name} hands on no name`);
    }
    if (built.join() !== source.join()) {
      const lost = source.filter((each) => !built.includes(each));
      const gained = built.filter((each) => !source.includes(each));
      throw new Error(
        `${name} as built lacks [${lost.join()}] of its source and adds [${gained.join()}]`,
      );
    }
  }
  process.stderr.write(
    `harness-exported-load: ${exported.length} names load as their source does\n`,
  );
}
