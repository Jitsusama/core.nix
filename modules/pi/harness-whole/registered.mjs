// What a harness's extensions register with pi as they load, said as
// one JSON document: for each extension, by its folder's name, the
// tools, commands, flags, shortcuts and renderers it names and how many
// handlers it lays on each event. The build (package.nix) asks it of
// the harness it built and of the same harness read from its source,
// and holds the two answers equal, so a build that dropped, doubled or
// renamed anything an extension registers fails before a machine takes
// it. Run by node with pi's folder and the harness's, it loads the
// harness as `pi --no-extensions -e` does, through the loader a start
// finds and reads a package's extensions with, and opens no session.
// Its errors say the folders the extensions were read from, so whoever
// asks can tell the built files from their source.
// Ends 1, saying each, where an extension did not load, and where none
// was found.
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { pathToFileURL } from "node:url";

// What a command ends with when it was given the wrong words.
const WRONG_WORDS = 64;

const says = (line) => process.stderr.write(`harness-registered: ${line}\n`);

const [, , piDir, harness] = process.argv;
if (!(piDir && harness)) {
  says("wants pi's folder and the harness's");
  process.exit(WRONG_WORDS);
}
const { DefaultResourceLoader } = await import(pathToFileURL(join(piDir, "dist/index.js")).href);

const inOrder = (a, b) => a.localeCompare(b);
const names = (map) => [...map.keys()].map(String).sort(inOrder);
// No folder of the person's is read for settings or extensions of their
// own: the working folder and pi's are empty ones made for this.
const empty = mkdtempSync(join(tmpdir(), "harness-registered-"));
const loader = new DefaultResourceLoader({
  cwd: empty,
  agentDir: empty,
  additionalExtensionPaths: [harness],
  noExtensions: true,
  noSkills: true,
  noPromptTemplates: true,
  noThemes: true,
  noContextFiles: true,
});
await loader.reload();
const { extensions, errors } = loader.getExtensions();
for (const { path, error } of errors) {
  says(`${path}: ${error}`);
}
if (extensions.length === 0) {
  says(`no extension was found in ${harness}`);
  process.exit(1);
}

const registered = {};
for (const extension of extensions) {
  const name = basename(dirname(extension.path));
  if (name in registered) {
    says(`two extensions are named ${name}`);
    process.exit(1);
  }
  registered[name] = {
    tools: names(extension.tools),
    commands: names(extension.commands),
    flags: names(extension.flags),
    shortcuts: names(extension.shortcuts),
    messageRenderers: names(extension.messageRenderers),
    entryRenderers: names(extension.entryRenderers),
    handlers: Object.fromEntries(
      [...extension.handlers]
        .map(([event, laid]) => [event, laid.length])
        .sort(([a], [b]) => inOrder(a, b)),
    ),
  };
}
const folders = new Set(extensions.map((extension) => dirname(dirname(extension.path))));
says(`${extensions.length} extensions read from ${[...folders].sort(inOrder).join(" and ")}`);
// By name, not as they loaded: pi loads a folder's extensions as the
// folder lists them, which is the file system's order and none the
// build decides, so two folders of the same names may differ in it.
const sorted = Object.fromEntries(Object.entries(registered).sort(([a], [b]) => inOrder(a, b)));
process.stdout.write(`${JSON.stringify(sorted, null, "\t")}\n`);
// An extension's timers and sockets would hold node open past its answer.
process.exit(errors.length === 0 ? 0 : 1);
