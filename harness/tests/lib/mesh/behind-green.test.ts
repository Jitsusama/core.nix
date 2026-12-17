/**
 * The count of machines whose node is more than an hour behind the
 * newest build a following machine runs.
 */
import { describe, expect, it } from "vitest";
import {
	behindOf,
	type Machine,
	renderBehind,
	type Stood,
} from "../../../lib/mesh/behind-green.ts";

const NOON = Date.parse("2026-12-16T12:00:00Z");
const MINUTE_MS = 60_000;
/** The commit times of an older build, one between and a newer, in seconds. */
const OLD = Date.parse("2026-12-15T09:00:00Z") / 1000;
const MID = Date.parse("2026-12-16T08:00:00Z") / 1000;
const NEW = Date.parse("2026-12-16T10:00:00Z") / 1000;

function made(name: string, revision: number | undefined, holds = 0): Machine {
	return { name, state: "ready", revision, madeBy: "skiff", holds };
}

/** A machine's word that it took its build so many minutes before noon. */
function took(machine: string, minutesAgo: number, commit = "c0ffee"): Stood {
	return {
		machine,
		commit: commit.padEnd(40, "0"),
		took: new Date(NOON - minutesAgo * MINUTE_MS).toISOString(),
	};
}

describe("the machines behind the newest build", () => {
	it("counts none where every machine runs it", () => {
		const count = behindOf({
			machines: [made("kestrel", NEW), made("osprey", NEW)],
			stood: [took("kestrel", 300), took("osprey", 290)],
			now: NOON,
		});

		expect(count.behind).toEqual([]);
		expect(count.onTheWay).toEqual([]);
		expect(count.newest).toMatchObject({
			on: 2,
			since: "2026-12-16T07:00:00Z",
		});
	});

	it("counts a machine on an older build once the newest was first taken over an hour before", () => {
		const count = behindOf({
			machines: [made("kestrel", NEW), made("osprey", OLD, 3)],
			stood: [took("kestrel", 61), took("osprey", 2000, "0ld")],
			now: NOON,
		});

		expect(count.behind).toEqual([
			{
				machine: "osprey",
				commit: "0ld".padEnd(40, "0"),
				built: "2026-12-15T09:00:00Z",
				holds: 3,
				made: true,
			},
		]);
		expect(count.onTheWay).toEqual([]);
	});

	it("holds a machine as on the way where it took its own build within the hour", () => {
		const count = behindOf({
			machines: [made("kestrel", NEW), made("osprey", OLD)],
			stood: [took("kestrel", 20), took("osprey", 60, "0ld")],
			now: NOON,
		});

		expect(count.behind).toEqual([]);
		expect(count.notTold).toEqual([]);
		expect(count.onTheWay.map((one) => one.machine)).toEqual(["osprey"]);
	});

	it("says as not told a machine that took its build long ago where every machine ahead took theirs within the hour", () => {
		const count = behindOf({
			machines: [made("kestrel", NEW), made("osprey", OLD), made("tern", OLD)],
			stood: [took("kestrel", 59), took("osprey", 2000, "0ld")],
			now: NOON,
		});

		expect(count.behind).toEqual([]);
		expect(count.onTheWay).toEqual([]);
		expect(count.notTold.map((one) => one.machine)).toEqual(["osprey", "tern"]);
	});

	it("counts a machine a build before the newest passed over an hour ago, however new the newest", () => {
		const count = behindOf({
			machines: [made("kestrel", NEW), made("tern", MID), made("osprey", OLD)],
			stood: [took("kestrel", 10), took("tern", 120)],
			now: NOON,
		});

		expect(count.behind.map((one) => one.machine)).toEqual(["osprey"]);
		expect(count.notTold.map((one) => one.machine)).toEqual(["tern"]);
	});

	it("goes by a build's commit time where no machine on it said when it took it, build by build", () => {
		const count = behindOf({
			machines: [made("kestrel", NEW), made("tern", MID), made("osprey", OLD)],
			stood: [took("kestrel", 10)],
			now: NOON,
		});

		expect(count.behind.map((one) => one.machine)).toEqual(["osprey"]);
		expect(count.notTold.map((one) => one.machine)).toEqual(["tern"]);
	});

	it("takes the list's word of a machine's last take where it didn't say how its take went", () => {
		const at = new Date(NOON - 90 * MINUTE_MS).toISOString();
		const count = behindOf({
			machines: [
				{
					...made("kestrel", NEW),
					taken: { kind: "mycelium", ended: "took", at },
				},
				made("osprey", OLD),
			],
			stood: [],
			now: NOON,
		});

		expect(count.newest?.since).toBe("2026-12-16T10:30:00Z");
		expect(count.behind.map((one) => one.machine)).toEqual(["osprey"]);
	});

	it("reads no time from a last take of another kind, or one that didn't end in a take", () => {
		const at = new Date(NOON - 5 * MINUTE_MS).toISOString();
		const count = behindOf({
			machines: [
				{
					...made("kestrel", NEW),
					taken: { kind: "harness", ended: "took", at },
				},
				{
					...made("tern", NEW),
					taken: { kind: "mycelium", ended: "refused", at },
				},
				made("osprey", OLD),
			],
			stood: [],
			now: NOON,
		});

		expect(count.newest?.since).toBeUndefined();
		expect(count.behind.map((one) => one.machine)).toEqual(["osprey"]);
	});

	it("goes by the earliest take of the newest build", () => {
		const count = behindOf({
			machines: [made("kestrel", NEW), made("tern", NEW), made("osprey", OLD)],
			stood: [took("kestrel", 20), took("tern", 90)],
			now: NOON,
		});

		expect(count.behind.map((one) => one.machine)).toEqual(["osprey"]);
	});

	it("goes by the build's commit time where no machine on it said when it took it", () => {
		const count = behindOf({
			machines: [made("kestrel", NEW), made("osprey", OLD)],
			stood: [],
			now: NOON,
		});

		expect(count.newest?.since).toBeUndefined();
		expect(count.behind.map((one) => one.machine)).toEqual(["osprey"]);
	});

	it("puts no made machine behind a machine nobody made", () => {
		const ahead = NEW + 3600;
		const count = behindOf({
			machines: [
				{ name: "skiff", state: "ready", revision: ahead },
				made("kestrel", NEW),
			],
			stood: [took("kestrel", 500)],
			now: NOON,
		});

		expect(count.behind).toEqual([]);
		expect(count.newest?.built).toBe("2026-12-16T10:00:00Z");
	});

	it("says a machine nobody made that is behind as one not made", () => {
		const count = behindOf({
			machines: [
				{ name: "skiff", state: "ready", revision: OLD, holds: 4 },
				made("kestrel", NEW),
			],
			stood: [took("kestrel", 500)],
			now: NOON,
		});

		expect(count.behind).toMatchObject([{ machine: "skiff", made: false }]);
	});

	it("lists the oldest build first", () => {
		const count = behindOf({
			machines: [
				made("kestrel", NEW),
				made("tern", OLD + 60),
				made("osprey", OLD),
			],
			stood: [took("kestrel", 500)],
			now: NOON,
		});

		expect(count.behind.map((one) => one.machine)).toEqual(["osprey", "tern"]);
	});

	it("reads only ready machines, and says which of those don't say their build", () => {
		const count = behindOf({
			machines: [
				made("kestrel", NEW),
				made("osprey", undefined),
				{ name: "tern", state: "unreachable", revision: OLD, madeBy: "skiff" },
			],
			stood: [took("kestrel", 500)],
			now: NOON,
		});

		expect(count).toMatchObject({
			read: 1,
			behind: [],
			unsaid: ["osprey"],
			unreached: 1,
		});
	});

	it("says a machine that took a build and went back from it", () => {
		const count = behindOf({
			machines: [made("kestrel", NEW)],
			stood: [{ ...took("kestrel", 500), wentBack: "/nix/store/bad-node" }],
			now: NOON,
		});

		expect(count.wentBack).toMatchObject([
			{ machine: "kestrel", wentBack: "/nix/store/bad-node" },
		]);
	});

	it("says a machine the list says pointed back from a node's build", () => {
		const count = behindOf({
			machines: [
				{
					...made("kestrel", NEW),
					taken: {
						kind: "mycelium",
						ended: "pointed back",
						path: "/nix/store/bad-node",
					},
				},
				{
					...made("tern", NEW),
					taken: {
						kind: "harness",
						ended: "pointed back",
						path: "/nix/store/bad-harness",
					},
				},
			],
			stood: [],
			now: NOON,
		});

		expect(count.wentBack).toMatchObject([
			{ machine: "kestrel", wentBack: "/nix/store/bad-node" },
		]);
	});

	it("has no newest build where no ready machine says one", () => {
		const count = behindOf({
			machines: [made("osprey", undefined)],
			stood: [],
			now: NOON,
		});

		expect(count.newest).toBeUndefined();
		expect(count.behind).toEqual([]);
	});
});

describe("the count as a report's section", () => {
	const count = behindOf({
		machines: [made("kestrel", NEW), made("osprey", OLD, 3)],
		stood: [took("kestrel", 90), took("osprey", 2000, "0ld")],
		now: NOON,
		green: "c0ffee".padEnd(40, "0"),
	});

	it("gives the number behind, the newest build's age and each machine behind", () => {
		const section = renderBehind(count);

		expect(section).toContain(
			"more than an hour behind: **1** of 2 that said, at 2026-12-16T12:00:00Z.",
		);
		expect(section).toContain(
			"The newest build is of c0ffee000000, on 1: first taken 2026-12-16T10:30:00Z, 90 minutes before.",
		);
		expect(section).toContain(
			"| osprey | 0ld000000000 | 2026-12-15T09:00:00Z | 3 |",
		);
	});

	it("says none where none is behind", () => {
		const section = renderBehind(
			behindOf({
				machines: [made("kestrel", NEW)],
				stood: [took("kestrel", 90)],
				now: NOON,
			}),
		);

		expect(section).toContain("more than an hour behind: **none** of 1");
		expect(section).not.toContain("| Machine |");
	});

	it("says apart, with its table, what one look can't tell", () => {
		const section = renderBehind(
			behindOf({
				machines: [made("kestrel", NEW), made("osprey", OLD, 3)],
				stood: [took("kestrel", 20), took("osprey", 2000, "0ld")],
				now: NOON,
			}),
		);

		expect(section).toContain("more than an hour behind: **none** of 2");
		expect(section).toContain(
			"Not told by one look, so not none: **1** on an older build",
		);
		expect(section).toContain(
			"| osprey | 0ld000000000 | 2026-12-15T09:00:00Z | 3 |",
		);
	});

	it("says whether green reads the newest build's commit", () => {
		expect(renderBehind(count)).toContain("Green reads the same commit.");
		expect(renderBehind({ ...count, green: "beef".padEnd(40, "0") })).toContain(
			"Green reads beef00000000: a later commit",
		);
	});

	it("says that no machine said its build", () => {
		const section = renderBehind(
			behindOf({
				machines: [{ name: "tern", state: "unreachable" }],
				stood: [],
				now: NOON,
			}),
		);

		expect(section).toContain("No ready machine said what its node runs");
		expect(section).toContain("1 weren't ready");
	});

	it("says what went back, what is too old to say and what wasn't reached", () => {
		const section = renderBehind(
			behindOf({
				machines: [
					made("kestrel", NEW),
					made("osprey", undefined),
					{ name: "tern", state: "unreachable" },
				],
				stood: [{ ...took("kestrel", 90), wentBack: "/nix/store/bad-node" }],
				now: NOON,
			}),
		);

		expect(section).toContain(
			"kestrel took a build and went back from it: /nix/store/bad-node.",
		);
		expect(section).toContain("Too old to say what they run: osprey.");
		expect(section).toContain("Not ready, so not read: 1.");
	});
});
