/**
 * An arrival's commands run inside a session's fence: what a command
 * wrote, what it said and how it exited all come back down the one
 * pipe a fenced run has, and a command no fence can be laid for is
 * answered as failed, never run out here.
 */

import { existsSync } from "node:fs";
import { join } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import {
	type FenceAt,
	fencedExec,
	unrunInFence,
} from "../../../../lib/internal/carry/fenced-git.ts";
import { fencedFor } from "../../../../lib/internal/carry/fenced-run.ts";
import { shellHere } from "../../../../lib/internal/shell/shell-here.ts";
import { SSH_GUARD_OFF } from "../../../../lib/internal/shell/ssh-guard.ts";
import { folder, removeAll } from "./support/machines.ts";

const made: string[] = [];
afterEach(() => removeAll(made));

/** A fence its session is already inside, so a command runs as it is; `laid` counts each laying. */
function inside(laid: string[] = []): FenceAt {
	return (cwd) => {
		laid.push(cwd);
		return fencedFor(
			{ session: "s-arriving", cwd },
			{ kind: "none", asked: "fence" },
			shellHere,
			async () => SSH_GUARD_OFF,
		);
	};
}

describe("a command an arrival runs inside a session's fence", () => {
	it("answers what it wrote, what it said and how it exited", async () => {
		const exec = fencedExec(inside(), folder(made, "stood"), 60);

		const failed = await exec("sh", [
			"-c",
			"echo wrote; echo 'fatal: said so' >&2; exit 3",
		]);
		const well = await exec("sh", ["-c", "printf 'one\\ntwo'"]);

		expect(failed).toEqual({
			code: 3,
			stdout: "wrote\n",
			stderr: "fatal: said so\n",
		});
		expect(well).toEqual({ code: 0, stdout: "one\ntwo", stderr: "" });
	});

	it("gives each argument as one word, whatever it holds", async () => {
		const exec = fencedExec(inside(), folder(made, "stood"), 60);
		const odd = ["a b", "it's", "$HOME", "`id`", "", "semi;colon"];

		const ran = await exec("printf", ["%s\\n", ...odd]);

		expect(ran.stdout.split("\n")).toEqual([...odd, ""]);
	});

	it("keeps a NUL a command wrote, and one a command said splits nothing", async () => {
		const exec = fencedExec(inside(), folder(made, "stood"), 60);

		const ran = await exec("sh", [
			"-c",
			"printf 'a\\0b'; printf 'said\\0more' >&2; exit 1",
		]);

		expect(ran).toEqual({ code: 1, stdout: "a\0b", stderr: "saidmore" });
	});

	it("runs in English, as the arrival's own git does", async () => {
		const exec = fencedExec(inside(), folder(made, "stood"), 60);

		const ran = await exec("sh", ["-c", 'printf %s "$LC_ALL"']);

		expect(ran.stdout).toBe("C");
	});

	it("lays its fence once, at its first command", async () => {
		const laid: string[] = [];
		const stood = folder(made, "stood");
		const exec = fencedExec(inside(laid), stood, 60);
		const before = laid.length;

		await exec("true", []);
		await exec("true", []);

		expect([before, laid]).toEqual([0, [stood]]);
	});

	it.each<[string, FenceAt, string]>([
		["no fence can be laid", async () => undefined, "no fence can be laid"],
		[
			"laying it throws",
			() => Promise.reject(new Error("a guard that can't be read")),
			"a guard that can't be read",
		],
	])(
		"answers a command as failed where %s, and runs nothing",
		async (_where, fence, why) => {
			const stood = folder(made, "stood");
			const exec = fencedExec(fence, stood, 60);

			const ran = await exec("touch", [join(stood, "ran")]);

			expect(ran.code).not.toBe(0);
			expect(ran.stderr).toMatch(/^fatal: it wasn't run/);
			expect(ran.stderr).toContain(why);
			expect(existsSync(join(stood, "ran")), "the command ran").toBe(false);
		},
	);

	it("tells a command no fence ran from one that ran and failed with the same exit", async () => {
		const stood = folder(made, "stood");

		const unrun = await fencedExec(
			async () => undefined,
			stood,
			60,
		)("true", []);
		const failed = await fencedExec(
			inside(),
			stood,
			60,
		)("sh", ["-c", "echo 'fatal: its own' >&2; exit 126"]);

		expect(unrunInFence(unrun)).toContain("no fence can be laid");
		expect(failed.code).toBe(126);
		expect(unrunInFence(failed), failed.stderr).toBeUndefined();
	});

	it("answers a command as failed where its clock stops it before it answers, saying so", async () => {
		const exec = fencedExec(inside(), folder(made, "stood"), 1);

		// Longer than its one second, so its clock stops it.
		const ran = await exec("sleep", ["30"]);

		expect(ran.code).not.toBe(0);
		expect(ran.stderr).toContain("run past the 1 seconds it had");
	}, 20_000);

	it("is stopped as its arrival is, and says so", async () => {
		const stop = new AbortController();
		const exec = fencedExec(inside(), folder(made, "stood"), 60, stop.signal);
		const began = Date.now();

		// any time: a stop before the command starts ends it the same way,
		// and half a second most often finds it running.
		setTimeout(() => stop.abort(), 500);
		const ran = await exec("sleep", ["30"]);

		expect(ran.code).not.toBe(0);
		expect(ran.stderr).toContain("stopped there as its arrival was");
		expect(Date.now() - began, "how long it ran on").toBeLessThan(10_000);
	}, 20_000);

	it("answers as its command ends, whatever that left running with its output closed", async () => {
		const exec = fencedExec(inside(), folder(made, "stood"), 60);
		const began = Date.now();

		// As git's own upkeep goes on: in the background, its output closed.
		// It ends by itself fifteen seconds on.
		const ran = await exec("sh", [
			"-c",
			"sleep 15 >/dev/null 2>&1 </dev/null & echo went",
		]);

		expect(ran, ran.stderr).toMatchObject({ code: 0, stdout: "went\n" });
		expect(Date.now() - began, "how long it waited").toBeLessThan(10_000);
	}, 30_000);

	it.each([
		[126, "the fence refused to run it"],
		[127, "no shell could be started"],
		[141, "written more than the 128 MiB"],
		[74, "its run there ended 74 before it answered"],
	])("says why a run that ended %i answered nothing", async (code, why) => {
		const ended: FenceAt = async () => ({
			into: async () => ({ code, bytes: 0 }),
			said: async () => ({ code, bytes: 0, said: "" }),
		});

		const ran = await fencedExec(ended, folder(made, "stood"), 60)("true", []);

		expect(unrunInFence(ran), "read as a run no fence made").toContain(why);
	});
});
