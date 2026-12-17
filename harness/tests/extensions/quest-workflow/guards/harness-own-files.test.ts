/**
 * What the harness itself writes into a hypha's folder is the record's
 * own, wherever the record is judged: the audit, the telling after a
 * call, and the gate on a write or a move.
 *
 * On 17 December 2026 two cells on two machines were told, after a
 * call, to move `attachments/overlaps-from-<machine>.jsonl` to the
 * scratch folder, since its type reads as raw data. The harness wrote
 * that file and writes it again at its next line, and every machine
 * reads it where it lay. Each path here is the one its writer names,
 * so a writer that changes its file's name or type fails here first.
 */

import {
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { LOOKS_KEPT } from "../../../../extensions/mesh-workflow/look-copy.ts";
import { enforceQuest } from "../../../../extensions/quest-workflow/enforce.ts";
import { RecordWatch } from "../../../../extensions/quest-workflow/record-watch.ts";
import { createQuestState } from "../../../../extensions/quest-workflow/state.ts";
import {
	auditQuestRecord,
	isRecordSound,
} from "../../../../lib/core/internal/quest/record-audit.ts";
import { sharedChangesPath } from "../../../../lib/internal/carry/shared-changes.ts";
import { sharedNotesPath } from "../../../../lib/internal/carry/shared-notes.ts";
import { sharedRunsPath } from "../../../../lib/internal/carry/shared-runs.ts";
import { harnessLogPath } from "../../../../lib/internal/quest/documents/harness-log.ts";
import {
	formerJourneyFilePath,
	journeyDayFilePath,
	journeyFilePath,
} from "../../../../lib/internal/quest/documents/journey.ts";
import { seatSessionsPath } from "../../../../lib/internal/quest/sessions/seat-sessions.ts";
import {
	keepOverlap,
	overlapsOf,
	overlapsPath,
} from "../../../../lib/mesh/overlap.ts";

const QUEST = "QEST-20260924-ABC123";
const MACHINE = "kestrel";
let root: string;
let questsRoot: string;
let workspaceRoot: string;
let questDir: string;

/** A line as a session's harness keeps it of an overlap it told. */
const TOLD = {
	kind: "told",
	at: "2026-12-17T15:00:00.000Z",
	quest: QUEST,
	cell: "AB12CD",
	session: "one",
	about: "quest",
	with: ["EF34GH"],
} as const;

/**
 * The files a machine writes of a hypha under its attachments, each by
 * the path its writer names: a session can lay one there by hand, as
 * when it puts back one it was told to move.
 */
function besideTheRecord(dir: string): string[] {
	return [
		sharedNotesPath(dir, MACHINE),
		sharedRunsPath(dir, MACHINE),
		sharedChangesPath(dir, MACHINE),
		seatSessionsPath(dir, MACHINE),
		overlapsPath(dir, MACHINE),
		join(dir, LOOKS_KEPT, "0123456789ab-plan.md"),
	];
}

/**
 * The rest of what the harness writes there, which only it writes: the
 * Journey, in each place it has lived, the person's lines and the log.
 */
function onlyTheHarnessWrites(dir: string): string[] {
	const day = journeyDayFilePath(dir, MACHINE, "2026-12-17");
	return [
		journeyFilePath(dir),
		formerJourneyFilePath(dir),
		day,
		join(dirname(day), "lines-2026-12-17-from-kestrel.md"),
		harnessLogPath(dir),
	];
}

function lay(path: string, content = "{}\n"): void {
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(path, content);
}

/** Lay every file the harness writes into the hypha's folder. */
function layAll(): void {
	for (const path of besideTheRecord(questDir)) lay(path);
	for (const path of onlyTheHarnessWrites(questDir)) lay(path, "x\n");
	rmSync(overlapsPath(questDir, MACHINE));
	expect(keepOverlap(questDir, TOLD, MACHINE), "the line is kept").toBe(true);
}

/** What the gate says of a call by a session with no hypha loaded. */
function gated(toolName: string, input: Record<string, unknown>) {
	return enforceQuest(createQuestState({ questsRoot }), toolName, input, root, {
		tempRoots: [],
		workspaceRoot,
		home: root,
	});
}

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "harness-own-files-"));
	questsRoot = join(root, "quests");
	workspaceRoot = join(root, "workspaces");
	questDir = join(questsRoot, QUEST);
	lay(join(questDir, "README.md"), "# Hypha\n");
});

afterEach(() => rmSync(root, { recursive: true, force: true }));

describe("a hypha's folder holding only what the harness writes there", () => {
	// The seal asks the audit whether the record is whole: three cells
	// had an autolyse refused for the overlaps file alone.
	it("is whole to the audit, so it seals, with nothing left for a document to cite", () => {
		layAll();

		const audit = auditQuestRecord(questDir);

		expect(audit).toEqual({
			strays: [],
			attachments: [],
			broken: [],
			uncited: [],
		});
		expect(isRecordSound(audit), "the seal's own question").toBe(true);
	});

	it("is in shape after a call during which the harness wrote them", () => {
		const watch = new RecordWatch({ questsRoot, workspaceRoot });
		watch.before("call-1", [QUEST]);
		layAll();

		expect(watch.after("call-1")).toBeUndefined();
		expect(watch.settle()).toBeUndefined();
	});

	it("lets a session move one of a machine's files back under attachments", async () => {
		const scratch = join(workspaceRoot, QUEST);
		for (const path of besideTheRecord(questDir)) {
			const rel = relative(questDir, path);
			const moved = join(scratch, rel);
			lay(moved);
			const verdict = await gated("bash", {
				command: `mkdir -p ${dirname(path)} && mv ${moved} ${path}`,
			});
			expect(verdict, rel).toBeUndefined();
		}
	});

	it("still reads the lines of an overlaps file a session put back", () => {
		layAll();
		const path = overlapsPath(questDir, MACHINE);
		const moved = join(workspaceRoot, QUEST, "overlaps-from-kestrel.jsonl");
		lay(moved, readFileSync(path, "utf8"));
		rmSync(path);
		expect(overlapsOf(questDir), "moved away, no machine reads it").toEqual([]);

		lay(path, readFileSync(moved, "utf8"));

		expect(overlapsOf(questDir)).toEqual([TOLD]);
	});
});

describe("a file that only looks like one of the harness's", () => {
	it("is raw data still, to the audit and to the gate", async () => {
		const others = [
			"attachments/events.jsonl",
			"attachments/kept/overlaps-from-kestrel.jsonl",
			"attachments/overlaps-from-.jsonl",
			"attachments/overlaps-from-kestrel.jsonl.gz",
			"attachments/looks/0123456789ab-events.jsonl",
		];
		for (const rel of others) {
			const verdict = await gated("write", { path: join(questDir, rel) });
			expect(verdict?.reason, rel).toContain("which is raw data");
			lay(join(questDir, rel));
		}

		expect(
			auditQuestRecord(questDir).attachments.map((one) => [
				one.rel,
				one.problem.reason,
			]),
		).toEqual(others.sort().map((rel) => [rel, "raw-data"]));
	});
});
