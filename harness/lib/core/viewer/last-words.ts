/**
 * The last words each viewer is told as a conversation lets it go, which
 * a window shows and what starts the window next reads: each says one
 * kind of end and no other, so its words can be read as that end.
 */

/**
 * What each viewer is told as a conversation it watched ends for good,
 * and of no other end, so a window may read it as that.
 */
export const CLOSED = "Conversation closed";

/**
 * What each viewer is told as its host lets go a conversation that hasn't
 * ended: the host stops or restarts, it parks with no screen to keep them
 * on, or another holder takes it. A window waits for it and joins again.
 */
export const STOPPED = "Conversation stopped, not ended";

/**
 * What each viewer is told as its conversation is released, handed back to
 * plain pi, so its window can start that pi where a close would just end.
 */
export const RELEASED = "Conversation released";
