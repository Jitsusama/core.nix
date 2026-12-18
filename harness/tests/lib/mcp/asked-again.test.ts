import { describe, expect, it, vi } from "vitest";
import { askedAgain, MAX_ASKS } from "../../../lib/mcp/asked-again.ts";

/** A failure as node's fetch throws one, with `code` on its cause. */
function fetchFailed(code: string): TypeError {
	return new TypeError("fetch failed", {
		cause: Object.assign(new Error("free text"), { code }),
	});
}

const NEVER_OPENED = "UND_ERR_CONNECT_TIMEOUT";
const CUT = "ECONNRESET";

/** An ask that fails with each of `failures` in turn, then answers. */
function failing(failures: unknown[]) {
	const left = [...failures];
	return vi.fn(async () => {
		if (left.length > 0) throw left.shift();
		return "answer";
	});
}

/** A pause that ends at once and keeps how long each was asked to be. */
function noPause() {
	const waited: number[] = [];
	const pause = vi.fn(async (ms: number) => {
		waited.push(ms);
	});
	return { pause, waited };
}

describe("askedAgain", () => {
	it("answers a call that answers, asked once", async () => {
		const ask = failing([]);
		const { pause } = noPause();
		await expect(
			askedAgain(ask, { onlyReads: false, pause, spread: () => 1 }),
		).resolves.toEqual({ answered: true, answer: "answer" });
		expect(ask).toHaveBeenCalledOnce();
		expect(pause).not.toHaveBeenCalled();
	});

	it("asks a call whose connection never opened again, whatever the tool", async () => {
		const ask = failing([fetchFailed(NEVER_OPENED), fetchFailed(NEVER_OPENED)]);
		const { pause, waited } = noPause();
		await expect(
			askedAgain(ask, { onlyReads: false, pause, spread: () => 1 }),
		).resolves.toEqual({ answered: true, answer: "answer" });
		expect(ask).toHaveBeenCalledTimes(3);
		expect(waited, "a wait that grows between asks").toEqual([1000, 2000]);
	});

	it("asks a call that may have been sent and writes once", async () => {
		const failure = fetchFailed(CUT);
		const ask = failing([failure]);
		const { pause } = noPause();
		await expect(
			askedAgain(ask, { onlyReads: false, pause, spread: () => 1 }),
		).resolves.toEqual({
			answered: false,
			failure,
			fault: { kind: "cut", code: CUT, sent: "maybe" },
			asked: 1,
		});
		expect(
			ask,
			"a write that may have run is never sent twice",
		).toHaveBeenCalledOnce();
		expect(pause).not.toHaveBeenCalled();
	});

	it("asks a call that only reads again when its connection was cut", async () => {
		const ask = failing([fetchFailed(CUT)]);
		const { pause } = noPause();
		await expect(
			askedAgain(ask, { onlyReads: true, pause, spread: () => 1 }),
		).resolves.toEqual({ answered: true, answer: "answer" });
		expect(ask).toHaveBeenCalledTimes(2);
	});

	it("stops asking a write the moment a fault may have sent it", async () => {
		const cut = fetchFailed(CUT);
		const ask = failing([fetchFailed(NEVER_OPENED), cut]);
		const { pause } = noPause();
		const outcome = await askedAgain(ask, {
			onlyReads: false,
			pause,
			spread: () => 1,
		});
		expect(outcome).toMatchObject({ answered: false, failure: cut, asked: 2 });
		expect(ask).toHaveBeenCalledTimes(2);
	});

	it("gives up after a bounded few asks, with the last failure", async () => {
		const failures = Array.from({ length: MAX_ASKS + 3 }, () =>
			fetchFailed(NEVER_OPENED),
		);
		const ask = failing(failures);
		const { pause, waited } = noPause();
		const outcome = await askedAgain(ask, {
			onlyReads: false,
			pause,
			spread: () => 1,
		});
		expect(outcome).toMatchObject({
			answered: false,
			failure: failures[MAX_ASKS - 1],
			fault: { kind: "timed-out-opening", sent: "never" },
			asked: MAX_ASKS,
		});
		expect(ask).toHaveBeenCalledTimes(MAX_ASKS);
		expect(waited).toEqual([1000, 2000, 4000]);
	});

	it("spreads each wait between half of it and the whole", async () => {
		const ask = failing([fetchFailed(NEVER_OPENED), fetchFailed(NEVER_OPENED)]);
		const { pause, waited } = noPause();
		await askedAgain(ask, { onlyReads: false, pause, spread: () => 0 });
		expect(waited).toEqual([500, 1000]);
	});

	it("asks a failure that names no connection fault once", async () => {
		for (const failure of [
			{ code: 503, message: "unavailable" },
			{ code: -32001, message: "Request timed out" },
			new Error("MCP connection to gw is closed."),
		]) {
			const ask = failing([failure]);
			const { pause } = noPause();
			await expect(
				askedAgain(ask, { onlyReads: true, pause, spread: () => 1 }),
			).resolves.toMatchObject({ answered: false, failure, asked: 1 });
			expect(ask).toHaveBeenCalledOnce();
		}
	});

	it("asks a stopped call no more, and ends it on the stop", async () => {
		const stop = new AbortController();
		const stopped = new Error("stopped by its caller");
		const ask = vi.fn(async () => {
			stop.abort(stopped);
			throw fetchFailed(NEVER_OPENED);
		});
		const { pause } = noPause();
		const outcome = await askedAgain(ask, {
			onlyReads: true,
			signal: stop.signal,
			pause,
			spread: () => 1,
		});
		// The fault is left out, so nothing tells a stopped call to ask again.
		expect(outcome).toEqual({ answered: false, failure: stopped, asked: 1 });
		expect(ask).toHaveBeenCalledOnce();
		expect(pause).not.toHaveBeenCalled();
	});

	it("waits on the clock between asks where it is handed no pause", async () => {
		const ask = failing([fetchFailed(NEVER_OPENED)]);
		vi.useFakeTimers();
		try {
			const outcome = askedAgain(ask, { onlyReads: false, spread: () => 1 });
			await vi.advanceTimersByTimeAsync(999);
			expect(ask, "asked before the wait is over").toHaveBeenCalledOnce();
			await vi.advanceTimersByTimeAsync(1);
			await expect(outcome).resolves.toEqual({
				answered: true,
				answer: "answer",
			});
			expect(ask).toHaveBeenCalledTimes(2);
		} finally {
			vi.useRealTimers();
		}
	});

	it("ends at once when the call is stopped while it waits", async () => {
		const stop = new AbortController();
		const ask = failing([fetchFailed(NEVER_OPENED)]);
		// The real pause, on a clock that never moves: only the stop can end
		// it, and a pause deaf to the stop would hold this case to its limit.
		vi.useFakeTimers();
		try {
			const outcome = askedAgain(ask, {
				onlyReads: true,
				signal: stop.signal,
				spread: () => 1,
			});
			await vi.advanceTimersByTimeAsync(0);
			expect(vi.getTimerCount(), "waits running").toBe(1);
			stop.abort(new Error("stopped by its caller"));
			await expect(outcome).resolves.toMatchObject({
				answered: false,
				failure: new Error("stopped by its caller"),
				asked: 1,
			});
			expect(vi.getTimerCount(), "waits left running").toBe(0);
			expect(ask).toHaveBeenCalledOnce();
		} finally {
			vi.useRealTimers();
		}
	});
});
