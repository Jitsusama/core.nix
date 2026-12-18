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
 * open as a spawn that named its window does. A realm that starts
 * another agent in pi's place has nothing there to say the word, so
 * a spawn landing on such a machine is refused it too.
 *
 * The word is of work one machine alone can do, and no cloud machine
 * is that machine: a session there is carried from it as any other,
 * and a worker's launcher drops what its environment was handed. So
 * a spawn that says it and names no machine starts on the machine
 * it is asked from, and one that would land on a cloud machine is
 * refused.
 *
 * A spawn judges the word as soon as it knows enough to: its shape,
 * its host and its command before anything is read, the agent its
 * realm starts once the realm has said, and where it lands and what
 * it takes up before anything is listed, counted or reached. So a
 * refusal leaves nothing behind it, and no road answers before the
 * word is judged.
 *
 * The started session's own harness settles the word, on its machine:
 * it is told whether it was taken, and tells whoever gave it where it
 * wasn't. A harness from before the word reads past it, so a session
 * one starts stays by nothing, with nothing said. So does a window a
 * terminal's driver opens as a shell it cannot type into: the spawn
 * answers that a window opened, the command never runs there, and
 * whatever pi the person starts in it starts with no word.
 */

import {
	staysHandedOn,
	WHY_MOST,
	whyOf,
} from "../../../mesh/presence-stays.ts";

/**
 * What a spawn knows of the session it would start, for its word:
 * each field as soon as the spawn has it, and left out until then.
 */
export interface SpawnStaysAsked {
	/** The call's `stays`, as it was given. */
	readonly stays: string | undefined;
	/** The session the spawn takes up again, where it starts none. */
	readonly resumes?: string;
	/** Whether what it starts is a pi; one until a command says otherwise. */
	readonly startsPi?: boolean;
	/** The host the call names, where it names one. */
	readonly host?: string;
	/**
	 * The agents started in pi's place where it lands, as words, and
	 * the machine that starts them; empty where pi is started.
	 */
	readonly swapped?: { readonly agents: string; readonly machine: string };
	/** The cloud machine it would start on, where it would. */
	readonly room?: string;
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
export function spawnStays(asked: SpawnStaysAsked): StaysSpawned {
	const said = asked.stays;
	if (said === undefined) return { ok: true, env: {} };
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
	if (asked.startsPi === false) {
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
	if (asked.swapped?.agents) {
		const { agents, machine } = asked.swapped;
		return {
			ok: false,
			refusal: `${machine} starts ${agents} for its sessions in pi's place, and only a pi says in its presence that it stays, so nothing was started: leave \`stays\` out, or name a machine that starts pi.`,
		};
	}
	if (asked.room !== undefined) {
		return {
			ok: false,
			refusal: `${asked.room} is a cloud machine, where no session stays by a start's word, so nothing was started: name as \`machine\` the one machine the work can be done on, or leave \`stays\` out for a session that may run anywhere.`,
		};
	}
	return { ok: true, env: staysHandedOn(said, asked.by) };
}
