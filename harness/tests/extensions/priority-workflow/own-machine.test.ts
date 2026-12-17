/**
 * The guard on work on the person's own machine, as the extension
 * wires it: the build it guards is refused there, by the machine's own
 * config and the name its node recorded, and a run of a program the
 * machine doesn't have is the shell's to turn away. core.nix deleted
 * `elsewhere` on 16 December (f9813c8b), and a guard that went on
 * reading its runs refused them with advice naming the program.
 */

import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { refuseWorkOnOwnMachine } from "../../../extensions/priority-workflow/own-machine.ts";
import { restoreSessionModes } from "../../../lib/guardian/policy.ts";
import { machineRecordOf } from "../../../lib/internal/machine/machine.ts";
import { packageConfigPath } from "../../../lib/internal/paths.ts";
import { toldWorkplace } from "../../../lib/internal/priority/told-workplace.ts";

type Verdict = { block?: boolean; reason?: string } | undefined;
type Session = {
	cwd: string;
	hasUI: boolean;
	ui: { notify(said: string, level: string): void };
};
type Handler = (event: unknown, ctx: Session) => Promise<Verdict>;
type Reads = Parameters<typeof refuseWorkOnOwnMachine>[1];

const WARNED: string[] = [];
const HERE: Session = {
	cwd: "/tmp",
	hasUI: true,
	ui: { notify: (said, level) => WARNED.push(`${level}: ${said}`) },
};

/**
 * A build the guard refuses on the person's own machine: these configs
 * tell no heavy builder, so each is read as the queue knew them before.
 */
const BUILD = "tec build //a:b";

/** What the guards wired with `reads` say of each command they refuse. */
function wired(reads?: Reads): (command: string) => Promise<Verdict[]> {
	const handlers: Handler[] = [];
	const pi = {
		on: (_name: string, handler: Handler) => {
			handlers.push(handler);
		},
	} as unknown as Pick<ExtensionAPI, "on">;
	refuseWorkOnOwnMachine(pi, reads);
	return async (command) => {
		const call = {
			type: "tool_call",
			toolName: "bash",
			toolCallId: "t1",
			input: { command },
		};
		const said = await Promise.all(handlers.map((ask) => ask(call, HERE)));
		return said.filter((verdict) => verdict !== undefined);
	};
}

/** The guards on tern, which its config names as the person's own. */
const onTern = () =>
	wired({
		machine: () => "tern",
		place: toldWorkplace(async () => ({ ownMachine: "tern" })),
	});

beforeEach(() => {
	restoreSessionModes({});
	WARNED.length = 0;
});

describe("work on the person's own machine", () => {
	it("refuses the build it guards", async () => {
		const [verdict, ...more] = await onTern()(BUILD);

		expect(verdict).toMatchObject({ block: true });
		expect(verdict?.reason).toContain("is a heavy build, refused on tern");
		expect(more).toEqual([]);
	});

	// Wired with nothing handed in, as a session with no queue to share
	// a reader with wires it, the guard reads the machine's own config
	// file and the name its node recorded, each at every call (council
	// 000027, F30; 000028, F47, F49 and F50).
	it("is armed from the machine's own config and record, read at each call", async () => {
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
		const refused = [expect.objectContaining({ block: true })];
		try {
			named("tern");
			const verdicts = wired();

			expect(await verdicts(BUILD), "no config").toEqual([]);
			told({ ownMachine: "tern" });
			expect(await verdicts(BUILD), "set since").toEqual(refused);
			named("skiff");
			expect(await verdicts(BUILD), "the machine named anew").toEqual([]);
			named("tern");
			expect(await verdicts(BUILD), "and named back").toEqual(refused);
			expect(WARNED).toEqual([]);
			told({ ownMachine: "tern.example" });
			expect(await verdicts(BUILD), "a config out of shape").toEqual([]);
			expect(await verdicts(BUILD), "and asked again").toEqual([]);
			expect(WARNED, "said once").toHaveLength(1);
		} finally {
			vi.unstubAllEnvs();
			rmSync(config, { recursive: true, force: true });
			rmSync(state, { recursive: true, force: true });
		}
	});

	it.each([
		"elsewhere run harness-check --here -- pnpm typecheck",
		"elsewhere run harness-check -- pnpm exec vitest run tests/lib",
		"cd harness && timeout 900 elsewhere run $KIND -- pnpm test",
	])("leaves `%s` to the shell, which finds no such program", async (run) => {
		expect(await onTern()(run)).toEqual([]);
	});
});
