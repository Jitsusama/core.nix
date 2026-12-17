/**
 * Everything one line's road reaches, stood in for, and the road's own
 * ports over it: the models, the need's road, the machine's count, the
 * session's log and notes, the hypha's record and the machine's node.
 */

import {
	carryLine,
	type LineJudged,
	type Ports,
	type Typed,
} from "../../../extensions/line-needs-workflow/carry.ts";
import type { Complete } from "../../../extensions/line-needs-workflow/judge.ts";
import type { Held } from "../../../lib/internal/firings/kept.ts";
import { lineRef } from "../../../lib/internal/firings/line-ref.ts";
import { lineSha } from "../../../lib/mesh/line-need.ts";
import type { NeedPut, NeedWent } from "../../../lib/mesh/need-road.ts";
import type { Vouch } from "../../../lib/mesh/typed-mark.ts";

/** When the line was read. */
export const AT = Date.parse("2026-12-16T04:25:10.000Z");
/** The road's clock. */
export const NOW = AT + 2_300;
/** The line. */
export const WORDS =
	"i don't want dedicated cells keeping the system in check.\nthe system has to know when it lacks a need.";
/** The line's sum. */
export const SUM = lineSha(WORDS);
/** The key the stood-in machine names its lines under. */
const KEY = Buffer.alloc(32, 3);
/** The name `words` go by in the count and the log: their keyed sum. */
export const refOf = (words: string): string => lineRef(KEY, words);
/** The line's name in the count and the log. */
export const REF = refOf(WORDS);

/** A model's answer that the line asks beyond its session. */
export const BEYOND = '{"beyond": true, "about": "cells for unmet needs"}';
/** A model's answer that the line is its session's own. */
export const WITHIN = '{"beyond": false, "about": ""}';

/** A node that was asked and holds no mark of the line. */
const UNMARKED: Vouch = {
	kind: "unvouched",
	why: "the node holds no mark of it",
};
/** A node that holds the line's own mark. */
export const MARKED: Vouch = {
	kind: "marked",
	mark: {
		at: NOW,
		session: "session-a",
		machine: "kestrel",
		joined: true,
		fenced: false,
	},
};

/** Everything a road reached, and the road's own ports over it. */
export function world(
	over: {
		answers?: Record<string, string | undefined>;
		went?: NeedWent | Error;
		road?: boolean;
		carries?: Ports["carries"];
		home?: boolean;
		branch?: unknown[];
		own?: Typed["own"] | null;
		/** Whether the machine's count holds a need sent for the line. */
		before?: boolean;
		/** Held until released, so lines can be on the road together. */
		gate?: Promise<void>;
		/** What the machine's node says of the line. */
		vouch?: Vouch;
		/** Whether pi's own terminal's input gave the line. */
		terminal?: boolean;
	} = {},
) {
	/** Each line the node was asked of, and how many models had been asked by then. */
	const vouched: {
		sha: string;
		ref: string;
		at: number;
		terminal: boolean;
		models: number;
	}[] = [];
	const nodes: (Vouch | undefined)[] = [];
	const counted: Held[] = [];
	const kept: LineJudged[] = [];
	const told: { words: string; act: boolean }[] = [];
	const held: { sha: string; words: string; came: string }[] = [];
	const put: NeedPut[] = [];
	const asked: string[] = [];
	/** Each name the machine's count was asked of for a need sent already. */
	const before: string[] = [];
	const answers = over.answers ?? { "light-1": BEYOND, "deep-1": BEYOND };
	const complete: Complete = async (_registry, request) => {
		asked.push(request.prompt ?? "");
		const text = answers[request.model ?? ""];
		return text === undefined
			? { ok: false, text: "", error: "504" }
			: { ok: true, text, provider: request.provider, model: request.model };
	};
	const typed: Typed = {
		session: "session-a",
		address: "K3STRL",
		quest: "QEST-20261216-SKIFF1",
		machine: "kestrel",
		...(over.own === null
			? {}
			: { own: over.own ?? { provider: "osprey", id: "deep-1" } }),
		available: [
			{
				id: "light-1",
				provider: "osprey",
				cost: { input: 1, output: 5, cacheRead: 0.1, cacheWrite: 1.2 },
			},
			{
				id: "deep-1",
				provider: "osprey",
				cost: { input: 15, output: 75, cacheRead: 1.5, cacheWrite: 18 },
			},
		],
		registry: {
			getAvailable: () => [],
			find: () => undefined,
			getApiKeyAndHeaders: async () => ({ ok: true }),
		},
		branch: () =>
			over.branch ?? [
				{
					type: "message",
					message: {
						role: "assistant",
						content: [
							{ type: "text", text: "The pin is cut. Shall I fit it?" },
						],
					},
				},
			],
		log: () => over.branch ?? [],
	};
	const ports: Ports = {
		carries: over.carries ?? { carried: true },
		mission: () => ({
			title: "Mend the Skiff's Rudder",
			summary: "The rudder sticks at full lock.",
			home: over.home ?? false,
		}),
		complete,
		road: () =>
			over.road === false
				? undefined
				: async (need) => {
						put.push(need);
						await over.gate;
						if (over.went instanceof Error) throw over.went;
						return (
							over.went ?? {
								sent: true,
								message: "9c41d2aa",
								reached: ["T3RN01"],
								said: "Sent as K3STRL; it went to T3RN01.",
							}
						);
					},
		sending: new Set<string>(),
		keyed: refOf,
		wentBefore: async (ref) => {
			before.push(ref);
			return over.before ?? false;
		},
		count: (row) => counted.push(row),
		keep: (entry) => kept.push(entry),
		hold: ({ sha, words, node }, came) => {
			nodes.push(node);
			held.push({ sha, words, came });
		},
		vouched: async (line) => {
			vouched.push({ ...line, models: asked.length });
			return over.vouch ?? UNMARKED;
		},
		tell: (words, act) => told.push({ words, act }),
		now: () => NOW,
	};
	const read = (words = WORDS) =>
		carryLine(
			{
				words,
				at: AT,
				...(over.terminal !== undefined && { terminal: over.terminal }),
			},
			typed,
			ports,
		);
	return {
		counted,
		kept,
		told,
		held,
		put,
		asked,
		read,
		vouched,
		nodes,
		before,
	};
}
