/**
 * pi-carry lays, run as it stands: a session's pi asks it, off its
 * own thread, to lay the archive of a scratch that landed after the
 * session started without it, and a hand asks it once what kept an
 * archive is mended. What it prints and exits with is all either
 * reads of it.
 */

import {
	appendFileSync,
	existsSync,
	readFileSync,
	rmSync,
	statSync,
	symlinkSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { arrivalHomeOf } from "../../lib/internal/carry/arrival-home.ts";
import { recordRead } from "../../lib/internal/carry/arrival-record.ts";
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
	const one = await cameWithout({
		workspaces: join(cache, "pi", "agentic-harness.pi", "quest-workspace"),
		left: join(folder(made, "left"), QUEST),
		held: folder(made, "held"),
		session: SESSION,
		quest: QUEST,
		came: Date.now() - 60_000,
	});
	const lays = (room = false, args = ["--session", SESSION]) =>
		piCarrySaid({ ...env, ...(room ? ROOM : {}) }, "lays", ...args);
	return { ...one, lays };
}

describe("pi-carry lays", () => {
	it("prints nothing and ends well while the archive hasn't landed, lays it once it has, and lays nothing twice", async () => {
		const one = await cameOn();

		const before = await one.lays();
		one.lands();
		const bytes = statSync(one.archive).size;
		const laid = await one.lays();
		const again = await one.lays();

		expect(before, "before it landed").toEqual({
			code: 0,
			stdout: "",
			stderr: "",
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

	it("writes down which archive it held and took, and says of one it keeps why it stays, on a line and in the record", async () => {
		const took = await cameOn();
		took.lands();
		const bytes = statSync(took.archive).size;
		const kept = await cameOn();
		kept.lands();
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
			{ kind: "scratch", session: SESSION, laid: true, files: 1, bytes: 4 },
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
