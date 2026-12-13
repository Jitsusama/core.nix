/**
 * The guard on a VM check run here as the interceptor applies it to a
 * timed project's run: the run is timed on this machine whatever it
 * times, so it is never told to send it, and the interceptor knows the
 * run by the words this machine's config tells, which it reads for the
 * call (council 000029, F1). The run speaks for its own step alone: VM
 * work in another step of the command is still refused (council
 * 000033, F70).
 */

import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import remoteCheckInterceptor from "../../../extensions/remote-check-interceptor/index.ts";
import { forgetRedirects } from "../../../lib/guardian/apply.ts";
import {
	restoreSessionModes,
	setSessionMode,
} from "../../../lib/guardian/policy.ts";

const COMMAND =
	"node /src/tideline/tools/timed.mjs boot -- nix build --no-link -L .#checks.x86_64-linux.vm-a";

let root: string;
let repo: string;

beforeEach(() => {
	root = mkdtempSync(join(tmpdir(), "timed-run-"));
	// A stand-in for an nix-offload that takes folders, and a public
	// repository whose VM checks it would take.
	const bin = join(root, "bin");
	mkdirSync(bin);
	writeFileSync(
		join(bin, "nix-offload"),
		"#!/bin/sh\nprintf 'tree\\napply\\nout\\nwants\\nfolder\\nchanged\\n'\n",
		{ mode: 0o755 },
	);
	repo = join(root, "public");
	mkdirSync(repo);
	writeFileSync(join(repo, "flake.nix"), "{ }\n");
	for (const args of [
		["init", "-q"],
		["remote", "add", "origin", "https://github.com/Owner/public.git"],
	]) {
		execFileSync("git", args, { cwd: repo, stdio: "ignore" });
	}
	vi.stubEnv("PATH", `${bin}:${process.env.PATH ?? ""}`);
	vi.stubEnv("XDG_CONFIG_HOME", join(root, "config"));
	restoreSessionModes({});
	forgetRedirects();
	setSessionMode("vm-here", "block");
});

afterEach(() => {
	vi.unstubAllEnvs();
	restoreSessionModes({});
	rmSync(root, { recursive: true, force: true });
});

/** A VM check the interceptor can't send: a loop's variable is unread. */
const BESIDE =
	'node /src/tideline/tools/timed.mjs boot -- true && for c in a b; do nix build --no-link -L ".#checks.x86_64-linux.vm-$c"; done';

/** What the interceptor answers `command` on a machine told `words`. */
async function answerWhenTold(
	words: readonly string[],
	command = COMMAND,
): Promise<string | undefined> {
	const config = join(root, "config", "pi", "agentic-harness.pi");
	mkdirSync(config, { recursive: true });
	writeFileSync(
		join(config, "config.json"),
		JSON.stringify({
			version: 1,
			sections: {
				"remote-checks": { repos: ["Owner/public"] },
				workplace: { timedProjects: words },
			},
		}),
	);
	let heard: ((event: unknown, ctx: unknown) => Promise<unknown>) | undefined;
	remoteCheckInterceptor({
		on: (name: string, handler: typeof heard) => {
			if (name === "tool_call") heard = handler;
		},
	} as unknown as ExtensionAPI);
	const input = { command };
	const verdict = await heard?.(
		{
			type: "tool_call",
			toolName: "bash",
			toolCallId: `told-${words.join("-")}-${command.length}`,
			input,
		},
		{ cwd: repo },
	);
	const refused = (verdict as { block?: boolean } | undefined)?.block === true;
	if (refused) return "refused";
	return input.command === command ? undefined : "sent";
}

it("leaves a timed run here though it times a VM check, by the words the config tells", async () => {
	expect({
		toldAnother: await answerWhenTold(["shoal"]),
		told: await answerWhenTold(["tideline"]),
	}).toEqual({ toldAnother: "refused", told: undefined });
});

it("refuses a VM check it can't send though a timed run goes in the step before it", async () => {
	expect({
		toldAnother: await answerWhenTold(["shoal"], BESIDE),
		told: await answerWhenTold(["tideline"], BESIDE),
	}).toEqual({ toldAnother: "refused", told: "refused" });
});
