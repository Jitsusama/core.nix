/**
 * A fenced session's own bash is the one fence handed sudo's road
 * (lib/internal/fence/fence-sudo.ts), and its guidelines say so only on
 * a machine whose image allows it. The sandbox is a stand-in, so the
 * extension loads as a fenced session's does on any machine.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { createEventBus } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import shellWorkflow from "../../../extensions/shell-workflow/index.ts";
import {
	SUDO_SAID,
	sessionsSudo,
} from "../../../lib/internal/fence/fence-sudo.ts";

/** What the stand-ins answer: the fence drawn, and the image's word. */
const machine = vi.hoisted(() => ({
	fence: { kind: "fence", bwrap: "/sealed/bwrap", landrun: "/sealed/landrun" },
	allowed: false,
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
		sudoAllowed: () => machine.allowed,
		sessionsSudo: vi.fn(real.sessionsSudo),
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

	it("is told a lone sudo call runs outside the fence, as root, where the image allows it", () => {
		machine.allowed = true;
		expect(guidelines()).toContain(SUDO_SAID);
		expect(SUDO_SAID).toMatch(/`sudo \.\.\.` call on its own.*as root/);
	});

	it("is told nothing of sudo where the image doesn't", () => {
		expect(guidelines().join("\n")).not.toContain("sudo");
	});
});
