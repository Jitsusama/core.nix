/**
 * A session spawned for the fence's first stage, listed by its id too
 * as it starts, so reopening it keeps it fenced as it first ran
 * (lib/internal/fence/fence-stage.ts).
 *
 * The token it was spawned with is read from the session's own
 * environment, named by its context: in a host that is its
 * conversation's, where its spawn put the token, and never the host's
 * own, whatever runs around the call. Where the listing fails it is
 * said with the session's own hypha, the one its commands carry, since
 * a host hands a conversation its hypha as a hint and its environment
 * never names the one it was started to load.
 */

import { sessionEnv } from "../../lib/core/session/env.ts";
import {
	type SessionContext,
	sessionKeyOf,
} from "../../lib/core/session/index.ts";
import {
	codeOf,
	recordUnlisted,
	type Unlisted,
} from "../../lib/internal/fence/fence-log.ts";
import { settleStage } from "../../lib/internal/fence/fence-stage.ts";
import { offeredShellEnvironment } from "../../lib/internal/shell/environment.ts";

/** The variable naming the hypha a fresh pi of its own loads. */
const STARTED_TO_LOAD = "QUEST_WORKFLOW_AUTOLOAD_ID";

/** The variable naming the hypha a session's commands work for. */
const HYPHA = "PI_QUEST";

/**
 * List the session `ctx` names for the fence's first stage by its id,
 * where the token its own environment names is listed. One that can't
 * be listed is said to `record`, the system's log unless given.
 */
export function listById(
	ctx: SessionContext,
	{
		folder,
		record = (unlisted) => void recordUnlisted(unlisted),
	}: {
		/** The stage's folder, pi's own unless a test gives one. */
		readonly folder?: string;
		readonly record?: (unlisted: Unlisted) => void;
	} = {},
): void {
	const session = sessionKeyOf(ctx);
	const own = sessionEnv(ctx);
	try {
		settleStage(own.snapshot(), session, folder);
	} catch (error) {
		// Unlisted by id, a reopen by id runs unfenced until the everyone
		// stage, as every reopen does; this session stays fenced as it is.
		record({
			kind: "id",
			session,
			quest: own.get(STARTED_TO_LOAD) ?? offeredShellEnvironment(ctx)[HYPHA],
			error: codeOf(error),
		});
	}
}
