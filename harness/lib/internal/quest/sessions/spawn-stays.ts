/**
 * The word a spawn gives that the session it starts stays on the
 * machine it starts on, and why (lib/mesh/presence-stays.ts says what
 * the word is, how long it stands and how many a machine takes).
 *
 * A spawn hands it to a fresh pi in that pi's environment, on the two
 * roads that carry one: a start its node holds, and a window opened
 * here. It is given at a start alone, so a spawn that takes up a
 * session already begun is refused it, as is one whose command starts
 * no pi, which would say it nowhere. A pi host and the desktop's
 * launcher hand a session no such word, so a spawn that gives one
 * goes by neither: one that names a host is refused, and the rest
 * open as a spawn that named its window does.
 *
 * The started session's own harness settles the word, on its machine:
 * it is told whether it was taken, and tells whoever gave it where it
 * wasn't. A harness from before the word reads past it, so a session
 * one starts stays by nothing, with nothing said.
 */

import {
	staysHandedOn,
	WHY_MOST,
	whyOf,
} from "../../../mesh/presence-stays.ts";

/** What a spawn says of the session it would start, for its word. */
export interface StaysAsked {
	/** The call's `stays`, as it was given. */
	readonly stays: string | undefined;
	/** The session the spawn takes up again, where it starts none. */
	readonly resumes?: string;
	/** Whether what it starts is a pi. */
	readonly startsPi: boolean;
	/** The host the call names, where it names one. */
	readonly host?: string;
	/** The address of the cell that asks, where one is known. */
	readonly by?: string;
}

/** What a spawn hands on of its word, or why it starts nothing. */
export type StaysSpawned =
	| { readonly ok: true; readonly env: Readonly<Record<string, string>> }
	| { readonly ok: false; readonly refusal: string };

/** What is wrong with a `stays` that is no why, in a few words. */
function misshapen(said: string): string {
	const line = said.replace(/\s+/g, " ").trim();
	if (line === "") return "empty";
	if (line.length > WHY_MOST) return `${line.length} characters long`;
	return "without a letter in it";
}

/**
 * What a spawn asked as `asked` hands the pi it starts so its session
 * stays: nothing where it gives no word, and a refusal where the word
 * is no sentence or the spawn is none that can carry one.
 */
export function spawnStays(asked: StaysAsked): StaysSpawned {
	const said = asked.stays;
	if (said === undefined || said.trim() === "") return { ok: true, env: {} };
	if (whyOf(said) === undefined) {
		return {
			ok: false,
			refusal: `\`stays\` is one line of 1 to ${WHY_MOST} characters saying why the session stays where it starts, and this one is ${misshapen(said)}: say why in a sentence, or leave the word out. Nothing was started.`,
		};
	}
	if (asked.resumes !== undefined) {
		return {
			ok: false,
			refusal: `This spawn takes up session ${asked.resumes}, which has started, and the word that a session stays is given at its start alone, so nothing was started. Leave \`stays\` out to take it up; one that must stay where it is waits for its machine's own list of what stays to name its hypha.`,
		};
	}
	if (!asked.startsPi) {
		return {
			ok: false,
			refusal:
				"`stays` is said to a pi, which says it in its presence, and this spawn's command starts none, so nothing was started: leave `stays` out, or leave the command out.",
		};
	}
	if (asked.host?.trim()) {
		return {
			ok: false,
			refusal:
				"A pi host hands the session it opens no word that it stays, so nothing was started: leave `host` out, and the session starts held by its node or in a window, with the word.",
		};
	}
	return { ok: true, env: staysHandedOn(said, asked.by) };
}
