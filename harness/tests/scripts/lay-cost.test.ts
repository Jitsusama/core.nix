/**
 * The check a writer runs by name before a head is laid: it begins a
 * session on the tree a ref names, restarts it on the checkout as it
 * stands, and says whether the restart costs every running session its
 * cache, with the reason. The pi here is a stand-in that sends what
 * its tree's `request.json` holds, so each case is a small repository
 * whose two trees differ in that file alone.
 */

import { execFile } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { promisify } from "node:util";
import { afterEach, describe, expect, it } from "vitest";
import {
	disposeRepo,
	freshRepo,
	git,
	REAL_GIT_MS,
} from "../support/git-fixture.ts";

const run = promisify(execFile);

const SCRIPT = join(import.meta.dirname, "../../scripts/lay-cost.ts");
const STAND_IN = join(import.meta.dirname, "fixtures/stand-in-pi.mts");

const tool = (name: string) => ({ name, description: `The ${name} tool.` });

let repo: string | undefined;
afterEach(() => {
	disposeRepo(repo);
	repo = undefined;
});

/** A repository whose sessions sent `request` as of its one commit. */
async function laid(request: object): Promise<string> {
	repo = await freshRepo("lay-cost");
	writeFileSync(join(repo, "request.json"), JSON.stringify(request));
	await git(repo, "add", "request.json");
	await git(repo, "commit", "-m", "what a session sends");
	return repo;
}

/**
 * The check's words and how it ended, run on `root` against `ref` with
 * the stand-in pi, or with the checkout's own where `pi` says none.
 */
async function check(
	root: string,
	ref = "HEAD",
	pi: readonly string[] = ["--pi", STAND_IN],
): Promise<{ said: string; code: number }> {
	try {
		const { stdout } = await run(
			process.execPath,
			[SCRIPT, ...pi, "--from", ref, root],
			{ cwd: root },
		);
		return { said: stdout, code: 0 };
	} catch (error) {
		const failed = error as { stdout?: string; code?: number };
		return { said: failed.stdout ?? "", code: failed.code ?? -1 };
	}
}

describe("the check of what a lay costs", { timeout: REAL_GIT_MS }, () => {
	it("passes a tree that leads a request as the ref's does", async () => {
		const root = await laid({ tools: [tool("read"), tool("quest")] });

		expect(await check(root)).toEqual({
			said: expect.stringContaining(
				"Laying this keeps a running session's cache: its next request leads with the same 2 tools",
			),
			code: 0,
		});
	});

	it("refuses a tree that hides a tool the ref's declares", async () => {
		const root = await laid({
			tools: [tool("read"), tool("quest"), tool("work")],
		});
		writeFileSync(
			join(root, "request.json"),
			JSON.stringify({ tools: [tool("read"), tool("work")] }),
		);

		expect(await check(root)).toEqual({
			said: expect.stringContaining(
				"Laying this will cost every running session its cache: the tools that lead its request lose quest, tool 2 of 3, so each tool after it moves.",
			),
			code: 1,
		});
	});

	it("weighs a package that is a folder of its repository", async () => {
		const top = await laid({ tools: [] });
		const root = join(top, "package");
		mkdirSync(root);
		writeFileSync(
			join(root, "request.json"),
			JSON.stringify({ tools: [tool("read"), tool("quest")] }),
		);
		await git(top, "add", "package");
		await git(top, "commit", "-m", "a package in a folder");
		writeFileSync(
			join(root, "request.json"),
			JSON.stringify({ tools: [tool("read")] }),
		);

		expect(await check(root)).toEqual({
			said: expect.stringContaining(
				"the tools that lead its request lose quest, tool 2 of 2",
			),
			code: 1,
		});
	});

	it("says what it weighed: the ref, and the checkout as it stands", async () => {
		const root = await laid({ tools: [] });
		const head = await git(root, "rev-parse", "--short", "HEAD");

		expect((await check(root)).said).toContain(
			`A session begun on HEAD (${head}) and restarted on ${root} as it stands`,
		);
	});

	it("says each time what it never weighs", async () => {
		const root = await laid({ tools: [] });

		const { said } = await check(root);

		expect(said).toContain(
			"Not weighed: the tools a session loads after its first turn",
		);
		expect(said).not.toContain("pnpm-lock.yaml");
	});

	it("says a lockfile that differs brings a pi it did not weigh", async () => {
		const root = await laid({ tools: [] });
		writeFileSync(join(root, "pnpm-lock.yaml"), "lockfileVersion: '9.0'\n");
		await git(root, "add", "pnpm-lock.yaml");
		await git(root, "commit", "-m", "a lockfile");
		writeFileSync(join(root, "pnpm-lock.yaml"), "lockfileVersion: '9.1'\n");

		expect((await check(root)).said).toContain(
			"pnpm-lock.yaml differs from HEAD's",
		);
	});

	it("decides nothing of what is no request, and says so", async () => {
		const root = await laid({ messages: [] });

		expect(await check(root)).toEqual({
			said: expect.stringContaining(
				"Nothing was weighed: what it sent before the restart reads as no request a session sends",
			),
			code: 2,
		});
	});

	it("decides nothing where the checkout has no pi installed", async () => {
		const root = await laid({ tools: [] });

		expect(await check(root, "HEAD", [])).toEqual({
			said: expect.stringContaining("Nothing was weighed: "),
			code: 2,
		});
	});

	it("decides nothing of a ref it can't read, and says so", async () => {
		const root = await laid({ tools: [] });

		expect(await check(root, "no-such-ref")).toEqual({
			said: expect.stringContaining(
				"Nothing was weighed: git names no tree no-such-ref",
			),
			code: 2,
		});
	});
});
