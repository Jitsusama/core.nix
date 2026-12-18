/**
 * What a host says before it restarts itself, ending what it runs: that
 * each conversation it holds can come back, and how.
 *
 * On 18 December a session quit to take a new harness and could not
 * start again, and nothing written before it quit said what it held or
 * where that was kept. A host's restart said as little: one journal line
 * with the rule and the reason, and the coming back only after, in the
 * next host's `ready`, which a host that never starts never says. So
 * before a restart is asked for, the journal says how many
 * conversations the host holds, by state; that each is parked and
 * taken up again from the roster, and where that is; what stands if the next
 * host doesn't start; and each conversation that cannot come back, by
 * name, with why. Each attached viewer reads the same in one sentence,
 * drawn on its window as the stop sends it to join again, as a rolled
 * child's notice is (server.ts), so the protocol gains no frame.
 *
 * Three kinds are known before the stop not to come back, or not to be
 * sure of it. One whose session file is gone is dropped by the next
 * start (resume-held.ts). One the host runs with no entry on the roster
 * is resumed by no start. One this host could not resume as it started
 * is still held, and the next start tries it again, most often to fail
 * the same way; it is named apart, since it is not lost. What only the
 * stop or the next start can find is said there: a park that ran out of
 * time (stop.ts), a start refused for its configuration (program.ts).
 *
 * Each step the restart then takes is one journal line, said as the
 * step begins, so a restart that stops part way shows how far it got.
 */

import type { RosterEntry } from "../../lib/core/session/roster.ts";
import type { Unresumed } from "./backend.ts";
import type { ServingHost } from "./serve.ts";
import { firstLine, namedConversation, quoted } from "./status.ts";

/** What a host holds as a restart is about to be asked for. */
export interface Holding {
	/** Each conversation the host runs, as it lists them. */
	readonly held: readonly {
		readonly id: string;
		readonly state: "busy" | "idle" | "parked";
	}[];
	/** Each hold on the roster, by its conversation and session file. */
	readonly holds: readonly Pick<RosterEntry, "sessionId" | "file">[];
	/** Whether a conversation runs in a process of its own, which a stop leaves running. */
	inChild(sessionId: string): boolean;
	/** Those the host's start could not resume, still held and not running, each with why. */
	readonly failed: readonly Unresumed[];
	/** Whether the next start would find this session file gone, and drop its hold. */
	gone(file: string): boolean;
	/** The roster's file. */
	readonly roster: string;
}

/** How what a host holds comes back, in words. */
export interface WayBack {
	/** What the journal says before the restart is asked for, a line each. */
	readonly journal: readonly string[];
	/** What each attached viewer reads as the restart's stop sends it to join again. */
	readonly notice: string;
	/** How many conversations cannot come back. */
	readonly cannot: number;
}

/** `count` of a thing, in words: 1 conversation, 2 conversations. */
function counted(count: number, one: string): string {
	return `${count} ${one}${count === 1 ? "" : "s"}`;
}

/** Parts as a list in a sentence: a, b and c. */
function listed(parts: readonly string[]): string {
	const last = parts.at(-1) ?? "";
	return parts.length < 2
		? last
		: `${parts.slice(0, -1).join(", ")} and ${last}`;
}

/** How what a host holds comes back, worked out from what it holds now. */
export function wayBack(holding: Holding): WayBack {
	const { held, holds, roster } = holding;
	const live = new Set(held.map(({ id }) => id));
	const rostered = new Set(holds.map(({ sessionId }) => sessionId));
	const failed = new Set(holding.failed.map(({ sessionId }) => sessionId));
	// Held on the roster alone: in a child, failed at the start, or resting parked.
	const apart = holds.filter(({ sessionId }) => !live.has(sessionId));
	const children = apart.filter(({ sessionId }) => holding.inChild(sessionId));
	const resting = apart.filter(
		({ sessionId }) => !(holding.inChild(sessionId) || failed.has(sessionId)),
	);
	const total = held.length + apart.length;
	if (total === 0)
		return {
			journal: ["It holds no conversation, so nothing waits on the next host."],
			notice: "pi-host: this host restarts. It holds no conversation.",
			cannot: 0,
		};
	// One that failed once it had registered stays listed, parked, and is no park.
	const state = (wanted: string) =>
		held.filter(({ id, state }) => state === wanted && !failed.has(id)).length;
	const busy = state("busy");
	const parts = [
		[busy, "busy"],
		[state("idle"), "idle"],
		[state("parked") + resting.length, "parked"],
		[children.length, "in a process of its own"],
		[failed.size, "held but not running"],
	]
		.filter(([count]) => count !== 0)
		.map(([count, what]) => `${count} ${what}`);
	const summary = `It holds ${counted(total, "conversation")}, ${listed(parts)}`;
	const lost = [
		...holds
			.filter(
				({ sessionId, file }) =>
					!holding.inChild(sessionId) && holding.gone(file),
			)
			.map(
				({ sessionId, file }) =>
					`${namedConversation(sessionId)}, since its session file ${quoted(file)} is gone, so the next start drops its hold`,
			),
		...held
			.filter(({ id }) => !rostered.has(id))
			.map(
				({ id }) =>
					`${namedConversation(id)}, since the roster holds no entry for it, so no start resumes it`,
			),
	];
	const cannot =
		lost.length > 0
			? `${lost.length} cannot come back: ${lost.join("; ")}.`
			: undefined;
	const doubtful =
		failed.size > 0
			? `${failed.size} held but not running may stay so, since this host could not resume ${failed.size === 1 ? "it" : "them"} as it started and the next start tries again: ${holding.failed
					.map(
						({ sessionId, reason }) =>
							`${namedConversation(sessionId)}: ${firstLine(reason) || "with no reason given"}`,
					)
					.join("; ")}.`
			: undefined;
	const after = [cannot, doubtful].filter((said) => said !== undefined);
	const short = [
		...(cannot ? [`${lost.length} cannot come back`] : []),
		...(doubtful ? [`${failed.size} may not come back`] : []),
	];
	const comes = [
		`${summary}, and ${short.length > 0 ? `${short.join(" and ")}: each other` : "each can come back: it"} is parked as the host stops and taken up again as the next host starts, from its hold in ${quoted(roster)}, and a window on one joins it again by itself.`,
		...(busy > 0
			? [
					"A turn the stop cuts off is carried on by the next host, and background work it ends is named in the restart's own line.",
				]
			: []),
		...(children.length > 0
			? [
					"One in a process of its own runs on through the stop, and the next host takes it up.",
				]
			: []),
	].join(" ");
	return {
		journal: [
			comes,
			"If the next host doesn't start, every hold stays in that roster, which names each conversation's session file, and starting the host again resumes them all. Plain pi refuses a log a roster holds, so pi --session with that file opens one by hand only once its entry is taken out of the roster.",
			...after,
		],
		notice: [
			`pi-host: this host restarts. ${summary}. Each is parked and comes back as the host starts again, and this window joins its own by itself. If the host doesn't start, each stays held in ${quoted(roster)}.`,
			...after,
		].join(" "),
		cannot: lost.length,
	};
}

/**
 * `notice` as a viewer's window is sent it, so that the window draws
 * it whole. Pi draws its screen with the terminal's line wrap off, so a
 * sentence longer than the window is wide was cut at its last column,
 * and a window of 160 columns showed no word of what stands if the
 * host doesn't start. This turns the wrap on first; the screen the next
 * host draws as the window joins again turns it off as it always did.
 */
export function drawnWhole(notice: string): string {
	return `\u001b[?7h${notice}`;
}

/**
 * What says a step of a restart in the journal as the step begins,
 * through `say`; nothing where the host has no journal to say it in.
 */
export function restartStep(
	say: ((line: string) => void) | undefined,
): (step: string) => void {
	return (step) => say?.(`Restart step: ${step}`);
}

/**
 * Restart a host through `supervisor`, saying first the line a restart
 * has always said (`restarting`: its rule and its reason), then how what
 * the host holds comes back, where its serving can say, then each step
 * as it is taken. A way back that throws is reported and the restart
 * goes on. A refused restart is said as a step and thrown on, so
 * whoever asked reports it and no viewer is told. A supervisor whose
 * restart is the host's own stop (`exits`) says only that it stops: the
 * stop says its own steps (serve.ts), and whether a signal kept the
 * host down is the program's to say.
 */
export async function restartSaid(
	host: {
		report(said: unknown): void;
		readonly serving: Pick<ServingHost, "restartComing" | "wayBack">;
	},
	supervisor: { restart(): Promise<void>; readonly exits?: boolean },
	restarting: string,
): Promise<void> {
	host.report(restarting);
	try {
		for (const line of host.serving.wayBack?.() ?? []) host.report(line);
	} catch (error) {
		// A way back that can't be said never holds a restart, least of all
		// one a heap running out asks for: the holds stand all the same.
		host.report(
			new Error("The host couldn't say how what it holds comes back", {
				cause: error,
			}),
		);
	}
	const step = restartStep((line) => host.report(line));
	if (supervisor.exits) {
		step(
			"stopping as a stop signal would, to exit for launchd to start the host again",
		);
		await supervisor.restart();
		return;
	}
	step("asking systemd for the restart, without waiting for it");
	try {
		await supervisor.restart();
	} catch (error) {
		step(
			`the restart was refused, so the host runs on and no window is told: ${firstLine(error)}`,
		);
		throw error;
	}
	step("systemd has the restart queued, and stops the host for it");
}
