/**
 * A machine with a run road, as the cases of scripts/head-lands stand
 * one up: the kept machine hgate-run.sh's cases use (an origin whose
 * main holds the package in a folder, and a clone to commit in), and
 * a road folder of the test's own holding inbox/ and ended/, with a
 * folder beside it for what a run sends back.
 */

import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
// Imported only to be named: the two programs every case here runs.
import "../../../../scripts/head-lands/laid-run.sh";
import "../../../../scripts/head-lands/lay.sh";
import { kept, ownFolder } from "../../support/hgate-run.ts";

/** The folder of the repository the harness's gate judges. */
export const PACKAGE = "harness";
/** The two programs, where the repository keeps them. */
const SCRIPTS = join(
	import.meta.dirname,
	"..",
	"..",
	"..",
	"..",
	"scripts",
	"head-lands",
);
export const LAY = readFileSync(join(SCRIPTS, "lay.sh"), "utf8");
export const RUN = join(SCRIPTS, "laid-run.sh");
/** Where main keeps the run a writer lays. */
export const RUN_ON_MAIN = `${PACKAGE}/scripts/head-lands/laid-run.sh`;
/** A writer's address. */
export const WRITER = "KESTR1";

/** A machine whose origin's main holds `files` under the package, and a road. */
export async function withRoad(files: Record<string, string> = {}) {
	const on = await kept({
		[`${PACKAGE}/list.txt`]: "one\ntwo\nthree\nfour\nfive\n",
		...files,
	});
	const road = ownFolder("road");
	mkdirSync(join(road, "inbox"));
	mkdirSync(join(road, "ended"));
	return { ...on, road, carried: ownFolder("carried") };
}

export type Road = Awaited<ReturnType<typeof withRoad>>;

/** How a program ended, and what it said. */
export interface Ended {
	code: number;
	out: string;
	err: string;
}

/**
 * Runs bash on `words` in `cwd` under `env`, the program's text coming
 * down its input where `text` is given, as a writer pipes main's copy.
 */
export function bash(
	words: string[],
	cwd: string,
	env: NodeJS.ProcessEnv,
	text?: string,
): Promise<Ended> {
	return new Promise((resolve, reject) => {
		const child = spawn("bash", words, { cwd, env });
		let out = "";
		let err = "";
		child.stdout.on("data", (chunk: Buffer) => {
			out += chunk.toString();
		});
		child.stderr.on("data", (chunk: Buffer) => {
			err += chunk.toString();
		});
		child.on("error", reject);
		child.on("close", (code) => {
			resolve({ code: code ?? -1, out, err });
		});
		child.stdin.end(text ?? "");
	});
}

/** The run a writer's lay names for `head`, by `again` where one is said. */
export const tagOf = (head: string, again = ""): string =>
	`${WRITER.toLowerCase()}-hl${again}-${head.slice(0, 8)}`;

/** Lays the end of the run `tag` on `on`'s road, as the road does, with its result. */
export function endedWith(
	on: Road,
	tag: string,
	code: number,
	result: string,
): void {
	mkdirSync(join(on.carried, tag, "out"), { recursive: true });
	writeFileSync(join(on.carried, tag, "out", "result.txt"), result);
	writeFileSync(
		join(on.road, "ended", tag),
		`rc=${code} END 2026-01-02T03:04:05Z began 2026-01-02T03:00:00Z\nout: carried\n`,
	);
}
