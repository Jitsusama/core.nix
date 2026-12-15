/**
 * What the job workflow leaves in a session's log as a carry takes it
 * to another machine, and which of its waits it says such a carry
 * loses nothing of.
 *
 * On 15 December 2026 the program that empties a machine passed over
 * one session 68 times for a command it had out that only waited. A
 * carry stopped such a command and named it in a note that began no
 * turn, so the session rested where it landed with nothing to begin
 * the turn its wait would have begun.
 */

import { EventEmitter } from "node:events";
import {
	createEventBus,
	type ExtensionAPI,
} from "@earendil-works/pi-coding-agent";
import { describe, expect, it } from "vitest";
import jobWorkflow from "../../../extensions/job-workflow/index.ts";
import {
	CARRIED_ENTRY,
	TAKEN_ENTRY,
} from "../../../extensions/job-workflow/moved.ts";
import { withSession } from "../../../lib/core/session/index.ts";
import { findJobHost } from "../../../lib/jobs/index.ts";
import { leaveEnds } from "../../../lib/jobs/leaving.ts";
import { waitsOf } from "../../../lib/jobs/waits.ts";

/** Just enough of pi and a session, its log the entries it appends. */
function activate(log: unknown[], id = "s1") {
	const handlers = new Map<string, ((e: unknown, c: unknown) => unknown)[]>();
	const events = createEventBus();
	const said: string[] = [];
	const session = { busy: false };
	const pi = {
		events,
		on: (name: string, handler: (e: unknown, c: unknown) => unknown) => {
			handlers.set(name, [...(handlers.get(name) ?? []), handler]);
		},
		registerCommand: () => {},
		registerTool: () => {},
		sendUserMessage: (text: string) => said.push(text),
		appendEntry: (customType: string, data: unknown) =>
			log.push({ type: "custom", customType, data }),
	};
	const ctx = {
		hasUI: true,
		isIdle: () => !session.busy,
		sessionManager: { getBranch: () => log, getSessionId: () => id },
		ui: {
			setStatus: () => {},
			theme: { fg: (_colour: string, text: string) => text },
			notify: () => {},
		},
	};
	jobWorkflow(pi as unknown as ExtensionAPI, { signals: new EventEmitter() });
	const fire = async (name: string, event: unknown = {}) => {
		for (const handler of handlers.get(name) ?? [])
			await withSession(id, () => handler(event, ctx));
	};
	return { events, said, session, fire };
}

/** The entries of `log` typed `type`, each as its data. */
function entries(log: readonly unknown[], type: string): unknown[] {
	return log.flatMap((entry) =>
		typeof entry === "object" &&
		entry !== null &&
		"customType" in entry &&
		entry.customType === type &&
		"data" in entry
			? [entry.data]
			: [],
	);
}

const END = {
	jobId: "j7",
	label: "sleep 600",
	text: "The carry to m2 stopped `sleep 600`, a command that only waited.",
};

describe("a carry to another machine, as the job workflow answers it", () => {
	it("writes each end where the session's next start says it, in a turn", async () => {
		const log: unknown[] = [];
		const leaving = activate(log);
		await leaving.fire("session_start", { reason: "startup" });

		const back = leaveEnds(leaving.events, "s1", [END]);
		expect(back, "how to take it back").toBeTypeOf("function");
		expect(entries(log, CARRIED_ENTRY)).toEqual([
			{ at: expect.any(Number), jobs: [], results: [END] },
		]);
		expect(leaving.said, "nothing is said where it leaves").toEqual([]);

		// The log as it was copied, opened on the machine it landed on.
		const landed = activate([...log]);
		await landed.fire("session_start", { reason: "startup" });
		expect(landed.said.join("\n"), "said, which begins a turn").toContain(
			END.text,
		);
	});

	it("writes with them a result that finished and was not yet said", async () => {
		const log: unknown[] = [];
		const leaving = activate(log);
		await leaving.fire("session_start", { reason: "startup" });
		leaving.session.busy = true;
		findJobHost(leaving.events)
			?.start({ kind: "shell", label: "merge-net needs" })
			.finish({ summary: "`merge-net needs` exited 0 after 4m" });

		expect(leaveEnds(leaving.events, "s1", [])).toBeTypeOf("function");
		const landed = activate([...log]);
		await landed.fire("session_start", { reason: "startup" });
		expect(landed.said.join("\n")).toContain(
			"`merge-net needs` exited 0 after 4m",
		);
	});

	it("takes back what it wrote for a carry that didn't go", async () => {
		const log: unknown[] = [];
		const staying = activate(log);
		await staying.fire("session_start", { reason: "startup" });

		leaveEnds(staying.events, "s1", [END])?.();
		expect(entries(log, TAKEN_ENTRY), "taken, as one said").toHaveLength(1);

		// Its jobs still run here: a later start on this log says no end.
		const again = activate([...log]);
		await again.fire("session_start", { reason: "startup" });
		expect(again.said).toEqual([]);
	});

	it("writes nothing with no end and nothing unsaid, or for another session, or once closed", async () => {
		const log: unknown[] = [];
		const session = activate(log);
		await session.fire("session_start", { reason: "startup" });

		expect(leaveEnds(session.events, "s1", [])).toBeUndefined();
		expect(leaveEnds(session.events, "s2", [END])).toBeUndefined();
		await session.fire("session_shutdown", { reason: "quit" });
		expect(leaveEnds(session.events, "s1", [END])).toBeUndefined();
		expect(log).toEqual([]);
	});
});

describe("a wait a carry to another machine loses nothing of", () => {
	/** What session s1 says of the one job started as `spec`. */
	async function saidOf(spec: { kind: string; label: string }) {
		const { events, fire } = activate([]);
		await fire("session_start", { reason: "startup" });
		findJobHost(events)?.start(spec);
		return waitsOf(events, "s1")?.[0];
	}

	it("is a command whose label reads whole as a wait", async () => {
		expect(await saidOf({ kind: "shell", label: "sleep 600" })).toMatchObject({
			label: "sleep 600",
			laidAgain: true,
		});
	});

	it("is no command that does more, none whose label is cut short, and no fleet or round", async () => {
		for (const spec of [
			{ kind: "shell", label: "npm test" },
			{ kind: "shell", label: "sleep 600 ..." },
			{ kind: "subagent", label: "sleep 600" },
			{ kind: "review-council", label: "sleep 600" },
		]) {
			const said = await saidOf(spec);
			expect(said, spec.label).toMatchObject({ label: spec.label });
			expect(said, `${spec.kind}: ${spec.label}`).not.toHaveProperty(
				"laidAgain",
			);
		}
	});
});
