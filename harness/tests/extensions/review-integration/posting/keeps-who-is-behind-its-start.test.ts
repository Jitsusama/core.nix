/**
 * A start keeps, in its session's log, who its node says is behind
 * it, so a session carried to a machine whose node names nobody is
 * still the person's there.
 */

import { afterEach, describe, expect, it, vi } from "vitest";
import { keepStartBehind } from "../../../../extensions/review-integration/start-behind.ts";
import type { BehindSaid } from "../../../../lib/mesh/started-own.ts";
import { fakePi } from "../../../support/fake-pi.ts";

const NODE = {
	MYCELIUM_WORKER_SOCKET: "/run/node/worker.sock",
	XDG_STATE_HOME: "/nowhere/state",
};
const LAUNCHED = {
	at: 1,
	words: "c".repeat(64),
	from: "tern",
	surface: "launcher",
};

/** A session of its own whose log holds `entries`, by an id it may change. */
let sessions = 0;
function session(entries: readonly unknown[] = []) {
	sessions += 1;
	delete (globalThis as Record<symbol, unknown>)[
		Symbol.for("pi:person-behind")
	];
	const held = { id: `start-behind-${sessions}` };
	return {
		held,
		sessionManager: {
			getSessionId: () => held.id,
			getEntries: () => [...entries],
		},
	};
}

afterEach(() => vi.restoreAllMocks());

describe("a start keeping who is behind it", () => {
	it("writes its node's yes to the session's log, once", async () => {
		const pi = fakePi();
		const ask = vi.fn(async (): Promise<BehindSaid> => ({ who: LAUNCHED }));

		await keepStartBehind(pi, session(), { env: NODE, ask });
		await keepStartBehind(
			pi,
			session([
				{ type: "custom", customType: "session-start-behind", data: LAUNCHED },
			]),
			{ env: NODE, ask },
		);

		expect(pi.recorded.entries).toEqual([
			{ customType: "session-start-behind", data: LAUNCHED },
		]);
		expect(ask).toHaveBeenCalledTimes(1);
	});

	it("writes nothing where its node names nobody", async () => {
		const pi = fakePi();

		await keepStartBehind(pi, session(), {
			env: NODE,
			ask: async () => ({ none: "nobody" }),
		});

		expect(pi.recorded.entries).toEqual([]);
	});

	it("writes nothing to the log of a session switched to while its node answered", async () => {
		const pi = fakePi();
		const started = session();

		await keepStartBehind(pi, started, {
			env: NODE,
			ask: async () => {
				started.held.id = "another-session";
				return { who: LAUNCHED };
			},
		});

		expect(pi.recorded.entries).toEqual([]);
	});

	it("fails no start where the log can't be written, and says so", async () => {
		const said = vi.spyOn(process.stderr, "write").mockReturnValue(true);
		const pi = fakePi({
			appendEntry: () => {
				throw new Error("the log is gone");
			},
		});

		await keepStartBehind(pi, session(), {
			env: NODE,
			ask: async () => ({ who: LAUNCHED }),
		});

		expect(said).toHaveBeenCalledWith(
			"[review-integration] who is behind a start couldn't be kept in its log: the log is gone\n",
		);
	});
});
