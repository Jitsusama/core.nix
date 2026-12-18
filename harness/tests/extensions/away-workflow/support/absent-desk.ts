/**
 * A session at a desk whose person leaves: the away workflow whole,
 * over a fake pi, with what its wants say, what it gave its log and
 * what it was sent back to work with; and what every such desk does
 * before and after a case, and to have its person leave.
 */

import { rmSync } from "node:fs";
import { vi } from "vitest";
import awayWorkflow from "../../../../extensions/away-workflow/index.ts";
import { machineAwayPath } from "../../../../lib/internal/away/machine.ts";
import { resetAway } from "../../../../lib/internal/away/state.ts";
import { PERSON_TALKED } from "../../../../lib/internal/priority/typed.ts";
import { keptWantsDir } from "../../../../lib/internal/session/kept-wants.ts";
import {
	forgetWants,
	onWants,
	type WantEvent,
} from "../../../../lib/internal/session/wants.ts";
import { announceJobHost } from "../../../../lib/jobs/index.ts";
import { fakePi } from "../../../support/fake-pi.ts";

/** What a handler said beside a run's start, where it said anything. */
function saidBy(answer: unknown): string[] {
	if (typeof answer !== "object" || answer === null) return [];
	if (!("message" in answer)) return [];
	const { message } = answer;
	if (typeof message !== "object" || message === null) return [];
	const content = "content" in message ? message.content : undefined;
	return typeof content === "string" ? [content] : [];
}

/** Nothing kept, nobody away and no ask sent back to be weighed first. */
export function clearDesk(): void {
	vi.stubEnv("MYCELIUM_WORKER_SOCKET", undefined);
	vi.stubEnv("PI_SETTLE_FIRST", "off");
	forgetWants();
	resetAway();
	rmSync(keptWantsDir(), { recursive: true, force: true });
	rmSync(machineAwayPath(), { force: true });
}

/** What {@link clearDesk} set is put back. */
export function leaveDesk(): void {
	vi.unstubAllEnvs();
	resetAway();
	rmSync(machineAwayPath(), { force: true });
	rmSync(keptWantsDir(), { recursive: true, force: true });
}

/** The person of the session at `ctx` leaves, by the session's own call. */
export async function callsAway(
	pi: ReturnType<typeof fakePi>,
	ctx: unknown,
): Promise<void> {
	const tool = pi.recorded.tools.find((one) => one.name === "away");
	if (!tool) throw new Error("away tool not registered");
	await tool.execute(
		"t1",
		{ goal: "carry on" },
		undefined,
		undefined,
		ctx as never,
	);
}

/** Each want among `wants` that stands, as its kind and its line. */
export function standing(wants: WantEvent[]): [string, string | null][] {
	const last = new Map<string, string | null>();
	for (const want of wants) last.set(want.kind, want.said);
	return [...last].filter(([, said]) => said !== null);
}

/** A session at a desk: what its wants say, its log, what it was sent back with. */
export function absentDesk() {
	const pi = fakePi();
	const wants: WantEvent[] = [];
	const jobs: string[] = [];
	const offWants = onWants(pi.events, (want) => wants.push(want));
	const offJobs = announceJobHost(pi.events, {
		running: () => [],
		start: () => ({
			id: `j${jobs.length + 1}`,
			signal: new AbortController().signal,
			finish: (outcome) => void jobs.push(outcome.summary ?? ""),
			onDelivered: () => {},
			withdraw: () => false,
		}),
	});
	// One under way holds a message, so what changes is said beside a run.
	const log: unknown[] = [{ type: "message", id: "m1" }];
	const ctx = {
		hasUI: true,
		cwd: "/work",
		isIdle: () => true,
		sessionManager: {
			getBranch: () => log,
			getEntries: () => log,
			getSessionId: () => "0199cccc-0000-7000-8000-00000000000c",
		},
		ui: {
			setStatus() {},
			notify() {},
			theme: { fg: (_: string, s: string) => s },
		},
	};
	awayWorkflow(pi);
	const fire = async (name: string, event: unknown = {}) => {
		const answers: unknown[] = [];
		for (const handler of pi.recorded.handlers.get(name) ?? [])
			answers.push(await handler(event, ctx));
		return answers;
	};
	// Each after a tool call, so no run counts as idle.
	const reply = (text: string) => ({
		role: "assistant",
		stopReason: "stop",
		content: [
			{ type: "toolCall", name: "bash" },
			{ type: "text", text },
		],
	});
	return {
		fire,
		/** A run begins and ends on `text`, settling as any does. */
		async ends(text: string) {
			await fire("agent_start");
			await fire("agent_end", { messages: [reply(text)] });
			await fire("agent_settled", {});
		},
		/** A run is about to start: what the session is told beside it. */
		async told() {
			const event = {
				messageType: "user",
				systemPromptOptions: { sections: {} },
			};
			return (await fire("before_agent_start", event)).flatMap(saidBy);
		},
		off: () => [offWants(), offJobs()],
		/** How many times the session was sent back to work. */
		sentBack: () => jobs.length,
		/** What it was last sent back with. */
		lastSentBack: () => jobs.at(-1) ?? "",
		/** Their words from the launcher, written now, which end no absence. */
		talks: () =>
			pi.events.emit(PERSON_TALKED, { at: new Date().toISOString() }),
		/** Each want that stands, as its kind and its line. */
		stands: () => standing(wants),
		/** How often a want of `kind` was said or ended. */
		events: (kind: string) => wants.filter((want) => want.kind === kind).length,
		/** What the log holds under the entry `named`, oldest first. */
		logged: (named: string) =>
			pi.recorded.entries
				.filter((one) => one.customType === named)
				.map((one) => one.data),
		/** Their person leaves. */
		leaves: () => callsAway(pi, ctx),
	};
}
