/**
 * A fenced session's own bash is the one fence handed sudo's road
 * (lib/internal/fence/fence-sudo.ts), and its guidelines speak of the
 * road only where the one it holds stands. The sandbox and the road are
 * stand-ins, so the extension loads as a fenced session's does on any
 * machine.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import shellWorkflow from "../../../extensions/shell-workflow/index.ts";
import {
	SUDO_SAID,
	type SudoPrograms,
	sessionsSudo,
} from "../../../lib/internal/fence/fence-sudo.ts";

/** The road's programs, as a machine that has them all would name them. */
const PROGRAMS: SudoPrograms = {
	sudo: "/sealed/sudo",
	env: "/sealed/env",
	setsid: "/sealed/setsid",
	setpriv: "/sealed/setpriv",
	bash: "/sealed/bash",
};

/** What the stand-ins answer: the fence drawn, and the machine's road. */
const machine = vi.hoisted(() => ({
	fence: {
		kind: "fence",
		bwrap: "/sealed/bwrap",
		landrun: "/sealed/landrun",
	} as Record<string, unknown>,
	allowed: false,
	programs: undefined as unknown,
}));

vi.mock("../../../lib/internal/sandbox/sandbox.ts", async (original) => ({
	...(await original<
		typeof import("../../../lib/internal/sandbox/sandbox.ts")
	>()),
	sandboxFor: () => machine.fence,
}));

vi.mock("../../../lib/internal/fence/fence-sudo.ts", async (original) => {
	const real =
		await original<
			typeof import("../../../lib/internal/fence/fence-sudo.ts")
		>();
	return {
		...real,
		// The extension's own call, handed a road that stands in for the machine's.
		sessionsSudo: vi.fn((sandbox: Parameters<typeof real.sessionsSudo>[0]) =>
			real.sessionsSudo(sandbox, {
				allowed: () => machine.allowed,
				programs: () => machine.programs as SudoPrograms | undefined,
			}),
		),
	};
});

/** The guidelines the extension registers its bash with, loaded afresh. */
function guidelines(): string[] {
	let said: string[] = [];
	shellWorkflow({
		events: createEventBus(),
		on: () => {},
		registerTool: (definition: { promptGuidelines?: string[] }) => {
			said = definition.promptGuidelines ?? [];
		},
	} as unknown as ExtensionAPI);
	return said;
}

afterEach(() => {
	machine.allowed = false;
	machine.programs = undefined;
	machine.fence = {
		kind: "fence",
		bwrap: "/sealed/bwrap",
		landrun: "/sealed/landrun",
	};
	vi.mocked(sessionsSudo).mockClear();
});

describe("a fenced session's bash and sudo", () => {
	it("is handed sudo's road as the extension draws its sandbox", () => {
		guidelines();
		expect(sessionsSudo).toHaveBeenCalledWith(machine.fence);
		expect(
			vi.mocked(sessionsSudo).mock.results[0]?.value,
			"the fence kept no road",
		).toHaveProperty("sudo");
	});

	it("is told a lone sudo call runs outside the fence, as root, where its road stands", () => {
		machine.allowed = true;
		machine.programs = PROGRAMS;
		expect(guidelines()).toContain(SUDO_SAID);
		expect(SUDO_SAID).toMatch(/`sudo \.\.\.` call on its own.*as root/);
	});

	it("is told nothing of it where the image doesn't allow it", () => {
		machine.programs = PROGRAMS;
		expect(guidelines()).not.toContain(SUDO_SAID);
	});

	it("is told nothing of it where the image allows it and the system lacks one of the road's programs", () => {
		machine.allowed = true;
		expect(guidelines()).not.toContain(SUDO_SAID);
	});

	it("is told nothing of it in a fence drawn from a sandbox by no name, which holds no road", () => {
		machine.allowed = true;
		machine.programs = PROGRAMS;
		machine.fence = {
			...machine.fence,
			note: "PI_SANDBOX names no sandbox, so it was read as the fence",
		};
		expect(guidelines()).not.toContain(SUDO_SAID);
	});
});
