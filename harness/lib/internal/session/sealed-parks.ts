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
 * the ask every ending session is sent, as a question at the address
 * only it has. Its node wakes it for that; woken, it writes its line,
 * finds its hypha ended and ends itself. Whoever keeps the mesh fills
 * the ask before `emit` returns, and the sealer says whom it sent the
 * ask and whom it could not. What it says is that the ask was sent,
 * never that a session woke: a send on a worker machine returns before
 * its node has taken the message, and a far machine may be out of
 * reach.
 */

/** Asked on the bus; the payload is a {@link SealedParksAsk}. */
export const SEALED_PARKS_ASK = "session:sealed-parks-ask:v1";

/** What {@link SEALED_PARKS_ASK} carries, filled by whoever keeps the mesh. */
export interface SealedParksAsk {
	/** The ids the sealing call named: hyphae, and documents that park none. */
	readonly ids: readonly string[];
	/** How they were sealed. */
	readonly how: "concluded" | "retired";
	/** The sessions sent their ending's ask. */
	asked?: FarPark[];
	/** The sessions whose ask could not be sent. */
	refused?: FarPark[];
}

/** A session parked on a sealed hypha that only a message reaches. */
export interface FarPark {
	/** The session's id. */
	readonly session: string;
	/** How it signs: its first address. */
	readonly name: string;
	/** The sealed hypha it is parked on. */
	readonly hypha: string;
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

/** Whom the mesh sent their ending's ask, and whom it could not. */
export interface SealedParksSaid {
	readonly asked: readonly FarPark[];
	readonly refused: readonly FarPark[];
}

/** The part of pi's bus asking needs. */
interface Bus {
	emit(channel: string, data: unknown): void;
}

/**
 * Ask the bus to wake the sessions parked on `ids` that only a message
 * reaches: nothing where nobody that keeps the mesh answered, or its
 * listener threw, since a seal that is made must not fail for it.
 */
export function askSealedParks(
	bus: Bus,
	ids: readonly string[],
	how: SealedParksAsk["how"],
): SealedParksSaid | undefined {
	if (ids.length === 0) return undefined;
	const ask: SealedParksAsk = { ids, how };
	try {
		bus.emit(SEALED_PARKS_ASK, ask);
	} catch {
		// A listener that threw answered nothing: the seal stands, and
		// its caller says whom it knows to be left asleep.
		return undefined;
	}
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

/** A marker of this machine, as much of one as is read here. */
interface Marked {
	readonly session: string;
	readonly addresses: readonly string[];
	readonly wake: string;
}

/**
 * What the sealer says of the sessions parked on `hypha` that only a
 * message reaches, or nothing where none was: those sent their
 * ending's ask, and those it was not sent to. Said of one hypha, so
 * its record keeps who was asked. `here` is what this machine's
 * markers say is parked on it: one that names no wake file and that
 * the mesh sent nothing, as where no mesh is kept or its presence
 * doesn't say it is parked, sleeps on, and is named so its sealer
 * knows.
 */
export function sealedParksSaid(
	hypha: string,
	said: SealedParksSaid | undefined,
	here: readonly Marked[],
): string | undefined {
	const on = (one: FarPark): boolean => one.hypha === hypha;
	const sent = (said?.asked ?? []).filter(on);
	const refused = (said?.refused ?? []).filter(on);
	const told = new Set([...sent, ...refused].map((one) => one.session));
	const missed = here
		.filter((one) => !wakesByFile(one) && !told.has(one.session))
		.map((one) => one.addresses[0] ?? one.session);
	return lineOf(
		sent.map((one) => one.name),
		[...refused.map((one) => one.name), ...missed],
		said ? "the mesh did not send it" : "no mesh is kept here to send it by",
	);
}

/** The sentence for those sent the ask and those not, and why not. */
function lineOf(
	sent: readonly string[],
	unsent: readonly string[],
	why: string,
): string | undefined {
	const lines: string[] = [];
	if (sent.length > 0) {
		const one = sent.length === 1;
		lines.push(
			`Sent ${sent.join(", ")}, parked with it where only a message wakes ${one ? "it" : "them"}, the ask to end: once woken ${one ? "it ends itself" : "each ends itself"}, within about four minutes.`,
		);
	}
	if (unsent.length > 0) {
		const one = unsent.length === 1;
		lines.push(
			`Could not ask ${unsent.join(", ")}, parked with it where only a message wakes ${one ? "it" : "them"}, since ${why}: ${one ? "it stays" : "they stay"} parked until a message wakes ${one ? "it, and ends itself" : "them, and end themselves"} then.`,
		);
	}
	return lines.length > 0 ? lines.join(" ") : undefined;
}
