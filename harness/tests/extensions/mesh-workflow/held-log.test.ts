/**
 * The process that owns a session holds its log open, read-only, for as
 * long as it owns it, so mycelium can believe a presence's claim only
 * where its owner holds that log (5HJZ8Z [9a66b4c0], 15 November). A
 * helper the session starts never inherits it.
 */

import { execFileSync } from "node:child_process";
import {
	closeSync,
	existsSync,
	mkdtempSync,
	openSync,
	readdirSync,
	readFileSync,
	readlinkSync,
	readSync,
	realpathSync,
	renameSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { holdSessionLog } from "../../../extensions/mesh-workflow/held-log.ts";

/** What this process holds open, as paths. */
function heldHere(): string[] {
	return readdirSync("/proc/self/fd").flatMap((fd) => {
		try {
			return [readlinkSync(join("/proc/self/fd", fd))];
		} catch {
			// Closed between the listing and the read, as readdir's own is.
			return [];
		}
	});
}

/** The number of the descriptor this process holds on `path`. */
function numberOf(path: string): number | undefined {
	const fd = readdirSync("/proc/self/fd").find((fd) => {
		try {
			return readlinkSync(join("/proc/self/fd", fd)) === path;
		} catch {
			return false;
		}
	});
	return fd === undefined ? undefined : Number(fd);
}

/** A fresh folder, by its real path, as a held descriptor names it. */
const aFolder = () => realpathSync(mkdtempSync(join(tmpdir(), "held-log-")));

type Handler = (event: unknown, ctx: unknown) => unknown;

/** A pi that keeps its handlers, and a session whose log is `file()`. */
function aPi(file: () => string | undefined) {
	const handlers = new Map<string, Handler[]>();
	const pi = {
		on: (name: string, handler: Handler) => {
			handlers.set(name, [...(handlers.get(name) ?? []), handler]);
		},
	};
	const ctx = { sessionManager: { getSessionFile: file } };
	const fire = async (name: string, event: unknown = {}) => {
		for (const handler of handlers.get(name) ?? []) await handler(event, ctx);
	};
	return { pi, fire };
}

const shutdowns: (() => Promise<void>)[] = [];
afterEach(async () => {
	for (const shutdown of shutdowns.splice(0)) await shutdown();
	vi.useRealTimers();
});

describe.skipIf(!existsSync("/proc/self/fd"))("a session's own log", () => {
	it("is held open once pi has written it, and let go when the session ends", async () => {
		const log = join(aFolder(), "s.jsonl");
		const { pi, fire } = aPi(() => log);
		holdSessionLog(pi as never);
		shutdowns.push(() => fire("session_shutdown"));

		await fire("session_start", { reason: "startup" });
		expect(heldHere(), "held before pi wrote it").not.toContain(log);
		writeFileSync(log, '{"type":"session"}\n');
		await fire("agent_end");
		expect(heldHere(), "not held once written").toContain(log);
		await fire("agent_end");
		expect(
			heldHere().filter((path) => path === log),
			"held more than once",
		).toHaveLength(1);

		await fire("session_shutdown");
		expect(heldHere(), "still held after the session ended").not.toContain(log);
	});

	it("stays held through a reload, which ends one instance and starts the next", async () => {
		const log = join(aFolder(), "s.jsonl");
		writeFileSync(log, "{}\n");
		const before = aPi(() => log);
		holdSessionLog(before.pi as never);
		await before.fire("session_start", { reason: "startup" });

		await before.fire("session_shutdown", { reason: "reload" });
		const between = heldHere().filter((path) => path === log);
		const after = aPi(() => log);
		holdSessionLog(after.pi as never);
		shutdowns.push(() => after.fire("session_shutdown"));
		await after.fire("session_start", { reason: "reload" });

		expect(between, "let go between the two").toHaveLength(1);
		expect(
			heldHere().filter((path) => path === log),
			"held twice once the next instance started",
		).toHaveLength(1);
		await after.fire("session_shutdown", { reason: "quit" });
		expect(heldHere(), "still held after the session ended").not.toContain(log);
	});

	it("is handed on as the very descriptor held, never let go and opened again", async () => {
		const log = join(aFolder(), "s.jsonl");
		writeFileSync(log, "{}\n");
		const before = aPi(() => log);
		holdSessionLog(before.pi as never);
		await before.fire("session_start", { reason: "startup" });
		// Read one byte through it: a descriptor opened anew starts at none.
		readSync(numberOf(log) ?? -1, Buffer.alloc(1), 0, 1, null);

		await before.fire("session_shutdown", { reason: "reload" });
		const after = aPi(() => log);
		holdSessionLog(after.pi as never);
		shutdowns.push(() => after.fire("session_shutdown"));
		await after.fire("session_start", { reason: "reload" });

		expect(readFileSync(`/proc/self/fdinfo/${numberOf(log)}`, "utf8")).toMatch(
			/^pos:\s+1$/m,
		);
	});

	it("waits its two minutes from its latest keeping, not from an earlier one", async () => {
		const log = join(aFolder(), "s.jsonl");
		writeFileSync(log, "{}\n");
		vi.useFakeTimers({ now: new Date("2026-12-13T00:00:00Z") });
		const first = aPi(() => log);
		holdSessionLog(first.pi as never);
		await first.fire("session_start", { reason: "startup" });
		await first.fire("session_shutdown", { reason: "reload" });
		vi.advanceTimersByTime(60_000);
		const second = aPi(() => log);
		holdSessionLog(second.pi as never);
		await second.fire("session_start", { reason: "reload" });
		vi.advanceTimersByTime(30_000);
		await second.fire("session_shutdown", { reason: "reload" });

		vi.advanceTimersByTime(119_999);
		const short = heldHere().filter((path) => path === log);
		vi.advanceTimersByTime(1);

		expect(short, "let go by the earlier keeping's time").toHaveLength(1);
		expect(heldHere(), "still held at two minutes").not.toContain(log);
	});

	it("is let go two minutes after a reload nothing came back from, with nobody looking", async () => {
		const log = join(aFolder(), "s.jsonl");
		writeFileSync(log, "{}\n");
		vi.useFakeTimers({ now: new Date("2026-12-13T00:00:00Z") });
		const before = aPi(() => log);
		holdSessionLog(before.pi as never);
		await before.fire("session_start", { reason: "startup" });
		await before.fire("session_shutdown", { reason: "reload" });

		vi.advanceTimersByTime(119_999);
		const short = heldHere().filter((path) => path === log);
		vi.advanceTimersByTime(1);

		expect(short, "let go short of two minutes").toHaveLength(1);
		expect(heldHere(), "still held at two minutes").not.toContain(log);
	});

	it("is let go when its session ends after a reload that never started again", async () => {
		const log = join(aFolder(), "s.jsonl");
		writeFileSync(log, "{}\n");
		const failed = aPi(() => log);
		holdSessionLog(failed.pi as never);
		await failed.fire("session_start", { reason: "startup" });
		await failed.fire("session_shutdown", { reason: "reload" });

		await failed.fire("session_shutdown", { reason: "quit" });

		expect(heldHere(), "held past the session's end").not.toContain(log);
	});

	it("is taken back by the instance a failed reload left running", async () => {
		const log = join(aFolder(), "s.jsonl");
		writeFileSync(log, "{}\n");
		const failed = aPi(() => log);
		holdSessionLog(failed.pi as never);
		shutdowns.push(() => failed.fire("session_shutdown"));
		await failed.fire("session_start", { reason: "startup" });
		await failed.fire("session_shutdown", { reason: "reload" });

		await failed.fire("agent_end");

		expect(heldHere().filter((path) => path === log)).toHaveLength(1);
		await failed.fire("session_shutdown", { reason: "quit" });
		expect(heldHere(), "held past the session's end").not.toContain(log);
	});

	it("stays held through a resume onto the log it is already on", async () => {
		const log = join(aFolder(), "s.jsonl");
		writeFileSync(log, "{}\n");
		const before = aPi(() => log);
		holdSessionLog(before.pi as never);
		await before.fire("session_start", { reason: "startup" });

		await before.fire("session_shutdown", {
			reason: "resume",
			targetSessionFile: log,
		});
		const between = heldHere().filter((path) => path === log);
		const after = aPi(() => log);
		holdSessionLog(after.pi as never);
		shutdowns.push(() => after.fire("session_shutdown"));
		await after.fire("session_start", { reason: "resume" });

		expect(between, "let go between the two").toHaveLength(1);
		expect(heldHere().filter((path) => path === log)).toHaveLength(1);
	});

	it("is let go at once by a switch to another log", async () => {
		const folder = aFolder();
		const first = join(folder, "a.jsonl");
		writeFileSync(first, "{}\n");
		const before = aPi(() => first);
		holdSessionLog(before.pi as never);
		await before.fire("session_start", { reason: "startup" });

		await before.fire("session_shutdown", {
			reason: "resume",
			targetSessionFile: join(folder, "b.jsonl"),
		});

		expect(heldHere(), "held after the switch").not.toContain(first);
	});

	it("opens the log anew where another file took its name during the reload", async () => {
		const folder = aFolder();
		const log = join(folder, "s.jsonl");
		const aside = join(folder, "s.jsonl.aside");
		writeFileSync(log, "{}\n");
		const before = aPi(() => log);
		holdSessionLog(before.pi as never);
		await before.fire("session_start", { reason: "startup" });
		await before.fire("session_shutdown", { reason: "reload" });

		renameSync(log, aside);
		writeFileSync(log, "{}\n");
		const after = aPi(() => log);
		holdSessionLog(after.pi as never);
		shutdowns.push(() => after.fire("session_shutdown"));
		await after.fire("session_start", { reason: "reload" });

		expect(heldHere(), "the file now at its name isn't held").toContain(log);
		expect(heldHere(), "the file moved aside is still held").not.toContain(
			aside,
		);
	});

	it("stays held while another session of the process looks, and once taken stays past two minutes", async () => {
		const folder = aFolder();
		const reloading = join(folder, "a.jsonl");
		const other = join(folder, "b.jsonl");
		writeFileSync(reloading, "{}\n");
		writeFileSync(other, "{}\n");
		vi.useFakeTimers({ now: new Date("2026-12-13T00:00:00Z") });
		const beside = aPi(() => other);
		holdSessionLog(beside.pi as never);
		shutdowns.push(() => beside.fire("session_shutdown"));
		await beside.fire("session_start", { reason: "startup" });
		const before = aPi(() => reloading);
		holdSessionLog(before.pi as never);
		await before.fire("session_start", { reason: "startup" });
		await before.fire("session_shutdown", { reason: "reload" });

		vi.advanceTimersByTime(119_000);
		await beside.fire("agent_end");
		const lookedAt = heldHere().filter((path) => path === reloading);
		const after = aPi(() => reloading);
		holdSessionLog(after.pi as never);
		shutdowns.push(() => after.fire("session_shutdown"));
		await after.fire("session_start", { reason: "reload" });
		vi.advanceTimersByTime(300_000);

		expect(lookedAt, "let go by another session's look").toHaveLength(1);
		expect(
			heldHere().filter((path) => path === reloading),
			"not held once by the instance the reload started",
		).toHaveLength(1);
	});

	it("is held once where two instances on one log both reload", async () => {
		const log = join(aFolder(), "s.jsonl");
		writeFileSync(log, "{}\n");
		const one = aPi(() => log);
		const two = aPi(() => log);
		holdSessionLog(one.pi as never);
		holdSessionLog(two.pi as never);
		await one.fire("session_start", { reason: "startup" });
		await two.fire("session_start", { reason: "startup" });

		await one.fire("session_shutdown", { reason: "reload" });
		await two.fire("session_shutdown", { reason: "reload" });
		const between = heldHere().filter((path) => path === log);
		const after = aPi(() => log);
		holdSessionLog(after.pi as never);
		await after.fire("session_start", { reason: "reload" });
		await after.fire("session_shutdown", { reason: "quit" });

		expect(between, "the earlier keeping was left open").toHaveLength(1);
		expect(heldHere(), "held past the session's end").not.toContain(log);
	});

	it("is taken up by an instance whose module was loaded afresh, as a reload loads it", async () => {
		const log = join(aFolder(), "s.jsonl");
		writeFileSync(log, "{}\n");
		const before = aPi(() => log);
		holdSessionLog(before.pi as never);
		await before.fire("session_start", { reason: "startup" });
		await before.fire("session_shutdown", { reason: "reload" });

		vi.resetModules();
		const afresh = await import(
			"../../../extensions/mesh-workflow/held-log.ts"
		);
		const after = aPi(() => log);
		afresh.holdSessionLog(after.pi as never);
		await after.fire("session_start", { reason: "reload" });
		const taken = heldHere().filter((path) => path === log);
		await after.fire("session_shutdown", { reason: "quit" });

		expect(afresh.holdSessionLog, "the same module copy").not.toBe(
			holdSessionLog,
		);
		expect(taken, "opened anew beside the one kept").toHaveLength(1);
		expect(heldHere(), "the kept one outlived its taker").not.toContain(log);
	});

	it("closes nothing else later, once the next instance took it up", async () => {
		const folder = aFolder();
		const log = join(folder, "s.jsonl");
		const unrelated = join(folder, "unrelated.txt");
		writeFileSync(log, "{}\n");
		writeFileSync(unrelated, "kept open by something else\n");
		vi.useFakeTimers({ now: new Date("2026-12-13T00:00:00Z") });
		const before = aPi(() => log);
		holdSessionLog(before.pi as never);
		await before.fire("session_start", { reason: "startup" });
		await before.fire("session_shutdown", { reason: "reload" });
		const after = aPi(() => log);
		holdSessionLog(after.pi as never);
		await after.fire("session_start", { reason: "reload" });
		const was = numberOf(log);
		await after.fire("session_shutdown", { reason: "quit" });
		const elsewhere = openSync(unrelated, "r");
		shutdowns.push(async () => closeSync(elsewhere));

		vi.advanceTimersByTime(300_000);
		const later = aPi(() => undefined);
		holdSessionLog(later.pi as never);
		await later.fire("session_start", { reason: "startup" });

		expect(elsewhere, "not the number the log gave up").toBe(was);
		expect(heldHere(), "a file the log never was is closed").toContain(
			unrelated,
		);
	});

	it("moves to the new log when the session forks or rolls over", async () => {
		const folder = aFolder();
		const first = join(folder, "a.jsonl");
		const second = join(folder, "b.jsonl");
		writeFileSync(first, "{}\n");
		writeFileSync(second, "{}\n");
		let current = first;
		const { pi, fire } = aPi(() => current);
		holdSessionLog(pi as never);
		shutdowns.push(() => fire("session_shutdown"));

		await fire("session_start", { reason: "startup" });
		expect(heldHere()).toContain(first);
		current = second;
		await fire("session_start", { reason: "fork" });
		expect(heldHere(), "the new log isn't held").toContain(second);
		expect(heldHere(), "the old log is still held").not.toContain(first);
	});

	it("is never handed to a command the session starts", async () => {
		const log = join(aFolder(), "s.jsonl");
		writeFileSync(log, "{}\n");
		const { pi, fire } = aPi(() => log);
		holdSessionLog(pi as never);
		shutdowns.push(() => fire("session_shutdown"));
		await fire("session_start", { reason: "startup" });
		expect(heldHere()).toContain(log);

		const child = execFileSync("sh", ["-c", "ls -l /proc/$$/fd"], {
			encoding: "utf8",
		});
		expect(child, "a child inherited the log").not.toContain(log);
	});

	it("holds nothing for a session that keeps no log", async () => {
		const before = heldHere().length;
		const { pi, fire } = aPi(() => undefined);
		holdSessionLog(pi as never);
		await fire("session_start", { reason: "startup" });
		await fire("agent_end");
		expect(heldHere().length, "something was opened").toBeLessThanOrEqual(
			before,
		);
	});
});
