/**
 * A session learns as it starts whether its start has no person.
 *
 * The asking goes to the session's node (lib/internal/session/
 * no-person.ts) as the session starts, and the start waits for the
 * answer: this is registered before all else of a session's start,
 * so what a start says from before, as its kept wants are, is said
 * once the answer is in and not to a launcher nobody reads. Each run
 * waits for it too, which costs nothing once the node has answered
 * and asks again where it had not. The wait is a round trip to a
 * node that answers, and a few seconds, a few times, to one that
 * doesn't. A session under a host asks nothing and waits on nothing.
 *
 * A reply is no call, so nothing refuses the `Needs you:` line such
 * a session ends on: its want is said to nobody
 * (lib/internal/session/wants.ts), and the session rests on an ask
 * no one reads. So the run is sent back once with the line and what
 * every road to the person says there ({@link askedOfNobody}), to
 * decide, end, or tell the work's owner or the network. It is said
 * in place of what a first ask is sent back with (settle-first.ts),
 * which promises that the line said again reaches its person.
 */

import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import {
	learnNoPerson,
	noPersonSaid,
} from "../../lib/internal/session/no-person.ts";
import { startUnattended } from "../../lib/mesh/started-own.ts";
import { replyThatAsked } from "./settle-first.ts";

/** The most of an ask's line that is said back to its session. */
const MAX_ASKED = 400;

/**
 * What a run that ended asking `asked` of its person is sent back
 * with, in a session started with no person; `earlier` where a reply
 * before its last asked it.
 */
export function askedOfNobody(asked: string, earlier = false): string {
	const line =
		asked.length > MAX_ASKED ? `${asked.slice(0, MAX_ASKED)}…` : asked;
	return `${replyThatAsked(earlier)} asks the person: "${line}". ${noPersonSaid("asked")}`;
}

/** Ask as the session starts, and have each run wait for the answer. */
export function learnsNoPerson(
	pi: ExtensionAPI,
	env: NodeJS.ProcessEnv = process.env,
	ask: (socket: string) => Promise<boolean | undefined> = startUnattended,
): void {
	const learn = () => learnNoPerson(env, ask);
	pi.on("session_start", async () => {
		await learn();
	});
	pi.on("before_agent_start", async () => {
		await learn();
	});
}
