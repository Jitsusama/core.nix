/**
 * A hypha's scratch in a home of its own, and node run there in the
 * agent fence as a node's run of the hypha is or as the account
 * itself, for the tests of what a carry's programs write where the
 * harness's state can't be written.
 */

import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach } from "vitest";
import { sandboxFor } from "../../../../../lib/internal/sandbox/sandbox.ts";
import { folder, removeAll } from "./machines.ts";

const HARNESS = join(import.meta.dirname, "..", "..", "..", "..", "..");
const PI_FENCE = join(HARNESS, "scripts", "pi-fence.ts");

/** The carry's own library, which a program a test writes loads from. */
export const CARRY = join(HARNESS, "lib", "internal", "carry");

/** What keeps node quiet about a package that names no type. */
const QUIET = "--disable-warning=MODULE_TYPELESS_PACKAGE_JSON";

/** Whether this machine lays the agent fence for a command. */
export function fenceLaid(): boolean {
	if (process.platform !== "linux") return false;
	return sandboxFor({ PI_SANDBOX: "fence" }).kind === "fence";
}

/**
 * How long a child is given: the fence is laid and a program loaded
 * in a second or two, and a spawn that waits holds a test file's
 * only thread, where no test's own timer can end it.
 */
const CHILD_WITHIN_MS = 30_000;

/** What a run of node said, and how it ended. */
interface Ran {
	readonly status: number | null;
	readonly out: string;
	/** Both its streams, and why it never ran where it didn't. */
	readonly said: string;
}

/**
 * A home of its own, in a folder `made` holds, with the scratch of
 * the hypha `quest` and the harness's state in it, and what runs
 * node there with `asked`: `fenced` through pi-fence as a node's run
 * is, or as the account itself. Its `program` writes one under the
 * scratch's temporary folder, which a fenced command reads where it
 * can't read a test's own folders, and answers what runs it with
 * `words` and gives the last line it printed, as the record it is.
 */
function fencedHome(made: string[], quest: string) {
	const home = folder(made, "fenced");
	const scratch = join(
		home,
		".cache",
		"pi",
		"agentic-harness.pi",
		"quest-workspace",
		quest,
	);
	const state = join(home, ".local", "state", "pi", "agentic-harness.pi");
	mkdirSync(state, { recursive: true });
	// As a node's run of the hypha has them: its own hypha named, a
	// temporary folder in that hypha's scratch, which is how the fence
	// tells whose scratch a command may write, and nothing of the
	// session this test runs in.
	mkdirSync(join(scratch, "tmp"), { recursive: true });
	const own = Object.entries(process.env).filter(
		([name]) => !name.startsWith("PI_") && !name.startsWith("XDG_"),
	);
	const env = {
		...Object.fromEntries(own),
		HOME: home,
		PI_QUEST: quest,
		TMPDIR: join(scratch, "tmp"),
		PI_QUEST_WORKSPACES: join(scratch, ".."),
	};
	const runs = (fenced: boolean, asked: readonly string[]): Ran => {
		const fence = [QUIET, PI_FENCE, "--kind", "fence", "--folder", scratch];
		const words = fenced ? [...fence, "--", "node", ...asked] : asked;
		const ran = spawnSync("node", words, {
			env,
			encoding: "utf8",
			timeout: CHILD_WITHIN_MS,
		});
		const failed = ran.error ? `\n${ran.error.message}` : "";
		return {
			status: ran.status,
			out: ran.stdout ?? "",
			said: `${ran.stdout ?? ""}\n${ran.stderr ?? ""}${failed}`,
		};
	};
	const program = (name: string, text: string) => {
		const file = join(scratch, "tmp", name);
		writeFileSync(file, text);
		return (fenced: boolean, ...words: readonly string[]) =>
			lastLineOf(runs(fenced, [QUIET, file, ...words]));
	};
	return { home, scratch, state, runs, program };
}

/**
 * What a test file makes its homes by ({@link fencedHome}), each
 * taken away after the test that made it.
 */
export function fencedHomes() {
	const made: string[] = [];
	afterEach(() => removeAll(made));
	return (quest: string) => fencedHome(made, quest);
}

/** The last line `ran` printed, as the record it is; what it said where it is none. */
function lastLineOf(ran: Ran): Record<string, unknown> {
	try {
		const line = ran.out.trim().split("\n").at(-1) ?? "";
		return JSON.parse(line) as Record<string, unknown>;
	} catch {
		// Not a record's line, so said whole for the failure.
		return { unread: ran.said };
	}
}
