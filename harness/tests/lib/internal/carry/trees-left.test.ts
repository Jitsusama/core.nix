/**
 * The trees a carry was given and left where they stood, through real
 * git: the done file names each with why and the commit it stood at,
 * and the machine it lands on says them on, in its record, home and
 * to the session, taking the done file's word only as far as it is in
 * shape.
 *
 * On 16 December a session arrived without a tree it had held on no
 * branch, clean, and no line of its arrival said so: the carry had
 * said it where it left, on streams that end with the machine.
 */

import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	arrivalHomeOf,
	sayArrivalHome,
} from "../../../../lib/internal/carry/arrival-home.ts";
import { arrivingHere } from "../../../../lib/internal/carry/arriving-here.ts";
import { carryAway } from "../../../../lib/internal/carry/carry-away.ts";
import {
	doneFileOf,
	type Handover,
	readHandover,
} from "../../../../lib/internal/carry/handover.ts";
import {
	type TreesLeft,
	treesLeftIn,
} from "../../../../lib/internal/carry/trees-left.ts";
import { sessionAddress } from "../../../../lib/mesh/address.ts";
import { inboxOf, takeSteers } from "../../../../lib/mesh/steer.ts";
import { git } from "../../../support/git-fixture.ts";
import {
	arrivals,
	fakeClock,
	QUEST,
	SESSION,
	scratchOf,
} from "./support/arriving.ts";
import {
	bareOrigin,
	cloneAhead,
	detach,
	exec,
	folder,
	removeAll,
} from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

const { arriveAt } = arrivals(made);

const NO_BRANCH =
	"It is on no branch, so it isn't carried: a snapshot is cut again there when it is wanted, and anything changed in it stays here.";
const NO_ORIGIN =
	"It has no origin, so the other machine has nowhere to clone it from.";

/** A commit's name, whole, as no tree here stands at. */
const COMMIT = "1a2b3c4d5e6f7a8b9c0d1a2b3c4d5e6f7a8b9c0d";

/**
 * A session on kestrel holding `app` on a branch with work, and `lib`
 * as `shaped` leaves it, carried; answers the done file's folder, what
 * the done file says, and the commit `lib` stood at.
 */
async function carriedWith(shaped: (lib: string) => Promise<void>) {
	const origin = await bareOrigin(made);
	const home = folder(made, "kestrel");
	const app = await cloneAhead(origin, join(home, "src", "app"), "app");
	const lib = await cloneAhead(origin, join(home, "src", "lib"), "lib");
	const head = await git(lib, "rev-parse", "HEAD");
	await shaped(lib);
	const file = join(folder(made, "sessions"), `2026-11-07_${SESSION}.jsonl`);
	writeFileSync(file, `${JSON.stringify({ type: "session", id: SESSION })}\n`);
	const from = join(folder(made, "scratch"), QUEST, "handover", "kestrel");
	await carryAway({
		exec,
		into: from,
		home,
		quest: QUEST,
		session: { id: SESSION, cwd: app, file },
		trees: [app, lib],
	});
	const done = readHandover(doneFileOf(from, SESSION));
	return { from, done, head };
}

/** A done file that holds up, saying `treesLeft` of the trees it left. */
function saying(treesLeft: unknown): Handover {
	return {
		session: SESSION,
		quest: QUEST,
		cwd: "~",
		trees: [],
		treesLeft,
	};
}

/** What the machine hands an arrival of the session, and what it heard. */
function here() {
	const steers = folder(made, "steer");
	const warned: string[] = [];
	const handed = arrivingHere({
		session: SESSION,
		registry: folder(made, "registry"),
		steers,
		records: folder(made, "records"),
		room: undefined,
		say: () => {},
		warn: (line) => warned.push(line),
	});
	const told = () =>
		takeSteers(inboxOf(steers, sessionAddress(SESSION)), "1").steers.map(
			({ text }) => text,
		);
	return { handed, warned, told };
}

describe("the trees a carry leaves where they stood", () => {
	it("names one on no branch in the done file, with why and the commit it stood at", async () => {
		const { done, head } = await carriedWith(detach);

		expect(done?.trees.map((tree) => tree.path)).toEqual(["~/src/app"]);
		expect(done?.treesLeft).toEqual({
			trees: [{ path: "~/src/lib", why: NO_BRANCH, head }],
		});
	});

	it("names one refused for having no origin, with its commit", async () => {
		const { done, head } = await carriedWith(async (lib) => {
			await git(lib, "config", "--unset", "remote.origin.url");
		});

		expect(done?.treesLeft).toEqual({
			trees: [{ path: "~/src/lib", why: NO_ORIGIN, head }],
		});
	});

	it("names none that is gone from the machine, since nothing of it stays", async () => {
		const { done } = await carriedWith(async (lib) => {
			rmSync(lib, { recursive: true });
		});

		expect(done?.trees.map((tree) => tree.path)).toEqual(["~/src/app"]);
		expect(done).not.toHaveProperty("treesLeft");
	});

	it("says nothing of trees left where every tree went", async () => {
		const { done } = await carriedWith(async () => {});

		expect(done?.trees).toHaveLength(2);
		expect(done).not.toHaveProperty("treesLeft");
	});

	it("tells the arrival of each, for the session it was asked for", async () => {
		const { from, head } = await carriedWith(detach);
		const told: [TreesLeft, string][] = [];

		const { whole } = await arriveAt(
			folder(made, "osprey"),
			from,
			fakeClock(),
			[],
			{ treesLeft: (left, machine) => told.push([left, machine]) },
		);

		expect(whole, "a tree left fails no arrival").toBe(true);
		expect(told).toEqual([
			[{ trees: [{ path: "~/src/lib", why: NO_BRANCH, head }] }, "kestrel"],
		]);
		expect(scratchOf(from)).toContain(QUEST);
	});
});

describe("a done file's word of the trees it left, as an arrival takes it", () => {
	it("takes none where it says none, or says it in another shape", () => {
		expect(treesLeftIn(saying(undefined))).toBeUndefined();
		expect(treesLeftIn(saying("~/src/lib"))).toBeUndefined();
		expect(treesLeftIn(saying({ trees: "~/src/lib" }))).toBeUndefined();
		expect(treesLeftIn(saying({ trees: [] }))).toBeUndefined();
	});

	it("counts each tree out of shape, and takes a commit only where it is one", () => {
		const left = treesLeftIn(
			saying({
				trees: [
					{ path: "~/src/lib", why: NO_BRANCH, head: COMMIT },
					{ path: "~/src/web", why: NO_ORIGIN, head: "main; rm -rf ~" },
					{ path: "src/climbs", why: NO_ORIGIN },
					{ path: "~/../etc", why: NO_ORIGIN },
					{ path: "~/src/quiet" },
					"~/src/bare",
				],
				more: 2,
			}),
		);

		expect(left).toEqual({
			trees: [
				{ path: "~/src/lib", why: NO_BRANCH, head: COMMIT },
				{ path: "~/src/web", why: NO_ORIGIN },
			],
			more: 6,
		});
	});

	it("says each path and why on one line and cut, whatever the done file wrote", () => {
		const left = treesLeftIn(
			saying({
				trees: [
					{
						path: `~/src/a\nb${"c".repeat(900)}`,
						why: `first\nthen ${"long ".repeat(400)}`,
					},
				],
			}),
		);

		const [tree] = left?.trees ?? [];
		expect(tree?.path).not.toMatch(/\n/);
		expect(tree?.path.length).toBeLessThanOrEqual(203);
		expect(tree?.why).toMatch(/^first then long /);
		expect(tree?.why.length).toBeLessThanOrEqual(243);
	});

	it("names the first twelve and counts the rest, in what home has room to read", () => {
		const trees = Array.from({ length: 40 }, (_, at) => ({
			path: `~/src/${"p".repeat(190)}${at}`,
			why: "w".repeat(240),
			head: COMMIT,
		}));

		const left = treesLeftIn(saying({ trees }));

		expect(left?.trees).toHaveLength(12);
		expect(left?.more).toBe(28);
		expect(Buffer.byteLength(JSON.stringify(left))).toBeLessThan(8 * 1024);
	});
});

describe("what the machine says of the trees an arrival's carry left", () => {
	const LEFT: TreesLeft = {
		trees: [
			{ path: "~/src/lib", why: NO_BRANCH, head: COMMIT },
			{ path: "~/src/web", why: NO_ORIGIN },
		],
		more: 3,
	};

	it("says them where its lines go, keeps them for its record, and tells the session once its log is placed", () => {
		const { handed, warned, told } = here();

		handed.arriving.treesLeft?.(LEFT, "kestrel");
		handed.arriving.say({
			kind: "sessions",
			sessions: [{ id: SESSION, cwd: "/home/w" }],
		});
		handed.ended();

		expect(warned).toEqual([
			`its carry left 5 trees on kestrel, which holds them while it stands: ~/src/lib at ${COMMIT.slice(0, 12)} (${NO_BRANCH}); ~/src/web (${NO_ORIGIN}); and 3 more`,
		]);
		expect(handed.laid()).toEqual({ treesLeft: LEFT });
		const [steer, ...rest] = told();
		expect(rest).toEqual([]);
		expect(steer).toContain(
			"This session's carry left 5 trees on kestrel, the machine it came from: none of them is on this machine.",
		);
		expect(steer).toContain(`~/src/lib, at commit ${COMMIT}: ${NO_BRANCH}`);
		expect(steer).toContain(`~/src/web: ${NO_ORIGIN}`);
		expect(steer).toContain("And 3 more");
		expect(steer).toContain(`arrivals/${SESSION}.json`);
	});

	it("tells no session where its log wasn't placed, and still keeps them for the record", () => {
		const { handed, told } = here();

		handed.arriving.treesLeft?.(LEFT, "kestrel");
		handed.arriving.say({ kind: "sessions", sessions: [] });
		handed.ended();

		expect(told()).toEqual([]);
		expect(handed.laid()).toEqual({ treesLeft: LEFT });
	});

	it("says nothing of trees where the arrival was told of none", () => {
		const { handed, warned, told } = here();

		handed.arriving.say({
			kind: "sessions",
			sessions: [{ id: SESSION, cwd: "/home/w" }],
		});
		handed.ended();

		expect(warned).toEqual([]);
		expect(handed.laid()).toEqual({});
		expect(told()).toEqual([]);
	});

	it("goes home with a whole arrival's word", () => {
		const scratch = folder(made, "scratch");
		const at = "2026-12-16T07:01:00.000Z";

		sayArrivalHome(
			scratch,
			SESSION,
			{ at, whole: true, said: [], treesLeft: LEFT },
			[],
		);

		expect(
			JSON.parse(readFileSync(arrivalHomeOf(scratch, SESSION), "utf8")),
		).toEqual({ session: SESSION, at, whole: true, treesLeft: LEFT });
	});
});
