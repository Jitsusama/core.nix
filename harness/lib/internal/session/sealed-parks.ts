/**
 * The sessions parked on a hypha as it is sealed that no wake file of
 * this machine reaches, asked over pi's bus so the sealer imports none
 * of the extension that keeps the mesh.
 *
 * Sealing a hypha wakes each session parked on it, so it finds its
 * hypha ended and ends itself (extensions/quest-workflow's
 * ends-with-quest.ts). The sealer does that by writing the wake file
 * the session's marker names, which reaches only a session parked on
 * this machine under a holder that watches such a file. A session
 * parked on a worker machine names no wake file, since its node wakes
 * its hold for a message that gives it a turn; and one parked on
 * another machine has no marker here at all. Both slept on with their
 * hypha sealed, and the first was told to be closed from a launcher no
 * worker machine has.
 *
 * So the sealer asks whoever keeps the mesh to send each such session
 * the ask every ending session is sent, as a pivot at the address only
 * it has. Its node wakes it for that; woken, it writes its line, finds
 * its hypha ended and ends itself two looks later. Whoever keeps the
 * mesh fills the ask before `emit` returns, and the sealer says whom
 * it asked and whom it could not.
 */

/** Asked on the bus; the payload is a {@link SealedParksAsk}. */
export const SEALED_PARKS_ASK = "session:sealed-parks-ask:v1";

/** What {@link SEALED_PARKS_ASK} carries, filled by whoever keeps the mesh. */
export interface SealedParksAsk {
	/** The ids the sealing call named: hyphae, and documents that park none. */
	readonly ids: readonly string[];
	/** How they were sealed. */
	readonly how: "concluded" | "retired";
	/** The sessions sent their ending's ask, as each signs. */
	asked?: string[];
	/** The sessions whose ask could not be sent, as each signs. */
	refused?: string[];
}

/** Whether a payload is a {@link SealedParksAsk}. */
export function isSealedParksAsk(data: unknown): data is SealedParksAsk {
	if (typeof data !== "object" || data === null) return false;
	const { ids, how } = data as Record<string, unknown>;
	return (
		(how === "concluded" || how === "retired") &&
		Array.isArray(ids) &&
		ids.every((id) => typeof id === "string")
	);
}

/** Whom the mesh asked to end, and whom it could not. */
export interface SealedParksSaid {
	readonly asked: readonly string[];
	readonly refused: readonly string[];
}

/** The part of pi's bus asking needs. */
interface Bus {
	emit(channel: string, data: unknown): void;
}

/**
 * Ask the bus to wake the sessions parked on `ids` that only a message
 * reaches: nothing where nothing was sealed, or where nobody that
 * keeps the mesh answered.
 */
export function askSealedParks(
	bus: Bus,
	ids: readonly string[],
	how: SealedParksAsk["how"],
): SealedParksSaid | undefined {
	if (ids.length === 0) return undefined;
	const ask: SealedParksAsk = { ids, how };
	bus.emit(SEALED_PARKS_ASK, ask);
	if (!Array.isArray(ask.asked) || !Array.isArray(ask.refused))
		return undefined;
	return { asked: ask.asked, refused: ask.refused };
}

/**
 * Whether a parked session's holder wakes it by the file its marker
 * names. A session parked on a worker machine names none: its node
 * wakes its hold for a message, so a file written for it wakes nothing.
 */
export function wakesByFile(parked: { readonly wake: string }): boolean {
	return parked.wake !== "";
}

/** What the sealer says of them, or nothing where none was parked so. */
export function sealedParksSaid(
	said: SealedParksSaid | undefined,
): string | undefined {
	if (!said) return undefined;
	const { asked, refused } = said;
	const lines: string[] = [];
	if (asked.length === 1) {
		lines.push(
			`Asked its one session parked where its node wakes it (${asked[0]}) to end: woken for the ask, it ends itself two looks after its line.`,
		);
	} else if (asked.length > 1) {
		lines.push(
			`Asked its ${asked.length} sessions parked where their nodes wake them (${asked.join(", ")}) to end: woken for the ask, each ends itself two looks after its line.`,
		);
	}
	if (refused.length > 0) {
		const one = refused.length === 1;
		const where =
			asked.length > 0
				? "parked so too"
				: `parked where ${one ? "its node wakes it" : "their nodes wake them"}`;
		lines.push(
			`Could not ask ${refused.join(", ")}, ${where}, since the mesh refused the send: ${one ? "it stays" : "they stay"} parked until a message wakes ${one ? "it, and ends itself" : "them, and end themselves"} then.`,
		);
	}
	return lines.length > 0 ? lines.join(" ") : undefined;
}
