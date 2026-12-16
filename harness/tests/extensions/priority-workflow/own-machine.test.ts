/**
 * The guards on work on the person's own machine, as the extension
 * wires them: a World build is refused there, and a run of a program
 * the machine doesn't have is the shell's to turn away. core.nix
 * deleted `elsewhere` on 16 December (f9813c8b), and a guard that went
 * on reading its runs refused them with advice naming the program.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { beforeEach, describe, expect, it } from "vitest";
import { refuseWorkOnOwnMachine } from "../../../extensions/priority-workflow/own-machine.ts";
import { restoreSessionModes } from "../../../lib/guardian/policy.ts";
import { GUARDS } from "../../../lib/internal/guardian/guards.ts";
import { toldOwnMachine } from "../../../lib/internal/priority/told-own-machine.ts";

type Verdict = { block?: boolean; reason?: string } | undefined;
type Session = {
	cwd: string;
	hasUI: boolean;
	ui: { notify(said: string, level: string): void };
};
type Handler = (event: unknown, ctx: Session) => Promise<Verdict>;

const HERE: Session = { cwd: "/tmp", hasUI: true, ui: { notify: () => {} } };

/** What the guards on tern, the person's own machine, say of `command`. */
async function verdictsOn(command: string): Promise<Verdict[]> {
	const handlers: Handler[] = [];
	const pi = {
		on: (_name: string, handler: Handler) => {
			handlers.push(handler);
		},
	} as unknown as Pick<ExtensionAPI, "on">;
	refuseWorkOnOwnMachine(pi, {
		machine: () => "tern",
		own: toldOwnMachine(async () => ({ ownMachine: "tern" })),
	});
	const call = {
		type: "tool_call",
		toolName: "bash",
		toolCallId: "t1",
		input: { command },
	};
	const said = await Promise.all(handlers.map((ask) => ask(call, HERE)));
	return said.filter((verdict) => verdict !== undefined);
}

beforeEach(() => restoreSessionModes({}));

describe("work on the person's own machine", () => {
	it("refuses a World build", async () => {
		const [verdict, ...more] = await verdictsOn("tec build //a:b");

		expect(verdict).toMatchObject({ block: true });
		expect(verdict?.reason).toContain("builds World on tern");
		expect(more).toEqual([]);
	});

	it.each([
		"elsewhere run harness-check --here -- pnpm typecheck",
		"elsewhere run harness-check -- pnpm exec vitest run tests/lib",
		"cd harness && timeout 900 elsewhere run $KIND -- pnpm test",
	])("leaves `%s` to the shell, which finds no such program", async (run) => {
		expect(await verdictsOn(run)).toEqual([]);
	});

	it("declares no guard on a program the machine doesn't have", () => {
		const declared = Object.values(GUARDS).map((guard) => guard.name);

		expect(declared).not.toContain("elsewhere-here");
	});
});
