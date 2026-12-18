/**
 * What a registry says and keeps of a job once it has ended: a summary
 * whose file is still named when it is long, and how its last few jobs
 * ended, for a read after the end.
 *
 * A job is let go once its result is in the session, so a read of one
 * that had just ended answered that the session held nothing by that id,
 * and the end message, cut at its bound, had lost the line naming the
 * file its output was kept in. On 18 December 2026 one machine counted
 * five sessions in a day left so.
 */

import { describe, expect, it } from "vitest";
import {
	createJobs,
	ENDED_KEPT,
	MAX_SUMMARY_CHARS,
} from "../../../extensions/job-workflow/jobs.ts";
import type { JobResult } from "../../../extensions/job-workflow/outbox.ts";
import { finishedOutcome } from "../../../lib/jobs/hand-off.ts";

/** A registry, and each result it posts. */
function registry() {
	const posted: JobResult[] = [];
	const jobs = createJobs(
		(result) => posted.push(result),
		() => {},
		() => true,
	);
	return { jobs, posted };
}

/** The end of a command that said `output`, its whole kept as a file. */
const ended = (output: string) =>
	finishedOutcome(
		"make",
		"exited 1 after 3 minutes",
		output,
		"s-1-j1",
		(name) => `/tmp/${name}.log`,
	);

describe("a finished job's summary, as its registry says it", () => {
	it("says a failed command's end whole, however long its lines: the file's name is still its last", () => {
		const { jobs, posted } = registry();
		const output = Array.from({ length: 60 }, () => "x".repeat(500)).join("\n");

		jobs
			.start({ kind: "shell", label: "make" })
			.finish({ ...ended(output), failed: true });

		const text = posted[0]?.text ?? "";
		expect(text.length).toBeLessThanOrEqual(MAX_SUMMARY_CHARS);
		expect(text.split("\n")[0]).toBe(
			"Failed. `make` exited 1 after 3 minutes.",
		);
		expect(text.split("\n").at(-1)).toBe("Full output: /tmp/s-1-j1.log");
		expect(text, "nothing of it is cut by the registry").not.toContain(
			"left out here",
		);
	});

	it("keeps both ends of one its producer left too long, saying how much the middle held", () => {
		const { jobs, posted } = registry();
		const summary = `opens ${"x".repeat(MAX_SUMMARY_CHARS)}\nFull output: /tmp/whole.log`;

		jobs.start({ kind: "subagent", label: "three lanes" }).finish({ summary });

		const text = posted[0]?.text ?? "";
		const half = MAX_SUMMARY_CHARS / 2;
		expect(text).toBe(
			`${summary.slice(0, half)}\n[${summary.length - MAX_SUMMARY_CHARS} characters left out here, to keep to ${MAX_SUMMARY_CHARS}]\n${summary.slice(-half)}`,
		);
		expect(text.split("\n").at(-1)).toBe("Full output: /tmp/whole.log");
	});
});

describe("how a job ended, as its registry keeps it", () => {
	it("is kept once its result is in the session and the job let go", () => {
		const { jobs } = registry();
		const job = jobs.start({ kind: "shell", label: "make" });
		expect(jobs.endOf(job.id), "while it runs").toBeUndefined();

		job.finish(ended("built"));
		jobs.delivered(() => false);

		expect(jobs.list()).toEqual([]);
		expect(jobs.endOf(job.id)).toEqual({
			kind: "shell",
			label: "make",
			said: { how: "exited 1 after 3 minutes", output: "built" },
		});
	});

	it("is kept without what it said for a job whose producer held none", () => {
		const { jobs } = registry();
		const job = jobs.start({ kind: "subagent", label: "three lanes" });

		job.finish({ summary: "agreed" });

		expect(jobs.endOf(job.id)).toEqual({
			kind: "subagent",
			label: "three lanes",
		});
	});

	it("takes what a job stopped here said, once its work is down", () => {
		const { jobs, posted } = registry();
		const job = jobs.start({ kind: "shell", label: "make" });

		jobs.stopForAgent(job.id);
		const stopped = jobs.endOf(job.id);
		job.finish(ended("half built"));

		expect(stopped).toEqual({ kind: "shell", label: "make", stopped: true });
		expect(jobs.endOf(job.id)).toEqual({
			kind: "shell",
			label: "make",
			stopped: true,
			said: { how: "exited 1 after 3 minutes", output: "half built" },
		});
		expect(posted, "a stop here is still said by no message").toEqual([]);
	});

	it("takes what a job the person stopped said, and says its end once", () => {
		const { jobs, posted } = registry();
		const job = jobs.start({ kind: "shell", label: "make" });

		jobs.stop(job.id);
		job.finish(ended("half built"));

		expect(posted).toHaveLength(1);
		expect(jobs.endOf(job.id)?.said?.output).toBe("half built");
	});

	it("goes with a result taken back, which nothing said", () => {
		const { jobs } = registry();
		const job = jobs.start({ kind: "shell", label: "make" });
		job.finish(ended("built"));

		expect(job.withdraw(), "the result is taken back").toBe(true);

		expect(jobs.endOf(job.id)).toBeUndefined();
	});

	it("gives way to work run again under the id it had", () => {
		const { jobs } = registry();
		const job = jobs.start({ kind: "shell", label: "sleep 60" });
		job.finish(ended("slept"));
		jobs.delivered(() => false);

		jobs.adopt(job.id, { kind: "shell", label: "sleep 60" });

		expect(jobs.endOf(job.id)).toBeUndefined();
	});

	it("is kept for the last few to end, the oldest let go first", () => {
		const { jobs } = registry();
		const ids = Array.from({ length: ENDED_KEPT + 1 }, () => {
			const job = jobs.start({ kind: "shell", label: "make" });
			job.finish(ended("built"));
			return job.id;
		});

		expect(jobs.endOf(ids[0] ?? ""), "the first to end").toBeUndefined();
		expect(ids.slice(1).map((id) => jobs.endOf(id) !== undefined)).toEqual(
			Array.from({ length: ENDED_KEPT }, () => true),
		);
	});

	it("is kept of nothing once its session has closed", () => {
		const { jobs } = registry();
		const job = jobs.start({ kind: "shell", label: "make" });

		jobs.close();
		job.finish(ended("built"));

		expect(jobs.endOf(job.id)).toBeUndefined();
	});
});
