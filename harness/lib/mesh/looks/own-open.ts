/**
 * What a quest says, as it is concluded or retired, of the changes its
 * sessions proposed that still stand open.
 *
 * A quest sealed with a change of its still open left that change, and
 * its branch, with nobody: nothing closed it, the quest that would
 * have taken it up was gone, and a draft nobody owned stood on its
 * host for as long as nobody looked. A conclude closes none of them
 * itself, since an open change may be waiting on its reviewer and is
 * not the quest's alone to end; it says which they are, once, where
 * the one sealing reads it. A retire closes the drafts that are the
 * quest's alone to end and says what became of each (own-drafts.ts).
 *
 * A change is the quest's whichever machine its session proposed it
 * on, so one only another machine said the quest proposed
 * (changes-shared.ts) is counted and named with this machine's own:
 * sealed here, it would be left with nobody all the same.
 *
 * A conclude of a quest the person asked for is held for their word
 * while a change of its is open
 * (extensions/quest-workflow/verbs/seal-asked.ts), and a row for
 * their word is the dearest thing a session lays. On 16 December one
 * stood on their list an hour over a change that had merged two
 * minutes before the conclude: what was counted was the state a
 * session's clock last kept, and one session a quest asks at most
 * every five minutes (github.ts), sooner only for a landing said on
 * its own bus, which a change a queue merges never says. So the seal
 * asks ({@link askOpenLeft}): as the quest concludes, each change
 * kept as open or never read is asked of its host, and only one read
 * open since that ask, or one nothing was read of since, holds the
 * conclude, each named as which it is ({@link openLeftSince}).
 */

import { count, verb } from "../../ui/count.ts";
import { askHosts, type HostAsks } from "./own-asked.ts";
import { byHost, type OwnChange, ownChanges } from "./own-landed.ts";
import { refOf } from "./untold.ts";

/** The most open changes named in the one line; the rest are counted. */
export const MOST_OPEN_NAMED = 8;

/** Whether a change may still be open: read as open, or never read. */
function mayBeOpen(change: OwnChange): boolean {
	return change.stands === undefined || change.stands.state === "open";
}

/**
 * How many of the changes kept as proposed under `quest` in `dir` may
 * still stand open, as {@link openLeftSaid} reads them; nothing known
 * where their record is there and can't be read.
 */
export function openLeftCount(dir: string, quest: string): number | undefined {
	try {
		return ownChanges(dir, quest).filter(mayBeOpen).length;
	} catch {
		return undefined;
	}
}

/**
 * The one line of the changes kept as proposed under `quest` in `dir`
 * that stood open when last read, or were never read on their host:
 * none where there are none. How one stands is what was last read of
 * it: by the seal as the quest concludes ({@link askOpenLeft}), else
 * by a session on the quest, one of which asks at most every five
 * minutes, and by nothing once no session is, so the line says so. A
 * record that is there and can't be read says that, since silence
 * would read as none left open.
 */
export function openLeftSaid(dir: string, quest: string): string | undefined {
	let left: OwnChange[];
	try {
		left = ownChanges(dir, quest).filter(mayBeOpen);
	} catch {
		return "What it proposed couldn't be read, so whether a change of its still stands open is not known.";
	}
	if (left.length === 0) return undefined;
	const many = left.length;
	const unread = left.some((one) => one.stands === undefined);
	const urls = left
		.map((one) => one.url)
		.sort((a, b) => a.localeCompare(b, "en", { numeric: true }));
	const named = urls.slice(0, MOST_OPEN_NAMED).join(", ");
	const more = many - Math.min(many, MOST_OPEN_NAMED);
	const stood = unread
		? `stood open when last read or ${verb(many, "was", "were")} never read`
		: "stood open when last read";
	return `${count(many, "change")} it proposed ${stood}, and nothing closes ${verb(many, "it", "them")} with the hypha: ${named}${more > 0 ? ` and ${more} more` : ""}. Close what is abandoned with review_offer close, which ends its branch too.`;
}

/** The changes a quest proposed that hold its conclude, by why each does. */
export interface OpenLeft {
	/** Those read as open on their hosts since the conclude's ask. */
	readonly open: readonly OwnChange[];
	/** Those nothing was read of since, so nothing says they are not open. */
	readonly unanswered: readonly OwnChange[];
}

/**
 * Ask its host, at `now`, how each change kept as proposed under
 * `quest` in `dir` stands that may still be open, and keep what each
 * says, for {@link openLeftSince} to read. Every such change is
 * asked of, whatever the clock's wait for it and however many there
 * are, and an ask left unanswered is no try of the clock's. With no
 * change that may be open, or a record that can't be read, no host
 * is asked. It never throws.
 */
export async function askOpenLeft(
	dir: string,
	quest: string,
	asks: Omit<HostAsks, "offTheClock">,
	now: number,
): Promise<void> {
	try {
		const may = ownChanges(dir, quest).filter(mayBeOpen);
		if (may.length === 0) return;
		await askHosts(byHost(may), { ...asks, offTheClock: true }, now);
	} catch {
		// The record unreadable now, which what is counted after says.
	}
}

/**
 * Which changes kept as proposed under `quest` in `dir` hold its
 * conclude, where their hosts were asked at `since`
 * ({@link askOpenLeft}): those read as open at that ask or after it,
 * and those nothing was read of since, among them one proposed after
 * the ask and one whose answer could not be kept. A change read as
 * merged or closed holds nothing, whatever was kept of it before.
 * With no `since`, nobody asked, and every change that may be open
 * holds as one nothing was read of. Nothing where the record is there
 * and can't be read.
 */
export function openLeftSince(
	dir: string,
	quest: string,
	since: number | undefined,
): OpenLeft | undefined {
	try {
		const left = ownChanges(dir, quest).filter(mayBeOpen);
		const open = left.filter(
			(one) =>
				since !== undefined &&
				one.stands !== undefined &&
				one.stands.readAt >= since,
		);
		return { open, unanswered: left.filter((one) => !open.includes(one)) };
	} catch {
		return undefined;
	}
}

/** `changes` named short, as their landings are, in the order a reader finds them. */
function namedShort(changes: readonly OwnChange[]): string {
	const names = changes
		.map((one) => refOf(one, undefined))
		.sort((a, b) => a.localeCompare(b, "en", { numeric: true }));
	const more = names.length - Math.min(names.length, MOST_OPEN_NAMED);
	return `${names.slice(0, MOST_OPEN_NAMED).join(", ")}${more > 0 ? ` and ${more} more` : ""}`;
}

/**
 * A phrase for each way the changes in `left` hold a conclude, naming
 * them: those open, then those nothing was read of, said as their
 * hosts giving no answer; none where nothing holds it. A change is named short since the phrase is read
 * on a row, which is cut.
 */
export function openLeftHeldOn(left: OpenLeft): string[] {
	const open = left.open.length;
	const unanswered = left.unanswered.length;
	return [
		...(open > 0
			? [`${count(open, "open change")} it proposed (${namedShort(left.open)})`]
			: []),
		...(unanswered > 0
			? [
					`${count(unanswered, "change")} it proposed whose ${verb(unanswered, "host", "hosts")} gave no answer (${namedShort(left.unanswered)})`,
				]
			: []),
	];
}
