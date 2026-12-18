/**
 * Where this machine's writes to a code host run, as the review tools
 * are given it: the checkout a call named, then a tree the session
 * asked the work tool for, then the checkout the machine keeps, each
 * taken only where git says its origin is the repository; and whether
 * its host program refuses mutations, as the package config says.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { runCommandsWith } from "../../../extensions/review-integration/commands.ts";
import { hostWritesFor } from "../../../extensions/review-integration/host-writes.ts";
import {
	forgetWorkLayer,
	watchForWorkLayer,
} from "../../../extensions/review-integration/work.ts";
import { WORK_READY } from "../../../lib/core/work/events.ts";
import { packageConfigPath } from "../../../lib/internal/paths.ts";
import { stubPi } from "../support/review-extension.ts";

const WHARF = "https://github.com/Harbour/wharf.git";
const WRITE = ["api", "--method", "POST", "repos/Harbour/wharf/pulls"];

let home = "";
/** Each folder's origin, as git answers it. */
let origins: Record<string, string> = {};
/** The folder each gh call ran in. */
let ranIn: (string | undefined)[] = [];

beforeEach(() => {
	home = mkdtempSync(join(tmpdir(), "host-writes-"));
	vi.stubEnv("HOME", home);
	vi.stubEnv("XDG_CONFIG_HOME", join(home, "config"));
	origins = {};
	ranIn = [];
	runCommandsWith({
		exec: async (command, args, options) => {
			if (command === "gh") ranIn.push(options?.cwd);
			const origin = command === "git" ? origins[args[1] ?? ""] : "";
			return {
				code: origin === undefined ? 128 : 0,
				stdout: origin ?? "",
				stderr: "",
				killed: false,
			};
		},
	});
});
afterEach(() => {
	runCommandsWith(undefined);
	forgetWorkLayer();
	vi.unstubAllEnvs();
	rmSync(home, { recursive: true, force: true });
});

/** A working layer in which session `skiff` asked for the tree at `path`. */
function sessionHolds(path: string) {
	const { pi } = stubPi();
	watchForWorkLayer(pi as never);
	pi.events.emit(WORK_READY, {
		ownWorktrees: async (session: string) =>
			session === "skiff" ? [{ path }] : [],
	});
}

/** A checkout of `origin` kept under the home folder's `src`. */
function machineKeeps(name: string, origin: string): string {
	const kept = join(home, "src", name);
	mkdirSync(join(kept, ".git"), { recursive: true });
	writeFileSync(
		join(kept, ".git", "config"),
		`[remote "origin"]\n\turl = ${origin}\n`,
	);
	origins[kept] = origin;
	return kept;
}

const writes = () => hostWritesFor(() => "skiff");
const write = async (repo: { key: string; localPath?: string }) =>
	(await writes().execFor(repo))("gh", WRITE);

describe("where the review tools' writes to a host run", () => {
	it("is the checkout the call named, where its origin is the repository", async () => {
		origins["/named"] = WHARF;
		sessionHolds("/tree");
		origins["/tree"] = WHARF;

		await write({ key: "github:Harbour/wharf", localPath: "/named" });

		expect(ranIn).toEqual(["/named"]);
	});

	it("is the checkout the review settings name, ahead of a tree the session holds", async () => {
		mkdirSync(join(packageConfigPath(), ".."), { recursive: true });
		writeFileSync(
			packageConfigPath(),
			JSON.stringify({
				version: 1,
				sections: {
					review: {
						repos: [{ match: "github:Harbour/wharf", path: "/settled" }],
					},
				},
			}),
		);
		origins["/settled"] = WHARF;
		sessionHolds("/tree");
		origins["/tree"] = WHARF;

		await write({ key: "github:Harbour/wharf" });

		expect(ranIn).toEqual(["/settled"]);
	});

	it("is a tree the session asked for, where no checkout was named", async () => {
		sessionHolds("/tree");
		origins["/tree"] = WHARF;
		machineKeeps("wharf", WHARF);

		await write({ key: "github:Harbour/wharf" });

		expect(ranIn).toEqual(["/tree"]);
	});

	it("is the checkout the machine keeps, where the session holds no tree of it", async () => {
		sessionHolds("/tree");
		origins["/tree"] = "https://github.com/Harbour/other.git";
		const kept = machineKeeps("wharf", WHARF);

		await write({ key: "github:Harbour/wharf" });

		expect(ranIn).toEqual([kept]);
	});

	it("is wherever a command runs, where the machine names no checkout of it", async () => {
		await write({ key: "github:Harbour/wharf" });

		expect(ranIn).toEqual([undefined]);
	});
});

describe("whether the machine's host program refuses mutations", () => {
	it("is what the package config's review section says, read at each ask", async () => {
		const asked = writes();
		expect(
			await asked.refusesMutations(),
			"a config that names no hostMutations takes mutations",
		).toBe(false);

		mkdirSync(join(packageConfigPath(), ".."), { recursive: true });
		writeFileSync(
			packageConfigPath(),
			JSON.stringify({
				version: 1,
				sections: { review: { hostMutations: "refused" } },
			}),
		);

		expect(
			await asked.refusesMutations(),
			'hostMutations "refused", written since the first ask, is read',
		).toBe(true);
	});
});
