/**
 * How a host says it refuses this machine, whatever its sign-in, and
 * what whoever asked is told of it.
 *
 * An owner on a host may list the addresses its repositories answer.
 * A machine made for the work, as a cloud one, has an address of its
 * own that is on no such list, so every call it makes of that owner's
 * repositories is refused, with the right sign-in and the right ask.
 * On 17 December two reviews the person had asked for by hand were
 * written on such a machine and could not be posted from it, and
 * nothing the host said told the session that asking again, signing
 * in again or another command of the same program could not help.
 *
 * Only the host's own words are read: what `gh` writes of a refused
 * call, and what `git` writes of a refused fetch. Both name the list.
 */

/** What the host's API says of a call from an address off the list. */
const API_REFUSES = /\bIP allow list enabled\b[\s\S]*\bnot permitted\b/i;

/** What those words mean, and that asking again here can't help. */
const MACHINE_REFUSED_MEANS =
	"That is the host refusing this machine by its address: the owner of those repositories lists the addresses they answer, and this machine's is not one. The sign-in and what was asked are not at fault, so asking again from this machine, or another way with the same program, is refused the same.";

/**
 * What `heard`, the words a host's program wrote of a call that
 * failed, means where they say the host refuses this machine by its
 * address; nothing where they say no such thing.
 */
export function machineRefusedMeans(heard: string): string | undefined {
	return API_REFUSES.test(heard) ? MACHINE_REFUSED_MEANS : undefined;
}

/**
 * Whether `said`, the words a failed call was thrown with, say the
 * host refuses this machine by its address.
 */
export function saidMachineRefused(said: string): boolean {
	return API_REFUSES.test(said);
}
