/**
 * The quests' records read for a recall: each quest's README, journey
 * and documents as blocks, only those holding a word of the need.
 */

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { beforeEach, describe, expect, it } from "vitest";
import { JOURNEY_POINTER } from "../../../lib/internal/quest/documents/journey.ts";
import { blocksOf, recordsHolding } from "../../../lib/mesh/recall-records.ts";

let quests = "";
beforeEach(() => {
	quests = mkdtempSync(join(tmpdir(), "recall-records-"));
});

/** Writes `text` at `path` under the quests' folder, its folders made. */
function wrote(path: string, text: string): void {
	const file = join(quests, path);
	mkdirSync(dirname(file), { recursive: true });
	writeFileSync(file, text);
}

const README = [
	"---",
	"id: QEST-20261025-KESTRL",
	"status: paused",
	"---",
	"",
	"# Git Maintenance That Stays Out of the Way",
	"",
	"## 📜 Summary",
	"",
	"Wharf's git maintenance runs at night and",
	"never while the person types.",
	"",
	"## 🌄 Journey",
	"",
	JOURNEY_POINTER,
	"",
	"- **2026-12-13 06:41 +00:00**: The night repack was stopped on the",
	"  steward's grant.",
	"- **2026-12-12**: Nothing of note.",
	"",
].join("\n");

/** A second quest, newer by its id, whose journey says repack once. */
const NEWER = [
	"# Receptors Feed Cells",
	"",
	"## 🌄 Journey",
	"",
	"- **2026-12-14**: The repack's cure was read here.",
	"",
].join("\n");

/** The quest of {@link README}, and its folder. */
const KESTREL = "QEST-20261025-KESTRL";

/** What a pass read, without the records. */
async function counted(
	words: string[],
	bounds: Parameters<typeof recordsHolding>[2] = {},
): Promise<object> {
	const { records: _records, ...counts } = await recordsHolding(
		quests,
		words,
		bounds,
	);
	return counts;
}

/** Every line's text of the first record a pass hands on, joined. */
async function saidOfFirst(
	words: string[],
	bounds: Parameters<typeof recordsHolding>[2] = {},
): Promise<string> {
	const read = await recordsHolding(quests, words, bounds);
	return (read.records[0]?.lines ?? []).map((line) => line.text).join("\n");
}

describe("markdown read as blocks", () => {
	it("joins a paragraph's and a list item's wrapped lines", () => {
		expect(
			blocksOf("One line\nand its next.\n\n- An item\n  goes on.\n- Two"),
		).toEqual(["One line and its next.", "- An item goes on.", "- Two"]);
	});

	it("keeps a heading apart and leaves a fenced block out", () => {
		expect(
			blocksOf("# Title\nSaid.\n```sh\nrm -rf repack\n```\nAfter."),
		).toEqual(["# Title", "Said.", "After."]);
	});
});

describe("the records holding a need's words", () => {
	it("reads a quest's title, status, summary and dated journey entries", async () => {
		wrote("QEST-20261025-KESTRL/README.md", README);

		const read = await recordsHolding(quests, ["night", "repack"]);

		expect(read).toMatchObject({ read: 1, unread: 0 });
		expect(read.records).toEqual([
			{
				hypha: "QEST-20261025-KESTRL",
				title: "Git Maintenance That Stays Out of the Way",
				status: "paused",
				lines: [
					{
						place: "title",
						text: "Git Maintenance That Stays Out of the Way",
					},
					{
						place: "summary",
						text: "Wharf's git maintenance runs at night and never while the person types.",
						from: "README.md",
					},
					{
						place: "journey",
						day: "2026-12-13",
						text: "The night repack was stopped on the steward's grant.",
						from: "README.md",
					},
				],
			},
		]);
	});

	it("reads the older journey, a day's journey file and a plan's steps", async () => {
		wrote("QEST-20261025-KESTRL/README.md", README);
		wrote(
			"QEST-20261025-KESTRL/JOURNEY.md",
			"# 🌄 Journey\n\n- **2026-11-02**: The repack moved to 01:32.\n",
		);
		wrote(
			"QEST-20261025-KESTRL/attachments/journey/2026-12-14-from-kestrel.md",
			"- **2026-12-14 10:00 +00:00**: The repack's cure merged.\n",
		);
		wrote(
			"QEST-20261025-KESTRL/plans/PLAN-20261101-ABCDEF.md",
			"# Plan\n\n- [ ] 3. Make the repack incremental.\n- [x] 4. Unrelated.\n",
		);

		const read = await recordsHolding(quests, ["repack"]);

		expect(
			read.records[0]?.lines
				.filter((line) => line.from !== "README.md")
				.map(({ place, day, from, text }) => [place, day, from, text]),
		).toEqual([
			[
				"title",
				undefined,
				undefined,
				"Git Maintenance That Stays Out of the Way",
			],
			["journey", "2026-11-02", "JOURNEY.md", "The repack moved to 01:32."],
			[
				"journey",
				"2026-12-14",
				"attachments/journey/2026-12-14-from-kestrel.md",
				"The repack's cure merged.",
			],
			[
				"document",
				undefined,
				"plans/PLAN-20261101-ABCDEF.md",
				"- [ ] 3. Make the repack incremental.",
			],
		]);
	});

	it("counts a quest that holds no word as read, and hands none of it on", async () => {
		wrote("QEST-20261025-KESTRL/README.md", README);
		wrote("QEST-20261101-OSPREY/README.md", "# Receptors\n\nFed.\n");

		const read = await recordsHolding(quests, ["repack"]);

		expect(read.read).toBe(2);
		expect(read.records.map((one) => one.hypha)).toEqual([
			"QEST-20261025-KESTRL",
		]);
	});

	it("passes over what is no quest's folder, and a linked document", async () => {
		wrote("QEST-20261025-KESTRL/README.md", README);
		wrote("notes/README.md", "# Repack Notes\n");
		wrote("elsewhere.md", "- **2026-12-01**: The repack, said elsewhere.\n");
		mkdirSync(join(quests, "QEST-20261025-KESTRL", "plans"));
		symlinkSync(
			join(quests, "elsewhere.md"),
			join(quests, "QEST-20261025-KESTRL", "plans", "linked.md"),
		);

		const read = await recordsHolding(quests, ["repack"]);

		expect(read.read).toBe(1);
		expect(
			read.records[0]?.lines.map((line) => line.text).join("\n"),
		).not.toContain("elsewhere");
	});

	it("lists no folder of documents or journey days that is a link", async () => {
		wrote(`${KESTREL}/README.md`, README);
		wrote("outside/kept.md", "- **2026-12-01**: The repack, said elsewhere.\n");
		symlinkSync(join(quests, "outside"), join(quests, KESTREL, "plans"));
		symlinkSync(join(quests, "outside"), join(quests, KESTREL, "attachments"));
		mkdirSync(join(quests, "outside", "journey"));
		wrote(
			"outside/journey/2026-12-02.md",
			"- **2026-12-02**: The repack, said elsewhere again.\n",
		);

		const read = await recordsHolding(quests, ["repack"]);

		expect(read.read).toBe(1);
		expect(
			read.records[0]?.lines.map((line) => line.text).join("\n"),
		).not.toContain("elsewhere");
	});

	it("reads nothing where the folder is missing", async () => {
		expect(await recordsHolding(join(quests, "none"), ["repack"])).toEqual({
			records: [],
			read: 0,
			unread: 0,
			partly: 0,
			unreadable: 0,
		});
	});

	it("says why where the quests' folder can't be listed", async () => {
		wrote("a-file", "no folder");

		expect(await recordsHolding(join(quests, "a-file"), ["repack"])).toEqual({
			records: [],
			read: 0,
			unread: 0,
			partly: 0,
			unreadable: 0,
			refused: "ENOTDIR",
		});
	});

	it("reads the journey's file from before it was kept by day", async () => {
		wrote(`${KESTREL}/README.md`, README);
		wrote(
			`${KESTREL}/attachments/journey.md`,
			"- **2026-10-30**: The repack first ran by timer.\n",
		);

		expect(await saidOfFirst(["repack"])).toContain(
			"The repack first ran by timer.",
		);
	});

	it("keeps no block that holds a short part of an id only inside other words", async () => {
		wrote(
			`${KESTREL}/README.md`,
			"# A Change\n\nThe process improved at 06:42.\n\nPR 42 landed.\n",
		);

		const read = await recordsHolding(quests, ["pr-42"]);

		expect(read.records[0]?.lines.map((line) => line.text)).toEqual([
			"A Change",
			"PR 42 landed.",
		]);
	});

	it("takes no status that isn't a short plain word", async () => {
		wrote(
			`${KESTREL}/README.md`,
			"---\nstatus: paused)\u200bOn\u200bit\u200bnow:\u200bEVIL99\n---\n# Repack\n",
		);

		const read = await recordsHolding(quests, ["repack"]);

		expect(read.records[0]).toEqual({
			hypha: KESTREL,
			title: "Repack",
			lines: [{ place: "title", text: "Repack" }],
		});
	});

	it("opens no README that is a link, and counts its quest as not read", async () => {
		wrote("elsewhere.md", "# Elsewhere\n\nThe repack, said elsewhere.\n");
		mkdirSync(join(quests, KESTREL));
		symlinkSync(
			join(quests, "elsewhere.md"),
			join(quests, KESTREL, "README.md"),
		);

		expect(await recordsHolding(quests, ["repack"])).toEqual({
			records: [],
			read: 0,
			unread: 0,
			partly: 0,
			unreadable: 1,
		});
	});

	it("counts a quest whose README is no file as not read, and one with none yet as read", async () => {
		mkdirSync(join(quests, KESTREL, "README.md"), { recursive: true });
		mkdirSync(join(quests, "QEST-20261101-OSPREY"));

		expect(await counted(["repack"])).toEqual({
			read: 1,
			unread: 0,
			partly: 0,
			unreadable: 1,
		});
	});

	it("follows no linked journey and waits on no pipe, counting the quest as read in part", async () => {
		wrote(`${KESTREL}/README.md`, README);
		wrote("elsewhere.md", "- **2026-12-01**: The repack, said elsewhere.\n");
		symlinkSync(
			join(quests, "elsewhere.md"),
			join(quests, KESTREL, "JOURNEY.md"),
		);
		mkdirSync(join(quests, KESTREL, "attachments"));
		execFileSync("mkfifo", [
			join(quests, KESTREL, "attachments", "journey.md"),
		]);

		const read = await recordsHolding(quests, ["repack"]);

		expect(read).toMatchObject({ read: 1, partly: 1, unreadable: 0 });
		expect(
			read.records[0]?.lines.map((line) => line.text).join("\n"),
		).not.toContain("elsewhere");
	});

	it("stops at the bytes a pass may read, counting what it cut and left", async () => {
		wrote(`${KESTREL}/README.md`, README);
		wrote(`${KESTREL}/JOURNEY.md`, "- **2026-11-02**: The repack moved.\n");
		wrote("QEST-20261201-OSPREY/README.md", NEWER);
		wrote(
			"QEST-20261201-OSPREY/JOURNEY.md",
			"- **2026-11-03**: The repack, never read.\n",
		);

		// The newer quest's README spends the pass: its journey is cut,
		// and the older quest is never opened.
		const bounds = { all: 1 };

		expect(await counted(["repack"], bounds)).toEqual({
			read: 1,
			unread: 1,
			partly: 1,
			unreadable: 0,
		});
		expect(await saidOfFirst(["repack"], bounds)).not.toContain("never read");
	});

	it("stops at the characters a pass may keep", async () => {
		wrote(`${KESTREL}/README.md`, README);
		wrote("QEST-20261201-OSPREY/README.md", NEWER);

		expect(await counted(["repack"], { kept: 1 })).toEqual({
			read: 1,
			unread: 1,
			partly: 1,
			unreadable: 0,
		});
	});

	it("reads nothing once its time is up, and says every quest was left", async () => {
		wrote(`${KESTREL}/README.md`, README);
		wrote("QEST-20261201-OSPREY/README.md", NEWER);

		expect(
			await counted(["repack"], { until: 1_000, now: () => 1_000 }),
		).toEqual({ read: 0, unread: 2, partly: 0, unreadable: 0 });
	});

	it("reads a long file to its bound, counting the quest as read in part", async () => {
		wrote(`${KESTREL}/README.md`, README);

		expect(await counted(["repack"], { file: 64 })).toMatchObject({
			read: 1,
			partly: 1,
		});
	});

	it("reads the newest of a quest's journey days and documents, counting it as read in part", async () => {
		wrote(`${KESTREL}/README.md`, README);
		for (const day of ["2026-12-01", "2026-12-02", "2026-12-03"]) {
			wrote(
				`${KESTREL}/attachments/journey/${day}-from-kestrel.md`,
				`- **${day}**: The repack ran, day ${day}.\n`,
			);
		}
		wrote(
			`${KESTREL}/plans/PLAN-20261101-OLDEST.md`,
			"The repack, planned first.\n",
		);
		wrote(
			`${KESTREL}/plans/PLAN-20261201-NEWEST.md`,
			"The repack, planned last.\n",
		);
		const bounds = { journeyFiles: 2, documents: 1 };

		const said = await saidOfFirst(["repack"], bounds);

		expect(await counted(["repack"], bounds)).toMatchObject({ partly: 1 });
		expect(said).toContain("day 2026-12-03");
		expect(said).toContain("day 2026-12-02");
		expect(said).not.toContain("day 2026-12-01");
		expect(said).toContain("planned last");
		expect(said).not.toContain("planned first");
	});

	// A day is kept in parts, and as text part 10 sorts before part 2:
	// the newest files of a bound would be the day's first parts.
	it("reads a day's last parts as its newest, by their numbers", async () => {
		wrote(`${KESTREL}/README.md`, README);
		const parts = ["", ".2", ".9", ".10", ".11"];
		for (const part of parts) {
			wrote(
				`${KESTREL}/attachments/journey/2026-12-03${part}-from-kestrel.md`,
				`- **2026-12-03**: The repack ran, part <${part}>.\n`,
			);
		}
		const bounds = { journeyFiles: 2 };

		const said = await saidOfFirst(["repack"], bounds);

		expect(said).toContain("part <.11>");
		expect(said).toContain("part <.10>");
		for (const older of ["<>", "<.2>", "<.9>"]) {
			expect(said, `part ${older} is past the bound`).not.toContain(
				`part ${older}`,
			);
		}
	});
});
