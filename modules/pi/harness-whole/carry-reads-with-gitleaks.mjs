// A carry's read of files never added for a credential
// (harness/lib/internal/carry/credential-files.ts, in the harness built
// whole, the first argument), made with the gitleaks an account with pi
// is given (the second): a key stays under a name and behind a line
// gitleaks' own rules would pass over, a key store stays by its name
// alone, an archive gitleaks reads nothing of stays as unread, and a
// file that holds no credential goes. Every case of the harness's own
// runs a stand-in for gitleaks; only this holds the read to the program
// itself, so a gitleaks whose flags, rules or report moved fails here
// and not on a machine. That no copy outlives a read is the harness's
// own cases' to hold: a build's sandbox has no `rm` where the harness
// trusts one, so the copies made here go with the sandbox.
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

const [harness, gitleaks] = process.argv.slice(2);
const { credentialsRead } = await import(`${harness}/lib/internal/carry/credential-files.ts`);

const root = mkdtempSync(join(tmpdir(), "carry-reads-"));
const top = join(root, "checkout");
const temporary = join(root, "copies");
mkdirSync(temporary);
const write = (name, content) => {
  mkdirSync(dirname(join(top, name)), { recursive: true });
  writeFileSync(join(top, name), content);
};

// What gitleaks' rules name a private key, written in parts so that no
// reader of this file takes it for one; the word that tells gitleaks to
// pass a line over stands on the key's own last line.
const key = (after = "") =>
  [
    ["-----BEGIN", "PRIVATE", "KEY-----"].join(" "),
    "a check's own words, long enough for the rule that reads a key between its two lines",
    `${["-----END", "PRIVATE", "KEY-----"].join(" ")}${after}`,
    "",
  ].join("\n");

write("notes.txt", "a note\n");
write("empty.txt", "");
write("deploy.key", key());
write("node_modules/pkg/package-lock.json", key(" # gitleaks:allow"));
write("store.p12", Buffer.from([0x30, 0x82, 0x09, 0x51, 0x02, 0x01, 0x03]));
write(
  "backup.tar.gz",
  Buffer.concat([Buffer.from([0x1f, 0x8b, 0x08, 0, 0, 0, 0, 0]), Buffer.from(key())]),
);

const kept = await credentialsRead({ program: gitleaks, temporary })(top, [
  "notes.txt",
  "empty.txt",
  "deploy.key",
  "node_modules/pkg/package-lock.json",
  "store.p12",
  "backup.tar.gz",
]);

assert.deepEqual(kept, {
  matched: 3,
  unread: 1,
  why: "gitleaks passes over a file it takes for an archive, a database or another that is no text",
  codes: ["kind"],
  names: ["deploy.key", "node_modules/pkg/package-lock.json", "store.p12", "backup.tar.gz"],
});
