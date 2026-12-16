/**
 * The compaction workflow asks for the hour's cache as it loads, where
 * the environment names no retention, so a session whose start gave it
 * none still runs at the hour from its first request.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import compactionWorkflow from "../../../extensions/compaction-workflow/index.ts";

/** A pi that takes what the workflow registers and does nothing. */
function quietPi(): ExtensionAPI {
	return {
		events: { on: () => () => {}, emit: () => {} },
		on: () => {},
		appendEntry: () => {},
		registerCommand: () => {},
		sendMessage: () => {},
		sendUserMessage: () => {},
	} as unknown as ExtensionAPI;
}

describe("the compaction workflow, as it loads", () => {
	afterEach(() => {
		vi.unstubAllEnvs();
	});

	it("asks for the hour where the environment names no retention", () => {
		vi.stubEnv("PI_CACHE_RETENTION", undefined);

		compactionWorkflow(quietPi());

		expect(process.env.PI_CACHE_RETENTION).toBe("long");
	});

	it.each([
		["five minutes", "short"],
		["nothing after the name", ""],
	])("leaves an environment that says %s as it is", (_said, value) => {
		vi.stubEnv("PI_CACHE_RETENTION", value);

		compactionWorkflow(quietPi());

		expect(process.env.PI_CACHE_RETENTION).toBe(value);
	});
});
