/**
 * A pi that comes up on a log whose session asked to be started again
 * writes the mark that says so, once.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { expect, it } from "vitest";
import { sayCameUp } from "../../../extensions/reload-workflow/came-up.ts";
import { RESTARTING_ENTRY } from "../../../extensions/reload-workflow/start-over.ts";
import { CAME_UP } from "../../../lib/internal/reload/came-up.ts";

const NOON = Date.parse("2026-12-17T12:00:00Z");
const LAID = "/store/abc-harness-0.1.0-57b8dfe4";

/** A session whose log holds `branch`, and what a pi appends to it. */
function session(branch: unknown[] | (() => never)) {
	const pi = {
		appendEntry: (customType: string, data: unknown) => {
			if (Array.isArray(branch))
				branch.push({ type: "custom", customType, data });
		},
	} as unknown as ExtensionAPI;
	const ctx = {
		sessionManager: {
			getBranch: () => (Array.isArray(branch) ? branch : branch()),
		},
	} as unknown as ExtensionContext;
	return { pi, ctx };
}

/** The entry the session wrote as it asked, at noon. */
const asked = () => ({
	type: "custom",
	customType: RESTARTING_ENTRY,
	data: { laid: LAID, at: new Date(NOON).toISOString() },
});

it("writes the mark once, as the pi the session asked for", () => {
	const branch: unknown[] = [asked()];
	const { pi, ctx } = session(branch);

	sayCameUp(pi, ctx, LAID, NOON + 3_000, NOON + 5_000);
	sayCameUp(pi, ctx, LAID, NOON + 3_000, NOON + 6_000);

	expect(branch.slice(1)).toEqual([
		{
			type: "custom",
			customType: CAME_UP,
			data: {
				laid: LAID,
				runs: LAID,
				asked: new Date(NOON).toISOString(),
				at: new Date(NOON + 5_000).toISOString(),
			},
		},
	]);
});

it("writes none as the pi that asked, reloaded in place", () => {
	const branch: unknown[] = [asked()];
	const { pi, ctx } = session(branch);

	sayCameUp(pi, ctx, LAID, NOON - 60_000, NOON + 5_000);

	expect(branch).toHaveLength(1);
});

it("leaves a runtime that has gone alone", () => {
	const { pi, ctx } = session(() => {
		throw new Error("stale");
	});

	expect(() => sayCameUp(pi, ctx, LAID, NOON + 1, NOON + 2)).not.toThrow();
});
