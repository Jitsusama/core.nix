/**
 * `pi-carry ahead` (lib/internal/carry/scratch-ahead-asked.ts): what
 * a node is answered when it asks a pass of the machine a session
 * runs on, says one landed, and asks the machine its scratch is sent
 * to to lay it.
 */

import { cpSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { ASKED_WRONGLY } from "../../../../lib/internal/carry/help.ts";
import { aheadFileOf } from "../../../../lib/internal/carry/scratch-ahead.ts";
import {
	aheadAnswered,
	aheadOr,
	PASS_ELSEWHERE,
} from "../../../../lib/internal/carry/scratch-ahead-asked.ts";
import { standsIn } from "../../../../lib/internal/carry/scratch-ahead-laid.ts";
import { folder, removeAll } from "./support/machines.ts";
import { wrote } from "./support/scratch-archive.ts";

const SESSION = "01a19111-asked";
const QUEST = "QEST-20261218-ASKED1";

/** The machine the session runs on, and the one its scratch is sent to. */
const LEFT = "skiff";
const LANDS = "osprey";

/** A disk with room for any case's parts. */
const ROOMY = async () => ({ used: 1_000_000, free: 99_000_000 });

/** What a part is closed at here, so a few thousand bytes make two. */
const limits = { part: { bytes: 8192, entries: 16 }, disk: ROOMY };

/** Every scratch here is worth a pass, whatever it holds. */
const how = { limits, worth: () => true };

const made: string[] = [];
afterEach(() => removeAll(made));

/** The two machines' scratch folders, the first holding the session's scratch. */
function ends() {
	const left = folder(made, "left");
	const landing = folder(made, "landing");
	const scratch = join(left, QUEST);
	mkdirSync(scratch);
	mkdirSync(join(landing, QUEST));
	wrote(scratch, "labs/a.bin", "a".repeat(5000));
	wrote(scratch, "labs/b.bin", "b".repeat(5000));
	wrote(scratch, "notes.md", "read\n");
	return { left, landing, scratch };
}

type Ends = ReturnType<typeof ends>;

/** What an ask said, and what it exits with. */
async function asked(
	workspaces: string,
	machine: string,
	flags: Record<string, string>,
	more: { whole?: boolean; words?: string[]; how?: object } = {},
) {
	const lines: object[] = [];
	const code = await aheadAnswered(
		more.words ?? ["ahead", QUEST],
		{ session: SESSION, ...flags },
		more.whole === true,
		{ workspaces, machine, now: Date.now(), how: more.how ?? how },
		(line) => lines.push(line),
	);
	return { lines, code };
}

/** Asks a pass of the machine the session runs on. */
const sends = (at: Ends, more: Parameters<typeof asked>[3] = {}) =>
	asked(at.left, LEFT, { to: LANDS }, more);

/** Brings what the machine left wrote to the landing, as a node's road does. */
function crossed(at: Ends): void {
	for (const name of ["handover", "bulk"]) {
		const from = join(at.scratch, name, LEFT);
		cpSync(from, join(at.landing, QUEST, name, LEFT), { recursive: true });
	}
}

/** Asks the landing to lay the pass that crossed. */
const lays = (at: Ends) => asked(at.landing, LANDS, { from: LEFT });

/** Says to the machine left that the pass numbered `pass` landed. */
const landed = (at: Ends, pass: number) =>
	asked(at.left, LEFT, { to: LANDS, landed: String(pass) });

describe("a pass asked of the machine a session runs on", () => {
	it("says the pass, the pass it follows and how many parts go", async () => {
		const at = ends();

		const said = await sends(at);

		expect(said).toEqual({
			lines: [
				{
					kind: "ahead",
					session: SESSION,
					pass: 1,
					after: 0,
					parts: 2,
					files: 3,
					bytes: 10005,
					gone: 0,
				},
			],
			code: 0,
		});
	});

	it("says why there is none for a scratch that goes with its carry in time", async () => {
		const at = ends();

		const said = await sends(at, { how: { limits } });

		expect(said).toEqual({
			lines: [
				{
					kind: "ahead",
					session: SESSION,
					not: "it packs and lays within two seconds of a move",
				},
			],
			code: 0,
		});
	});

	it("builds on a pass only once it is said landed, and says the pass that stands where nothing changed", async () => {
		const at = ends();
		await sends(at);

		const unsaid = await sends(at);
		const kept = await landed(at, 2);
		const still = await sends(at);
		wrote(at.scratch, "notes.md", "read twice\n");
		const next = await sends(at);

		expect(unsaid.lines).toMatchObject([{ pass: 2, after: 0, files: 3 }]);
		expect(kept).toEqual({
			lines: [{ kind: "ahead", session: SESSION, landed: 2 }],
			code: 0,
		});
		expect(still).toEqual({
			lines: [{ kind: "ahead", session: SESSION, stands: 2 }],
			code: 0,
		});
		expect(next.lines).toMatchObject([{ pass: 3, after: 2, files: 1 }]);
	});

	it("packs the scratch whole where asked to, whatever landed", async () => {
		const at = ends();
		await sends(at);
		await landed(at, 1);

		const said = await sends(at, { whole: true });

		expect(said.lines).toMatchObject([{ pass: 2, after: 0, files: 3 }]);
		expect(said.code).toBe(0);
	});

	it("fails where the pass said landed is none it sent", async () => {
		const at = ends();
		await sends(at);

		const said = await landed(at, 7);

		expect(said).toEqual({
			lines: [
				{
					kind: "failed",
					why: `Pass 7 is none this machine sent ${LANDS} of ${SESSION}'s scratch.`,
				},
			],
			code: 1,
		});
	});

	it("fails where this machine holds no scratch of the hypha", async () => {
		const said = await asked(folder(made, "empty"), LEFT, { to: LANDS });

		expect(said).toEqual({
			lines: [
				{ kind: "failed", why: `This machine holds no scratch of ${QUEST}.` },
			],
			code: 1,
		});
	});
});

describe("a pass asked laid on the machine it is sent to", () => {
	it("says the pass that stands, whether whole, and what it holds", async () => {
		const at = ends();
		await sends(at);
		crossed(at);

		const said = await lays(at);

		expect(said).toEqual({
			lines: [
				{
					kind: "ahead-laid",
					session: SESSION,
					pass: 1,
					whole: true,
					files: 3,
					bytes: 10005,
					stayed: [],
				},
			],
			code: 0,
		});
		const lands = { scratch: join(at.landing, QUEST), from: LEFT };
		expect(standsIn({ ...lands, session: SESSION })).toEqual({
			pass: 1,
			whole: true,
		});
	});

	it("fails, saying only a whole pass is laid next, where the pass follows one that never stood here", async () => {
		const at = ends();
		await sends(at);
		await landed(at, 1);
		wrote(at.scratch, "notes.md", "read twice\n");
		await sends(at);
		crossed(at);

		const said = await lays(at);

		expect(said.code).toBe(1);
		expect(said.lines).toMatchObject([{ kind: "failed", wholeNext: true }]);
		expect(JSON.stringify(said.lines)).toMatch(
			/Pass 2 of 01a19111-asked's wasn't laid: /,
		);
	});

	it("fails where no ahead file came, or one that is none", async () => {
		const at = ends();
		const none = await lays(at);
		const handover = join(at.landing, QUEST, "handover", LEFT);
		mkdirSync(handover, { recursive: true });
		writeFileSync(join(handover, aheadFileOf(SESSION)), "{not json");

		const torn = await lays(at);

		expect(none).toEqual({
			lines: [
				{
					kind: "failed",
					why: `No ahead file of ${SESSION} from ${LEFT} is here to read, or one past what is read of one.`,
				},
			],
			code: 1,
		});
		expect(torn.code).toBe(1);
		expect(JSON.stringify(torn.lines)).toMatch(/No pass of .* was laid: /);
	});

	it("fails where the ahead file is for another machine", async () => {
		const at = ends();
		await sends(at);
		crossed(at);

		const said = await asked(at.landing, "tern", { from: LEFT });

		expect(said).toEqual({
			lines: [
				{
					kind: "failed",
					why: `No pass of ${SESSION}'s was laid: its ahead file is for ${LANDS}, not this machine.`,
				},
			],
			code: 1,
		});
	});
});

describe("an ask of another form", () => {
	/** No machine is read for one. */
	const unread = () => {
		throw new Error("this machine was read");
	};

	/** What `words` and `flags` are answered, with `--whole` or without. */
	async function other(
		words: string[],
		flags: Record<string, string>,
		whole = false,
	) {
		const lines: object[] = [];
		const say = (line: object) => lines.push(line);
		return { code: await aheadOr(words, flags, whole, unread, say), lines };
	}

	it("is left to its own form where it names no pass", async () => {
		const said = await other([QUEST], { to: LANDS });

		expect(said).toEqual({ code: undefined, lines: [] });
	});

	it.each([
		["--whole", {}, true],
		["--landed", { landed: "1" }, false],
	])("is refused where it takes %s", async (_, flags, whole) => {
		const said = await other([QUEST], { to: LANDS, ...flags }, whole);

		expect(said).toEqual({
			code: ASKED_WRONGLY,
			lines: [{ kind: "failed", why: PASS_ELSEWHERE }],
		});
	});
});

describe("an ask that is none", () => {
	it.each([
		["no hypha", { to: LANDS }, { words: ["ahead"] }],
		["a word that is no hypha's id", { to: LANDS }, { words: ["ahead", "x"] }],
		["a word too many", { to: LANDS }, { words: ["ahead", QUEST, "more"] }],
		["neither machine", {}, {}],
		["both machines", { to: LANDS, from: LEFT }, {}],
		["a machine's name that is none", { to: "a/b" }, {}],
		["a session's id that is none", { to: LANDS, session: "../x" }, {}],
		["a pass that is no number", { to: LANDS, landed: "one" }, {}],
		["a pass of none", { to: LANDS, landed: "0" }, {}],
		[
			"a landed pass and a whole one",
			{ to: LANDS, landed: "1" },
			{ whole: true },
		],
		["a whole pass to lay", { from: LEFT }, { whole: true }],
		["a landed pass to lay", { from: LEFT, landed: "1" }, {}],
		["a flag of another form", { to: LANDS, why: "asked" }, {}],
	])("is refused and says how it is asked: %s", async (_, flags, more) => {
		const at = ends();

		const said = await asked(at.left, LEFT, flags, more);

		expect(said.code).toBe(ASKED_WRONGLY);
		expect(said.lines).toMatchObject([{ kind: "failed" }]);
		expect(JSON.stringify(said.lines)).toContain(
			"pi-carry ahead HYPHA --session ID --to MACHINE",
		);
	});
});
