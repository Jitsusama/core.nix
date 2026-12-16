/**
 * A hypha made before the tool was named hypha is given its new long
 * id: which records a pass moves, which it leaves and why, and what
 * one move does to a record on disk.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { newPass } from "../../../../../lib/internal/quest/discovery/discovery-reads.ts";
import { discoverQuestsUncached } from "../../../../../lib/internal/quest/discovery/discovery-walk.ts";
import { applyMove } from "../../../../../lib/internal/quest/re-id/apply.ts";
import {
	newIdOf,
	withMentionsMoved,
} from "../../../../../lib/internal/quest/re-id/mentions.ts";
import {
	type Move,
	planReId,
} from "../../../../../lib/internal/quest/re-id/plan.ts";

const ENDED = "QEST-20260604-AAA111";
const ENDED_NEW = "HYPH-20260604-AAA111";
const GROWING = "QEST-20260605-BBB222";
const OTHER = "QEST-20260606-CCC333";
const OTHER_NEW = "HYPH-20260606-CCC333";

let root: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "re-id-"));
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** A record's README, saying `id` whatever its folder is named. */
function readme(id: string, status: string, parent = "null"): string {
	return [
		"---",
		`id: ${id}`,
		"kind: quest",
		`parent: ${parent}`,
		`status: ${status}`,
		"priority: active",
		"rank: 1",
		"started: 2026-06-04",
		"updated: 2026-06-04",
		"aliases: []",
		"sessions: []",
		"---",
		"",
		"# Alpha",
		"",
		`Its own id is ${id}, and it came after ${GROWING}.`,
		"",
	].join("\n");
}

/** Lay a record under the root, in a folder named `folder`. */
function lay(id: string, status: string, parent = "null", folder = id): string {
	const dir = join(root, folder);
	mkdirSync(dir, { recursive: true });
	writeFileSync(join(dir, "README.md"), readme(id, status, parent));
	return dir;
}

/** What discovery reads of the root now. */
function read() {
	return discoverQuestsUncached(root, newPass());
}

/** The plan over the root, nothing held back by the caller. */
function plan(held: (id: string) => string | undefined = () => undefined) {
	return planReId(read().index.quests, (entry) =>
		held(entry.doc.frontMatter.id),
	);
}

/** The one move the plan over the root holds. */
function theMove(): Move {
	const [move, ...rest] = plan().moves;
	if (move === undefined || rest.length > 0)
		throw new Error("the plan holds no move, or more than one");
	return move;
}

describe("an id minted before", () => {
	it("is given its own day and tag under the new prefix", () => {
		expect(newIdOf(ENDED)).toBe(ENDED_NEW);
	});

	it("is the only id given one", () => {
		expect(newIdOf(ENDED_NEW)).toBeUndefined();
		expect(newIdOf("PLAN-20260604-BBB222")).toBeUndefined();
		expect(newIdOf(`${ENDED}X`)).toBeUndefined();
	});

	it("is moved in a text only where its record moves", () => {
		const text = `${ENDED} led ${GROWING}; see quests/${ENDED}/README.md, never qest-20260604-aaa111 or ${ENDED}9.`;
		const moved = withMentionsMoved(text, new Set([ENDED]));
		expect(moved).toEqual({
			text: `${ENDED_NEW} led ${GROWING}; see quests/${ENDED_NEW}/README.md, never qest-20260604-aaa111 or ${ENDED}9.`,
			mentions: 2,
		});
	});
});

describe("a pass over a machine's records", () => {
	it("moves an ended hypha and leaves one still growing", () => {
		const dir = lay(ENDED, "concluded");
		lay(GROWING, "active");
		expect(plan()).toEqual({
			moves: [{ from: ENDED, to: ENDED_NEW, dir }],
			stays: [{ id: GROWING, why: "it has not ended" }],
		});
	});

	it("leaves an ended hypha its caller holds back, saying why", () => {
		lay(ENDED, "retired");
		const held = plan((id) =>
			id === ENDED ? "the node shares it" : undefined,
		);
		expect(held).toEqual({
			moves: [],
			stays: [{ id: ENDED, why: "the node shares it" }],
		});
	});

	it("leaves an ended hypha that a record left behind names", () => {
		lay(ENDED, "concluded");
		lay(GROWING, "active", ENDED);
		expect(plan().stays).toEqual([
			{ id: ENDED, why: "BBB222 names it and keeps its own id" },
			{ id: GROWING, why: "it has not ended" },
		]);
		expect(plan().moves).toEqual([]);
	});

	it("moves an ended hypha with the ended one it names", () => {
		lay(ENDED, "concluded");
		lay(OTHER, "retired", ENDED);
		expect(plan().moves.map((move) => move.to)).toEqual([ENDED_NEW, OTHER_NEW]);
	});

	it("leaves an ended hypha whose new id is a record's already", () => {
		lay(ENDED, "concluded");
		lay(ENDED_NEW, "concluded");
		expect(plan()).toEqual({
			moves: [],
			stays: [
				{ id: ENDED, why: `a record named ${ENDED_NEW} is here already` },
			],
		});
	});

	it("lists a record a stopped pass left named for its old id", () => {
		const dir = lay(ENDED_NEW, "concluded", "null", ENDED);
		expect(plan().moves).toEqual([{ from: ENDED, to: ENDED_NEW, dir }]);
	});
});

describe("one record moved", () => {
	it("says its new id in its README, its documents and its Journey", () => {
		const dir = lay(ENDED, "concluded");
		mkdirSync(join(dir, "plans"));
		mkdirSync(join(dir, "attachments", "journey"), { recursive: true });
		const doc = `---\nid: PLAN-20260604-BBB222\nkind: plan\nquest: ${ENDED}\nstage: concluded\nupdated: 2026-06-04\n---\n\n# A Plan\n`;
		writeFileSync(join(dir, "plans", "PLAN-20260604-BBB222.md"), doc);
		const day = join("attachments", "journey", "2026-06-04-from-here.md");
		writeFileSync(join(dir, day), `- Split from ${OTHER} into ${ENDED}.\n`);
		const move = theMove();
		const applied = applyMove(move, new Set([ENDED]), () => undefined);
		expect(applied).toEqual({ moved: move, files: 3, mentions: 4 });
		expect(existsSync(dir), "the old folder").toBeFalsy();
		const now = join(root, ENDED_NEW);
		expect(readFileSync(join(now, "README.md"), "utf8")).toContain(
			`Its own id is ${ENDED_NEW}, and it came after ${GROWING}.`,
		);
		expect(
			readFileSync(join(now, "plans", "PLAN-20260604-BBB222.md"), "utf8"),
		).toContain(`quest: ${ENDED_NEW}`);
		expect(readFileSync(join(now, day), "utf8")).toBe(
			`- Split from ${OTHER} into ${ENDED_NEW}.\n`,
		);
		const after = read();
		expect(after.errors).toEqual([]);
		expect([...after.index.quests.keys()]).toEqual([ENDED_NEW]);
		expect(after.index.quests.get(ENDED_NEW)?.documents).toHaveLength(1);
	});

	it("carries its mention of another record moving in the pass", () => {
		lay(ENDED, "concluded");
		const dir = lay(OTHER, "retired", ENDED);
		const moves = plan().moves;
		const moving = new Set(moves.map((move) => move.from));
		for (const move of moves) applyMove(move, moving, () => undefined);
		expect(existsSync(dir), "the old folder").toBeFalsy();
		const after = read();
		expect(after.errors).toEqual([]);
		expect(after.index.quests.get(OTHER_NEW)?.doc.frontMatter.parent).toBe(
			ENDED_NEW,
		);
		expect(after.index.children.get(ENDED_NEW)).toEqual([OTHER_NEW]);
	});

	it("is left whole where it is held once its lock is taken", () => {
		const dir = lay(ENDED, "concluded");
		const before = readFileSync(join(dir, "README.md"), "utf8");
		const move = theMove();
		const applied = applyMove(move, new Set([ENDED]), () => "shared again");
		expect(applied).toEqual({ left: move, why: "shared again" });
		expect(readFileSync(join(dir, "README.md"), "utf8")).toBe(before);
		expect(
			existsSync(join(root, ENDED_NEW)),
			"a folder of the new id",
		).toBeFalsy();
	});

	it("is left where a folder already stands under its new id", () => {
		const dir = lay(ENDED, "concluded");
		const move = theMove();
		mkdirSync(join(root, ENDED_NEW));
		const applied = applyMove(move, new Set([ENDED]), () => undefined);
		expect(applied).toEqual({
			left: move,
			why: `${join(root, ENDED_NEW)} is there already`,
		});
		expect(existsSync(dir), "the old folder").toBeTruthy();
	});

	it("has a stopped pass's rename finished", () => {
		const dir = lay(ENDED_NEW, "concluded", "null", ENDED);
		const move = theMove();
		const applied = applyMove(move, new Set([ENDED]), () => undefined);
		expect(applied).toEqual({ moved: move, files: 0, mentions: 0 });
		expect(existsSync(dir), "the old folder").toBeFalsy();
		expect(read().errors).toEqual([]);
	});

	it("leaves a file that is no text as it was written", () => {
		const dir = lay(ENDED, "concluded");
		mkdirSync(join(dir, "attachments"));
		const bytes = Buffer.concat([
			Buffer.from([0xff, 0xfe, 0x00]),
			Buffer.from(ENDED),
		]);
		writeFileSync(join(dir, "attachments", "chart.png"), bytes);
		const move = theMove();
		applyMove(move, new Set([ENDED]), () => undefined);
		const kept = readFileSync(
			join(root, ENDED_NEW, "attachments", "chart.png"),
		);
		expect(kept.equals(bytes), "the bytes it held").toBeTruthy();
	});
});
