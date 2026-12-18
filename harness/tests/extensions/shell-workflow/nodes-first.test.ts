/**
 * The node's mycelium through the agent's own bash: a command a session
 * types finds the program its machine's node runs first, whatever its
 * search path named before, and runs as it would where the node names
 * none.
 */

import { chmodSync, mkdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, describe, expect, it, vi } from "vitest";
import { agentBash } from "../../../extensions/shell-workflow/agent-bash.ts";
import { nodesFirst } from "../../../lib/internal/shell/nodes-first.ts";
import { scratchFolder } from "../../support/firings-scratch.ts";

const scratch = scratchFolder("nodes-first-");
afterEach(() => vi.unstubAllEnvs());

/** A folder in the scratch one holding a `mycelium` that says `word`. */
function build(word: string): string {
	const bin = join(scratch(), word, "bin");
	mkdirSync(bin, { recursive: true });
	writeFileSync(join(bin, "mycelium"), `#!/bin/sh\necho ${word}\n`);
	chmodSync(join(bin, "mycelium"), 0o755);
	return bin;
}

/** What `command` prints, run by the agent's bash on a machine whose node's folder is `nodes`. */
async function run(
	nodes: (env: NodeJS.ProcessEnv) => string | undefined,
	command: string,
): Promise<string> {
	const bash = agentBash(
		tmpdir(),
		{},
		{ kind: "none" },
		undefined,
		{},
		undefined,
		nodes,
	);
	try {
		const result = await bash.execute(
			"t",
			{ command },
			undefined,
			undefined,
			undefined as never,
		);
		return result.content[0]?.type === "text" ? result.content[0].text : "";
	} finally {
		bash.retire();
	}
}

describe("a command a session types", () => {
	it("runs the mycelium its node runs, not the older one its search path names", async () => {
		const older = build("older");
		const newer = build("newer");
		vi.stubEnv("PATH", `${older}:${process.env.PATH}`);

		expect((await run(() => newer, "mycelium")).trim()).toBe("newer");
	});

	it("runs the search path's where the node names none", async () => {
		const older = build("older");
		vi.stubEnv("PATH", `${older}:${process.env.PATH}`);

		expect((await run(() => undefined, "mycelium")).trim()).toBe("older");
	});
});

describe("an environment with the node's folder first", () => {
	it("names it once, ahead of every folder it had", () => {
		const env = { PATH: "/a:/node/bin:/b", HOME: "/home/someone" };

		expect(nodesFirst(env, () => "/node/bin")).toEqual({
			PATH: "/node/bin:/a:/b",
			HOME: "/home/someone",
		});
	});

	it("reads the folder by the command's own environment", () => {
		const env = { PATH: "/a", MYCELIUM_REALM: "work" };
		const read: NodeJS.ProcessEnv[] = [];

		nodesFirst(env, (given) => {
			read.push(given);
			return undefined;
		});

		expect(read).toEqual([env]);
	});

	it.each([
		["the node names no program", () => undefined],
		[
			"the read of it throws",
			() => {
				throw new Error("no machine's name");
			},
		],
	])("is as it was where %s", (_what, folder) => {
		const env = { PATH: "/a:/b" };

		expect(nodesFirst(env, folder)).toBe(env);
	});

	it("is the folder alone where no search path was set", () => {
		expect(nodesFirst({}, () => "/node/bin")).toEqual({ PATH: "/node/bin" });
	});
});
