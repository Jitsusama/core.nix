/**
 * This machine as the program that closes a hypha for an asker
 * elsewhere reads it, over the machine's own folders: what was fed is
 * read up to its bound and no further, the hypha is found where this
 * machine keeps its hyphae, and a hypha it doesn't keep is said so.
 */

import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { Readable } from "node:stream";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { closeHere } from "../../../../../../extensions/quest-workflow/verbs/far/there/here.ts";
import {
	ASK_MOST_BYTES,
	ENDS,
} from "../../../../../../extensions/quest-workflow/verbs/far/there/wire.ts";
import { scaffoldQuestReadme } from "../../../../../../lib/internal/quest/creation/scaffold.ts";
import { discoverQuests } from "../../../../../../lib/internal/quest/discovery/discovery.ts";
import { setJournalSession } from "../../../../../../lib/internal/quest/fields/structural-journal.ts";
import { atomicWriteFile } from "../../../../../../lib/internal/quest/io.ts";
import { homeFolder } from "../../../_helpers.ts";

const folder = homeFolder("far-close-here-");

const QUEST = "QEST-20261218-AVB9W0";

beforeEach(() => {
	vi.stubEnv("PI_QUESTS_ROOT", join(folder.root, "quests"));
});
afterEach(() => setJournalSession(undefined));

/** A hypha this machine keeps, which K3STRL asked for. */
function keeps(): void {
	const dir = join(folder.root, "quests", QUEST);
	mkdirSync(dir, { recursive: true });
	atomicWriteFile(
		join(dir, "README.md"),
		scaffoldQuestReadme({
			frontMatter: {
				id: QUEST,
				kind: "quest",
				parent: null,
				status: "active",
				priority: "driving",
				rank: 1,
				started: "2026-12-18",
				updated: "2026-12-18",
				aliases: [],
				sessions: [],
				_extra: { asker: "K3STRL" },
			},
			title: "A Throwaway of a Proof",
		}),
	);
}

const status = () =>
	discoverQuests(join(folder.root, "quests")).index.quests.get(QUEST)?.doc
		.frontMatter.status;

const ask = `${JSON.stringify({ id: QUEST, act: "autolyse" })}\n`;

describe("a close asked from another machine, over this machine's own folders", () => {
	it("closes a hypha kept where this machine keeps its hyphae, fed in pieces", async () => {
		keeps();

		const ended = await closeHere(
			"K3STRL",
			Readable.from([ask.slice(0, 9), Buffer.from(ask.slice(9))]),
		);

		expect(ended).toMatchObject({ out: expect.stringContaining("autolysed") });
		expect(status()).toBe("concluded");
	});

	it("reads no more than an ask may be, and closes nothing on more", async () => {
		keeps();

		const ended = await closeHere(
			"K3STRL",
			Readable.from([ask, "x".repeat(ASK_MOST_BYTES)]),
		);

		expect(ended).toMatchObject({
			code: ENDS.shape,
			why: expect.stringMatching(
				/^\S+'s hypha-close was fed more than 4096 bytes: feed it one JSON line /u,
			),
		});
		expect(status()).toBe("active");
	});

	it("says it keeps no such hypha where its own folder holds none", async () => {
		const ended = await closeHere("K3STRL", Readable.from([ask]));

		expect(ended).toMatchObject({
			code: ENDS.none,
			why: expect.stringContaining(`holds no record of ${QUEST}`),
		});
	});
});
