/**
 * Point every XDG directory, and the home folder, at a throwaway tree,
 * for the whole unit suite.
 *
 * The code under test resolves its state, data and cache directories
 * through the XDG variables, falling back to the real `~/.local` when
 * they are unset. A test that never sets them therefore reads and
 * writes the developer's own files. That stayed invisible for as long
 * as nothing on a common path wrote anything, and stopped being
 * invisible the moment loading a quest began recording a session:
 * every test that loaded one deposited a record in the real registry,
 * under a pid belonging to a vitest worker that had since exited.
 *
 * A reader would later find that process gone, correctly conclude the
 * session had died, and offer it back as a tab to restore. Which is
 * precisely the bogus-offer behaviour the registry was built to end,
 * reintroduced through the test suite.
 *
 * Overriding HOME in each file was the existing habit and is not
 * enough: it only redirects the fallback, so it silently stops
 * working for anyone who has the XDG variables set. Setting them here
 * covers every test, including the ones nobody has written yet, which
 * is the only version of this that stays fixed.
 *
 * A test that wants its own sandbox still overrides these itself; it
 * is inheriting a safe default, not losing control.
 *
 * The sandbox sits in the run's temp directory, which temp-root.ts
 * removes when the run ends.
 */

import { mkdirSync, mkdtempSync } from "node:fs";
import { homedir, tmpdir } from "node:os";
import { join } from "node:path";
import { useSecretStore } from "../../lib/core/internal/keyring/secrets.ts";
import { processGlobal } from "../../lib/internal/process/process-global.ts";
import { useLauncherFileForTests } from "../../lib/internal/reload/launcher-says.ts";
import { holdRoomLayoutForTests } from "../../lib/internal/room/layout-held.ts";
import { memorySecretStore } from "../support/memory-secret-store.ts";
import { dropHeldSession } from "./held-session.ts";

const sandbox = mkdtempSync(join(tmpdir(), "pi-xdg-sandbox-"));

// What reads its place from the home folder alone follows none of the
// XDG variables below: the fence reads the repository homes the person's
// settings name, and pi's record of each, there and nowhere else. A
// test that named no home of its own read the account's, and one run
// from a tree in a named home wrote into the machine's record that pi
// found no folder there. A case that means the account's own home asks
// the system for it (`userInfo().homedir`).
mkdirSync(join(sandbox, "home"));
process.env.HOME = join(sandbox, "home");
process.env.XDG_STATE_HOME = join(sandbox, "state");
process.env.XDG_DATA_HOME = join(sandbox, "data");
process.env.XDG_CACHE_HOME = join(sandbox, "cache");
process.env.XDG_CONFIG_HOME = join(sandbox, "config");
// The machine's queue and each quest's weight live in the runtime
// directory's jobs folder, which every session on the machine reads.
process.env.XDG_RUNTIME_DIR = join(sandbox, "runtime");
// A Mac's host start names the runtime folder in AGENTS_RUNTIME_DIR,
// which is read before XDG_RUNTIME_DIR, so it would take a test back to
// the developer's own folder.
delete process.env.AGENTS_RUNTIME_DIR;
// A room names its node's quest store in these, which win over the XDG
// folders above, so a run there would reach the room's real quests.
delete process.env.PI_QUESTS_ROOT;
delete process.env.PI_QUEST_WORKSPACES;
// A room names where a copy of its queue's record goes for its node,
// which a test's queue would write its made-up record over.
delete process.env.PI_QUEUE_RECORD_COPY;
// A run of these tests that waited its turn in the queue was told its
// job's file, which a shell a test starts would say a machine in.
delete process.env.PI_QUEUE_SENT;
// A room's start names the person's zone for the strip, and a test
// that reads a time by the machine's clock would read it by that one.
delete process.env.PI_PERSON_ZONE;

// The desktop is the developer's too: a test that reaches someone
// through a notification must not put one on their screen.
process.env.PI_NOTIFY = "off";
// Nor may a restore hand sessions to the desktop's launcher to open.
process.env.PI_LAUNCHER = "off";
// Nor open a window in the desktop's sessions kitty in its place.
process.env.PI_SESSIONS_KITTY = "off";
// Nor may an opened window ask the developer's niri where to go.
delete process.env.NIRI_SOCKET;
// Nor may a reopen wake, or close, a window of the developer's.
process.env.PI_SETTLE = "off";
// Nor may a create on a room ask the developer's node to share a quest
// a test made up.
process.env.PI_QUEST_SHARE = "off";
// Nor may the sandbox the developer's session runs in reach what a
// test spawns, whose environment a strict parent's would change.
delete process.env.PI_SANDBOX;
// Nor is a test's session the run of a fleet the developer's session
// is in, behind which nobody is.
delete process.env.SUBAGENT_RUN_ID;
// Nor is a test's session one the developer's node holds.
dropHeldSession(process.env);
// Nor may a test read or write the developer's keyring: credentials
// go to a keyring in memory, fresh for each test file.
useSecretStore(memorySecretStore());
// Nor is a test's session judged by the launcher of the machine it
// runs on: a worker machine lays what its launcher says at a fixed
// path, read before the environment a suite gives its sessions.
// Nothing is laid at this one, and a case about the file names its own.
useLauncherFileForTests(join(sandbox, "launcher-says"));
// Nor is a case that leaves a cloud machine's layout unsaid judged by
// what the config of the machine it runs on tells, or by that machine
// being a cloud one: it reads this layout, which no machine has, on
// every machine. A case about a told layout names a home folder of
// its own.
// Nor is a commit a case makes read against the list the machine it
// runs on tells for commits bound for a public remote. A case about a
// told list names a home folder of its own. The slot is named here as
// the reader names it (`lib/internal/workplace/public-commits.ts`),
// whose test holds the two to one name: importing the reader would
// load a config's readers into every lane's setup.
processGlobal("public-commits-held", (): { home?: string } => ({})).home =
	homedir();
holdRoomLayoutForTests({
	root: "/wharf",
	store: "wharf.git",
	repositories: [
		["home", "basin", "git"],
		["home", "basin", "trees"],
	],
	machines: "skiff-cloud-room-",
	link: ["wharf", "trees"],
});
