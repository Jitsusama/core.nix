/**
 * Guard reports: what a guard saw, put in the transcript for the person.
 *
 * A guard that lets an action through, because it is off, because the
 * agent overrode a redirect, because it fixed the action itself, or
 * because it had only something to say, hands over a report. The report travels as plain data, because it is
 * stored as a session entry and drawn later by whatever renderer the
 * session has, so it holds markdown rather than a render closure.
 *
 * Entries never reach the model's context, so a report costs no tokens
 * and leaves the prompt prefix alone. That is also why a report alone
 * teaches the agent nothing: what the agent must learn from reaches it
 * as a refusal in its own tool result, under `redirect` or `block`.
 *
 * Reports go to a sink the policy workflow installs. With no sink
 * installed they are dropped, which is also what an uninstalled
 * renderer would amount to: there is nobody to show them to.
 */

import type { EventBus } from "@earendil-works/pi-coding-agent";
import { type SessionRef, sessionCell } from "../core/session/index.ts";

/** The custom entry type a report is stored under. */
export const GUARD_REPORT_ENTRY = "guard-report";

/**
 * What a redirected refusal ends with, so the agent knows its way past.
 * It lives here, beside the report an override leaves, because it is
 * also how a reader of the logs knows a redirect's refusal for one.
 */
export const OVERRIDE_HINT =
	"If this is right as it is, make the same call again, unchanged, and it will go through as a recorded override.";

/**
 * What became of the action the guard looked at.
 *
 * - shown: an approval that would have asked, and went ahead.
 * - waved: a refusal from a guard that is off, or one the person's own
 *   typed word lifted, and the action went ahead.
 * - overridden: a redirect the agent made again unchanged, so it went ahead.
 * - fixed: the guard made the change itself and let it through.
 * - said: the guard changed nothing and held nothing; the action went
 *   ahead and the tool's result says what the guard saw.
 * - held: an approval kept for the person's return, since they are away.
 * - unanswered: an approval nobody answered, refused and kept nowhere.
 * - asked: an approval said to the person where pi draws nothing, for
 *   the window that reads the session to show (gate-prompt.ts).
 * - approved: such an approval the person answered yes, and the
 *   action went ahead.
 * - rejected: such an approval the person answered no, and the action
 *   was refused.
 * - answered: an approval answered by a choice its gate named, where
 *   only the gate knows whether that choice lets the action run.
 * - refused: the guard refused the action; the tool's result says why,
 *   so this is drawn nowhere and kept only to count what each guard
 *   stopped.
 */
export type GuardReportKind = (typeof REPORT_KINDS)[number];

/**
 * Every kind, which the type is read from, so one a guard reports and
 * this leaves out fails to compile rather than going undrawn.
 */
const REPORT_KINDS = [
	"shown",
	"waved",
	"overridden",
	"fixed",
	"said",
	"held",
	"unanswered",
	"asked",
	"approved",
	"rejected",
	"answered",
	"refused",
] as const;

/**
 * The road a panel's answer came by, read from how the panel came
 * down: a key in its window, a pick from the person's list, a stop of
 * the call or the turn that asked, or a closer's end, as its asker's
 * clock or its session taking it back is.
 */
export type GateRoad = "window" | "list" | "stop" | "closer";

/** What a panel that stood on a screen says of how it was answered. */
export interface GateAnswered {
	readonly road: GateRoad;
	/** How long it had the screen before it settled, in milliseconds. */
	readonly waitedMs: number;
	/** The kind of thing its gate named as gated, such as a tool. */
	readonly kind?: string;
	/** That thing's name, never its arguments. */
	readonly name?: string;
	/** The key or the choice's own value picked, never words typed. */
	readonly choice?: string;
	/** That a note came with the answer, whose words are kept nowhere. */
	readonly noted?: true;
	/**
	 * That its guard keeps it to its session's window, so its row on
	 * the person's list, where it raised one, offered no choice.
	 */
	readonly atWindow?: true;
}

/** One guard's report, as stored. */
export interface GuardReport {
	/**
	 * The guard's declared name, or the name a gate that is no guard's
	 * gave itself; empty where a panel's gate named nothing, and its
	 * title is all the report has.
	 */
	readonly guard: string;
	readonly kind: GuardReportKind;
	/** What the panel would have been titled, or what was fixed. */
	readonly title: string;
	/** The content, as markdown. */
	readonly body?: string;
	/** Short marks shown under the body, such as validation results. */
	readonly notes?: readonly string[];
	/** How its panel was answered, where one stood on a screen. */
	readonly answered?: GateAnswered;
	/**
	 * Kept only to be counted and drawn nowhere, as a refusal is: what
	 * it says stands in the transcript already, in its panel's record.
	 */
	readonly counted?: true;
}

/** Where reports go. */
export type GuardReportSink = (report: GuardReport) => void;

/**
 * The conversation's sink: on plain pi the global symbol earlier copies
 * kept it under, so a reload between versions still finds it.
 */
function sinkOf(ref?: SessionRef) {
	return sessionCell<GuardReportSink>("pi:guard-report-sink", ref);
}

/** Install this conversation's sink. Passing undefined removes only that sink. */
export function setGuardReportSink(
	sink: GuardReportSink | undefined,
	ref?: SessionRef,
): void {
	if (sink) sinkOf(ref).set(sink);
	else sinkOf(ref).clear();
}

/** Hand a report to the installed sink, if there is one. */
export function reportGuard(report: GuardReport): void {
	sinkOf().get()?.(report);
}

/** Said on a session's bus for each report its sink took. */
const GUARD_REPORTED = "session:guard-report:v1";

/**
 * Say `report` on the session's bus, for an extension that counts
 * what the guards did without being the one sink they hand to.
 */
export function sayGuardReport(
	bus: Pick<EventBus, "emit">,
	report: GuardReport,
): void {
	bus.emit(GUARD_REPORTED, report);
}

/** Hear each report said on the session's bus. Returns a disposer. */
export function onGuardReport(
	bus: Pick<EventBus, "on">,
	heard: (report: GuardReport) => void,
): () => void {
	return bus.on(GUARD_REPORTED, (data) => {
		if (isGuardReport(data)) heard(data);
	});
}

/** Whether `value` names what became of an action a guard looked at. */
export function isGuardReportKind(value: unknown): value is GuardReportKind {
	return (REPORT_KINDS as readonly unknown[]).includes(value);
}

/** Whether a stored entry's data reads as a report. */
export function isGuardReport(value: unknown): value is GuardReport {
	if (typeof value !== "object" || value === null) return false;
	const record = value as Record<string, unknown>;
	return (
		typeof record.guard === "string" &&
		typeof record.title === "string" &&
		isGuardReportKind(record.kind)
	);
}
