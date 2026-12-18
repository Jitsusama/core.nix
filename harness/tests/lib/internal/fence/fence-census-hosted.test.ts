/**
 * The fence's census over a host's conversations
 * (lib/internal/fence/fence-census-hosted.ts): each is judged by what
 * its commands' processes show and, running none, by what its host's
 * record says its own tools hold it to, never by the host's
 * environment. On 18 December the census on the person's own machine
 * said «18 live sessions: 0 proven fenced, 0 claimed, 18 unfenced»
 * with one of them fenced at each command: the fence is laid round
 * each command inside a host that asks none for itself.
 *
 * Apart from fence-census.test.ts, which may not grow, so it lays its
 * own few processes.
 */

import {
	mkdirSync,
	mkdtempSync,
	rmSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { sayBegun } from "../../../../lib/internal/fence/fence-begun.ts";
import {
	type CensusPlace,
	fenceCensus,
	stageCensus,
} from "../../../../lib/internal/fence/fence-census.ts";
import { censusText } from "../../../../lib/internal/fence/fence-census-text.ts";
import {
	joinEveryone,
	listForStage,
	STAGE_VARIABLE,
} from "../../../../lib/internal/fence/fence-stage.ts";
import { KEEPING_STUB } from "../../../../lib/internal/shell/kept.ts";
import type { FenceKind, Presence } from "../../../../lib/mesh/presence.ts";

const BOOT = "b0075eed-0000-4000-8000-000000000000";
const HZ = 100;
const UPTIME = 500;
/** The tick every long-running process here began at. */
const BEGAN = 1000;
const MACHINE = "mnt:[4026531841]";
const FENCED = "mnt:[4026532999]";
const HOME = "/home/someone";
const KEPT = "/state/shell-workflow/kept";
const BASH = "/nix/store/0000-bash-interactive-5.3/bin/bash";
const NOW = Date.parse("2026-12-18T10:00:00Z");
const BACKGROUND = "work-background";

const ONE = "11111111-1111-4111-8111-111111111111";
const TWO = "22222222-2222-4222-8222-222222222222";
const THREE = "33333333-3333-4333-8333-333333333333";
const FOUR = "44444444-4444-4444-8444-444444444444";

/** One process to lay out, as the census reads it. */
interface Laid {
	readonly pid: number;
	readonly parent: number;
	readonly name: string;
	readonly fenced?: boolean;
	readonly env?: Record<string, string>;
	readonly argv?: readonly string[];
	readonly exe?: string;
}

let root = "";
let proc = "";
let stage = "";
let hosts = "";
let begun = "";

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "fence-census-hosted-"));
	proc = join(root, "proc");
	stage = join(root, "stage");
	hosts = join(root, "hosts");
	begun = join(root, "begun");
	mkdirSync(join(proc, "sys/kernel/random"), { recursive: true });
	mkdirSync(stage);
	mkdirSync(hosts);
	writeFileSync(join(proc, "sys/kernel/random/boot_id"), `${BOOT}\n`);
	writeFileSync(join(proc, "uptime"), `${UPTIME}.00 9000.00\n`);
});

afterEach(() => {
	rmSync(root, { recursive: true, force: true });
});

/** Lay one process's folder out as Linux does, in the fence or not. */
function lay(process: Laid): void {
	const folder = join(proc, String(process.pid));
	mkdirSync(join(folder, "ns"), { recursive: true });
	const fields: Record<number, string> = {
		0: String(process.parent),
		18: String(BEGAN),
	};
	const rest = Array.from({ length: 20 }, (_, at) => fields[at] ?? "0");
	writeFileSync(
		join(folder, "stat"),
		`${process.pid} (${process.name}) S ${rest.join(" ")}\n`,
	);
	writeFileSync(
		join(folder, "status"),
		`Name:\t${process.name}\nNoNewPrivs:\t${process.fenced ? 1 : 0}\n`,
	);
	symlinkSync(process.fenced ? FENCED : MACHINE, join(folder, "ns/mnt"));
	if (process.exe !== undefined) symlinkSync(process.exe, join(folder, "exe"));
	// Its root: public keys alone in the fence, a private one outside it.
	const ssh = join(folder, "root", HOME, ".ssh");
	mkdirSync(ssh, { recursive: true });
	writeFileSync(join(ssh, "id_ed25519.pub"), "ssh-ed25519 AAAA\n");
	if (!process.fenced) writeFileSync(join(ssh, "id_ed25519"), "PRIVATE\n");
	const env = Object.entries(process.env ?? {}).map(([k, v]) => `${k}=${v}\0`);
	writeFileSync(join(folder, "environ"), env.join(""));
	writeFileSync(
		join(folder, "cmdline"),
		(process.argv ?? [process.name]).map((word) => `${word}\0`).join(""),
	);
}

/** A host's process at `pid`, with the environment it was started in. */
function host(pid: number, env: Record<string, string> = {}): void {
	lay({ pid, parent: 1, name: "node", env });
}

/**
 * One bash call of `session` under the host at `parent`, numbered from
 * `pid`: the keeper's shell, and under it the command, in bubblewrap's
 * mounts when `fenced`.
 */
function command(
	pid: number,
	parent: number,
	session: string,
	fenced: boolean,
): void {
	lay({
		pid,
		parent,
		name: "bash",
		env: { PI_BASH_KEEP: `${KEPT}/one`, PI_SESSION_ID: session },
		argv: ["bash", "-c", KEEPING_STUB],
		exe: BASH,
	});
	lay({
		pid: pid + 1,
		parent: pid,
		name: "sleep",
		fenced,
		env: { PI_SESSION_ID: session },
	});
}

/** The owner a presence and a host's record both name for `pid`. */
function ownerOf(pid: number) {
	return { pid, startedAt: 0, bootId: BOOT, startTicks: BEGAN };
}

/** A conversation's presence, held by the host at `pid` under `key`. */
function hosted(
	session: string,
	pid: number,
	more: Partial<Presence> & { readonly key?: string } = {},
): Presence {
	const { key = BACKGROUND, ...rest } = more;
	return {
		session,
		addresses: [session.slice(0, 6).toUpperCase()],
		groups: [],
		worksOn: "",
		owns: [],
		busy: false,
		at: "2026-12-18T09:00:00Z",
		owner: { ...ownerOf(pid), session, host: key },
		...rest,
	};
}

/**
 * The record the host at `pid` keeps, as `session-host.ts` writes it:
 * each conversation with the fence its tools told, or none named where
 * `undefined` is given.
 */
function record(
	pid: number,
	fences: Readonly<Record<string, FenceKind | undefined>>,
	more: { readonly key?: string; readonly startTicks?: number } = {},
): void {
	const owner = { ...ownerOf(pid), startTicks: more.startTicks ?? BEGAN };
	const sessions = Object.entries(fences).map(([id, fence]) => ({
		id,
		state: "idle",
		since: "2026-12-18T09:00:00Z",
		...(fence === undefined ? {} : { fence }),
	}));
	const path = join(hosts, `${pid}-${owner.startTicks}.json`);
	mkdirSync(dirname(path), { recursive: true });
	writeFileSync(
		path,
		JSON.stringify({ key: more.key ?? BACKGROUND, owner, sessions }),
	);
}

/** The place the census reads, over the presences given. */
function place(
	presences: readonly Presence[],
	sightings: Readonly<Record<string, number>> = {},
): CensusPlace {
	return {
		proc,
		presences,
		stage,
		hosts,
		begun,
		ticksPerSecond: HZ,
		home: HOME,
		kept: KEPT,
		sightings,
		now: NOW,
		hidden: [],
	};
}

/** Each row's verdict and its why. */
function verdicts(presences: readonly Presence[]): (string | undefined)[][] {
	return fenceCensus(place(presences)).rows.map((row) => [row.judged, row.why]);
}

describe("the fence's census over a host's conversations", () => {
	// The count at home: the host asks nothing for itself, and the stage
	// had not taken it, so every conversation read as unfenced.
	it("counts an idle conversation by its host's record, as claimed where it names a fence", () => {
		host(500);
		record(500, { [ONE]: "fence", [TWO]: "none", [THREE]: "strict" });
		const census = fenceCensus(
			place(
				[
					hosted(ONE, 500, { fence: "fence" }),
					hosted(TWO, 500, { fence: "none" }),
					hosted(THREE, 500, { fence: "strict" }),
				],
				{ [ONE]: NOW - 1000 },
			),
		);
		expect(census.rows.map((row) => [row.judged, row.why])).toEqual([
			["claimed", "no command running; its host's record says fence"],
			["unfenced", "its host's record says its commands run as they are"],
			["claimed", "no command running; its host's record says strict"],
		]);
		expect(censusText(census).split("\n")).toEqual([
			"3 live sessions: 0 proven fenced, 2 claimed, 1 unfenced",
			"unfenced  222222: its host's record says its commands run as they are",
			"claimed  111111: no command running; its host's record says fence; seen fenced within the hour",
			"claimed  333333: no command running; its host's record says strict; not seen fenced in the last 24 hours",
			"",
		]);
	});

	it("never reads its host's own environment as a conversation's", () => {
		// A host whose own environment asks the fence by name, on a stage
		// every agent's pi has joined, holds a conversation that runs none.
		host(500, { PI_SANDBOX: "fence", PI_FENCE_DECLARED: "1" });
		joinEveryone("test", stage);
		record(500, { [ONE]: "none" });
		// And one whose own environment sets it off holds a fenced one.
		host(600, { PI_SANDBOX: "off" });
		record(600, { [TWO]: "fence" });
		expect(
			verdicts([hosted(ONE, 500), hosted(TWO, 600, { fence: "fence" })]).map(
				([judged]) => judged,
			),
		).toEqual(["unfenced", "claimed"]);
	});

	it("proves a conversation by its command in the fence, whatever its record says", () => {
		host(500);
		record(500, { [ONE]: undefined, [TWO]: "fence" });
		command(510, 500, ONE, true);
		command(520, 500, TWO, false);
		expect(
			verdicts([hosted(ONE, 500), hosted(TWO, 500, { fence: "fence" })]),
		).toEqual([
			["proven", "its commands run fenced"],
			["unfenced", "a command runs unfenced: sleep, pid 521"],
		]);
	});

	it("names a conversation begun with none with its why, idle or running", () => {
		host(500);
		record(500, { [ONE]: "none", [TWO]: "none" });
		command(520, 500, TWO, false);
		sayBegun(ONE, { fence: "none", why: "gcloud as the person" }, begun);
		sayBegun(
			TWO,
			{ fence: "none", why: "drives the browser", by: "TERN01" },
			begun,
		);
		const census = fenceCensus(place([hosted(ONE, 500), hosted(TWO, 500)]));
		expect(census.rows.map((row) => row.none)).toEqual([
			"gcloud as the person",
			"drives the browser (TERN01)",
		]);
		expect(censusText(census).split("\n").slice(1, 3)).toEqual([
			"unfenced  111111: its host's record says its commands run as they are; its starter began it with none: gcloud as the person",
			"unfenced  222222: a command runs unfenced: sleep, pid 521; its starter began it with none: drives the browser (TERN01)",
		]);
	});

	it("counts one as unfenced where the record names no fence for it or can't be read", () => {
		host(500);
		// Its runner's shell and file guard haven't both told one yet.
		record(500, { [ONE]: undefined });
		host(600);
		// The record of a host long gone that had the same pid names it
		// fenced: only the live host's own file is read.
		record(600, { [THREE]: "fence" }, { startTicks: 7 });
		host(700);
		// A record under another host's key at the live one's path.
		record(700, { [FOUR]: "fence" }, { key: "work-attended" });
		expect(
			verdicts([
				hosted(ONE, 500, { fence: "fence" }),
				hosted(TWO, 500),
				hosted(THREE, 600, { fence: "fence" }),
				hosted(FOUR, 700, { fence: "strict" }),
			]),
		).toEqual([
			[
				"unfenced",
				"no command running, and its host's record names no fence for it",
			],
			[
				"unfenced",
				"no command running, and its host's record names no fence for it",
			],
			[
				"unfenced",
				"no command running, and its host's record can't be read; its presence says fence",
			],
			[
				"unfenced",
				"no command running, and its host's record can't be read; its presence says strict",
			],
		]);
	});

	it("says where its presence and its host's record differ", () => {
		host(500);
		record(500, { [ONE]: "none", [TWO]: "fence", [THREE]: undefined });
		const census = fenceCensus(
			place([
				hosted(ONE, 500, { fence: "fence" }),
				hosted(TWO, 500),
				hosted(THREE, 500, { fence: "fence" }),
			]),
		);
		expect(census.rows.map((row) => row.differs)).toEqual([
			"its presence says fence, its host's record says none",
			"its presence says none, its host's record says fence",
			"its presence says fence, its host's record names no fence for it",
		]);
	});

	describe("narrowed to the stage", () => {
		it("leaves out an unfenced conversation by its own host's kind, and takes a fenced one", () => {
			host(500);
			record(500, { [ONE]: "none", [TWO]: "fence" }, { key: "work-attended" });
			host(600);
			record(600, { [THREE]: "none" });
			const census = fenceCensus(
				place([
					hosted(ONE, 500, { key: "work-attended" }),
					hosted(TWO, 500, { key: "work-attended", fence: "fence" }),
					hosted(THREE, 600),
				]),
			);
			expect(census.rows.map((row) => [row.judged, row.outside])).toEqual([
				["unfenced", "attended"],
				["claimed", undefined],
				["unfenced", "later"],
			]);
			joinEveryone("test", stage);
			expect(
				stageCensus(fenceCensus(place([hosted(THREE, 600)]))).rows.map(
					(row) => row.judged,
				),
				"taken once every agent's pi joins, so judged",
			).toEqual(["unfenced"]);
		});

		it("takes no conversation by a listing its host's own environment names", () => {
			// The host itself was started as a listed spawn, and by a
			// command line naming a listed session: neither is its
			// conversation's.
			const token = FOUR;
			listForStage(token, "test", stage);
			listForStage(TWO, "test", stage);
			lay({
				pid: 500,
				parent: 1,
				name: "node",
				env: { [STAGE_VARIABLE]: token },
				argv: ["node", "pi-host", "--session-id", TWO],
			});
			record(500, { [ONE]: "none" });
			expect(
				fenceCensus(place([hosted(ONE, 500)])).rows.map((row) => row.outside),
			).toEqual(["later"]);
		});

		it("takes a conversation listed by its own id", () => {
			host(500);
			record(500, { [ONE]: "none" });
			listForStage(ONE, "test", stage);
			expect(
				fenceCensus(place([hosted(ONE, 500)])).rows.map((row) => [
					row.judged,
					row.outside,
				]),
			).toEqual([["unfenced", undefined]]);
		});
	});

	// A pi of its own is read to the letter as before: by its own
	// environment, whatever a record at its pid's path says.
	it("reads a pi no host holds by its own environment, never by a record", () => {
		lay({ pid: 100, parent: 1, name: "node", env: {} });
		record(100, { [ONE]: "fence" });
		const plain: Presence = {
			...hosted(ONE, 100, { fence: "fence" }),
			owner: ownerOf(100),
		};
		const census = fenceCensus(place([plain]));
		expect(census.rows.map((row) => [row.judged, row.why])).toEqual([
			["unfenced", "its environment runs commands as they are"],
		]);
		expect(census.rows[0]?.differs).toBe(
			"its presence says fence, its environment asks none",
		);
	});
});
