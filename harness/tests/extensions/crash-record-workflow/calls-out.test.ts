/**
 * A pi that ends for want of work with a tool call out, through the
 * events pi emits and the listener the extension puts on its process:
 * it says which call on stderr and in its session's log, and ends
 * with a status that isn't 0.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
	CALLS_OUT_ENTRY,
	saysCallsOut,
} from "../../../extensions/crash-record-workflow/calls-out.ts";
import { CALLS_OUT_EXIT } from "../../../lib/internal/session/calls-out.ts";

type Handler = (event: unknown) => unknown;

const ENDS = "beforeExit";

/** A pi of the extension's watch alone, its session started. */
function begun() {
	const handlers = new Map<string, Handler[]>();
	const entries: { type: string; data: unknown }[] = [];
	const pi = {
		on: (name: string, handler: Handler) => {
			handlers.set(name, [...(handlers.get(name) ?? []), handler]);
		},
		appendEntry: (type: string, data: unknown) => entries.push({ type, data }),
	};
	saysCallsOut(pi as unknown as ExtensionAPI);
	const fire = (name: string, event: unknown = {}) => {
		for (const handler of handlers.get(name) ?? []) handler(event);
	};
	const before = process.listeners(ENDS);
	fire("session_start", { reason: "startup" });
	const added = process.listeners(ENDS).filter((l) => !before.includes(l));
	return {
		entries,
		fire,
		/** How many listeners its session's start left on the process. */
		listens: () =>
			process.listeners(ENDS).filter((l) => added.includes(l)).length,
		/** Node finding no work left, told to this pi's listener alone. */
		endsForWantOfWork: () => {
			for (const listener of added) listener(0);
		},
	};
}

describe("a pi that ends for want of work", () => {
	const status = process.exitCode;
	afterEach(() => {
		process.exitCode = status;
		vi.restoreAllMocks();
	});

	it("says the tool call still out on stderr and in its log, and ends with a status of its own", () => {
		const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
		const pi = begun();
		pi.fire("tool_execution_start", {
			toolCallId: "a",
			toolName: "reads_a_page",
		});
		pi.fire("tool_execution_start", {
			toolCallId: "b",
			toolName: "asks_a_queue",
		});
		pi.fire("tool_execution_end", { toolCallId: "a" });

		pi.endsForWantOfWork();

		expect(stderr).toHaveBeenCalledTimes(1);
		expect(stderr.mock.calls[0]?.[0]).toMatch(
			/^pi: ended with a tool call unanswered \(asks_a_queue, out \d+\.\d s\)/,
		);
		expect(process.exitCode).toBe(CALLS_OUT_EXIT);
		expect(pi.entries.map((entry) => entry.type)).toEqual([CALLS_OUT_ENTRY]);
		expect(pi.entries[0]?.data).toMatchObject({
			calls: [{ name: "asks_a_queue" }],
		});
		pi.fire("session_shutdown", { reason: "quit" });
	});

	it("says nothing and leaves the status alone once every call has ended", () => {
		const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
		const pi = begun();
		pi.fire("tool_execution_start", { toolCallId: "a", toolName: "read" });
		pi.fire("tool_execution_end", { toolCallId: "a" });

		pi.endsForWantOfWork();

		expect(stderr).not.toHaveBeenCalled();
		expect(process.exitCode).toBe(status);
		expect(pi.entries).toEqual([]);
		pi.fire("session_shutdown", { reason: "quit" });
	});

	it("keeps a status set before it, and still says the call", () => {
		const stderr = vi.spyOn(process.stderr, "write").mockReturnValue(true);
		const pi = begun();
		pi.fire("tool_execution_start", { toolCallId: "a", toolName: "read" });
		process.exitCode = 3;

		pi.endsForWantOfWork();

		expect(stderr).toHaveBeenCalledTimes(1);
		expect(process.exitCode).toBe(3);
		pi.fire("session_shutdown", { reason: "quit" });
	});

	it("leaves no listener on the process once its session has ended", () => {
		const pi = begun();
		expect(pi.listens()).toBe(1);
		pi.fire("session_shutdown", { reason: "reload" });
		expect(pi.listens()).toBe(0);
	});
});
