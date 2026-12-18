/**
 * The registered `bash` is pi's bash built with the person's settings:
 * a command prefix in settings.json still applies, and the agent's
 * commands still get no editor to wait on.
 */

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	utimesSync,
	writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { EventBus, ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import shellWorkflow from "../../../extensions/shell-workflow/index.ts";
import { outlivingIt } from "../../../extensions/shell-workflow/outliving.ts";
import { type Host, installHost } from "../../../lib/core/session/host.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import { OFF } from "../../../lib/internal/fence/fence-stage.ts";
import { stateDir } from "../../../lib/internal/paths.ts";
import { FENCE_UNSAID } from "../../../lib/internal/sandbox/fence-told.ts";
import { SANDBOX_VARIABLE } from "../../../lib/internal/sandbox/sandbox.ts";
import { TIMER_WORK } from "../../../lib/internal/shell/timer-work.ts";
import {
	announceJobHost,
	type Job,
	type JobOutcome,
	type JobSpec,
} from "../../../lib/jobs/host.ts";
import { offerCarried } from "../../../lib/jobs/take-up.ts";
import { until } from "../../support/until.ts";

interface Tool {
	name: string;
	promptGuidelines?: string[];
	parameters: { properties: Record<string, unknown> };
	execute: (
		id: string,
		params: unknown,
		signal: undefined,
		onUpdate: undefined,
		ctx: unknown,
	) => Promise<{ content: { type: string; text?: string }[] }>;
}

let agentDir: string;
let saved: string | undefined;
let tool: Tool | undefined;
let sessionStart: ((event: unknown, ctx: unknown) => Promise<void>) | undefined;
let bus: EventBus;

beforeEach(() => {
	saved = process.env.PI_CODING_AGENT_DIR;
	agentDir = mkdtempSync(join(tmpdir(), "shell-workflow-"));
	process.env.PI_CODING_AGENT_DIR = agentDir;
	// Unfenced, whatever runs the tests: these cases are about pi's bash
	// and the person's settings, and a fenced session's sandbox, asked for
	// as the extension loads, can't be had inside its own fence.
	vi.stubEnv(SANDBOX_VARIABLE, OFF);
	// As a host's user service has them from the user manager, and put
	// back after each case, since loading the extension changes them.
	vi.stubEnv("SSH_ASKPASS", "/run/current-system/sw/bin/ssh-askpass");
	vi.stubEnv("SSH_ASKPASS_REQUIRE", "prefer");
	vi.stubEnv("GIT_ASKPASS", "/run/current-system/sw/bin/ssh-askpass");
	// The person's own, which pi's editor and pager are read from.
	vi.stubEnv("EDITOR", "nvim");
	vi.stubEnv("PAGER", "less");
	vi.stubEnv("GIT_TERMINAL_PROMPT", "1");
	writeFileSync(
		join(agentDir, "settings.json"),
		JSON.stringify({ shellCommandPrefix: "export WIRED=yes" }),
	);
	bus = createEventBus();
	const pi = {
		events: bus,
		on: (event: string, handler: typeof sessionStart) => {
			if (event === "session_start") sessionStart = handler;
		},
		registerTool: (definition: Tool) => {
			tool = definition;
		},
	};
	shellWorkflow(pi as unknown as ExtensionAPI);
});

afterEach(() => {
	if (saved === undefined) delete process.env.PI_CODING_AGENT_DIR;
	else process.env.PI_CODING_AGENT_DIR = saved;
	rmSync(agentDir, { recursive: true, force: true });
	vi.unstubAllEnvs();
});

const ctx = (mode = "tui") => ({
	mode,
	cwd: agentDir,
	isProjectTrusted: () => false,
	// pi's bash names the session to the command it runs.
	sessionManager: {
		getSessionId: () => "session-1",
		getSessionFile: () => undefined,
	},
});

/** Whether the pass's stamp says it ended. */
function endedBy(stamp: string): boolean {
	try {
		return "ended" in JSON.parse(readFileSync(stamp, "utf-8"));
	} catch {
		// Not yet written, or between its two writes.
		return false;
	}
}

describe("node's compiled code in pi's state", () => {
	// Where a pi has no runtime folder to compile into, node's cache
	// lies on disk in pi's state, and nothing else ever takes an entry.
	it("loses what nothing used for a week as a session starts", async () => {
		const within = join(stateDir("node-compile-cache"), "v24-x64-aa");
		mkdirSync(within, { recursive: true });
		const idle = join(within, "0a1b");
		const used = join(within, "2c3d");
		writeFileSync(idle, "compiled");
		writeFileSync(used, "compiled");
		const then = new Date(Date.now() - 8 * 24 * 60 * 60 * 1000);
		utimesSync(idle, then, then);
		try {
			await sessionStart?.({ type: "session_start" }, ctx());

			await until("the idle entry goes", () => !existsSync(idle));
			// Judged once the pass says it ended, so the kept one was met.
			await until("the pass ends", () =>
				endedBy(join(stateDir("node-compile-cache"), ".aged.json")),
			);
			expect(existsSync(used), `${used} is kept`).toBe(true);
		} finally {
			rmSync(stateDir("node-compile-cache"), {
				recursive: true,
				force: true,
			});
		}
	});
});

describe("pi's own process", () => {
	// The work tool's git and a council's checkout run from pi, not from
	// the agent's shell, so the shell's environment never reaches them.
	it("has git and ssh ask nothing on the person's screen once loaded", () => {
		expect(process.env).toMatchObject({
			GIT_ASKPASS: "",
			SSH_ASKPASS: "",
			SSH_ASKPASS_REQUIRE: "never",
		});
	});

	// Only the askpass settings: an editor of `true` here would end pi's
	// own edits unsaved, and a pager of `cat` would page nothing.
	it("keeps the person's editor, pager and terminal prompt", () => {
		expect(process.env).toMatchObject({
			EDITOR: "nvim",
			PAGER: "less",
			GIT_TERMINAL_PROMPT: "1",
		});
	});
});

describe("the registered bash", () => {
	it("replaces pi's and offers background", () => {
		expect(tool?.name).toBe("bash");
		expect(Object.keys(tool?.parameters.properties ?? {})).toEqual([
			"command",
			"timeout",
			"background",
		]);
	});

	it("runs with the person's command prefix and no editor", async () => {
		await sessionStart?.({ type: "session_start" }, ctx());
		const result = await tool?.execute(
			"t1",
			{ command: 'printf "%s %s %s" "$WIRED" "$GIT_EDITOR" "$PI_SESSION_ID"' },
			undefined,
			undefined,
			ctx(),
		);

		expect(result?.content[0]?.text).toBe("yes true session-1");
	});

	// It reads the shell's command line from /proc, which a Mac lacks.
	it.skipIf(!existsSync("/proc/self/cmdline"))(
		"keeps the command, its prefix included, off the shell's command line",
		async () => {
			await sessionStart?.({ type: "session_start" }, ctx());
			const result = await tool?.execute(
				"t2",
				{ command: "tr '\\0' ' ' < /proc/$$/cmdline" },
				undefined,
				undefined,
				ctx(),
			);

			const shown = result?.content[0]?.text ?? "";
			expect(shown).toContain("eval");
			expect(shown).not.toContain("WIRED");
			expect(shown).not.toContain("cmdline");
		},
	);
});

// 80ECO2's fenced `pi -p` proof on 2026-11-11: a command handed off after
// the minute was killed as the run ended, and its result never came.
describe("a run that ends with its prompts", () => {
	const started: JobSpec[] = [];
	// Stops what a case's job still runs once it has read it.
	let stop: AbortController;

	beforeEach(() => {
		started.length = 0;
		stop = new AbortController();
		announceJobHost(bus, {
			start: (spec) => {
				started.push(spec);
				return {
					id: "j1",
					signal: stop.signal,
					finish: () => undefined,
					onDelivered: () => undefined,
					withdraw: () => false,
				};
			},
		});
	});

	const run = async (mode: string) => {
		await sessionStart?.({ type: "session_start" }, ctx(mode));
		return await tool?.execute(
			"t3",
			{ command: "printf ran", background: true },
			undefined,
			undefined,
			ctx(mode),
		);
	};

	it.each(["print", "json"])(
		"keeps a %s run's command in the call, since its job would die as the run ends",
		async (mode) => {
			const result = await run(mode);

			expect(
				result?.content[0]?.text,
				"the command's own result, not a hand-off",
			).toBe("ran");
			expect(started, "no job was started for it").toEqual([]);
		},
	);

	it("still hands a session's command to a job when the session goes on", async () => {
		const result = await run("tui");

		expect(
			result?.content[0]?.text,
			"the call says the command moved",
		).toContain("background command j1");
		expect(started, "one job holds the command").toHaveLength(1);
	});

	it("hands a timer's job its time limit, for the machine that runs it again", async () => {
		await sessionStart?.({ type: "session_start" }, ctx());
		const before = Date.now();

		await tool?.execute(
			"t4",
			{ command: "sleep 600", timeout: 900, background: true },
			undefined,
			undefined,
			ctx(),
		);
		const work = started[0]?.carry?.anywhere?.();
		stop.abort();

		expect(work).toEqual({
			kind: TIMER_WORK,
			command: "sleep 600",
			startedAt: expect.any(Number),
			deadline: expect.any(Number),
		});
		const limit = Number(work?.deadline) - Number(work?.startedAt);
		expect(limit, "fifteen minutes from its start").toBe(900_000);
		expect(
			Number(work?.startedAt) >= before,
			`started as the call was made: ${work?.startedAt} against ${before}`,
		).toBe(true);
	});
});

// 16 December 2026: ninety-one sessions had waits out, most of them a
// timer, and a carry to another machine stopped each for good.
describe("a timer a carry to another machine left", () => {
	/** Its work as the log it came in says it, its sleep long spent. */
	const left = (command: string) => ({
		kind: TIMER_WORK,
		command,
		startedAt: Date.now() - 700_000,
	});

	/** A job as the jobs' keeper adopts one, keeping its end. */
	function adopted(stop = new AbortController()) {
		const outcomes: JobOutcome[] = [];
		const job: Job = {
			id: "j5",
			signal: stop.signal,
			finish: (outcome) => void outcomes.push(outcome),
			onDelivered: () => {},
			withdraw: () => false,
		};
		return { job, outcomes };
	}

	it("is run again by the session's own bash, once it stands, and its end said as the call's", async () => {
		// Taken up as the jobs' keeper starts, before this extension has.
		const taking = offerCarried(
			bus,
			left('sleep 600; echo "the count is due"'),
		);
		const { job, outcomes } = adopted();
		taking?.start(job);
		expect(taking?.carry?.anywhere?.(), "still one any machine runs").toEqual(
			expect.objectContaining({ kind: TIMER_WORK }),
		);

		await sessionStart?.({ type: "session_start" }, ctx());
		await until("its end is said", () => outcomes.length > 0);

		expect(outcomes).toEqual([
			{
				summary: expect.stringMatching(
					/^`sleep 600; echo "the count is due"` exited 0 after 11 minutes 4\ds\.\nthe count is due$/,
				),
				said: {
					how: expect.stringMatching(/^exited 0 after 11 minutes 4\ds$/),
					output: "the count is due",
				},
			},
		]);
	});

	it("is run again at once where the session already stands", async () => {
		await sessionStart?.({ type: "session_start" }, ctx());
		const taking = offerCarried(bus, left("sleep 600; echo late"));
		const { job, outcomes } = adopted();

		taking?.start(job);
		await until("its end is said", () => outcomes.length > 0);

		expect(outcomes[0]?.summary).toContain("exited 0");
		expect(outcomes[0]?.summary).toContain("late");
	});

	it("is run again under what is left of its time limit", async () => {
		await sessionStart?.({ type: "session_start" }, ctx());
		// An hour's sleep begun a second ago, its limit a second off.
		const taking = offerCarried(bus, {
			kind: TIMER_WORK,
			command: "sleep 3600; echo never",
			startedAt: Date.now() - 1000,
			deadline: Date.now() + 1000,
		});
		const { job, outcomes } = adopted();

		taking?.start(job);
		await until("its end is said", () => outcomes.length > 0);

		expect(outcomes[0]?.failed, "ended by its limit").toBe(true);
		expect(outcomes[0]?.summary).toContain("Command timed out after 1 seconds");
	});

	it("keeps its carry within the machine through a reload", async () => {
		await sessionStart?.({ type: "session_start" }, ctx());
		const stop = new AbortController();
		const taking = offerCarried(bus, {
			kind: TIMER_WORK,
			command: "sleep 3600",
			startedAt: Date.now(),
		});
		taking?.start(adopted(stop).job);
		await until("its shell is kept", () => taking?.carry?.what() !== undefined);

		// A reload: the bash that ran it is retired, and another stands.
		await sessionStart?.({ type: "session_start" }, ctx());
		const work = taking?.carry?.what();
		stop.abort();

		expect(work, "still said by the bash that runs it").toEqual(
			expect.objectContaining({
				kind: "shell",
				timer: expect.objectContaining({ command: "sleep 3600" }),
			}),
		);
	});

	it("is not taken up where what the log says reads as more than a timer", () => {
		for (const command of [
			"sleep 600; touch marker",
			'sleep 600; echo "$(cat /etc/hostname)"',
		]) {
			expect(offerCarried(bus, left(command)), command).toBeUndefined();
		}
	});
});

// 480 of 1,499 queued jobs on record ran under `nice -n`, which in the jobs
// cgroup only ranks a command against other agents' work: a niced VM test
// loses to every build beside it.
describe("telling agents not to add nice", () => {
	let savedCgroup: string | undefined;

	beforeEach(() => {
		savedCgroup = process.env.JOBS_CGROUP;
	});

	afterEach(() => {
		if (savedCgroup === undefined) delete process.env.JOBS_CGROUP;
		else process.env.JOBS_CGROUP = savedCgroup;
	});

	const guidelines = (cgroup: string | undefined): string[] => {
		if (cgroup === undefined) delete process.env.JOBS_CGROUP;
		else process.env.JOBS_CGROUP = cgroup;
		let registered: Tool | undefined;
		shellWorkflow({
			events: createEventBus(),
			on: () => {},
			registerTool: (definition: Tool) => {
				registered = definition;
			},
		} as unknown as ExtensionAPI);
		return registered?.promptGuidelines ?? [];
	};

	it("says so where commands run in the jobs cgroup", () => {
		const said = guidelines("jobs.slice/jobs.service").filter((line) =>
			line.includes("nice"),
		);

		expect(said).toHaveLength(1);
		expect(said[0]).toMatch(/VM test.*every build/s);
	});

	it("says nothing where nice still does what it says", () => {
		expect(
			guidelines(undefined).filter((line) => line.includes("nice")),
		).toEqual([]);
	});
});

/** What the tool tells an agent, as the session's settings stand. */
function guidelines(): string[] {
	let registered: Tool | undefined;
	shellWorkflow({
		events: createEventBus(),
		on: () => {},
		registerTool: (definition: Tool) => {
			registered = definition;
		},
	} as unknown as ExtensionAPI);
	return registered?.promptGuidelines ?? [];
}

// The line once forbade the pipe on every command, and a count of
// session logs on 15 Dec found a third of shell calls piping so all
// the same: the interceptor drops the pipe from a build or a test run
// alone, and elsewhere it only keeps a result short.
describe("telling agents which output a pipe into tail or head holds back", () => {
	it("says the pipe is dropped from a build or a test run, and what it hides on a long command", () => {
		const said = guidelines().filter((line) => line.includes("tail or head"));

		expect(said, "one line speaks of the pipe").toHaveLength(1);
		expect(said[0]).toMatch(
			/^Let a build's or a test run's output through: a trailing pipe into tail or head is dropped from one/,
		);
		expect(said[0]).toMatch(
			/On any other command that may run long, such a pipe hides all progress until it ends\.$/,
		);
	});

	it("forbids the pipe on no command", () => {
		const said = guidelines().filter((line) => line.includes("tail or head"));

		expect(said.join(" ")).not.toMatch(/do not pipe/);
	});
});

// On 18 Nov two test:host runs started as `systemd-run --user --scope`,
// as the rule then said would spare them, died with the host that ran
// them: a scope in the jobs slice still carries the command's marks.
describe("telling agents what outlives a command", () => {
	it.runIf(process.platform === "linux")(
		"names the scopes that still die, then a service, where nothing is sandboxed",
		() => {
			vi.stubEnv(SANDBOX_VARIABLE, OFF);

			const said = guidelines().filter((line) =>
				line.startsWith("A process a command starts dies"),
			);

			expect(said, "one line says what outlives a command").toHaveLength(1);
			expect(said[0]).toMatch(/systemd-run --user --scope`.*jobs slice/s);
			expect(
				said[0]?.endsWith(outlivingIt("none")),
				"an unsandboxed session is told to start a service",
			).toBe(true);
		},
	);
});

// The host's record says a hosted session's fence to a mycelium node,
// so the shell, whose bash runs the commands, says it once its bash
// stands in pi's, before each command, and as it shuts down.
describe("telling a host the fence its commands run under", () => {
	const told: unknown[][] = [];
	let written = true;
	let uninstall: () => void = () => {};
	const handlers = new Map<string, (event: unknown, ctx: unknown) => unknown>();
	let registered: Tool | undefined;

	beforeEach(() => {
		told.length = 0;
		written = true;
		uninstall = installHost({
			fenced: (id: string, fence: string, by: string) => {
				told.push([id, fence, by]);
				return written;
			},
			left: (id: string) => told.push([id, "left"]),
			// The command runs in the conversation's own environment.
			env: () => ({
				get: (name: string) => process.env[name],
				set: () => {},
				delete: () => {},
				snapshot: () => ({ ...process.env }),
			}),
		} as unknown as Host);
		shellWorkflow({
			events: createEventBus(),
			on: (event: string, handler: (event: unknown, ctx: unknown) => unknown) =>
				handlers.set(event, handler),
			registerTool: (definition: Tool) => {
				registered = definition;
			},
		} as unknown as ExtensionAPI);
	});

	afterEach(() => uninstall());

	it("says it once the session starts, before each command, and as it shuts down", async () => {
		expect(told, "told before its bash stood in pi's").toEqual([]);
		await handlers.get("session_start")?.({ type: "session_start" }, ctx());
		// A host runs each call within its conversation.
		await withSession("session-1", () =>
			registered?.execute(
				"t4",
				{ command: "true" },
				undefined,
				undefined,
				ctx(),
			),
		);
		// Its context may not be read once the runner is gone, so none.
		await handlers.get("session_shutdown")?.({}, undefined);
		expect(told).toEqual([
			["session-1", "none", "shell"],
			["session-1", "none", "shell"],
			["session-1", "left"],
		]);
	});

	it("runs no command whose fence its host could neither write nor clear", async () => {
		await handlers.get("session_start")?.({ type: "session_start" }, ctx());
		written = false;
		await expect(
			withSession("session-1", () =>
				registered?.execute(
					"t5",
					{ command: "touch ran" },
					undefined,
					undefined,
					ctx(),
				),
			),
		).rejects.toThrow(FENCE_UNSAID);
		expect(existsSync(join(agentDir, "ran")), "the command ran").toBe(false);
		await handlers.get("session_shutdown")?.({}, ctx());
	});

	it("says the fence it drew as it loaded, never another", async () => {
		// Strict whether or not this machine can build it: one it can't is
		// refused, and runs no command at all.
		vi.stubEnv(SANDBOX_VARIABLE, "strict");
		const strict = new Map<string, (event: unknown, ctx: unknown) => unknown>();
		shellWorkflow({
			events: createEventBus(),
			on: (event: string, handler: (event: unknown, ctx: unknown) => unknown) =>
				strict.set(event, handler),
			registerTool: () => {},
		} as unknown as ExtensionAPI);
		vi.stubEnv(SANDBOX_VARIABLE, OFF);
		await strict.get("session_start")?.({ type: "session_start" }, ctx());
		await strict.get("session_shutdown")?.({}, ctx());
		expect(told[0]).toEqual(["session-1", "strict", "shell"]);
	});
});
