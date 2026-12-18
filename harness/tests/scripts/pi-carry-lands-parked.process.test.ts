/**
 * `pi-carry arrive --parked` as a node's hold runs it: the script as
 * it stands, on a session a real `pi-carry --to --parked` packed where
 * it lay parked, against a stand-in for the node's worker socket and a
 * stand-in `pi` on its path. What each step judges is held beside its
 * code (`tests/lib/internal/carry/parked-*.test.ts`); this holds that
 * the form is wired to them: it parks with no pi started and exits as
 * a park does; where a step is refused it starts the session's pi
 * itself, in the folder and under the fence it arrived with, or,
 * asked `--say`, starts none and says both for a launcher to start it;
 * and it starts nothing where the arrival wasn't whole.
 */

import {
	appendFileSync,
	chmodSync,
	existsSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	realpathSync,
	rmSync,
	statSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	readWarmingCarry,
	type WarmingCarry,
	warmingCarryFile,
	writeWarmingCarry,
} from "../../lib/internal/cache/warming-carry.ts";
import { landedRecordOf } from "../../lib/internal/carry/parked-here.ts";
import { thisMachine } from "../../lib/internal/machine/machine.ts";
import { PARKED_EXIT, readParked } from "../../lib/internal/session/park.ts";
import { markParked } from "../../lib/internal/session/park-marker.ts";
import { keepWill, type Will, willOf } from "../../lib/mesh/own-wake.ts";
import { PRESENCE_KEPT } from "../../lib/mesh/worker-presences.ts";
import {
	bareOrigin,
	cloneAt,
	folder,
	removeAll,
} from "../lib/internal/carry/support/machines.ts";
import {
	type Answer,
	dir,
	node,
	useStandInNode,
} from "../support/worker-node.ts";
import {
	leavingAndArriving,
	linesOf,
	piCarry,
	piCarrySaid,
} from "./support/carry-machines.ts";

const QUEST = "QEST-20261218-LANDPK";
const SESSION = "01a19111-lands-parked";
const ELSEWHERE = "elsewhere-machine";
const LOG = `2026-11-07T20-00-00-000Z_${SESSION}.jsonl`;
/** What the stand-in pi exits with, so its end is told from pi-carry's own. */
const PI_ENDED = 7;

const made: string[] = [];
afterEach(() => removeAll(made));

/** A machine's harness state folder. */
const stateOf = (home: string): string =>
	join(home, ".local", "state", "pi", "agentic-harness.pi");

const parkOf = (home: string): string => join(stateOf(home), "park-workflow");

/** Where a machine keeps the wills of its parked sessions (lib/mesh/own-flow.ts). */
const fallowOf = (home: string): string => join(stateOf(home), "fallow");

const warmingOf = (home: string): string =>
	join(stateOf(home), "compaction-workflow", "warming");

/** The budget the session's requests drew on where it left. */
const BUDGET = "team-budget";

/**
 * Where the live sessions of a machine that draw on `drawsOn`, its
 * default where that is null, say they look for parked neighbours to
 * warm (lib/internal/cache/neighbours.ts).
 */
const lookersOf = (home: string, drawsOn: string | null = BUDGET): string =>
	join(
		stateOf(home),
		"compaction-workflow",
		"warming-neighbours",
		drawsOn ?? "_default",
	);

/** The cache carry the session left with, warmed twice while it was parked. */
const CARRY: WarmingCarry = {
	sessionId: SESSION,
	payload: { messages: [{ role: "user", content: "go on" }] },
	headers: {},
	provider: "anthropic",
	modelId: "claude-opus-5-5",
	at: Date.parse("2026-12-18T13:00:00.000Z"),
	refreshedAt: Date.parse("2026-12-18T14:30:00.000Z"),
	warms: 2,
	drawsOn: BUDGET,
};

/**
 * A session packed where it lay parked on the machine it leaves, its
 * log keeping the presence it last said there and its cache carry
 * beside it, drawing on `drawsOn`, with `will` kept where it is to
 * wake at a time; and the machine it arrives on,
 * where a live session draws on the budget of that name, or on that
 * machine's default, and looks, with a stand-in `pi` first
 * on its path that writes the words it was started with, the folder
 * it was started in, what `PI_SANDBOX` it was given and the hypha it
 * was told to load, and ends {@link PI_ENDED}.
 */
async function packedParked(drawsOn: string | null = BUDGET, will?: Will) {
	const { cache, from, to } = await leavingAndArriving(made, QUEST, SESSION);
	const tree = join(from.home, "src", "app");
	const log = join(from.home, ".pi", "agent", "sessions", "--src-app--", LOG);
	appendFileSync(
		log,
		`${JSON.stringify({
			type: "custom",
			customType: PRESENCE_KEPT,
			data: {
				presence: {
					session: SESSION,
					addresses: ["PARKD1"],
					groups: ["#harness"],
					worksOn: "resting until a word comes",
					owns: [],
					busy: false,
					at: "2026-12-18T14:00:00.000Z",
					state: "parked",
				},
				at: "2026-12-18T14:00:01.000Z",
				machine: thisMachine(),
			},
		})}\n`,
	);
	markParked(
		{
			session: SESSION,
			sessionFile: log,
			cwd: tree,
			addresses: ["PARKD1"],
			quest: QUEST,
			parkedAt: "2026-12-18T14:00:00.000Z",
			afterMs: 1_800_000,
			pid: 4242,
			wake: join(parkOf(from.home), "wakes", `${SESSION}.wake`),
		},
		parkOf(from.home),
	);
	writeWarmingCarry(warmingOf(from.home), { ...CARRY, drawsOn });
	if (will !== undefined) keepWill(fallowOf(from.home), will);
	const packed = await piCarry(
		from.env,
		QUEST,
		"--to",
		ELSEWHERE,
		"--session",
		SESSION,
		"--parked",
	);
	expect(packed.code, JSON.stringify(packed.lines)).toBe(0);

	const bin = folder(made, "bin");
	const started = join(bin, "started-with");
	writeFileSync(
		join(bin, "pi"),
		`#!/bin/sh\nprintf '%s\\n' "$@" > "${started}"\nprintf '%s\\n' "$(pwd -P)" "\${PI_SANDBOX-unset}" "\${QUEST_WORKFLOW_AUTOLOAD_ID-unset}" > "${started}-in"\nexit ${PI_ENDED}\n`,
	);
	chmodSync(join(bin, "pi"), 0o755);
	const lookers = lookersOf(to.home, drawsOn);
	mkdirSync(lookers, { recursive: true });
	writeFileSync(join(lookers, "01a19111-a-live-neighbour"), "");
	const env = { ...to.env, PATH: `${bin}:${to.env.PATH}` };
	/** The words the stand-in pi was started with, or nothing where it never was. */
	const piStartedWith = (): string[] | undefined =>
		existsSync(started)
			? readFileSync(started, "utf8").split("\n").filter(Boolean)
			: undefined;
	/** The folder the stand-in pi was started in, its `PI_SANDBOX` and the hypha it was told. */
	const piStartedIn = (): string[] =>
		readFileSync(`${started}-in`, "utf8").split("\n").filter(Boolean);
	/** What `pi-carry where` and `pi-carry fence` answer of the session here. */
	const arrivedWith = async (): Promise<string[]> => {
		const said: string[] = [];
		for (const verb of ["where", "fence"]) {
			const words = [QUEST, "--from", thisMachine(), "--session", SESSION];
			said.push((await piCarrySaid(env, verb, ...words)).stdout.trimEnd());
		}
		return said;
	};
	/** How the landing ended, as it keeps it beside the arrival's record. */
	const landedRecord = (): unknown =>
		JSON.parse(
			readFileSync(
				landedRecordOf(
					join(cache, "pi", "agentic-harness.pi", "quest-workspace", QUEST),
					SESSION,
				),
				"utf8",
			),
		);
	return {
		home: to.home,
		env,
		piStartedWith,
		piStartedIn,
		arrivedWith,
		landedRecord,
	};
}

/** Who a node says carried the session, and why, as it starts the arrival. */
const CARRIED_BY = `node@${thisMachine()}`;
const CARRIED_FOR = "its machine is let go";

/** What a worker machine's launcher adds, to start the session's pi itself. */
const LAUNCHER_ASKS = ["--say", "where,fence"];

/**
 * Runs the parked arrival under `env`, with what a launcher adds
 * where one runs it, answering its code and what it said: every line
 * as it was printed, and those that are pi-carry's own as read.
 */
async function arrivesParked(env: NodeJS.ProcessEnv, ...adds: string[]) {
	const ran = await piCarrySaid(
		env,
		"arrive",
		QUEST,
		"--from",
		thisMachine(),
		"--session",
		SESSION,
		`--by=${CARRIED_BY}`,
		`--why=${CARRIED_FOR}`,
		"--parked",
		...adds,
	);
	const printed = ran.stdout.split("\n").filter((line) => line !== "");
	const lines = linesOf(
		printed.filter((line) => line.startsWith("{")).join("\n"),
	);
	return { code: ran.code, printed, lines, stderr: ran.stderr };
}

/** The nine words a node starts a parked arrival's hold with. */
const HELD = {
	Ok: {
		HeldOwn: {
			id: "hold-7",
			command: [
				"sh",
				"-c",
				'exec pi-carry arrive "$1" --from "$2" --session "$3" --by="$4" --why="$5" --parked',
				"pi-carry",
				QUEST,
				thisMachine(),
				SESSION,
				CARRIED_BY,
				CARRIED_FOR,
			],
		},
	},
};

/**
 * A node that takes each ask of a landing but those `refusing` names,
 * saying `more` of the hold with what it was started with.
 */
const nodeTaking =
	(
		refusing: Record<string, string> = {},
		more: Record<string, unknown> = {},
	): Answer =>
	(asked) => {
		const [ask = ""] = Object.keys(asked);
		const refused = refusing[ask];
		if (refused !== undefined) return [JSON.stringify({ Err: refused })];
		if (ask === "HeldOwn") {
			const held = { ...HELD.Ok.HeldOwn, ...more };
			return [JSON.stringify({ Ok: { HeldOwn: held } })];
		}
		if (ask === "Presence") return ['{"Ok":"Present"}'];
		if (ask === "AgainOwn") return ['{"Ok":{"Named":{"held":"hold-7"}}}'];
		if (ask === "UnnameOwn") return ['{"Ok":{"Unnamed":{"held":"hold-7"}}}'];
		if (ask === "ParkOwn") return ['{"Ok":"Parked"}'];
		return ['{"Err":"not asked of a worker"}'];
	};

describe("pi-carry arrive --parked, run as a node's hold runs it", () => {
	useStandInNode();
	const socket = () => join(dir, "worker.sock");
	/**
	 * What a worker machine gives the run: its node's socket, and its
	 * launcher's word that it keeps a session's record across a start
	 * and begins a carried one where it arrived. A worker machine that
	 * runs this lays those words in a file read before these, so there
	 * the cases stand on what that machine's own launcher says.
	 */
	const onWorker = (env: NodeJS.ProcessEnv): NodeJS.ProcessEnv => ({
		...env,
		MYCELIUM_WORKER_SOCKET: socket(),
		PI_ROOM_KEEPS_SESSIONS: "1",
		PI_ROOM_BEGINS_CARRIED: "1",
	});

	it("lands the session parked with no pi started, and exits as a park does", {
		timeout: 60_000,
	}, async () => {
		const one = await packedParked();
		const heard = await node(nodeTaking());

		const ran = await arrivesParked(onWorker(one.env), ...LAUNCHER_ASKS);

		expect(ran.code, ran.stderr).toBe(PARKED_EXIT);
		expect(one.piStartedWith(), "no pi was started").toBeUndefined();
		expect(
			ran.printed.at(-1)?.startsWith("{"),
			"no folder or fence is said after it, since nothing starts there",
		).toBe(true);
		expect(
			ran.printed.at(-1),
			"a line its launcher tells a park by without reading it whole",
		).toMatch(/^\{"kind":"landed",.*"parked":true/);
		expect(ran.lines.at(-1), "its last line says how it landed").toEqual({
			kind: "landed",
			session: SESSION,
			from: thisMachine(),
			parked: true,
			carry: true,
			warms: 0,
			ms: expect.any(Number),
		});
		const tree = realpathSync(join(one.home, "src", "app"));
		const placed = join(one.home, ".pi", "agent", "sessions");
		const [logFolder = ""] = readdirSync(placed);
		expect(readParked(SESSION, parkOf(one.home)), "its park's marker").toEqual({
			session: SESSION,
			sessionFile: join(placed, logFolder, LOG),
			cwd: tree,
			addresses: ["PARKD1"],
			quest: QUEST,
			parkedAt: "2026-12-18T14:00:00.000Z",
			afterMs: 1_800_000,
			pid: expect.any(Number),
			wake: "",
			boot: expect.any(String),
		});
		expect(
			heard.connections.map((on) => on.said),
			"its node was asked in the order a park can be taken back in",
		).toEqual([
			[{ HeldOwn: {} }],
			[
				{
					Presence: {
						presence: {
							session: SESSION,
							addresses: ["PARKD1"],
							groups: ["#harness"],
							worksOn: "resting until a word comes",
							owns: [],
							busy: false,
							state: "parked",
							cwd: tree,
							at: expect.any(String),
						},
					},
				},
			],
			[{ AgainOwn: { command: ["pi", "--session", SESSION], at_once: false } }],
			[{ ParkOwn: {} }],
		]);
		const carry = readWarmingCarry(warmingOf(one.home), SESSION);
		expect(
			{ warms: carry?.warms, refreshedAt: carry?.refreshedAt },
			"its cache carry lies here as it lay there",
		).toEqual({ warms: 2, refreshedAt: CARRY.refreshedAt });
		expect(
			statSync(warmingCarryFile(warmingOf(one.home), SESSION)).mtimeMs,
			"timed at its last refresh",
		).toBe(CARRY.refreshedAt);
		expect(one.landedRecord(), "and how it landed is kept").toMatchObject({
			kind: "landed",
			session: SESSION,
			parked: true,
		});
	});

	it("lands it parked with no carry laid where no live session here draws on its budget", {
		timeout: 60_000,
	}, async () => {
		const one = await packedParked();
		rmSync(lookersOf(one.home), { recursive: true });
		await node(nodeTaking());

		const ran = await arrivesParked(onWorker(one.env), ...LAUNCHER_ASKS);

		expect(ran.code, ran.stderr).toBe(PARKED_EXIT);
		expect(
			ran.lines.at(-1),
			"its line names the machine it left, and why nothing warms it here",
		).toMatchObject({
			kind: "landed",
			from: thisMachine(),
			parked: true,
			carry: false,
			warm: "none here draws on it",
		});
		expect(readWarmingCarry(warmingOf(one.home), SESSION)).toBeNull();
	});

	// Woken by its node at its time, it learns it was so woken from
	// its own will, which is kept here as its park kept it there.
	it("keeps the will a timed wake travelled with, and parks its hold until that time", {
		timeout: 60_000,
	}, async () => {
		const will: Will = {
			session: SESSION,
			cell: "PARKD1",
			since: Date.parse("2026-12-18T13:59:00.000Z"),
			wakes_at: new Date(Date.now() + 2 * 60 * 60_000).toISOString(),
		};
		const one = await packedParked(BUDGET, will);
		const heard = await node(nodeTaking());

		const ran = await arrivesParked(onWorker(one.env), ...LAUNCHER_ASKS);

		expect(ran.code, ran.stderr).toBe(PARKED_EXIT);
		expect(ran.lines.at(-1)).toMatchObject({
			parked: true,
			until: will.wakes_at,
		});
		expect(willOf(fallowOf(one.home), SESSION)).toEqual(will);
		expect(heard.connections.at(-1)?.said).toEqual([
			{ ParkOwn: { wakes_at: will.wakes_at } },
		]);
	});

	// Two machines' defaults are one budget only between two worker
	// machines of one maker, which the landing takes from its node alone.
	it("lays a carry drawn on its machine's default where its node says the machine it left was made by the one that made this", {
		timeout: 60_000,
	}, async () => {
		const one = await packedParked(null);
		await node(nodeTaking({}, { from_made_alike: true }));

		const ran = await arrivesParked(onWorker(one.env), ...LAUNCHER_ASKS);

		expect(ran.code, ran.stderr).toBe(PARKED_EXIT);
		expect(ran.lines.at(-1)).toMatchObject({ parked: true, carry: true });
		expect(
			readWarmingCarry(warmingOf(one.home), SESSION)?.drawsOn,
			"a neighbour on this machine's default warms it on",
		).toBeNull();
	});

	it("lays no carry drawn on its machine's default where its node doesn't say so, whatever looks here", {
		timeout: 60_000,
	}, async () => {
		const one = await packedParked(null);
		await node(nodeTaking());

		const ran = await arrivesParked(onWorker(one.env), ...LAUNCHER_ASKS);

		expect(ran.code, ran.stderr).toBe(PARKED_EXIT);
		expect(ran.lines.at(-1)).toMatchObject({
			parked: true,
			carry: false,
			warm: "not one maker's rooms",
		});
		expect(readWarmingCarry(warmingOf(one.home), SESSION)).toBeNull();
	});

	it("lands it awake where its arrival is started again after it landed parked, since that start is its wake", {
		timeout: 90_000,
	}, async () => {
		const one = await packedParked();
		const heard = await node(nodeTaking());
		const first = await arrivesParked(onWorker(one.env), ...LAUNCHER_ASKS);
		expect(first.code, first.stderr).toBe(PARKED_EXIT);

		const ran = await arrivesParked(onWorker(one.env), ...LAUNCHER_ASKS);

		expect(ran.code, ran.stderr).toBe(0);
		expect(ran.lines.at(-1)).toMatchObject({
			kind: "landed",
			parked: false,
			step: "again",
		});
		expect(
			ran.printed.slice(-2),
			"its launcher is told what to start its pi with",
		).toEqual(await one.arrivedWith());
		expect(
			heard.connections.flatMap((on) => on.said),
			"its node is asked nothing the second time",
		).toEqual([
			{ HeldOwn: expect.anything() },
			{ Presence: expect.anything() },
			{ AgainOwn: expect.anything() },
			{ ParkOwn: expect.anything() },
		]);
		expect(
			readParked(SESSION, parkOf(one.home))?.parkedAt,
			"the marker its pi wakes by still stands",
		).toBe("2026-12-18T14:00:00.000Z");
	});

	it("starts the session's pi in its place where its node refuses a step, having taken back what it laid", {
		timeout: 60_000,
	}, async () => {
		const one = await packedParked();
		const heard = await node(
			nodeTaking({ ParkOwn: "tern: a line waits for this hold" }),
		);

		const ran = await arrivesParked(onWorker(one.env));

		expect(ran.code, "it ends as the pi it became ended").toBe(PI_ENDED);
		expect(one.piStartedWith(), "the session's own pi").toEqual([
			"--session",
			SESSION,
		]);
		const [where = "", fence] = await one.arrivedWith();
		expect(
			one.piStartedIn(),
			"in the folder it arrived in, under the fence it left under, told its hypha to load",
		).toEqual([realpathSync(where), fence, QUEST]);
		expect(where, "which is its tree here").toBe(join(one.home, "src", "app"));
		expect(ran.lines.at(-1)).toEqual({
			kind: "landed",
			session: SESSION,
			from: thisMachine(),
			parked: false,
			step: "park",
			why: "Its node didn't mark its hold parked: tern: a line waits for this hold.",
			ms: expect.any(Number),
		});
		expect(
			readParked(SESSION, parkOf(one.home)),
			"nothing says the session is parked",
		).toBeUndefined();
		expect(
			heard.connections.map(
				(on) => JSON.stringify(on.said).slice(3).split('"')[0],
			),
			"and a wake of the hold starts nothing of its own",
		).toEqual(["HeldOwn", "Presence", "AgainOwn", "ParkOwn", "UnnameOwn"]);
		expect(
			readWarmingCarry(warmingOf(one.home), SESSION)?.warms,
			"its cache carry stays, for its pi to take up",
		).toBe(2);
	});

	it("starts no pi where a launcher asked what to start it with, and says that last", {
		timeout: 60_000,
	}, async () => {
		const one = await packedParked();
		await node(nodeTaking({ ParkOwn: "tern: a line waits for this hold" }));

		const ran = await arrivesParked(onWorker(one.env), ...LAUNCHER_ASKS);

		expect(ran.code, ran.stderr).toBe(0);
		expect(one.piStartedWith(), "its launcher starts it").toBeUndefined();
		expect(
			ran.printed.slice(-2),
			"its last two lines, as any arrival asked the same says them",
		).toEqual(await one.arrivedWith());
		expect(
			JSON.parse(ran.printed.at(-3) ?? "{}"),
			"after how it landed",
		).toMatchObject({ kind: "landed", parked: false, step: "park" });
		expect(readParked(SESSION, parkOf(one.home))).toBeUndefined();
	});

	it("starts the session's pi where no node is named, and keeps why beside the arrival's record", {
		timeout: 60_000,
	}, async () => {
		const one = await packedParked();

		const ran = await arrivesParked(one.env);

		expect(ran.code, ran.stderr).toBe(PI_ENDED);
		expect(one.piStartedWith()).toEqual(["--session", SESSION]);
		expect(
			one.landedRecord(),
			"a session found awake after a move is read back from here",
		).toEqual({
			at: expect.any(String),
			from: thisMachine(),
			kind: "landed",
			session: SESSION,
			parked: false,
			step: "hold",
			why: "This machine names no worker socket, so no node here keeps its hold.",
			ms: expect.any(Number),
		});
	});

	it("starts nothing, and exits 1, where the arrival wasn't whole", {
		timeout: 60_000,
	}, async () => {
		const one = await packedParked();
		// Another repository where its tree goes, which an arrival refuses.
		mkdirSync(join(one.home, "src"), { recursive: true });
		await cloneAt(await bareOrigin(made), join(one.home, "src", "app"));
		const heard = await node(nodeTaking());

		const ran = await arrivesParked(onWorker(one.env));

		expect(ran.code, JSON.stringify(ran.lines)).toBe(1);
		expect(one.piStartedWith(), "no pi").toBeUndefined();
		expect(heard.connections, "its node is asked nothing").toEqual([]);
		expect(
			ran.lines.filter((line) => JSON.stringify(line).includes('"landed"')),
			"and no landing is said",
		).toEqual([]);
		expect(readParked(SESSION, parkOf(one.home))).toBeUndefined();
	});
});
