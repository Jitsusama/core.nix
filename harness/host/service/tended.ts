/**
 * The conversations a tender tends. A session started with no screen of
 * pi's runs here, in the host, while the hold its node started it in
 * keeps one light process, its tender (host/tender/tender.mjs), so the
 * hold lives as long as the session and no longer. The tender asks
 * `tend` on a connection it keeps open:
 *
 * - the conversation ends, or is let go: the tender is told `ended`
 *   and ends, and its hold with it;
 * - the conversation left for plain pi, as the note its move left
 *   says: the tender is told `released` with its log and folder, and
 *   becomes the pi that draws it, so the hold sees no exit;
 * - the conversation becomes another (pi's /new, /fork, /resume): the
 *   tender is told `became` and tends that one;
 * - the tender's connection closes while the host runs on, as when its
 *   hold was stopped and the tender killed before it could ask: the
 *   host closes the conversation itself, so none runs on with no hold.
 *
 * A host that stops closes every connection and ends nothing for it:
 * the tender asks again of the host that starts next, which holds the
 * conversation still. Kept at the roster, so a conversation parked or
 * run by a child is tended as one the host runs itself; a tender asks
 * the host, never a child.
 */
import { readMoveNote } from "../../lib/internal/session/move.ts";
import { sessionAddress } from "../../lib/mesh/address.ts";
import { hostRefusal } from "./dispatch.ts";
import type { HostRoster } from "./roster.ts";

/** The code `tend` is refused with for a conversation the host doesn't hold. */
export const NOT_HELD_CODE = "not-held";

/**
 * What the host's journal says, after which conversation, once a
 * tender tends it. Until then a conversation opened to be tended is
 * held like any other, and a tender killed that early closes nothing.
 */
export const TENDED_NOW = "a tender in its hold tends it from now";

/** What a tender is told after its answer, a line each. */
export type TendLine =
	| { readonly type: "ended" }
	| { readonly type: "released"; readonly file: string; readonly cwd: string }
	| { readonly type: "became"; readonly sessionId: string }
	| { readonly type: "replaced" };

/** A tender's connection, as the tenders write to it. */
export interface TenderConnection {
	send(line: TendLine): void;
	/** End the connection once what was sent has gone. */
	end(): void;
}

/** What the control server asks as a `tend` arrives (server.ts). */
export interface TendBridge {
	/**
	 * Take `tender` as the one tending `sessionId`, in place of any
	 * earlier one, which is told `replaced`. Refused for a conversation
	 * the host doesn't hold. Answers the request's result, and `left` to
	 * call once the connection has closed.
	 */
	tend(
		sessionId: string,
		tender: TenderConnection,
	): { readonly result: { readonly sessionId: string }; left(): void };
}

/** The host's tenders: its roster watched for them, and the server's bridge. */
export interface Tenders {
	/** `roster`, telling each tender as its conversation ends or becomes another. */
	over(roster: HostRoster): HostRoster;
	readonly bridge: TendBridge;
}

/** The log and folder of a conversation that left its host for plain pi. */
export interface LeftForPlain {
	readonly sessionFile: string;
	readonly cwd: string;
}

/**
 * What the conversation `sessionId` left for plain pi with, by the
 * note its move left (lib/internal/session/move.ts): written before it
 * asks its host to let it go, and taken away by the pi that starts it
 * again. None where it left no note, or one for a host.
 */
export function leftForPlain(sessionId: string): LeftForPlain | undefined {
	const note = readMoveNote(sessionId);
	return note?.to === "pi" ? note : undefined;
}

/** Keep the tender of each conversation a tender asked to tend. */
export function tenders(options: {
	/**
	 * Close the conversation `sessionId` for good, as a `close` asked of
	 * the host does, whichever process runs it.
	 */
	close(sessionId: string): Promise<unknown>;
	/** Whether the host is stopping, when a connection's close ends nothing. */
	stopping(): boolean;
	/**
	 * What the conversation `sessionId`, dropped from the roster, left
	 * for plain pi with ({@link leftForPlain}), if it did. One given
	 * none only ends.
	 */
	leftForPlain?(sessionId: string): LeftForPlain | undefined;
	report(error: unknown): void;
	/** Writes a line to the host's journal. */
	say?: (line: string) => void;
}): Tenders {
	const tending = new Map<string, TenderConnection>();
	let held: HostRoster | undefined;
	const who = (sessionId: string) =>
		`${sessionAddress(sessionId)} (${sessionId})`;

	function dropped(sessionId: string): void {
		const tender = tending.get(sessionId);
		if (!tender) return;
		tending.delete(sessionId);
		let plain: LeftForPlain | undefined;
		try {
			plain = options.leftForPlain?.(sessionId);
		} catch (error) {
			// A note that can't be read says nothing: its tender only ends.
			options.report(error);
		}
		if (plain)
			options.say?.(
				`${who(sessionId)}: left for plain pi, so its tender is told to become it`,
			);
		tender.send(
			plain
				? { type: "released", file: plain.sessionFile, cwd: plain.cwd }
				: { type: "ended" },
		);
		tender.end();
	}

	function replaced(previousId: string, nextId: string): void {
		const tender = tending.get(previousId);
		if (!tender) return;
		tending.delete(previousId);
		tending.set(nextId, tender);
		tender.send({ type: "became", sessionId: nextId });
	}

	return {
		over(roster) {
			held = roster;
			return {
				key: roster.key,
				entries: () => roster.entries(),
				hold: (entry) => roster.hold(entry),
				async replace(previousId, entry) {
					await roster.replace(previousId, entry);
					replaced(previousId, entry.sessionId);
				},
				async drop(sessionId) {
					await roster.drop(sessionId);
					dropped(sessionId);
				},
				close: () => roster.close(),
			};
		},
		bridge: {
			tend(sessionId, tender) {
				const holds = held
					?.entries()
					.some((entry) => entry.sessionId === sessionId);
				if (!holds)
					throw hostRefusal(
						NOT_HELD_CODE,
						`${who(sessionId)} isn't held by this host: it ended, was let go, or was never opened here, so there is nothing to tend.`,
					);
				const earlier = tending.get(sessionId);
				tending.set(sessionId, tender);
				if (earlier) {
					earlier.send({ type: "replaced" });
					earlier.end();
				}
				options.say?.(`${who(sessionId)}: ${TENDED_NOW}`);
				return {
					result: { sessionId },
					left() {
						// What it tends now, since it may have become another.
						const [now] = [...tending].find(([, one]) => one === tender) ?? [];
						if (now === undefined) return;
						tending.delete(now);
						if (options.stopping()) return;
						options.say?.(
							`${who(now)}: its tender's connection closed while the host runs, so its hold is gone and it is closed`,
						);
						options.close(now).catch(options.report);
					},
				};
			},
		},
	};
}
