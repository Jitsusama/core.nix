/**
 * A quests root that lies in a folder named as a quest, or that a
 * write reaches by another name.
 *
 * A quest session's temporary folder has its quest's id on its path,
 * so every quests root a test makes there lies in a folder named as a
 * quest. A write is placed by the quest folder nearest the file, which
 * each reader then places under its own root, so neither a host's own
 * discovery nor the journal every host reads takes the folder the root
 * lies in for the quest written. A write through another name for the
 * root, and one a copy of io.ts from before that logged, are still
 * shown at once.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	symlinkSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	clearDiscoveryCache,
	discoverQuests,
} from "../../../../../lib/internal/quest/discovery/discovery.ts";
import { entriesUnder } from "../../../../../lib/internal/quest/discovery/discovery-walk.ts";
import {
	atomicWriteFile,
	questsWrittenSince,
	questWritesMade,
	useRunFolderForTests,
	withQuestLock,
} from "../../../../../lib/internal/quest/io.ts";
import { journalIn } from "../../../../../lib/internal/quest/write-journal.ts";
import { installTestHost } from "../../../../support/session-host.ts";
import { ID, readme, settle, writeSettled } from "../support/discovery-tree.ts";

/** The quest whose folder the quests root lies in, as a session's would. */
const ABOVE = "QEST-20260101-ZZZ999";

let base: string;
let root: string;
let readmePath: string;
let journal: string;
let host: ReturnType<typeof installTestHost>;

/** The quest's status, as discovery answers it now. */
function statusNow(): string | undefined {
	return discoverQuests(root).index.quests.get(ID)?.doc.frontMatter.status;
}

/**
 * Keep no journal, as a machine with no runtime folder for the quest
 * locks keeps none, so only the process's own log can place a write.
 */
function keepNoJournal(): void {
	const bare = join(base, "bare");
	mkdirSync(bare);
	useRunFolderForTests(bare);
}

/**
 * A write an older copy of io.ts counted and logged: by the id of the
 * outermost folder on its path named as a quest, and nothing more.
 */
function writtenByAnOlderCopy(quest: string): void {
	const shared = globalThis as Record<symbol, unknown>;
	const writes = Symbol.for("agentic-harness.quest-writes");
	const placed = Symbol.for("agentic-harness.quest-writes-placed");
	const count = questWritesMade() + 1;
	shared[writes] = count;
	const log = (shared[placed] ?? []) as { count: number; quest: string }[];
	shared[placed] = log;
	log.push({ count, quest });
}

/** The quest folders the journal names, past the line it was born with. */
function journaled(): string[] {
	return readFileSync(journal, "utf8")
		.split("\n")
		.filter((line) => line !== "" && !line.startsWith("/dev/null/"));
}

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "root-in-a-quest-"));
	root = join(base, ABOVE, "tmp", "quests");
	const dir = join(root, ID);
	mkdirSync(dir, { recursive: true });
	readmePath = join(dir, "README.md");
	writeSettled(readmePath, readme("active"));
	settle(dir);
	settle(root);
	const locks = join(base, "run", "agentic-harness.pi", "quest-locks");
	mkdirSync(locks, { recursive: true, mode: 0o700 });
	journal = journalIn(locks);
	useRunFolderForTests(join(base, "run"));
	clearDiscoveryCache();
	host = installTestHost();
});

afterEach(() => {
	host.dispose();
	useRunFolderForTests(undefined);
	clearDiscoveryCache();
	rmSync(base, { recursive: true, force: true });
});

describe("a quests root in a folder named as a quest", () => {
	it("shows a host its own write to a quest there", () => {
		expect(statusNow()).toBe("active");
		atomicWriteFile(readmePath, readme("paused"));
		expect(statusNow()).toBe("paused");
	});

	it("shows a host what it wrote under a quest's lock there", () => {
		expect(statusNow()).toBe("active");
		withQuestLock(join(root, ID), () =>
			writeSettled(readmePath, readme("blocked")),
		);
		expect(statusNow()).toBe("blocked");
	});

	it("places a write by the quest folder nearest the file", () => {
		const since = questWritesMade();
		atomicWriteFile(join(root, ID, "plans", "notes.md"), "notes\n");
		expect([...(questsWrittenSince(since) ?? [])]).toEqual([join(root, ID)]);
	});

	it("notes the quest written in the journal, not the folder its root lies in", () => {
		atomicWriteFile(readmePath, readme("paused"));
		expect(journaled()).toEqual([join(root, ID)]);
	});

	it("shows a host its own write by its own log, where no journal is kept", () => {
		keepNoJournal();
		expect(statusNow()).toBe("active");
		atomicWriteFile(readmePath, readme("paused"));
		expect(statusNow()).toBe("paused");
		withQuestLock(join(root, ID), () =>
			writeSettled(readmePath, readme("blocked")),
		);
		expect(statusNow()).toBe("blocked");
	});
});

describe("a hypha whose folder is named for an id minted HYPH", () => {
	const MINTED = "HYPH-20261217-DDD444";

	it("places a write by its folder, as it does one named QEST", () => {
		const dir = join(root, MINTED);
		mkdirSync(dir, { recursive: true });
		writeSettled(join(dir, "README.md"), readme("active", MINTED));
		const since = questWritesMade();
		atomicWriteFile(join(dir, "plans", "notes.md"), "notes\n");
		expect([...(questsWrittenSince(since) ?? [])]).toEqual([dir]);
	});

	it("shows a host its own write to it", () => {
		const dir = join(root, MINTED);
		mkdirSync(dir, { recursive: true });
		writeSettled(join(dir, "README.md"), readme("active", MINTED));
		settle(dir);
		settle(root);
		clearDiscoveryCache();
		const status = () =>
			discoverQuests(root).index.quests.get(MINTED)?.doc.frontMatter.status;
		expect(status()).toBe("active");
		atomicWriteFile(join(dir, "README.md"), readme("paused", MINTED));
		expect(status()).toBe("paused");
	});
});

describe("a write the root's own name doesn't lead to", () => {
	it("shows a host its own write through another name for its root", () => {
		const linked = join(base, "linked");
		symlinkSync(root, linked);
		expect(statusNow()).toBe("active");
		atomicWriteFile(join(linked, ID, "README.md"), readme("paused"));
		expect(statusNow()).toBe("paused");
	});

	it("shows a host a write an older copy of io.ts logged by its id alone", () => {
		keepNoJournal();
		expect(statusNow()).toBe("active");
		writeSettled(readmePath, readme("paused"));
		writtenByAnOlderCopy(ID);
		expect(statusNow()).toBe("paused");
	});

	it("names an entry for a folder elsewhere only where the root holds a quest of its id", () => {
		const other = join(base, "other", "QEST-20260604-CCC333");
		const held = new Set([ID]);
		expect([...entriesUnder(root, [other], held)]).toEqual([]);
		expect([...entriesUnder(root, [join(base, "other", ID)], held)]).toEqual([
			ID,
		]);
		expect([...entriesUnder(root, [join(base, "other", ID)])]).toEqual([]);
	});
});
