/**
 * A machine whose config says nothing of how its change host's token
 * is asked is asked exactly as every machine was before a config could
 * say: the same program, with the same words, into the same two
 * variables. The list is written out here, so a change to it is a
 * change to what such a machine runs as the person and fails this
 * file. It goes with the list.
 */

import { describe, expect, it } from "vitest";
import { askWords } from "../../../../lib/internal/sandbox/host-token.ts";
import { HOST_TOKEN_BEFORE } from "../../../../lib/internal/sandbox/host-token-told-before.ts";
import { settledHostToken } from "../../../../lib/internal/workplace/change-host-token.ts";

const HOST = "changes.tideline.example";

describe("what a silent config is asked by", () => {
	it("is the program, the words and the two variables every machine ran", () => {
		expect(HOST_TOKEN_BEFORE).toEqual({
			command: ["mint", "token"],
			fresh: "--fresh",
			variables: { token: "WGH_TOKEN", host: "WGH_HOST" },
		});
	});

	it("runs the program with the words it was run with, cached and afresh", () => {
		expect(askWords(HOST_TOKEN_BEFORE, false, HOST)).toEqual(["token", HOST]);
		expect(askWords(HOST_TOKEN_BEFORE, true, HOST)).toEqual([
			"token",
			HOST,
			"--fresh",
		]);
	});

	// So a machine's config can say the same and the list can go.
	it("is in the shape a config may tell", () => {
		const settled = settledHostToken({
			ok: true,
			path: "/home/someone/.config/pi/agentic-harness.pi/config.json",
			config: {
				version: 1,
				sections: { workplace: { changeHostToken: HOST_TOKEN_BEFORE } },
			},
		});
		expect(settled).toEqual({ value: HOST_TOKEN_BEFORE });
	});
});
