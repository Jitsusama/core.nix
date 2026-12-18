/**
 * pi-carry lays, run as it stands: a session's pi asks it, off its
 * own thread, to lay the archive of a scratch that landed after the
 * session started without it, and a hand asks it once what kept an
 * archive is mended, and the machine's node asks it as the last
 * part of a scratch lands. What it prints and exits with is all any
 * of them reads of it.
 */

import {
	appendFileSync,
	existsSync,
	lstatSync,
	mkdirSync,
	readFileSync,
	rmSync,
	statSync,
	symlinkSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { setTimeout as later } from "node:timers/promises";
import { afterEach, describe, expect, it } from "vitest";
import {
	arrivalHomeOf,
	sayArrivalHome,
} from "../../lib/internal/carry/arrival-home.ts";
import {
	type ArrivalRecord,
	recordRead,
} from "../../lib/internal/carry/arrival-record.ts";
import { laysLate } from "../../lib/internal/carry/scratch-late.ts";
import { cameWithout } from "../lib/internal/carry/support/came-without.ts";
import { folder, removeAll } from "../lib/internal/carry/support/machines.ts";
import { linesOf, machineIn, piCarrySaid } from "./support/carry-machines.ts";

const QUEST = "QEST-20261216-CARRY3";
const SESSION = "01a19111-pi-carry-lays";
/** What names a machine a room: its node's worker socket. */
const ROOM = { MYCELIUM_WORKER_SOCKET: "/run/mycelium/work-worker.sock" };

const made: string[] = [];
afterEach(() => removeAll(made));

/** A machine the session came to a minute ago without its scratch's archive. */
async function cameOn() {
	const cache = folder(made, "cache");
	const { env } = machineIn(made, "skiff", cache);
	const workspaces = join(cache, "pi", "agentic-harness.pi", "quest-workspace");
	const one = await cameWithout({
		workspaces,
		left: join(folder(made, "left"), QUEST),
		held: folder(made, "held"),
		session: SESSION,
		quest: QUEST,
		came: Date.now() - 60_000,
	});
	const lays = (room = false, args = ["--session", SESSION]) =>
		piCarrySaid({ ...env, ...(room ? ROOM : {}) }, "lays", ...args);
	return { ...one, workspaces, lays };
}

/** The session's arrival as its record under `scratch` says it now. */
const recorded = (scratch: string) =>
	recordRead(scratch, SESSION) as Record<string, unknown>;

/** What `pi-carry lays` says last, aside, where it ends in 75 or 1. */
const lastOf = (stderr: string) => stderr.trimEnd().split("\n").at(-1) ?? "";

describe("pi-carry lays", () => {
	it("exits 75 with a line aside while the archive hasn't landed, lays it once it has, and lays nothing twice", async () => {
		const one = await cameOn();

		const before = await one.lays();
		one.lands();
		const bytes = statSync(one.archive).size;
		const laid = await one.lays();
		const again = await one.lays();

		expect(before, "before it landed").toEqual({
			code: 75,
			stdout: "",
			stderr: `pi-carry: lays ${SESSION}: what its scratch lacks hasn't all landed yet, so nothing was laid\n`,
		});
		expect(laid.code, laid.stderr).toBe(0);
		expect(linesOf(laid.stdout)).toEqual([
			{ kind: "scratch", session: SESSION, laid: true, files: 1, bytes: 4 },
			{ kind: "archive", session: SESSION, taken: true, bytes },
		]);
		expect(readFileSync(join(one.scratch, "labs/out.txt"), "utf8")).toBe(
			"ran\n",
		);
		expect(again, "asked again").toEqual({ code: 0, stdout: "", stderr: "" });
		expect(
			existsSync(arrivalHomeOf(one.scratch, SESSION)),
			"a word home from a machine that is no room",
		).toBe(false);
	});

	// A room's node asks as the last part of a scratch lands, and its
	// run names no worker socket where the room's sessions run as an
	// account of their own: the machine left was never told, and kept
	// its copy of a scratch that stood whole elsewhere.
	it("says home what it laid where the arrival's own word stands in the outbox, asked with no worker socket named", async () => {
		const one = await cameOn();
		const home = arrivalHomeOf(one.scratch, SESSION);
		const came = recorded(one.scratch) as unknown as ArrivalRecord;
		sayArrivalHome(one.scratch, SESSION, came, []);
		one.lands();
		const bytes = statSync(one.archive).size;

		const laid = await one.lays();

		expect(laid.code, laid.stderr).toBe(0);
		expect(linesOf(laid.stdout)).toEqual([
			{ kind: "scratch", session: SESSION, laid: true, files: 1, bytes: 4 },
			{ kind: "archive", session: SESSION, taken: true, bytes },
		]);
		const record = recorded(one.scratch);
		expect(record.scratchLate, "when it was laid").toEqual(expect.any(String));
		expect(
			record.scratchOwed,
			"a word said home is owed no more",
		).toBeUndefined();
		expect(JSON.parse(readFileSync(home, "utf8"))).toMatchObject({
			session: SESSION,
			at: came.at,
			whole: true,
			scratch: { laid: true, files: 1, bytes: 4 },
			scratchLate: record.scratchLate,
			scratchTaken: { file: `${SESSION}.scratch.tar`, bytes },
		});
	});

	it("says nothing home where a link stands in that word's place, asked with no worker socket named", async () => {
		const one = await cameOn();
		const home = arrivalHomeOf(one.scratch, SESSION);
		const elsewhere = join(folder(made, "elsewhere"), "word.json");
		writeFileSync(elsewhere, "{}\n");
		mkdirSync(dirname(home), { recursive: true });
		symlinkSync(elsewhere, home);
		one.lands();

		// Asked as the node asks it.
		const laid = await one.lays();

		expect(laid.code, laid.stderr).toBe(0);
		expect(linesOf(laid.stdout)).toMatchObject([
			{ kind: "scratch", session: SESSION, laid: true },
			{ kind: "archive", session: SESSION, taken: true },
		]);
		// A word is written by a rename over its name, never through a
		// link, so the link itself is what a word said would have replaced.
		expect(
			lstatSync(home).isSymbolicLink(),
			"the link stands, no word written in its place",
		).toBe(true);
	});

	// What the fault left: a record that says when the scratch was laid,
	// no mark of a word owed, and a word home that still says it wasn't.
	it("says home a laying an asking before it left unsaid, by the arrival's own word, and then takes the archive", async () => {
		const one = await cameOn();
		const home = arrivalHomeOf(one.scratch, SESSION);
		const came = recorded(one.scratch) as unknown as ArrivalRecord;
		sayArrivalHome(one.scratch, SESSION, came, []);
		one.lands();
		const bytes = statSync(one.archive).size;
		const { workspaces } = one;
		laysLate({ workspaces, session: SESSION, now: Date.now(), room: false });
		const unsaid = JSON.parse(readFileSync(home, "utf8"));

		const asked = await one.lays();
		const again = await one.lays();

		expect(unsaid.scratch, "the word home, as the fault left it").toMatchObject(
			{ laid: false },
		);
		expect(asked.code, asked.stderr).toBe(0);
		expect(linesOf(asked.stdout)).toEqual([
			{ kind: "said-home", session: SESSION },
			{ kind: "archive", session: SESSION, taken: true, bytes },
		]);
		expect(JSON.parse(readFileSync(home, "utf8"))).toMatchObject({
			at: came.at,
			scratch: { laid: true, files: 1, bytes: 4 },
			scratchLate: recorded(one.scratch).scratchLate,
			scratchTaken: { file: `${SESSION}.scratch.tar`, bytes },
		});
		expect(again, "asked again").toEqual({ code: 0, stdout: "", stderr: "" });
	});

	it("exits 1 where it read the archive and couldn't lay it, its last line aside saying so in under 240 bytes", async () => {
		const one = await cameOn();
		one.lands();
		writeFileSync(one.archive, "x".repeat(statSync(one.archive).size));

		const tried = await one.lays();

		expect(tried.code, tried.stderr).toBe(1);
		expect(linesOf(tried.stdout)).toMatchObject([
			{ kind: "scratch", session: SESSION, laid: false },
		]);
		expect(lastOf(tried.stderr)).toBe(
			`pi-carry: lays ${SESSION}: its scratch was read and not laid whole; arrivals/${SESSION}.json says what stayed`,
		);
		expect(Buffer.byteLength(lastOf(tried.stderr))).toBeLessThan(240);
	});

	// A hand that asks sees a file under the archive's name, and the
	// sizes were only in the arrival's record.
	it("exits 75 where a file of another size holds the archive's name, its last line aside saying both sizes in under 240 bytes", async () => {
		const one = await cameOn();
		one.lands();
		const bytes = statSync(one.archive).size;
		writeFileSync(one.archive, Buffer.alloc(512));

		const asked = await one.lays();

		expect(asked.code, asked.stderr).toBe(75);
		expect(lastOf(asked.stderr)).toBe(
			`pi-carry: lays ${SESSION}: the file under its archive's name holds 512 bytes where its done file gives ${bytes}, so nothing was laid; the archive is laid once it lands at that size`,
		);
		expect(Buffer.byteLength(lastOf(asked.stderr))).toBeLessThan(240);
		expect(statSync(one.archive).size, "the file, left as it lay").toBe(512);
	});

	it("exits 0 with nothing said where no arrival of the session is recorded here", async () => {
		const one = await cameOn();

		const none = await one.lays(false, ["--session", "01a19111-came-nowhere"]);

		expect(none).toEqual({ code: 0, stdout: "", stderr: "" });
	});

	it("waits while another laying holds the session's claim, and lays once that one gives it back", async () => {
		const one = await cameOn();
		one.lands();
		const claim = join(one.scratch, "arrivals", `${SESSION}.laying`);
		writeFileSync(claim, "another-laying");
		const fresh = setInterval(() => {
			const now = new Date();
			utimesSync(claim, now, now);
		}, 200);
		let ended = false;

		const asked = one.lays().finally(() => {
			ended = true;
		});
		await later(2_500);
		const before = ended;
		const unlaid = !existsSync(join(one.scratch, "labs/out.txt"));
		clearInterval(fresh);
		rmSync(claim);
		const laid = await asked;

		expect(before, "ended while another held the claim").toBe(false);
		expect(unlaid, "nothing laid while another held the claim").toBe(true);
		expect(laid.code, laid.stderr).toBe(0);
		expect(linesOf(laid.stdout)).toMatchObject([
			{ kind: "scratch", session: SESSION, laid: true },
			{ kind: "archive", session: SESSION, taken: true },
		]);
		expect(existsSync(claim), "its own claim, once it ended").toBe(false);
	});

	it("writes down which archive it held and took, and says of one it keeps why it stays, on a line and in the record", async () => {
		const took = await cameOn();
		took.lands();
		const bytes = statSync(took.archive).size;
		const kept = await cameOn();
		kept.lands();
		// Laid while it is the size its done file gives: a file of another
		// size is no archive to lay (archive-stands.test.ts), and what takes
		// one away then finds it grown.
		const { workspaces } = kept;
		laysLate({ workspaces, session: SESSION, now: Date.now(), room: false });
		appendFileSync(kept.archive, Buffer.alloc(512));

		const taken = await took.lays();
		const stays = await kept.lays();

		const archive = {
			file: `${SESSION}.scratch.tar`,
			bytes,
			sha256: expect.stringMatching(/^[0-9a-f]{64}$/),
		};
		const why = `it holds ${bytes + 512} bytes where its done file says ${bytes}`;
		expect(taken.code, taken.stderr).toBe(0);
		expect(recordRead(took.scratch, SESSION)).toMatchObject({
			scratch: { laid: true, files: 1, bytes: 4 },
			scratchArchive: archive,
			scratchTaken: archive,
		});
		expect(stays.code, stays.stderr).toBe(0);
		expect(linesOf(stays.stdout)).toEqual([
			{ kind: "archive", session: SESSION, taken: false, why },
		]);
		expect(existsSync(kept.archive), "the archive it keeps").toBe(true);
		expect(recordRead(kept.scratch, SESSION)).toMatchObject({
			scratchKept: { why },
		});
	});

	it("exits 1 on a room where the word home failed, saying so aside, and says it home once it can", async () => {
		const one = await cameOn();
		const home = arrivalHomeOf(one.scratch, SESSION);
		symlinkSync(folder(made, "elsewhere"), dirname(home));
		one.lands();
		const bytes = statSync(one.archive).size;

		const laid = await one.lays(true);
		const owed = existsSync(one.archive);
		rmSync(dirname(home));
		const said = await one.lays(true);

		expect(laid.code, "the word home is owed").toBe(1);
		expect(linesOf(laid.stdout)).toEqual([
			{ kind: "scratch", session: SESSION, laid: true, files: 1, bytes: 4 },
		]);
		expect(laid.stderr).toMatch(
			/^pi-carry: .*The machine it left hasn't been told the archive was read/,
		);
		expect(said.code, said.stderr).toBe(0);
		expect(owed, "the archive, while the word home is owed").toBe(true);
		expect(linesOf(said.stdout)).toEqual([
			{ kind: "said-home", session: SESSION },
			{ kind: "archive", session: SESSION, taken: true, bytes },
		]);
		expect(JSON.parse(readFileSync(home, "utf8"))).toMatchObject({
			session: SESSION,
			scratch: { laid: true, files: 1, bytes: 4 },
		});
	});

	it.each([
		["no session", []],
		["a session and more", ["--session", SESSION, "--from", "kestrel"]],
		["a name that is no session's", ["--session", "../another"]],
		["a word beside it", ["--session", SESSION, "now"]],
	])("exits 64 asked with %s, laying nothing", async (_what, args) => {
		const one = await cameOn();
		one.lands();

		const asked = await one.lays(false, args);

		expect(asked.code).toBe(64);
		expect(linesOf(asked.stdout)).toEqual([
			{
				kind: "failed",
				why: "Say which session's, alone: pi-carry lays --session <id>.",
			},
		]);
		expect(existsSync(join(one.scratch, "labs/out.txt")), "a file laid").toBe(
			false,
		);
	});
});
