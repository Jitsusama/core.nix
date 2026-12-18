/**
 * The one entry a gate's panel writes in its session's file as it
 * settles.
 *
 * A gate that let a call run left nothing behind it. On 17 December
 * a write was let run by a key in its window, inside the five
 * seconds before a panel counts as a want, and no line anywhere said
 * a gate had stood or how it was passed; how long a gate waited rode
 * only a failed call's words. So a reader of the session's file
 * could not tell a pass from a gate that never asked.
 *
 * Every approval passes `promptSingle` or `promptTabbed`, so the
 * entry is written here, once, as the panel settles: a guard's
 * report (lib/guardian/report.ts) naming the gate, the panel's title
 * and what the gate said it gated, with how long the panel had the
 * screen and the road its answer came by, and that its guard keeps
 * it to its window, where it does. The road is read from how
 * the panel came down, never from the answer's shape. It holds
 * neither the panel's body nor a word the person typed, and it is
 * drawn nowhere: the panel's own record stands in the transcript.
 * A pass with no such entry is then a fault a reader can count.
 *
 * A question is no gate and writes none. A panel its asker follows
 * itself (`PromptCloser.listed`) and takes back is that asker's to
 * write, since it knows why (lib/guardian/unanswered.ts).
 */

import type {
	GateRoad,
	GuardReport,
	GuardReportKind,
} from "../../guardian/report.ts";
import { reportGuard } from "../../guardian/report.ts";
import { ENTER_ACTION } from "../prompt/prompt-single.ts";
import type {
	PromptCloser,
	PromptGated,
	PromptResult,
	PromptWant,
	TabbedResult,
} from "../types.ts";
import type { Standing } from "./panel-standing.ts";

/** The title a panel with none is entered under. */
const UNTITLED = "A decision";

/** What of a prompt its entry is written from. */
interface Asked {
	readonly title?: string;
	readonly closer?: PromptCloser;
	readonly want?: PromptWant;
	readonly gated?: PromptGated | Omit<PromptGated, "runs">;
}

/** A prompt being answered: what to show it with, and how it settled. */
export interface Answering {
	/** The closer to show it with, which says when it has the screen. */
	readonly closer: PromptCloser;
	/** An answer given from away from the panel was taken. */
	elsewhere(): void;
	/** It settled on `result`: its one entry is written. */
	settled(result: PromptResult | TabbedResult | null): void;
}

/** Whether `asked` is an approval, which alone is a gate's. */
function gates(asked: Asked): boolean {
	return (asked.want?.kind ?? "approval") === "approval";
}

/** The report of `asked` answered so, less how. */
function entryOf(asked: Asked, kind: GuardReportKind): GuardReport {
	return {
		guard: asked.gated?.gate ?? asked.closer?.guard ?? "",
		kind,
		title: asked.title ?? UNTITLED,
		counted: true,
	};
}

/** What the gate named as gated, as an entry carries it. */
function namedBy(asked: Asked): { kind?: string; name?: string } {
	const { kind, name } = asked.gated ?? {};
	return {
		...(kind !== undefined ? { kind } : {}),
		...(name !== undefined ? { name } : {}),
	};
}

/**
 * Write the entry of a prompt asked for a call already stopped, which
 * asked nobody and stood no time.
 */
export function neverAsked(asked: Asked): void {
	if (!gates(asked)) return;
	entered({
		...entryOf(asked, "unanswered"),
		answered: { road: "stop", waitedMs: 0, ...namedBy(asked) },
	});
}

/**
 * Write `report`, costing the prompt nothing where it can't be
 * written: an entry that fails must not lose the person's answer.
 */
function entered(report: GuardReport): void {
	try {
		reportGuard(report);
	} catch {
		// The answer stands without its entry.
	}
}

/** What a single prompt's answer picked, and whether a note came. */
function picked(result: PromptResult): { choice: string; noted?: true } {
	const choice =
		result.type === "action"
			? result.key
			: result.type === "option"
				? result.value
				: "redirect";
	return { choice, ...(result.note ? { noted: true as const } : {}) };
}

/**
 * Whether a single prompt's answer let its call run, as far as is
 * known. A gate whose own function throws is told nothing of it
 * here, and its entry says only what was picked.
 */
function ruled(asked: Asked, result: PromptResult): GuardReportKind {
	const runs = asked.gated && "runs" in asked.gated && asked.gated.runs;
	if (runs) {
		try {
			return runs(result) ? "approved" : "rejected";
		} catch {
			return "answered";
		}
	}
	if (result.type === "option") return "answered";
	return result.type === "action" && result.key === ENTER_ACTION
		? "approved"
		: "rejected";
}

/**
 * Follow the prompt `asked` describes, standing as `standing` says,
 * to its one entry. `turn` is the signal of the turn that asked.
 */
export function answering(
	asked: Asked,
	standing: Standing,
	turn: AbortSignal | undefined,
): Answering {
	const inner = standing.closer;
	let since: number | undefined;
	let away = false;
	const roadOf = (answered: boolean): GateRoad => {
		if (away) return "list";
		if (answered) return "window";
		if (standing.stopped()) return "stop";
		if (inner.signal.aborted) return "closer";
		return turn?.aborted ? "stop" : "window";
	};
	return {
		closer: {
			signal: inner.signal,
			get verdict() {
				return inner.verdict;
			},
			shown: () => {
				since ??= Date.now();
				inner.shown?.();
			},
			...(inner.touched ? { touched: inner.touched } : {}),
			...(inner.listed ? { listed: true } : {}),
			...(inner.guard !== undefined ? { guard: inner.guard } : {}),
			...(inner.atWindow ? { atWindow: true } : {}),
			...(inner.cleared ? { cleared: inner.cleared } : {}),
			...(inner.firstSince ? { firstSince: inner.firstSince } : {}),
		},
		elsewhere: () => {
			away = true;
		},
		settled: (given) => {
			if (!gates(asked)) return;
			// A screen that gives nothing back answered nothing.
			const result = given ?? null;
			// Taken back by an asker that follows it: the entry is its own.
			if (inner.listed && inner.signal.aborted) return;
			const road = roadOf(result !== null);
			const waitedMs = since === undefined ? 0 : Date.now() - since;
			const single = result !== null && "type" in result;
			const kind: GuardReportKind =
				result === null
					? road === "window"
						? "rejected"
						: "unanswered"
					: single
						? ruled(asked, result)
						: "answered";
			entered({
				...entryOf(asked, kind),
				answered: {
					road,
					waitedMs,
					...namedBy(asked),
					...(single ? picked(result) : {}),
					...(inner.atWindow ? { atWindow: true as const } : {}),
				},
			});
		},
	};
}
