/**
 * A close held for the person's word says what their yes would be a
 * yes to, and in a session started as a rehearsal, where nobody is
 * asked, what refuses it.
 */

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { sealYes } from "../../../../lib/internal/quest/seal-yes.ts";
import {
	forgetRehearsal,
	learnRehearsal,
	rehearsalGate,
} from "../../../../lib/internal/session/rehearsal.ts";

beforeEach(() => {
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	forgetRehearsal();
});

afterEach(() => {
	forgetRehearsal();
	vi.unstubAllEnvs();
});

describe("what a yes to a held close is a yes to", () => {
	it("is a conclude with what stands open", () => {
		expect(sealYes("conclude", "the hypha Kestrel", "1 item open")).toEqual({
			asked: "autolysing the hypha Kestrel, with 1 item open",
		});
	});

	it("is a retire alone where it closes no draft", () => {
		expect(sealYes("retire", "the hypha Kestrel", "", 0)).toEqual({
			asked: "regressing the hypha Kestrel",
		});
	});

	it("is a retire with the drafts of theirs it closes, counted", () => {
		expect(sealYes("retire", "the hypha Kestrel", "", 2).asked).toBe(
			"regressing the hypha Kestrel, and closing 2 drafts of yours that nobody else touched",
		);
	});
});

describe("a held close in a session its node says is a rehearsal", () => {
	beforeEach(async () => {
		await learnRehearsal(
			{ MYCELIUM_WORKER_SOCKET: "/run/mycelium/worker.sock" },
			async () => true,
		);
	});

	it("is refused as an approval is there, naming what was asked", () => {
		const { asked, rehearsal } = sealYes(
			"conclude",
			"the hypha Kestrel",
			"1 item open",
		);

		expect(asked).toBe("autolysing the hypha Kestrel, with 1 item open");
		expect(rehearsal).toBe(rehearsalGate(asked));
	});
});
