// pi-ask's launcher tool (modules/pi/ask-launcher.ts, the first argument),
// over a stand-in qs answering as the launcher's catalogue does. Listing
// gives each entry's place, words and what its row says now, then its id
// whole in quotes, so an id holding colons, spaces and "›" can't be cut
// short; marks a disruptive one as not offered until it's run; and keeps to
// a match; running one, with runWith for one
// that takes words, passes on what the launcher did, that a
// disruptive one was only offered for Return, or why it couldn't; and a
// launcher that doesn't answer is said so. pi's own library, which the tool
// takes its schema builder from, is a stand-in too.
import assert from "node:assert/strict";
import {
  chmodSync,
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const work = mkdtempSync(join(tmpdir(), "ask-launcher-"));
copyFileSync(process.argv[2], join(work, "ask-launcher.ts"));

const library = join(work, "node_modules", "@earendil-works", "pi-ai");
mkdirSync(library, { recursive: true });
writeFileSync(
  join(library, "package.json"),
  JSON.stringify({ name: "@earendil-works/pi-ai", type: "module" }),
);
writeFileSync(
  join(library, "index.js"),
  "const schema = (kind) => (...args) => ({ kind, args });\n" +
    "export const Type = { Object: schema('object'), Union: schema('union'), Literal: schema('literal'), " +
    "Optional: schema('optional'), String: schema('string') };\n",
);

const catalogue = [
  { id: "app:kitty", kind: "place", in: "Programs", words: "Kitty", disruptive: false },
  {
    id: "category:computer›category:energy›session:Reboot",
    kind: "action",
    in: "Machine › Power",
    words: "Reboot",
    disruptive: true,
  },
  {
    id: "category:computer›category:energy›session:Log Out",
    kind: "action",
    in: "Machine › Power",
    words: "Log Out",
    disruptive: true,
  },
  {
    id: "category:computer›setting:brightness",
    kind: "action",
    in: "Machine › Screen",
    words: "Brightness",
    says: "60%",
    disruptive: false,
    args: [{ name: "percent", words: "a percentage" }],
  },
];
const asked = join(work, "asked");
const qs = join(work, "qs");
writeFileSync(
  qs,
  `#!/bin/sh
echo "$*" >> "${asked}"
[ -e "${work}/down" ] && { echo "no running instance" >&2; exit 1; }
[ -e "${work}/dropped" ] && {
  printf '\\033[31m ERROR\\033[97m quickshell.ipc\\033[0m: Socket Error QLocalSocket::PeerClosedError\\n'
  exit 0
}
case "$4" in
  list) cat "${work}/catalogue" ;;
  run)
    case "$5" in
      app:kitty) echo '{"done":true,"said":"Opened Kitty"}' ;;
      category:computer›category:energy›session:Reboot) echo '{"done":false,"offered":true,"said":"Reboot?"}' ;;
      ask:Whimbrel›yes) echo '{"done":false,"said":"Whimbrel › Yes: not without your own key press"}' ;;
      *) echo '{"error":"no entry by that id"}' ;;
    esac ;;
  runWith)
    case "$5" in
      category:computer›setting:brightness) echo "{\\"done\\":true,\\"said\\":\\"Brightness at $6%\\"}" ;;
      *) echo '{"error":"no entry by that id"}' ;;
    esac ;;
esac
`,
);
chmodSync(qs, 0o755);
writeFileSync(join(work, "catalogue"), JSON.stringify(catalogue));
process.env.ASK_LAUNCHER = qs;

let tool;
const { default: register } = await import(join(work, "ask-launcher.ts"));
register({
  registerTool: (registered) => {
    tool = registered;
  },
});
assert.equal(tool.name, "launcher");
assert.match(tool.description, /never that it happened/u);

const said = async (params) => (await tool.execute("call", params, undefined)).content[0].text;

const everything = await said({ action: "list" });
assert.match(everything, /^Programs › Kitty; its id is "app:kitty"$/mu);
// A listing alone offers nothing, and the mark says so: read as "already
// offered", it had an answer tell him to press Return on a row never shown.
assert.match(
  everything,
  /^Machine › Power › Reboot \[disruptive: run it to offer it as a row for Return; nothing is offered until you do\]; its id is "category:computer›category:energy›session:Reboot"$/mu,
);
// An id with a space and a colon in it ends where its quotes do.
assert.match(
  everything,
  /^Machine › Power › Log Out \[[^\]]+\]; its id is "category:computer›category:energy›session:Log Out"$/mu,
);
assert.match(
  everything,
  /^Machine › Screen › Brightness \(now 60%\) \(takes a percentage\); its id is "category:computer›setting:brightness"$/mu,
);
assert.doesNotMatch(everything, /offered for Return, not done/u);

const power = await said({ action: "list", match: "power" });
assert.match(power, /Reboot/u);
assert.doesNotMatch(power, /Kitty/u);
assert.equal(
  await said({ action: "list", match: "toaster" }),
  'Nothing in the launcher matches "toaster".',
);

assert.equal(await said({ action: "run", id: "app:kitty" }), "Done: Opened Kitty");
assert.equal(
  await said({ action: "run", id: "category:computer›setting:brightness", arg: "40" }),
  "Done: Brightness at 40%",
);
// What the launcher says of an offered row is passed on whole and nothing is
// added about what Return does: of an act taking words the launcher says
// Return asks for them, and that words given were not kept.
assert.match(
  await said({ action: "run", id: "category:computer›category:energy›session:Reboot" }),
  /^Not done yet: .*a row for Return: Reboot\?\.$/u,
);
assert.equal(await said({ action: "run", id: "nothing" }), "Not done: no entry by that id");
// One the launcher ran and was refused, as a yes to a secret ask withheld
// without Joel's own key press, is said not done in its words.
assert.equal(
  await said({ action: "run", id: "ask:Whimbrel›yes" }),
  "Not done: Whimbrel › Yes: not without your own key press",
);
assert.equal(await said({ action: "run" }), "Name the id to run, as list gives it.");

const calls = readFileSync(asked, "utf8").trim().split("\n");
assert.equal(calls[0], "ipc call launcher list");
assert.ok(calls.includes("ipc call launcher runWith category:computer›setting:brightness 40"));
assert.ok(calls.includes("ipc call launcher run app:kitty"));

// qs prints a dropped call's error on stdout, in colour, and exits 0.
writeFileSync(join(work, "dropped"), "");
await assert.rejects(
  said({ action: "list" }),
  /^Error: The launcher didn't answer: ERROR quickshell\.ipc: Socket Error QLocalSocket::PeerClosedError$/u,
);
await assert.rejects(said({ action: "run", id: "app:kitty" }), /The launcher didn't answer/u);

writeFileSync(join(work, "down"), "");
await assert.rejects(said({ action: "list" }), /The launcher didn't answer: no running instance/u);
