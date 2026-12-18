/**
 * A pi that comes up on a log whose session asked to be started again
 * writes the mark that says so, once, and tells the session where it
 * was long down.
 */

import type {
	ExtensionAPI,
	ExtensionContext,
} from "@earendil-works/pi-coding-agent";
import { expect, it } from "vitest";
import { sayCameUp } from "../../../extensions/reload-workflow/came-up.ts";
import { RESTARTING_ENTRY } from "../../../extensions/reload-workflow/start-over.ts";
import { CAME_UP, LONG_DOWN_MS } from "../../../lib/internal/reload/came-up.ts";
import {
	LONG_DOWN,
	longDownSaid,
} from "../../../lib/internal/reload/long-down.ts";

const NOON = Date.parse("2026-12-17T12:00:00Z");
const LAID = "/store/abc-harness-0.1.0-57b8dfe4";

/**
 * A session whose log holds `branch`, what a pi appends to it, and the
 * messages it is `told`.
 */
function session(branch: unknown[] | (() => never)) {
	const told: unknown[] = [];
	const pi = {
		appendEntry: (customType: string, data: unknown) => {
			if (Array.isArray(branch))
				branch.push({ type: "custom", customType, data });
		},
		sendMessage: (...sent: unknown[]) => {
			told.push(sent);
		},
	} as unknown as ExtensionAPI;
	const ctx = {
		sessionManager: {
			getBranch: () => (Array.isArray(branch) ? branch : branch()),
		},
	} as unknown as ExtensionContext;
	return { pi, ctx, told };
}

/** The entry the session wrote as it asked, at noon. */
const asked = () => ({
	type: "custom",
	customType: RESTARTING_ENTRY,
	data: { laid: LAID, at: new Date(NOON).toISOString() },
});

it("writes the mark once, as the pi the session asked for", () => {
	const branch: unknown[] = [asked()];
	const { pi, ctx, told } = session(branch);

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
	expect(told, "a start that took seconds is told nothing").toEqual([]);
});

it("tells a session long down so, once, and keeps the time in its mark", () => {
	const branch: unknown[] = [asked()];
	const { pi, ctx, told } = session(branch);
	const down = LONG_DOWN_MS + 37_000;
	const mark = {
		laid: LAID,
		runs: LAID,
		asked: new Date(NOON).toISOString(),
		at: new Date(NOON + down).toISOString(),
		downMs: down,
	};

	sayCameUp(pi, ctx, LAID, NOON + down - 2_000, NOON + down);
	sayCameUp(pi, ctx, LAID, NOON + down - 2_000, NOON + down + 1_000);

	expect(branch.slice(1)).toEqual([
		{ type: "custom", customType: CAME_UP, data: mark },
	]);
	// Sent bare: stored at once at rest, and put into a turn under way.
	expect(told).toEqual([
		[{ customType: LONG_DOWN, content: longDownSaid(mark), display: true }],
	]);
});

it("writes none as the pi that asked, reloaded in place", () => {
	const branch: unknown[] = [asked()];
	const { pi, ctx, told } = session(branch);

	sayCameUp(pi, ctx, LAID, NOON - 60_000, NOON + LONG_DOWN_MS);

	expect(branch).toHaveLength(1);
	expect(told).toEqual([]);
});

it("says nothing on a log that asked for no start, however old", () => {
	const branch: unknown[] = [{ type: "message", message: { role: "user" } }];
	const { pi, ctx, told } = session(branch);

	sayCameUp(pi, ctx, LAID, NOON + 1, NOON + 24 * LONG_DOWN_MS);

	expect(branch).toHaveLength(1);
	expect(told).toEqual([]);
});

it("leaves a runtime that has gone alone", () => {
	const { pi, ctx } = session(() => {
		throw new Error("stale");
	});

	expect(() => sayCameUp(pi, ctx, LAID, NOON + 1, NOON + 2)).not.toThrow();
});
