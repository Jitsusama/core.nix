/**
 * The token a session's tab is lent where it is sent.
 *
 * A read's tab is closed with the read, and its token with it. A
 * session's tab stays: it is sent elsewhere, reloads, steps back,
 * and is asked things between. So what it is lent is held to the
 * stay it was lent for. It is asked for when the tab is sent to an
 * address, goes by a read's own rules while the tab stays (token.ts:
 * only with what the origin's own page asks the origin, and spent
 * once the tab is on another origin's page), and ends when the tab
 * is sent anywhere next, whether or not it is lent one there.
 *
 * Kept apart from navigating because it changes with what a token
 * may go with, not with how a page arrives. The token is held by
 * the tab's own request handler alone: the browser is given nothing
 * to keep, and the session's record of what the page asked is read
 * before the token is laid on a request, so it holds none.
 */

import { type Sent, sendToken } from "../token.ts";
import type { SessionWires } from "./wires.ts";

/** One session's lending: at most one token, on the tab it was lent to. */
export class SessionLending {
	/** What ends the sending now under way, if one is. */
	private ending?: () => Promise<void>;

	/** The live view of the browser the tab is lent through. */
	private readonly wires: SessionWires;

	constructor(wires: SessionWires) {
		this.wires = wires;
	}

	/**
	 * Have the session's tab send `sent` with what it asks of the
	 * origin of `url`, in the place of anything it was lent before;
	 * with none, the tab sends none.
	 */
	async lend(url: string, sent: Sent | undefined): Promise<void> {
		await this.end();
		if (sent === undefined) return;
		this.ending = await sendToken(this.wires.page(), url, sent);
	}

	/** Have the tab that was lent a token send it no further. */
	async end(): Promise<void> {
		const ending = this.ending;
		this.ending = undefined;
		// A tab that crashed or closed can't be told, and sends nothing.
		await ending?.().catch(() => undefined);
	}
}
