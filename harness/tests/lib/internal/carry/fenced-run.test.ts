/**
 * A command the carry runs where its session's commands run: what it
 * wrote is taken off a pipe to a size and no further, and nothing of
 * it is opened by a name a fenced command could have swapped.
 */

import { spawnSync } from "node:child_process";
import {
	existsSync,
	readFileSync,
	statSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
	EXIT_ABORTED,
	EXIT_SAID_TOO_MUCH,
	EXIT_TIMED_OUT,
	withCallSignal,
} from "../../../../lib/core/exec/index.ts";
import {
	EXIT_UNKEPT,
	type Fenced,
} from "../../../../lib/internal/carry/fenced-ran.ts";
import {
	fencedFor,
	fenceLaid,
} from "../../../../lib/internal/carry/fenced-run.ts";
import type { Sandbox } from "../../../../lib/internal/sandbox/sandbox.ts";
import { shellHere } from "../../../../lib/internal/shell/shell-here.ts";
import {
	SSH_GUARD_MACHINES,
	SSH_GUARD_OFF,
} from "../../../../lib/internal/shell/ssh-guard.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
let checkout: string;
let staging: string;

beforeEach(() => {
	checkout = folder(made, "fenced-checkout");
	staging = folder(made, "fenced-staging");
});
afterEach(() => {
	removeAll(made);
	vi.unstubAllEnvs();
});

/** A session whose commands run as they are inside the sandbox its pi runs in. */
const INSIDE: Sandbox = { kind: "none", asked: "fence" };

const unguarded = async () => SSH_GUARD_OFF;

/** The runs of a session started in the checkout, in `drawn`. */
async function runs(drawn: Sandbox = INSIDE): Promise<Fenced> {
	const fenced = await fencedFor(
		{ session: "this-session", cwd: checkout },
		drawn,
		shellHere,
		unguarded,
	);
	if (!fenced) throw new Error("no fence was laid for it");
	return fenced;
}

const ROOMY = { size: 1_000_000, clockMs: 20_000 };

/**
 * Whether the process whose id a run wrote in `pidFile` is gone. The
 * id is read first: a file never written would otherwise pass as a
 * process gone.
 */
const gone = (pidFile: string) => () => {
	const pid = Number(readFileSync(pidFile, "utf8"));
	expect(pid, "the id its command wrote").toBeGreaterThan(0);
	expect(() => process.kill(pid, 0), "it is gone").toThrow();
};

/** Whether this machine has a program that starts one in a session of its own. */
const SETSID =
	spawnSync("sh", ["-c", "command -v setsid"], { stdio: "ignore" }).status ===
	0;

describe("whether a fence is laid for a session's commands", () => {
	it("is laid where they are fenced or the pi that runs them is, and nowhere else", () => {
		expect(
			[
				fenceLaid({ kind: "none" }),
				fenceLaid({ kind: "refused", reason: "no fence on this machine" }),
				fenceLaid({ kind: "none", asked: "fence" }),
				fenceLaid({ kind: "none", asked: "strict" }),
				fenceLaid({ kind: "fence", bwrap: "/bwrap", landrun: "/landrun" }),
			],
			"unfenced, refused, inside a fence, inside strict, fenced",
		).toEqual([false, false, true, true, true]);
	});

	it("runs nothing where none is laid", async () => {
		const place = { session: "this-session", cwd: checkout };
		expect(
			[
				await fencedFor(place, { kind: "none" }, shellHere, unguarded),
				await fencedFor(
					place,
					{ kind: "refused", reason: "no fence on this machine" },
					shellHere,
					unguarded,
				),
			],
			"unfenced, refused",
		).toEqual([undefined, undefined]);
	});

	// Answered as no fence, its session would go without its checkout.
	it("throws where one is laid and its ssh guard can't be read, so it is never taken for no fence", async () => {
		await expect(
			fencedFor(
				{ session: "this-session", cwd: checkout },
				INSIDE,
				shellHere,
				() => Promise.reject(new Error("a config that can't be read")),
			),
		).rejects.toThrow(
			"this session's ssh guard couldn't be read, so nothing is started inside its fence",
		);
	});
});

describe("a run whose standard output is kept as a file of the carry's", () => {
	it("keeps what the command wrote, in the session's folder, and answers its exit and size", async () => {
		writeFileSync(join(checkout, "here"), "of the checkout\n");
		const kept = join(staging, "kept");

		const ran = await (await runs()).into("cat here; pwd", kept, ROOMY);

		const wrote = `of the checkout\n${checkout}\n`;
		expect(ran, "its exit and how much it wrote").toEqual({
			code: 0,
			bytes: wrote.length,
		});
		expect(readFileSync(kept, "utf8"), "what it wrote").toBe(wrote);
		expect(statSync(kept).mode & 0o777, "the carry's alone to read").toBe(
			0o600,
		);
	});

	it("keeps bytes as they are written, whatever they are", async () => {
		const kept = join(staging, "kept");

		const ran = await (await runs()).into(
			"printf '\\377\\000\\200\\n'",
			kept,
			ROOMY,
		);

		expect(ran.bytes, "four bytes").toBe(4);
		expect([...readFileSync(kept)], "kept as written").toEqual([
			0xff, 0x00, 0x80, 0x0a,
		]);
	});

	it("runs as the session's own commands run: its session named, asking nothing on a screen", async () => {
		vi.stubEnv("GIT_TERMINAL_PROMPT", "");
		const kept = join(staging, "kept");

		await (await runs()).into(
			`printf '%s %s %s' "$PI_SESSION_ID" "$GIT_TERMINAL_PROMPT" "$${SSH_GUARD_MACHINES}"`,
			kept,
			ROOMY,
		);

		expect(readFileSync(kept, "utf8")).toBe("this-session 0 ");
	});

	// XL4N3E's first term: read to a size, and no byte past it.
	it("stops a command that writes past the size, with all it started, and keeps no file", async () => {
		const kept = join(staging, "kept");
		const pid = join(checkout, "pid");
		const began = Date.now();

		const ran = await (await runs()).into(
			`sleep 30 & echo $! > ${pid}; head -c 5000 /dev/zero; wait`,
			kept,
			{ size: 4999, clockMs: 20_000 },
		);

		expect(ran.code, "stopped for writing too much").toBe(EXIT_SAID_TOO_MUCH);
		expect(ran.bytes, "no more counted than the size").toBeLessThanOrEqual(
			4999,
		);
		expect(existsSync(kept), "a file kept of it").toBe(false);
		expect(Date.now() - began, "nor waited out").toBeLessThan(10_000);
		await vi.waitFor(gone(pid), { timeout: 5000 });
	});

	it("keeps a command that writes exactly the size", async () => {
		const kept = join(staging, "kept");

		const ran = await (await runs()).into("head -c 5000 /dev/zero", kept, {
			size: 5000,
			clockMs: 20_000,
		});

		expect(ran).toEqual({ code: 0, bytes: 5000 });
		expect(statSync(kept).size, "the file's size").toBe(5000);
	});

	it("keeps no file of a command that failed, and answers its exit", async () => {
		const kept = join(staging, "kept");

		const ran = await (await runs()).into("echo half; exit 3", kept, ROOMY);

		expect(ran.code, "its exit").toBe(3);
		expect(existsSync(kept), "a file kept of it").toBe(false);
	});

	it("stops a command at its clock, with all it started, and keeps no file", async () => {
		const kept = join(staging, "kept");
		const pid = join(checkout, "pid");
		const began = Date.now();

		const ran = await (await runs()).into(
			`sleep 30 & echo $! > ${pid}; echo begun; wait; true`,
			kept,
			{ size: 1000, clockMs: 2000 },
		);

		expect(ran.code, "stopped at its clock").toBe(EXIT_TIMED_OUT);
		expect(existsSync(kept), "a file kept of it").toBe(false);
		expect(Date.now() - began, "nor waited out").toBeLessThan(10_000);
		await vi.waitFor(gone(pid), { timeout: 5000 });
	});

	it("is ended with all it started as its session ends", async () => {
		const kept = join(staging, "kept");
		const pid = join(checkout, "pid");
		const ending = new AbortController();
		const ran = (await runs()).into(
			`sleep 30 & echo $! > ${pid}; wait; true`,
			kept,
			{ ...ROOMY, ending: ending.signal },
		);
		await vi.waitFor(
			() => expect(existsSync(pid), "its command began").toBe(true),
			{ timeout: 5000 },
		);

		ending.abort();

		expect((await ran).code, "ended, not waited to its clock").toBe(
			EXIT_ABORTED,
		);
		expect(existsSync(kept), "a file kept of it").toBe(false);
		await vi.waitFor(gone(pid), { timeout: 5000 });
	}, 30_000);

	it("is ended as the call its carry runs for ends, where it is given no ending of its own", async () => {
		const kept = join(staging, "kept");
		const pid = join(checkout, "pid");
		const call = new AbortController();
		const ran = withCallSignal(call.signal, async () =>
			(await runs()).into(
				`sleep 30 & echo $! > ${pid}; wait; true`,
				kept,
				ROOMY,
			),
		);
		await vi.waitFor(
			() => expect(existsSync(pid), "its command began").toBe(true),
			{ timeout: 5000 },
		);

		call.abort();

		expect((await ran).code, "ended, not waited to its clock").toBe(
			EXIT_ABORTED,
		);
		await vi.waitFor(gone(pid), { timeout: 5000 });
	}, 30_000);

	// A command a fenced one chose can leave the group a run is killed
	// by and keep the run's output open: it must hold no carry.
	it.skipIf(!SETSID)(
		"answers at its clock though a process that left its group holds its output open",
		async () => {
			const pid = join(checkout, "pid");
			const began = Date.now();

			const ran = await (await runs()).said(
				`setsid sleep 20 & echo $! > ${pid}; wait; true`,
				{ size: 1000, clockMs: 1000 },
			);

			expect(ran.code, "stopped at its clock").toBe(EXIT_TIMED_OUT);
			expect(Date.now() - began, "not held by what left").toBeLessThan(10_000);
			// What left the group runs on, as the note says: ended here.
			process.kill(Number(readFileSync(pid, "utf8")), "SIGKILL");
		},
		40_000,
	);

	it("answers that it couldn't be started, and throws nothing, where no process can be given its text", async () => {
		const ran = await (await runs()).said(
			`: ${"x".repeat(3 * 1024 * 1024)}`,
			ROOMY,
		);

		expect(ran).toEqual({ code: 127, bytes: 0, said: "" });
	});

	it("writes through no name that is already there, and leaves what it names alone", async () => {
		const elsewhere = join(checkout, "elsewhere");
		writeFileSync(elsewhere, "another's\n");
		const linked = join(staging, "linked");
		symlinkSync(elsewhere, linked);
		const taken = join(staging, "taken");
		writeFileSync(taken, "already here\n");

		const fenced = await runs();
		const through = await fenced.into("echo swapped", linked, ROOMY);
		const over = await fenced.into("echo swapped", taken, ROOMY);

		expect([through.code, over.code], "neither kept").toEqual([
			EXIT_UNKEPT,
			EXIT_UNKEPT,
		]);
		expect(
			[readFileSync(elsewhere, "utf8"), readFileSync(taken, "utf8")],
			"what was there stands",
		).toEqual(["another's\n", "already here\n"]);
	});

	it("takes nothing the command says of itself but its standard output", async () => {
		const kept = join(staging, "kept");

		const ran = await (await runs()).into(
			"echo aside >&2; echo kept",
			kept,
			ROOMY,
		);

		expect(ran).toEqual({ code: 0, bytes: 5 });
		expect(readFileSync(kept, "utf8")).toBe("kept\n");
	});

	it("runs nothing inside a fence that can't be laid for its folder", async () => {
		// A fence names programs to lay it with; ones that aren't there
		// start nothing, so the command never runs outside them.
		const fenced = await runs({
			kind: "fence",
			bwrap: join(staging, "no-bwrap"),
			landrun: join(staging, "no-landrun"),
		});
		const ran = await fenced.into(
			`touch ${join(checkout, "ran")}`,
			join(staging, "kept"),
			ROOMY,
		);

		expect(ran.code, "not ended well").not.toBe(0);
		expect(existsSync(join(checkout, "ran")), "the command ran").toBe(false);
	});
});

describe("a run whose standard output is read as words", () => {
	it("answers what the command wrote with its exit and size", async () => {
		const ran = await (await runs()).said(`printf '{"kind":"clean"}\\n'`, {
			size: 1000,
			clockMs: 20_000,
		});

		expect(ran).toEqual({ code: 0, bytes: 17, said: '{"kind":"clean"}\n' });
	});

	it("answers no words of a command that wrote past the size or failed", async () => {
		const fenced = await runs();
		const long = await fenced.said("head -c 2000 /dev/zero", {
			size: 1000,
			clockMs: 20_000,
		});
		const failed = await fenced.said("echo why; exit 5", ROOMY);

		expect([long.code, long.said], "past the size").toEqual([
			EXIT_SAID_TOO_MUCH,
			"",
		]);
		expect([failed.code, failed.said], "failed").toEqual([5, ""]);
	});
});
