/**
 * A job that waits on the person's approval reads so wherever its
 * state is said: the jobs tool's list and read, and `/jobs`.
 *
 * A job said only `running` while its call stood at an approval
 * panel, so its session took it for hung, stopped it and made the
 * call again, and the person was asked twice for one thing.
 */

import type {
	ExtensionAPI,
	ExtensionCommandContext,
} from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import { showJobs } from "../../../extensions/job-workflow/command.ts";
import {
	createJobs,
	type Jobs,
} from "../../../extensions/job-workflow/jobs.ts";
import { registerJobsTool } from "../../../extensions/job-workflow/tool.ts";

const WAITS = "waits on the person's approval of slack-send";

interface Answer {
	content: { type: string; text?: string }[];
}

interface Tool {
	execute: (
		toolCallId: string,
		params: Record<string, unknown>,
	) => Promise<Answer>;
}

/** A registry as this version builds it. */
function registry(): Jobs {
	return createJobs(
		() => {},
		() => {},
	);
}

/** What the jobs tool answers `params` over `jobs`. */
async function toolSays(
	jobs: Jobs,
	params: Record<string, unknown>,
): Promise<string> {
	let tool: Tool | undefined;
	const pi = {
		registerTool: (registered: Tool) => {
			tool = registered;
		},
	};
	registerJobsTool(pi as unknown as ExtensionAPI, () => jobs);
	if (!tool) throw new Error("the jobs tool was not registered");
	const answer = await tool.execute("call-1", params);
	return answer.content[0]?.text ?? "";
}

/** The rows `/jobs` offers the person over `jobs`. */
async function commandLists(jobs: Jobs): Promise<readonly string[]> {
	let listed: readonly string[] = [];
	const ctx = {
		ui: {
			notify: () => {},
			select: async (_title: string, options: readonly string[]) => {
				listed = options;
				return undefined;
			},
		},
	};
	await showJobs(jobs, ctx as unknown as ExtensionCommandContext);
	return listed;
}

describe("a job whose call stands at an approval panel", () => {
	it("reads so in the jobs tool's list, in place of running", async () => {
		const jobs = registry();
		jobs.start({ kind: "codemode", label: "a script", waitsOn: () => WAITS });
		jobs.start({ kind: "shell", label: "pnpm test" });

		const list = await toolSays(jobs, { action: "list" });

		expect(list).toBe(
			`j1 codemode (${WAITS}): a script\nj2 shell (running): pnpm test`,
		);
	});

	it("reads so when the jobs tool reads it", async () => {
		const jobs = registry();
		jobs.start({
			kind: "codemode",
			label: "a script",
			waitsOn: () => WAITS,
			shown: () => ({ output: "", silentForMs: 90_000 }),
		});

		const read = await toolSays(jobs, { action: "read", id: "j1" });

		expect(read.split("\n")[0]).toBe(`j1 codemode (${WAITS}): a script`);
	});

	it("reads so to the person in /jobs", async () => {
		const jobs = registry();
		jobs.start({ kind: "codemode", label: "a script", waitsOn: () => WAITS });

		expect(await commandLists(jobs)).toEqual([`codemode: a script (${WAITS})`]);
	});

	it("reads as running again once its panel has come down", async () => {
		const jobs = registry();
		let waits: string | undefined = WAITS;
		jobs.start({ kind: "codemode", label: "a script", waitsOn: () => waits });

		waits = undefined;

		expect(await toolSays(jobs, { action: "list" })).toBe(
			"j1 codemode (running): a script",
		);
	});

	it("reads as finished once its work has ended, whatever it waited on", async () => {
		const jobs = registry();
		const job = jobs.start({
			kind: "codemode",
			label: "a script",
			waitsOn: () => WAITS,
		});

		job.finish({ summary: "done" });

		expect(await toolSays(jobs, { action: "list" })).toBe(
			"j1 codemode (finished, result on its way): a script",
		);
	});
});
