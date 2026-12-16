/**
 * The priority workflow's guard on an `elsewhere run` that would run on
 * the person's own machine: refused every time, naming a room, asked of
 * elsewhere once a kind and only where its answer decides, left alone
 * on any other machine and on one told no machine of the person's own,
 * and waved through when the person turns it off.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it, vi } from "vitest";
import {
	type ElsewhereAsked,
	refuseElsewhereHere,
	refuseWorkOnOwnMachine,
} from "../../../extensions/priority-workflow/own-machine.ts";
import {
	restoreSessionModes,
	setSessionMode,
} from "../../../lib/guardian/policy.ts";
import { GUARDS } from "../../../lib/internal/guardian/guards.ts";
import { machineRecordOf } from "../../../lib/internal/machine/machine.ts";
import { packageConfigPath } from "../../../lib/internal/paths.ts";
import { toldOwnMachine } from "../../../lib/internal/priority/told-own-machine.ts";
import { toldWorkplace } from "../../../lib/internal/priority/told-workplace.ts";
import type { SettledWorkplace } from "../../../lib/internal/workplace/workplace.ts";

type Verdict = { block?: boolean; reason?: string } | undefined;
type Session = {
	cwd: string;
	hasUI: boolean;
	ui: { notify(said: string, level: string): void };
};
type Handler = (event: unknown, ctx: Session) => Promise<Verdict>;

type Placing = boolean | "fails" | "silent";

/**
 * A session on `quest`, or on none, with elsewhere placing every kind
 * `far`, or each kind as `far` names it.
 */
function asking(
	far: Placing | Record<string, Placing>,
	quest: string | null = "QEST-1",
) {
	const asked: string[] = [];
	const answers: ElsewhereAsked = {
		quest: () => quest ?? undefined,
		placedFar: async (kind, of) => {
			asked.push(`${kind} for ${of}`);
			const says = typeof far === "object" ? far[kind] : far;
			if (says === "fails") throw new Error("elsewhere gave no answer");
			return says === "silent" ? undefined : says;
		},
	};
	return { asked, answers };
}

/** How often a guard's config has been read. */
const read = { times: 0 };

/** A guard on `machine`, its config telling `place`: tern is the person's. */
function guard(
	machine: string,
	answers: ElsewhereAsked,
	place: SettledWorkplace = { ownMachine: "tern" },
): Handler {
	let handler: Handler | undefined;
	const pi = {
		on: (_name: string, fn: Handler) => {
			handler = fn;
		},
	} as unknown as Pick<ExtensionAPI, "on">;
	refuseElsewhereHere(
		pi,
		() => machine,
		answers,
		toldOwnMachine(async () => {
			read.times += 1;
			return place;
		}),
	);
	if (!handler) throw new Error("no tool_call handler registered");
	return handler;
}

const bash = (command: string) => ({
	type: "tool_call",
	toolName: "bash",
	toolCallId: "t1",
	input: { command },
});

const WARNED: string[] = [];
const HERE: Session = {
	cwd: "/tmp",
	hasUI: true,
	ui: { notify: (said, level) => WARNED.push(`${level}: ${said}`) },
};
const RUN = bash("elsewhere run harness-check -- pnpm typecheck");

beforeEach(() => {
	restoreSessionModes({});
	WARNED.length = 0;
	read.times = 0;
});

describe("an elsewhere run on the person's machine", () => {
	it("is refused every time where elsewhere places it here, naming a room", async () => {
		const { asked, answers } = asking(false);
		const handler = guard("tern", answers);

		for (const _ of [1, 2]) {
			const verdict = await handler(RUN, HERE);
			expect(verdict).toMatchObject({ block: true });
			expect(verdict?.reason).toContain("bash scripts/lent-check.sh");
		}
		expect(asked, "asked each time, for the session's quest").toEqual([
			"harness-check for QEST-1",
			"harness-check for QEST-1",
		]);
	});

	it("goes ahead where elsewhere places it on another machine", async () => {
		expect(
			await guard("tern", asking(true).answers)(RUN, HERE),
		).toBeUndefined();
	});

	it("is refused when elsewhere gives no answer, said as none", async () => {
		for (const none of ["fails", "silent"] as const) {
			const verdict = await guard("tern", asking(none).answers)(RUN, HERE);

			expect(verdict, none).toMatchObject({ block: true });
			expect(verdict?.reason, none).toContain(
				"elsewhere didn't say where it places a harness-check job",
			);
		}
	});

	it("judges each run by its own kind's placing, asking each kind once", async () => {
		const { asked, answers } = asking({
			"harness-check": true,
			"model-check": false,
		});
		const handler = guard("tern", answers);

		const verdict = await handler(
			bash(
				"elsewhere run harness-check -- pnpm typecheck && elsewhere run model-check -- tla-rs Spec.tla; elsewhere run harness-check -- pnpm lint",
			),
			HERE,
		);

		expect(verdict?.reason).toContain(
			"mycelium places a model-check job here now",
		);
		expect(verdict?.reason).toContain("`elsewhere run model-check -- tla-rs");
		expect(asked.sort()).toEqual([
			"harness-check for QEST-1",
			"model-check for QEST-1",
		]);
		expect(
			await guard("tern", asking({ "harness-check": true }).answers)(RUN, HERE),
			"a run of the kind placed far goes ahead",
		).toBeUndefined();
	});

	it("asks elsewhere nothing for a run its answer can't change", async () => {
		for (const [command, refused] of [
			["elsewhere run harness-check --here -- pnpm typecheck", true],
			["elsewhere run harness-check --there -- pnpm typecheck", false],
			["elsewhere run harness-check", false],
			["elsewhere where harness-check", false],
			["PI_QUEST= elsewhere run harness-check -- pnpm typecheck", true],
		] as const) {
			const { asked, answers } = asking(false);

			const verdict = await guard("tern", answers)(bash(command), HERE);

			expect(verdict?.block === true, command).toBe(refused);
			expect(asked, command).toEqual([]);
		}
	});

	it("is refused on no quest, asking elsewhere nothing", async () => {
		const { asked, answers } = asking(true, null);

		const verdict = await guard("tern", answers)(RUN, HERE);

		expect(verdict?.reason).toContain("this session is on no quest");
		expect(asked).toEqual([]);
	});

	it("goes ahead on another machine, asking elsewhere nothing", async () => {
		const { asked, answers } = asking(false);

		expect(
			await guard("skiff", answers)(
				bash("elsewhere run harness-check --here -- pnpm typecheck"),
				HERE,
			),
		).toBeUndefined();
		expect(asked).toEqual([]);
	});

	it("goes ahead, unwarned, on a machine told no machine of the person's own", async () => {
		const { asked, answers } = asking(false);

		expect(await guard("tern", answers, {})(RUN, HERE)).toBeUndefined();
		expect(asked).toEqual([]);
		expect(WARNED).toEqual([]);
	});

	it("goes ahead where the config can't be read, warning the person once", async () => {
		const { asked, answers } = asking(false);
		const handler = guard("tern", answers, {
			unread: { ownMachine: "config", timedProjects: "config" },
		});

		for (const _ of [1, 2]) {
			expect(await handler(RUN, HERE)).toBeUndefined();
		}

		expect(asked).toEqual([]);
		expect(WARNED).toEqual([
			"warning: No heavy build and no elsewhere run is refused on this machine, and none of its runs is timed: this machine's package config couldn't be read, so nothing says whether it is the person's own or which projects are timed. `quest config` names the file.",
		]);
	});

	it("leaves every other command alone, asking elsewhere nothing", async () => {
		const { asked, answers } = asking(false);

		expect(
			await guard("tern", answers)(bash("git status"), HERE),
		).toBeUndefined();
		expect(asked).toEqual([]);
		expect(read.times, "the config isn't read for it").toBe(0);
	});

	// A command may hold the word and run nothing the guard refuses:
	// the config is asked only for a run some answer of elsewhere's
	// would refuse (council 000027, F27).
	it("reads no config for a run it refuses nowhere", async () => {
		const handler = guard("tern", asking(false).answers, {
			unread: { ownMachine: "shape" },
		});

		for (const command of [
			"elsewhere run harness-check --there -- pnpm typecheck",
			"elsewhere where harness-check",
			"echo elsewhere",
		]) {
			expect(await handler(bash(command), HERE), command).toBeUndefined();
		}

		expect(read.times).toBe(0);
		expect(WARNED).toEqual([]);
	});

	// A label's case tells no two machines apart, so a name set in
	// another case still arms the guard (council 000026, F3).
	it("is refused where the config names the machine in another case", async () => {
		const handler = guard("tern", asking(false).answers, {
			ownMachine: "TERN",
		});

		expect(await handler(RUN, HERE)).toMatchObject({ block: true });
	});

	// The two guards are wired with one reader, as the extension wires
	// them, so a command both would refuse warns of a config they can't
	// read once, not once a guard, though each reads it (council
	// 000026, F6; 000027, F25 and F31).
	it("warns once with the guard on World's builds, where both read one config", async () => {
		const handlers: Handler[] = [];
		const pi = {
			on: (_name: string, fn: Handler) => {
				handlers.push(fn);
			},
		} as unknown as Pick<ExtensionAPI, "on">;
		refuseWorkOnOwnMachine(pi, {
			machine: () => "tern",
			asked: asking(false).answers,
			place: toldWorkplace(async () => {
				read.times += 1;
				return { unread: { ownMachine: "shape" } };
			}),
		});
		const both = bash(
			"tec build //a:b && elsewhere run harness-check -- pnpm typecheck",
		);

		const verdicts = await Promise.all(
			handlers.map((handler) => handler(both, HERE)),
		);

		expect(handlers, "both guards are registered").toHaveLength(2);
		expect(verdicts).toEqual([undefined, undefined]);
		expect(read.times, "each guard read the config").toBe(2);
		expect(WARNED).toHaveLength(1);
	});

	// Wired with nothing handed in but elsewhere's answers, as the
	// extension wires them, both guards read the machine's own config
	// file and the name its node recorded, each at every call, through
	// one reader of the config (council 000027, F30; 000028, F47, F49
	// and F50).
	it("arms both guards from the machine's own config and record, read at each call", async () => {
		const config = mkdtempSync(join(tmpdir(), "own-machine-"));
		const state = mkdtempSync(join(tmpdir(), "own-machine-state-"));
		vi.stubEnv("XDG_CONFIG_HOME", config);
		vi.stubEnv("XDG_STATE_HOME", state);
		const named = (machine: string) => {
			mkdirSync(join(machineRecordOf(), ".."), { recursive: true });
			writeFileSync(machineRecordOf(), `${machine}\n`);
		};
		const told = (workplace: unknown) => {
			mkdirSync(join(packageConfigPath(), ".."), { recursive: true });
			writeFileSync(
				packageConfigPath(),
				JSON.stringify({ sections: { workplace } }),
			);
		};
		const refused = [
			expect.objectContaining({ block: true }),
			expect.objectContaining({ block: true }),
		];
		const handlers: Handler[] = [];
		const pi = {
			on: (_name: string, fn: Handler) => {
				handlers.push(fn);
			},
		} as unknown as Pick<ExtensionAPI, "on">;
		try {
			named("tern");
			refuseWorkOnOwnMachine(pi, { asked: asking(false).answers });
			const verdicts = (command: string) =>
				Promise.all(handlers.map((handler) => handler(bash(command), HERE)));
			const both =
				"tec build //a:b && elsewhere run harness-check -- pnpm typecheck";

			expect(await verdicts(both), "no config").toEqual([undefined, undefined]);
			told({ ownMachine: "tern" });
			expect(await verdicts(both), "set since").toEqual(refused);
			named("skiff");
			expect(await verdicts(both), "the machine named anew").toEqual([
				undefined,
				undefined,
			]);
			named("tern");
			expect(await verdicts(both), "and named back").toEqual(refused);
			expect(WARNED).toEqual([]);
			told({ ownMachine: "tern.example" });
			expect(await verdicts(both), "a config out of shape").toEqual([
				undefined,
				undefined,
			]);
			expect(WARNED, "said once between the two").toHaveLength(1);
		} finally {
			vi.unstubAllEnvs();
			rmSync(config, { recursive: true, force: true });
			rmSync(state, { recursive: true, force: true });
		}
	});

	it("goes ahead when the person turns the guard off", async () => {
		setSessionMode(GUARDS.elsewhereHere.name, "off");

		expect(
			await guard("tern", asking(false).answers)(RUN, HERE),
		).toBeUndefined();
	});
});
