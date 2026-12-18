/**
 * `pi-carry ahead` (lib/internal/carry/scratch-ahead-asked.ts): what
 * a node is answered when it asks a pass of the machine a session
 * runs on, says one landed, and asks the machine its scratch is sent
 * to to lay it.
 */

import {
	cpSync,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { ASKED_WRONGLY } from "../../../../lib/internal/carry/help.ts";
import { aheadFileOf } from "../../../../lib/internal/carry/scratch-ahead.ts";
import {
	aheadAnswered,
	aheadOr,
	PASS_ELSEWHERE,
	type TreesAhead,
} from "../../../../lib/internal/carry/scratch-ahead-asked.ts";
import {
	folderHeld,
	standsIn,
} from "../../../../lib/internal/carry/scratch-ahead-laid.ts";
import { packsHeld } from "../../../../lib/internal/carry/scratch-ahead-packed.ts";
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
	more: {
		whole?: boolean;
		dropped?: boolean;
		words?: string[];
		how?: object;
		trees?: TreesAhead;
	} = {},
) {
	const lines: object[] = [];
	const { whole, dropped, trees } = more;
	const at = { workspaces, machine, now: Date.now(), how: more.how ?? how };
	const code = await aheadAnswered(
		more.words ?? ["ahead", QUEST],
		{ session: SESSION, ...flags },
		{ whole, dropped },
		trees === undefined ? at : { ...at, trees },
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
		// A pass that holds nothing of the scratch wrote no part.
		if (!existsSync(from)) continue;
		cpSync(from, join(at.landing, QUEST, name, LEFT), { recursive: true });
	}
}

/** Asks the landing to lay the pass that crossed. */
const lays = (at: Ends, more: Parameters<typeof asked>[3] = {}) =>
	asked(at.landing, LANDS, { from: LEFT }, more);

/** Asks the landing to take away what the session's passes left there. */
const drops = (at: Ends, more: Parameters<typeof asked>[3] = {}) =>
	asked(at.landing, LANDS, { from: LEFT }, { ...more, dropped: true });

/** What lies where the machine left's parts lie at the landing, by name. */
const partsAt = (at: Ends) =>
	readdirSync(join(at.landing, QUEST, "bulk", LEFT)).sort();

/** Which pass the landing keeps as standing. */
const standsAt = (at: Ends) =>
	standsIn({ scratch: join(at.landing, QUEST), from: LEFT, session: SESSION });

/** What the ahead file the machine left wrote says. */
const aheadFile = (at: Ends) =>
	JSON.parse(
		readFileSync(
			join(at.scratch, "handover", LEFT, aheadFileOf(SESSION)),
			"utf8",
		),
	);

/**
 * A session's trees named as `named` and answered `cut` where they
 * are cut, or failing as it says where it is an error; with what
 * each was asked.
 */
function trees(named: unknown, cut: unknown = { cut: 1 }) {
	const asks: object[] = [];
	const by: TreesAhead = {
		named: async (whose) => {
			asks.push(whose);
			return named;
		},
		cut: async (of) => {
			asks.push(of);
			if (cut instanceof Error) throw cut;
			return cut;
		},
	};
	return { asks, by };
}

/** The trees a session's are named as here. */
const NAMED = [{ path: "trees/a", branch: "a" }];

/** A scratch here goes with its carry in time, by the true figures. */
const small = { limits };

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
		expect(standsIn({ ...lands, session: SESSION })).toMatchObject({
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
		wrote(handover, aheadFileOf(SESSION), "{not json");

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

	/** What `words` and `flags` are answered, with `marks` or none. */
	async function other(
		words: string[],
		flags: Record<string, string>,
		marks: { whole?: boolean; dropped?: boolean } = {},
	) {
		const lines: object[] = [];
		const say = (line: object) => lines.push(line);
		return { code: await aheadOr(words, flags, marks, unread, say), lines };
	}

	it("is left to its own form where it names no pass", async () => {
		const said = await other([QUEST], { to: LANDS });

		expect(said).toEqual({ code: undefined, lines: [] });
	});

	it.each([
		["--whole", {}, { whole: true }],
		["--landed", { landed: "1" }, {}],
		["--dropped", {}, { dropped: true }],
	])("is refused where it takes %s", async (_, flags, marks) => {
		const said = await other([QUEST], { to: LANDS, ...flags }, marks);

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
		["a landing dropped where it runs", { to: LANDS }, { dropped: true }],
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

describe("a landing named ahead that is dropped", () => {
	/** What a landing that held something of the session's says. */
	const had = { kind: "ahead-dropped", session: SESSION, had: true };

	it("takes away the folder its passes were laid in and which pass stood", async () => {
		const at = ends();
		await sends(at);
		crossed(at);
		await lays(at);

		const said = await drops(at);

		expect(said).toEqual({ lines: [had], code: 0 });
		expect(partsAt(at)).toEqual([]);
		expect(standsAt(at)).toEqual({ pass: 0, whole: false });
	});

	it("takes away the parts of a pass never laid, and nothing of another's", async () => {
		const at = ends();
		await sends(at);
		crossed(at);
		const parts = join(at.landing, QUEST, "bulk", LEFT);
		const others = [
			`${SESSION}.ahead.1.1.tar.kept`,
			`${SESSION}.scratch.1.tar`,
			`${SESSION}0.ahead.1.1.tar`,
		];
		for (const name of others) wrote(parts, name, "another's");
		mkdirSync(join(parts, `${SESSION}0.ahead`));

		const said = await drops(at);

		expect(said).toEqual({ lines: [had], code: 0 });
		expect(partsAt(at)).toEqual([...others, `${SESSION}0.ahead`].sort());
	});

	it("says it had nothing where nothing of the session's stood, scratch or none, and makes no scratch to say so", async () => {
		const at = ends();
		const empty = folder(made, "empty");

		const none = await drops(at);
		const nowhere = await asked(
			empty,
			LANDS,
			{ from: LEFT },
			{ dropped: true },
		);

		expect(none).toEqual({
			lines: [{ kind: "ahead-dropped", session: SESSION, had: false }],
			code: 0,
		});
		expect(nowhere).toEqual(none);
		expect(readdirSync(empty), "no scratch is made").toEqual([]);
	});

	it("leaves only a pass that holds the scratch whole to be laid after it", async () => {
		const at = ends();
		await sends(at);
		crossed(at);
		await lays(at);
		await landed(at, 1);
		await drops(at);
		wrote(at.scratch, "notes.md", "read twice\n");
		await sends(at);
		crossed(at);

		const follows = await lays(at);
		await sends(at, { whole: true });
		crossed(at);
		const whole = await lays(at);

		expect(follows.lines).toMatchObject([{ kind: "failed", wholeNext: true }]);
		expect(whole.lines).toMatchObject([
			{ kind: "ahead-laid", pass: 3, whole: true, files: 3 },
		]);
	});

	it("asks its session's trees cut with none named, and says what that came to", async () => {
		const at = ends();
		const cuts = trees(undefined, { cut: 0 });

		const said = await drops(at, { trees: cuts.by });

		expect(said.lines).toEqual([
			{
				kind: "ahead-dropped",
				session: SESSION,
				had: false,
				trees: { cut: 0 },
			},
		]);
		expect(cuts.asks).toEqual([{ quest: QUEST, session: SESSION, from: LEFT }]);
	});
});

describe("a session's trees named beside its pass", () => {
	it("are written in its ahead file as they were named", async () => {
		const at = ends();
		const named = trees(NAMED);

		await sends(at, { trees: named.by });

		expect(aheadFile(at).trees).toEqual(NAMED);
		expect(named.asks).toEqual([{ quest: QUEST, session: SESSION }]);
	});

	it("go in a pass that holds nothing of a scratch that goes with its carry in time", async () => {
		const at = ends();

		const said = await sends(at, { how: small, trees: trees(NAMED).by });

		expect(said).toEqual({
			lines: [
				{
					kind: "ahead",
					session: SESSION,
					pass: 1,
					after: 0,
					parts: 0,
					files: 0,
					bytes: 0,
					gone: 0,
					bare: true,
				},
			],
			code: 0,
		});
		expect(aheadFile(at)).toEqual({
			session: SESSION,
			quest: QUEST,
			scratch: { parts: [] },
			ahead: { pass: 1, after: 0, to: LANDS, gone: [], bare: true },
			trees: NAMED,
		});
	});

	it("number such a pass anew only where they are named otherwise", async () => {
		const at = ends();
		await sends(at, { how: small, trees: trees(NAMED).by });

		const same = await sends(at, { how: small, trees: trees(NAMED).by });
		const other = await sends(at, { how: small, trees: trees([]).by });

		expect(same.lines).toMatchObject([{ pass: 1, bare: true }]);
		expect(other.lines).toMatchObject([{ pass: 2, bare: true }]);
		expect(aheadFile(at)).toMatchObject({ ahead: { pass: 2 }, trees: [] });
	});

	it("leave the scratch to go whole in the pass after one that held nothing of it", async () => {
		const at = ends();
		await sends(at, { how: small, trees: trees(NAMED).by });

		const said = await sends(at, { trees: trees(NAMED).by });

		expect(said.lines).toMatchObject([
			{ pass: 2, after: 0, files: 3, parts: 2 },
		]);
		expect(said.lines[0]).not.toHaveProperty("bare");
		expect(aheadFile(at)).toMatchObject({
			ahead: { pass: 2, after: 0 },
			trees: NAMED,
		});
	});

	it("make no pass of such a scratch where the session holds none either", async () => {
		const at = ends();

		const said = await sends(at, { how: small, trees: trees(undefined).by });

		expect(said.lines).toEqual([
			{
				kind: "ahead",
				session: SESSION,
				not: "it packs and lays within two seconds of a move",
			},
		]);
	});

	it("keep no pass that held nothing of the scratch as landed", async () => {
		const at = ends();
		await sends(at, { how: small, trees: trees(NAMED).by });

		const said = await landed(at, 1);
		const next = await sends(at, { trees: trees(NAMED).by });

		expect(said.code).toBe(1);
		expect(said.lines).toMatchObject([{ kind: "failed" }]);
		expect(next.lines).toMatchObject([{ pass: 2, after: 0, files: 3 }]);
	});

	it("are named anew in the file of a pass that stands, which its line says", async () => {
		const at = ends();
		await sends(at, { trees: trees(NAMED).by });
		await landed(at, 1);
		const before = aheadFile(at);

		const same = await sends(at, { trees: trees(NAMED).by });
		const other = await sends(at, { trees: trees([]).by });

		expect(same.lines).toEqual([
			{ kind: "ahead", session: SESSION, stands: 1 },
		]);
		expect(other.lines).toEqual([
			{ kind: "ahead", session: SESSION, stands: 1, renamed: true },
		]);
		expect(aheadFile(at)).toEqual({ ...before, trees: [] });
	});
});

describe("a session's trees cut where its pass is laid", () => {
	it("are cut as its ahead file names them once the pass is laid, and said on its line", async () => {
		const at = ends();
		await sends(at, { trees: trees(NAMED).by });
		crossed(at);
		const cuts = trees(undefined, { cut: 1 });

		const said = await lays(at, { trees: cuts.by });

		expect(said.lines).toMatchObject([
			{ kind: "ahead-laid", pass: 1, whole: true, trees: { cut: 1 } },
		]);
		expect(cuts.asks).toEqual([
			{ quest: QUEST, session: SESSION, from: LEFT, trees: NAMED },
		]);
	});

	it("are cut where the pass holds nothing of the scratch, and nothing is laid", async () => {
		const at = ends();
		await sends(at, { how: small, trees: trees(NAMED).by });
		crossed(at);

		const said = await lays(at, { trees: trees(undefined).by });

		expect(said).toEqual({
			lines: [
				{
					kind: "ahead-laid",
					session: SESSION,
					pass: 1,
					whole: false,
					files: 0,
					bytes: 0,
					stayed: [],
					bare: true,
					trees: { cut: 1 },
				},
			],
			code: 0,
		});
		expect(standsAt(at)).toEqual({ pass: 0, whole: false });
	});

	it("leave the pass laid where they can't be cut, and say why", async () => {
		const at = ends();
		await sends(at, { trees: trees(NAMED).by });
		crossed(at);
		const fails = trees(undefined, new Error("no room for a tree"));

		const said = await lays(at, { trees: fails.by });

		expect(said.code).toBe(0);
		expect(said.lines).toMatchObject([
			{ kind: "ahead-laid", whole: true, trees: { not: "no room for a tree" } },
		]);
		expect(standsAt(at)).toMatchObject({ pass: 1, whole: true });
	});

	it("are not asked cut where the pass wasn't laid", async () => {
		const at = ends();
		await sends(at, { trees: trees(NAMED).by });
		await landed(at, 1);
		wrote(at.scratch, "notes.md", "read twice\n");
		await sends(at, { trees: trees(NAMED).by });
		crossed(at);
		const cuts = trees(undefined);

		const said = await lays(at, { trees: cuts.by });

		expect(said.lines).toMatchObject([{ kind: "failed", wholeNext: true }]);
		expect(cuts.asks).toEqual([]);
	});
});

describe("an ask refused while another process holds the session's passes", () => {
	/** The session's passes on the machine it runs on, held by another. */
	const heldLeft = (at: Ends) =>
		packsHeld({ scratch: at.scratch, machine: LEFT, session: SESSION });

	/** The folder its passes are laid in at the landing, held by another. */
	const heldLanding = (at: Ends) =>
		folderHeld({
			scratch: join(at.landing, QUEST),
			from: LEFT,
			session: SESSION,
		});

	it.each([
		["a pass", heldLeft, (at: Ends) => sends(at)],
		["a pass kept as landed", heldLeft, (at: Ends) => landed(at, 1)],
		["a pass laid", heldLanding, (at: Ends) => lays(at)],
		["a landing dropped", heldLanding, (at: Ends) => drops(at)],
	])(
		"says %s is held, and is answered once it is let go",
		async (_, held, ask) => {
			const at = ends();
			await sends(at);
			crossed(at);
			const letGo = held(at);

			const refused = await ask(at);
			letGo?.();
			const again = await ask(at);

			expect(refused.code).toBe(1);
			expect(refused.lines).toMatchObject([{ kind: "failed", held: true }]);
			expect(again.code).toBe(0);
		},
	);

	it("says no ask is held that failed for another reason", async () => {
		const at = ends();

		const said = await landed(at, 1);

		expect(said.code).toBe(1);
		expect(said.lines[0]).not.toHaveProperty("held");
	});
});
