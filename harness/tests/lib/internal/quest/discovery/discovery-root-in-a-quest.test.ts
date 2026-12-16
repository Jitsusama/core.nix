/**
 * A quests root that lies in a folder named as a quest.
 *
 * A quest session's temporary folder has its quest's id on its path,
 * so every quests root a test makes there lies in a folder named as a
 * quest. A write is placed by the quest folder nearest the file, which
 * each reader then places under its own root, so neither a host's own
 * discovery nor the journal every host reads takes the folder the root
 * lies in for the quest written.
 */

import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import {
	clearDiscoveryCache,
	discoverQuests,
} from "../../../../../lib/internal/quest/discovery/discovery.ts";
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
});
