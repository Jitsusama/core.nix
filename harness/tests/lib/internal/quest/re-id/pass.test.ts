/**
 * One pass over a quests root: what the node still shares, what a
 * session is still on and what the machine's configuration names by
 * its old id are left, a pass held to some records moves no other, a
 * bare run writes nothing, and what the pass did is said.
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
import { afterEach, beforeEach, expect, it } from "vitest";
import {
	formatPass,
	reIdPass,
	reIdPassKept,
} from "../../../../../lib/internal/quest/re-id/pass.ts";

const ENDED = "QEST-20260604-AAA111";
const ENDED_NEW = "HYPH-20260604-AAA111";
const SHARED = "QEST-20260605-BBB222";
const SAT_ON = "QEST-20260606-CCC333";
const GROWING = "QEST-20260607-DDD444";

let base: string;
let root: string;
let shares: string;

beforeEach(() => {
	base = mkdtempSync(join(tmpdir(), "re-id-pass-"));
	root = join(base, "quests");
	shares = join(base, "shared");
	mkdirSync(shares, { recursive: true });
	lay(ENDED, "concluded");
	lay(SHARED, "concluded");
	lay(SAT_ON, "retired");
	lay(GROWING, "active");
	writeFileSync(join(shares, `${SHARED}.json`), "{}");
});

afterEach(() => {
	rmSync(base, { recursive: true, force: true });
});

/** Lay a record under the root. */
function lay(id: string, status: string): void {
	mkdirSync(join(root, id), { recursive: true });
	const readme = [
		"---",
		`id: ${id}`,
		"kind: quest",
		"parent: null",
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
	].join("\n");
	writeFileSync(join(root, id, "README.md"), readme);
}

/** Run the pass over the root. */
function pass(write: boolean) {
	return reIdPass({
		root,
		shared: [shares],
		sessionsOn: new Set([SAT_ON]),
		write,
	});
}

it("says what would move and why the rest are left, writing nothing", () => {
	const said = pass(false);
	expect(said).toEqual({
		write: false,
		files: 0,
		mentions: 0,
		moves: [{ from: ENDED, to: ENDED_NEW, dir: join(root, ENDED) }],
		stays: [
			{ id: SHARED, why: "this machine's node shares it" },
			{ id: SAT_ON, why: "a session is still on it" },
			{ id: GROWING, why: "it has not ended" },
		],
	});
	expect(existsSync(join(root, ENDED)), "the old folder").toBeTruthy();
	expect(formatPass(root, said)).toBe(
		[
			`${root}: 1 hypha would be given a new id; 3 hyphae would be left as they are.`,
			"  1: this machine's node shares it",
			"  1: a session is still on it",
			"  1: it has not ended",
			`  ${ENDED} -> ${ENDED_NEW}`,
			"",
		].join("\n"),
	);
});

it("moves what may move and says what it rewrote", () => {
	const said = pass(true);
	expect(said.moves.map((move) => move.to)).toEqual([ENDED_NEW]);
	expect(existsSync(join(root, ENDED_NEW)), "the new folder").toBeTruthy();
	expect(existsSync(join(root, SHARED)), "the shared record").toBeTruthy();
	expect(formatPass(root, said).split("\n")[0]).toBe(
		`${root}: 1 hypha given a new id, in 1 file and 1 mention; 3 hyphae left as they are.`,
	);
});

it("renames the scratch a moved record still keeps, and no other", () => {
	const scratch = join(base, "scratch");
	mkdirSync(join(scratch, ENDED), { recursive: true });
	mkdirSync(join(scratch, SHARED), { recursive: true });
	reIdPass({
		root,
		shared: [shares],
		sessionsOn: new Set([SAT_ON]),
		beside: [scratch, join(base, "no-such-folder")],
		write: true,
	});
	expect(existsSync(join(scratch, ENDED_NEW)), "the new scratch").toBeTruthy();
	expect(existsSync(join(scratch, ENDED)), "the old scratch").toBeFalsy();
	expect(existsSync(join(scratch, SHARED)), "a staying one's").toBeTruthy();
});

it("leaves a record shared again between the plan and its lock", () => {
	// The plan asks what is shared once for each of the three ended
	// records, so the fourth ask is the look under the first lock: the
	// share's file is laid then, after the plan read it gone.
	let asks = 0;
	const said = reIdPass({
		root,
		get shared() {
			asks += 1;
			if (asks > 3) writeFileSync(join(shares, `${ENDED}.json`), "{}");
			return [shares];
		},
		sessionsOn: new Set([SAT_ON]),
		write: true,
	});
	expect(said.moves).toEqual([]);
	expect(said.stays).toContainEqual({
		id: ENDED,
		why: "this machine's node shares it",
	});
	expect(existsSync(join(root, ENDED)), "the old folder").toBeTruthy();
});

it("leaves what the node says it shares, where no folder of its shares is read", () => {
	const said = reIdPass({
		root,
		shared: [],
		nodeShares: (id) => id === SHARED,
		sessionsOn: new Set([SAT_ON]),
		write: true,
	});

	expect(said.moves.map((move) => move.to)).toEqual([ENDED_NEW]);
	expect(said.stays).toContainEqual({
		id: SHARED,
		why: "this machine's node shares it",
	});
	expect(existsSync(join(root, SHARED)), "the shared record").toBeTruthy();
});

it("leaves a record the node says it shares again under its lock", () => {
	// The plan asks the node once of each of the three ended records,
	// so the fourth ask is the one under the first record's lock.
	let asks = 0;
	const said = reIdPass({
		root,
		shared: [],
		nodeShares: () => {
			asks += 1;
			return asks > 3;
		},
		sessionsOn: new Set(),
		write: true,
	});

	expect(said.moves).toEqual([]);
	expect(said.stays.filter((stay) => stay.id !== GROWING)).toEqual(
		[ENDED, SHARED, SAT_ON].map((id) => ({
			id,
			why: "this machine's node shares it",
		})),
	);
});

it("leaves a record the machine's configuration names by its old id, saying where", () => {
	const said = reIdPass({
		root,
		shared: [],
		sessionsOn: new Set(),
		named: new Map([[ENDED, "skills/reef.md"]]),
		write: true,
	});
	expect(said.moves.map((move) => move.from)).toEqual([SHARED, SAT_ON]);
	expect(said.stays).toContainEqual({
		id: ENDED,
		why: "this machine's configuration names it by this id, in skills/reef.md",
	});
	expect(existsSync(join(root, ENDED)), "the named record").toBeTruthy();
});

it("moves a record the configuration names by its new id as well", () => {
	const said = reIdPass({
		root,
		shared: [shares],
		sessionsOn: new Set([SAT_ON]),
		named: new Map([
			[ENDED, "skills/reef.md"],
			[ENDED_NEW, "skills/reef.md"],
		]),
		write: false,
	});
	expect(said.moves.map((move) => move.from)).toEqual([ENDED]);
});

it("moves no record but those it is held to", () => {
	const said = reIdPass({
		root,
		shared: [],
		sessionsOn: new Set(),
		only: new Set([SAT_ON]),
		write: true,
	});
	expect(said.moves.map((move) => move.from)).toEqual([SAT_ON]);
	expect(said.stays).toContainEqual({
		id: ENDED,
		why: "this pass was not asked to move it",
	});
	expect(existsSync(join(root, ENDED)), "one it was not held to").toBeTruthy();
});

it("keeps each record whole under its old id before it moves it", () => {
	const into = join(base, "kept");

	const { said, whole } = reIdPassKept(
		{ root, shared: [shares], sessionsOn: new Set([SAT_ON]) },
		into,
	);

	expect(whole).toEqual({ at: into, records: 1, files: 1 });
	expect(said.write, "it wrote").toBeTruthy();
	expect(said.moves.map((move) => move.to)).toEqual([ENDED_NEW]);
	expect(readFileSync(join(into, ENDED, "README.md"), "utf8")).toContain(
		`id: ${ENDED}\n`,
	);
	expect(readFileSync(join(root, ENDED_NEW, "README.md"), "utf8")).toContain(
		`id: ${ENDED_NEW}\n`,
	);
});

it("moves nothing where a copy reads other than its record", () => {
	const { said, whole } = reIdPassKept(
		{ root, shared: [shares], sessionsOn: new Set([SAT_ON]) },
		join(base, "kept"),
		(_from, to) => {
			mkdirSync(to, { recursive: true });
			writeFileSync(join(to, "README.md"), "Another record.\n");
		},
	);

	expect(whole).toEqual({ differs: join(ENDED, "README.md") });
	expect(said.write, "it wrote").toBeFalsy();
	expect(existsSync(join(root, ENDED)), "the record, unmoved").toBeTruthy();
});

it("keeps nothing where no record moves", () => {
	const into = join(base, "kept");

	const { said, whole } = reIdPassKept(
		{ root, shared: [shares], sessionsOn: new Set([SAT_ON, ENDED]) },
		into,
	);

	expect(whole).toBeUndefined();
	expect(said.moves).toEqual([]);
	expect(existsSync(into), "a folder to keep them in").toBeFalsy();
});

it("counts together the records the configuration names, wherever it names them", () => {
	const said = formatPass(root, {
		write: false,
		files: 0,
		mentions: 0,
		moves: [],
		stays: [
			{
				id: ENDED,
				why: "this machine's configuration names it by this id, in a.md",
			},
			{
				id: SAT_ON,
				why: "this machine's configuration names it by this id, in b.nix",
			},
		],
	});
	expect(said.split("\n")[1]).toBe(
		"  2: this machine's configuration names it by this id",
	);
});

it("counts together the records another hypha's naming holds back", () => {
	const said = formatPass(root, {
		write: false,
		files: 0,
		mentions: 0,
		moves: [],
		stays: [
			{ id: ENDED, why: "BBB222 names it and keeps its own id" },
			{ id: SAT_ON, why: "DDD444 names it and keeps its own id" },
		],
	});
	expect(said.split("\n")[1]).toBe(
		"  2: a hypha that keeps its own id names it",
	);
});
