import {
	chmod,
	mkdir,
	mkdtemp,
	readFile,
	rm,
	symlink,
	writeFile,
} from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
	type BashOperations,
	createLocalBashOperations,
} from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type {
	SpawnerOperations,
	SpawnerOptions,
} from "../../../lib/internal/shell/spawner.ts";
import { commandTray } from "../../../lib/mesh/sensed.ts";
import {
	errorsFolder,
	runThrough,
	sensedRuns,
	spawnerOfSession,
} from "../../../lib/mesh/sensed-below.ts";
import { runProgram } from "../../../lib/mesh/sprout.ts";
import { quietFor, until } from "../../support/until.ts";

let bin: string;

beforeEach(async () => {
	bin = await mkdtemp(join(tmpdir(), "sensed-below-"));
	// Each read's error output is kept in the runtime folder, here the test's own.
	await mkdir(join(bin, "run"), { mode: 0o700 });
	vi.stubEnv("XDG_RUNTIME_DIR", join(bin, "run"));
});

afterEach(async () => {
	vi.unstubAllEnvs();
	vi.useRealTimers();
	await rm(bin, { recursive: true, force: true });
});

/** A program named `name` in the test's own folder, running `body`. */
async function program(name: string, body: string): Promise<string> {
	const path = join(bin, name);
	await writeFile(path, `#!/bin/sh\n${body}\n`);
	await chmod(path, 0o755);
	return path;
}

/** An environment that finds the test's programs first. */
function env(): NodeJS.ProcessEnv {
	return { ...process.env, PATH: `${bin}:${process.env.PATH ?? ""}` };
}

/**
 * How long a stand-in's saying of its spawner takes where no read
 * begins meanwhile: long enough that one not waiting on it would.
 */
const SAYING_MS = 50;

/**
 * Spawner operations that run each command through pi's own shell,
 * counting each time they were asked to say their spawner again. A
 * saying takes SAYING_MS and is noted as it ends, or as a command
 * begins meanwhile, so a read that didn't wait on it shows before it.
 */
function spawner(commands: string[] = []): SpawnerOperations & {
	retired: number;
	resaid: number;
} {
	const local = createLocalBashOperations();
	let begins: (() => void) | undefined;
	const ops = {
		retired: 0,
		resaid: 0,
		exec: (
			command: string,
			cwd: string,
			settings: Parameters<SpawnerOperations["exec"]>[2],
		) => {
			commands.push(command);
			begins?.();
			return local.exec(command, cwd, settings);
		},
		retire: () => {
			ops.retired += 1;
		},
		spares: async () => true,
		resay: async () => {
			ops.resaid += 1;
			await new Promise<void>((said) => {
				begins = said;
				// A real pause is the point: that no read begins meanwhile is an
				// absence, with no event to wait on.
				setTimeout(said, SAYING_MS);
			});
			begins = undefined;
			commands.push("said again");
			return "taken" as const;
		},
	};
	return ops;
}

describe("a program run through a shell's operations", () => {
	it("keeps its output and its error output apart", async () => {
		await program("talker", `echo "out $1"; echo "err $2" >&2; exit 3`);
		const ran = await runThrough(spawner())("talker", ["a b", "it's"], {
			cwd: "/",
			timeoutMs: 10_000,
			env: env(),
		});
		expect(ran).toEqual({ code: 3, stdout: "out a b\n", stderr: "err it's\n" });
	});

	it("says a program that isn't there is missing", async () => {
		const ran = await runThrough(spawner())("no-such-program-here", [], {
			cwd: "/",
			timeoutMs: 10_000,
			env: env(),
		});
		expect(ran.missing, "a program not on the path is said missing").toBe(true);
	});

	it("says a folder that's gone, without running anything", async () => {
		await program("talker", "echo ran");
		const ran = await runThrough(spawner())("talker", [], {
			cwd: join(bin, "gone"),
			timeoutMs: 10_000,
			env: env(),
		});
		expect(ran).toMatchObject({ code: null, noFolder: true, stdout: "" });
	});

	it("is stopped once its time passes", async () => {
		await program("sleeper", "exec sleep 30");
		const ran = await runThrough(spawner())("sleeper", [], {
			cwd: "/",
			timeoutMs: 200,
			env: env(),
		});
		expect(ran.timedOut, "a read past its time is said timed out").toBe(true);
	});

	it("is stopped when whoever asked stops it", async () => {
		await program("sleeper", "exec sleep 30");
		const asked = new AbortController();
		const running = runThrough(spawner())("sleeper", [], {
			cwd: "/",
			timeoutMs: 10_000,
			env: env(),
			signal: asked.signal,
		});
		// any time: the program sleeps 30 s, so a stop at any moment before
		// then, the program started or not, must end it as stopped.
		setTimeout(() => asked.abort(), 100);
		expect(
			(await running).stopped,
			"a read its asker stops is said stopped",
		).toBe(true);
	});
});

describe("each session's reads", () => {
	it("run as pi's own child where the process hosts no sessions", () => {
		const runs = sensedRuns({
			sharing: () => false,
			spawnerFor: () => spawner(),
		});
		expect(runs.runFor("session-a")).toBe(runProgram);
	});

	it("keep one spawner for a session however often it reads", () => {
		const made: string[] = [];
		const runs = sensedRuns({
			sharing: () => true,
			spawnerFor: (session) => {
				made.push(session);
				return spawner();
			},
		});
		runs.runFor("session-a");
		runs.runFor("session-a");
		runs.runFor("session-b");
		expect(made).toEqual(["session-a", "session-b"]);
	});

	it("retire the session's spawner as it ends, and only its own", () => {
		const made = new Map<string, ReturnType<typeof spawner>>();
		const runs = sensedRuns({
			sharing: () => true,
			spawnerFor: (session) => {
				const one = spawner();
				made.set(session, one);
				return one;
			},
		});
		runs.runFor("session-a");
		runs.runFor("session-b");
		runs.retire("session-a");
		expect(made.get("session-a")?.retired).toBe(1);
		expect(made.get("session-b")?.retired).toBe(0);
	});
});

describe("the tray of a session on a host", () => {
	it("is read below the asking session's spawner, and answers what it read", async () => {
		await program(
			"mycelium",
			`[ "$PI_SESSION_ID" = session-a ] || exit 77; echo '{"cell":"7M6JKG","seq":1}'`,
		);
		vi.stubEnv("PATH", env().PATH);
		const commands: string[] = [];
		const asked: string[] = [];
		const runs = sensedRuns({
			sharing: () => true,
			spawnerFor: (session) => {
				asked.push(session);
				return spawner(commands);
			},
		});
		const tray = commandTray(
			() => "7M6JKG",
			() => "session-a",
			runs,
		);
		const answer = await tray.read();
		expect(asked).toEqual(["session-a"]);
		expect(commands).toHaveLength(1);
		expect(commands[0]).toContain("exec 'mycelium' 'sensed' '--cell' '7M6JKG'");
		expect(answer).not.toHaveProperty("unanswered");
	});
});

describe("a session's spawner", () => {
	it("is said for the session, and reaps no other session's", () => {
		const given: (SpawnerOptions | undefined)[] = [];
		const fallback: BashOperations = createLocalBashOperations();
		spawnerOfSession("session-a", fallback, (passed, options) => {
			expect(passed).toBe(fallback);
			given.push(options);
			return spawner();
		});
		expect(given).toHaveLength(1);
		expect(given[0]?.session).toBe("session-a");
		expect(given[0]?.reap?.()).toBeUndefined();
	});

	it("is given back once no read has run through it for a while", async () => {
		await program("talker", "echo ran");
		vi.stubEnv("PATH", env().PATH);
		const made: ReturnType<typeof spawner>[] = [];
		const runs = sensedRuns({
			sharing: () => true,
			idle: 50,
			spawnerFor: () => {
				const one = spawner();
				made.push(one);
				return one;
			},
		});
		await runs.runFor("session-a")("talker", [], {
			cwd: "/",
			timeoutMs: 10_000,
		});
		await until(
			"the idle spawner to be given back",
			() => made[0]?.retired === 1,
		);
		runs.runFor("session-a");
		expect(made).toHaveLength(2);
	});

	it("is kept while a read runs through it", async () => {
		await program("sleeper", "sleep 0.3; echo done");
		vi.stubEnv("PATH", env().PATH);
		const made: ReturnType<typeof spawner>[] = [];
		const runs = sensedRuns({
			sharing: () => true,
			idle: 50,
			spawnerFor: () => {
				const one = spawner();
				made.push(one);
				return one;
			},
		});
		const reading = runs.runFor("session-a")("sleeper", [], {
			cwd: "/",
			timeoutMs: 10_000,
		});
		// Three idle spans pass while the 0.3 s read still runs.
		await quietFor(50, 3);
		expect(made[0]?.retired, "a spawner with a read running is kept").toBe(0);
		expect((await reading).stdout).toBe("done\n");
	});

	it("says once on the host's log where the session's reads fall to pi's own shell", async () => {
		await program("talker", "echo ran");
		vi.stubEnv("PATH", env().PATH);
		const said: string[] = [];
		const runs = sensedRuns({
			sharing: () => true,
			say: (line) => said.push(line),
			// A spawner lost from the start hands every command to the fallback.
			spawnerFor: (_session, fallback) => ({
				exec: (command, cwd, settings) => fallback.exec(command, cwd, settings),
				retire: () => undefined,
				spares: async () => true,
				resay: async () => "unsaid",
			}),
		});
		const run = runs.runFor("session-a");
		const ran = await run("talker", [], { cwd: "/", timeoutMs: 10_000 });
		await run("talker", [], { cwd: "/", timeoutMs: 10_000 });
		expect(ran.stdout).toBe("ran\n");
		expect(said).toHaveLength(1);
		expect(said[0]).toContain("session-a: ");
	});
});

describe("a read the node refuses for holding no word for its spawner", () => {
	/** What the node says of a spawner its host hasn't said, in its own words. */
	const NO_WORD =
		"this asks below pi host process 7 through a pi-spawner this node can't tie to a session the host proves: it holds no word for the spawner, as where the host hasn't said it since this node started or its word was refused (the node's log says why), or a process on the line has changed since";

	/** A read of session-a's through a spawner stand-in, and what that was asked. */
	async function readBelow(name: string) {
		vi.stubEnv("PATH", env().PATH);
		const commands: string[] = [];
		const runs = sensedRuns({
			sharing: () => true,
			spawnerFor: () => spawner(commands),
		});
		const ran = await runs.runFor("session-a")(name, [], {
			cwd: "/",
			timeoutMs: 10_000,
		});
		const asked = commands.map((one) => (one === "said again" ? one : "read"));
		return { ran, asked };
	}

	it("has the spawner said again and is run once more, ending on what that says", async () => {
		const once = join(bin, "refused-once");
		await program(
			"reader",
			`[ -e '${once}' ] && { echo read; exit 0; }; : > '${once}'; echo "${NO_WORD}" >&2; exit 77`,
		);

		const { ran, asked } = await readBelow("reader");

		expect(asked, "what the spawner was asked, in turn").toEqual([
			"read",
			"said again",
			"read",
		]);
		expect(ran, "what the read came to").toEqual({
			code: 0,
			stdout: "read\n",
			stderr: "",
		});
	});

	it("ends on the second refusal, asking no third time", async () => {
		await program("reader", `echo "${NO_WORD}" >&2; exit 77`);

		const { ran, asked } = await readBelow("reader");

		expect(asked, "what the spawner was asked, in turn").toEqual([
			"read",
			"said again",
			"read",
		]);
		expect(ran, "what the read came to").toEqual({
			code: 77,
			stdout: "",
			stderr: `${NO_WORD}\n`,
		});
	});

	it("is run once where the node refuses it for anything else", async () => {
		await program(
			"reader",
			`echo "the session that asks isn't the cell it names" >&2; exit 77`,
		);

		const { ran, asked } = await readBelow("reader");

		expect(asked, "what the spawner was asked").toEqual(["read"]);
		expect(ran.code, "how the read ended").toBe(77);
	});
});

describe("a session with no runtime folder of its account's alone", () => {
	it("reads by pi's own process, as before, and says so once", () => {
		const said: string[] = [];
		const made: string[] = [];
		const runs = sensedRuns({
			sharing: () => true,
			say: (line) => said.push(line),
			under: () => undefined,
			spawnerFor: (session) => {
				made.push(session);
				return spawner();
			},
		});
		expect(runs.runFor("session-a")).toBe(runProgram);
		expect(runs.runFor("session-a")).toBe(runProgram);
		expect(made).toEqual([]);
		expect(said).toHaveLength(1);
		expect(said[0]).toContain("session-a: ");
	});

	it("is one shared with other accounts", async () => {
		const open = join(bin, "open");
		await mkdir(open, { mode: 0o755 });
		await chmod(open, 0o755);
		expect(errorsFolder({ XDG_RUNTIME_DIR: open })).toBeUndefined();
		expect(errorsFolder({})).toBeUndefined();
	});
});

describe("what a read runs through a spawner", () => {
	it("files it under no quest, so reads in and out of a quest share one spawner", async () => {
		await program("talker", 'echo "quest=${PI_QUEST:-none}"');
		const ran = await runThrough(spawner())("talker", [], {
			cwd: "/",
			timeoutMs: 10_000,
			env: { ...env(), PI_QUEST: "QEST-1" },
		});
		expect(ran.stdout).toBe("quest=none\n");
	});

	it("never writes its error output through a link planted where it goes", async () => {
		const victim = join(bin, "victim");
		await writeFile(victim, "kept\n");
		await program("talker", "echo said >&2");
		// A shell that plants the link before the run, as a fenced command
		// writing to the same temp could.
		const local = createLocalBashOperations();
		const planting: BashOperations = {
			exec: async (command, cwd, settings) => {
				const folder = /2>'([^']+)\/stderr'/.exec(command)?.[1];
				if (folder) await symlink(victim, join(folder, "stderr"));
				return local.exec(command, cwd, settings);
			},
		};
		await runThrough(planting)("talker", [], {
			cwd: "/",
			timeoutMs: 10_000,
			env: env(),
		});
		expect(await readFile(victim, "utf8")).toBe("kept\n");
	});

	it("keeps its error output where the temporary folder isn't", async () => {
		await program("talker", 'readlink "/proc/$$/fd/2" >&2');
		const ran = await runThrough(spawner())("talker", [], {
			cwd: "/",
			timeoutMs: 10_000,
			env: env(),
		});
		const kept = join(bin, "run", "pi-fence", "sensed");
		expect(ran.stderr.slice(0, kept.length)).toBe(kept);
	});

	it("never reads back a file a link put in its error output's place", async () => {
		const victim = join(bin, "victim");
		await writeFile(victim, "secret\n");
		await program(
			"swapper",
			`at=$(readlink "/proc/$$/fd/2"); rm "$at"; ln -s '${victim}' "$at"; exit 1`,
		);
		const ran = await runThrough(spawner())("swapper", [], {
			cwd: "/",
			timeoutMs: 10_000,
			env: env(),
		});
		expect(ran.code).toBe(1);
		expect(ran.stderr).not.toContain("secret");
	});

	it("says a program killed by a signal has no exit code", async () => {
		await program("dier", "kill -9 $$");
		const ran = await runThrough(spawner())("dier", [], {
			cwd: "/",
			timeoutMs: 10_000,
			env: env(),
		});
		expect(ran.code).toBeNull();
	});
});
