/**
 * A cloud room the merge gates are run on, for the tests of what they
 * do there: a clone of a bare origin on a machine with no nix-offload
 * keeper, stand-ins on its PATH for the tools a run looks for, a change
 * committed with the check it carries, and a gate's answer for a commit
 * with what it kept of the run.
 */

import { execFile } from "node:child_process";
import {
	chmodSync,
	copyFileSync,
	mkdirSync,
	readFileSync,
	symlinkSync,
	writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { promisify } from "node:util";
import { isRecord } from "../../../lib/internal/record.ts";
import {
	bareOrigin,
	cloneAt,
	folder,
} from "../../lib/internal/carry/support/machines.ts";
import { git } from "../../support/git-fixture.ts";
// Imported only to be named, so `--changed` runs the files that use
// these when one changes alone: how a room's name begins, the check a
// commit carries, and the stand-ins for it and for pnpm.
import "../../../scripts/gate-room.sh";
import "../../../scripts/lent-check-run.sh";
import "../gate-here-check.sh";
import "../gate-here-pnpm.sh";

const run = promisify(execFile);
/** The tools a gate's words name, which it finds in the profiles. */
const TOOLS = ["bash", "mycelium", "fd", "rg", "script"] as const;
/**
 * A cloud room's name: how the gates' own script says one begins, then
 * a made-up rest, so the name is a room's for as long as the scripts
 * say what a room is.
 */
export const ROOM = `${roomBegins()}kestrel-1796380160`;

/** How gate-room.sh says a cloud room's name begins. */
function roomBegins(): string {
	const script = join(
		import.meta.dirname,
		"..",
		"..",
		"..",
		"scripts",
		"gate-room.sh",
	);
	const begins = /^GATE_ROOM_PREFIX=(\S+)$/m.exec(
		readFileSync(script, "utf8"),
	)?.[1];
	if (begins === undefined)
		throw new Error("gate-room.sh sets no GATE_ROOM_PREFIX");
	return begins;
}

/** A program on the stand-in PATH. */
export function program(bin: string, name: string, script: string): void {
	writeFileSync(join(bin, name), `#!/usr/bin/env bash\n${script}\n`);
	chmodSync(join(bin, name), 0o755);
}

/** The check a commit carries, scripts/lent-check-run.sh's stand-in. */
export const CHECK = readFileSync(
	join(import.meta.dirname, "..", "gate-here-check.sh"),
	"utf8",
);
/** pnpm's stand-in, which runs test:host's. */
const PNPM = join(import.meta.dirname, "..", "gate-here-pnpm.sh");

/**
 * A harness clone on a machine with no keeper, named `ROOM` unless a
 * case says otherwise, with a runtime, a profile of the tools a gate's words name, and
 * stand-ins for the tools a run here looks for. It goes with what
 * `made` holds.
 */
export async function machine(made: string[]) {
	const origin = await bareOrigin(made);
	const checkout = await cloneAt(origin, join(folder(made, "clone"), "h"));
	const state = folder(made, "state");
	const runtime = folder(made, "runtime");
	const profile = folder(made, "profile");
	const store = folder(made, "store");
	for (const tool of TOOLS) {
		const home = join(store, `0000-${tool}`, "bin");
		mkdirSync(home, { recursive: true });
		writeFileSync(join(home, tool), "");
		chmodSync(join(home, tool), 0o755);
		symlinkSync(join(home, tool), join(profile, tool));
	}
	const bin = folder(made, "bin");
	program(
		bin,
		"nix-offload",
		'[[ "$1 $2" == "passed ran" ]] || exit 64\nexit 69',
	);
	program(bin, "hostname", 'echo "$FAKE_HOST"');
	program(bin, "gcc", "exit 0");
	// The realm's machines, asked for, are what the case says in
	// FAKE_MACHINES, or none; anything else it is asked passes.
	program(
		bin,
		"mycelium",
		'if [[ $3 == machines ]]; then printf "%s\\n" "$FAKE_MACHINES"; fi\nexit 0',
	);
	// A stand-in for the node a run here looks for, which still walks what
	// a host's program reaches when host-gate.sh asks it to.
	program(
		bin,
		"node",
		`if [[ "$1" == */host-reach.ts ]]; then exec "${process.execPath}" "$@"; fi\nexit 0`,
	);
	copyFileSync(PNPM, join(bin, "pnpm"));
	chmodSync(join(bin, "pnpm"), 0o755);
	const runs = join(folder(made, "runs"), "runs");
	writeFileSync(runs, "");
	return { checkout, state, runtime, profile, bin, runs, origin };
}

export type Machine = Awaited<ReturnType<typeof machine>>;

/** Commits `files`, and the check, on a branch of its own. */
export function change(on: Machine, ...files: string[]): Promise<string> {
	return commit(on, files, CHECK);
}

/**
 * Commits `files`, and `check` as the check a commit carries, on a
 * branch of its own. Each file holds its own name, but one `texts`
 * gives a text.
 */
export async function commit(
	on: Machine,
	files: string[],
	check: string,
	texts: Record<string, string> = {},
): Promise<string> {
	await git(on.checkout, "checkout", "-q", "-B", "work", "origin/main");
	const carried = "scripts/lent-check-run.sh";
	const held: Record<string, string> = { ...texts, [carried]: check };
	const all = [...files, carried];
	for (const file of all) {
		const path = join(on.checkout, file);
		mkdirSync(dirname(path), { recursive: true });
		writeFileSync(path, held[file] ?? file);
	}
	await git(on.checkout, "add", ...all);
	await git(on.checkout, "commit", "-q", "-m", `change ${files.join(" ")}`);
	return git(on.checkout, "rev-parse", "HEAD");
}

/** What a gate on `on` is run with, on a machine named `host`. */
export function gateEnv(
	on: Machine,
	host = ROOM,
	given: NodeJS.ProcessEnv = {},
): NodeJS.ProcessEnv {
	return {
		PATH: `${on.bin}:${process.env.PATH ?? ""}`,
		HOME: on.state,
		XDG_STATE_HOME: on.state,
		PI_HOST_RUNTIME: on.runtime,
		HOST_TEST_PROFILES: on.profile,
		FAKE_HOST: host,
		FAKE_RUNS: on.runs,
		// Never the build this machine's own node published: the stand-in
		// mycelium is a script, so the gate would look behind it.
		HOST_GATE_PUBLISHED: join(on.state, "published-none"),
		...given,
	};
}

/** What `gate` answers for `sha` on a machine named `host`. */
export async function answer(
	on: Machine,
	gate: string,
	sha: string,
	host = ROOM,
	given: NodeJS.ProcessEnv = {},
): Promise<{ code: number; said: string }> {
	const env = gateEnv(on, host, given);
	try {
		const { stdout, stderr } = await run("bash", [gate, sha], {
			cwd: on.checkout,
			env,
		});
		return { code: 0, said: stdout + stderr };
	} catch (error) {
		if (!isRecord(error)) throw error;
		const { code, stdout, stderr } = error;
		return {
			code: typeof code === "number" ? code : -1,
			said: `${typeof stdout === "string" ? stdout : ""}${typeof stderr === "string" ? stderr : ""}`,
		};
	}
}

/** Where the gates keep their store, and what a run here said. */
export function gateHome(on: Machine): string {
	return join(on.state, "pi", "agentic-harness.pi", "merge-gate");
}

/**
 * What the run of `check` at `sha` said, as the gate kept it, less the
 * line the gate opens the file with, which names the run's origin.
 */
export function kept(on: Machine, sha: string, check: string): string {
	const said = readFileSync(
		join(gateHome(on), "here", `${sha}.${check}.log`),
		"utf8",
	);
	return said.replace(/^gate-here: a run for origin .*\n/, "");
}

/** How many times a check ran on `on`. */
export function runs(on: Machine): number {
	return readFileSync(on.runs, "utf8").split("\n").filter(Boolean).length;
}
