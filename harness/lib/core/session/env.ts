/** Environment and launch hints belong to a conversation in a host. */
import { startsOwn } from "../../internal/automated.ts";
import { hosted, type LaunchHints, type SessionEnvironment } from "./host.ts";
import { requireSession, type SessionRef } from "./identity.ts";

const processEnvironment: SessionEnvironment = {
	get: (name) => process.env[name],
	set: (name, value) => {
		process.env[name] = value;
	},
	delete: (name) => {
		delete process.env[name];
	},
	snapshot: () => ({ ...process.env }),
};

/** Reads and writes process.env on pi, or the host's conversation environment. */
export function sessionEnv(ref?: SessionRef): SessionEnvironment {
	const host = hosted();
	return host ? host.env(requireSession(ref)) : processEnvironment;
}

/** The variable a sprout's seed comes in, beside its first words. */
const SPROUT_SEED = "QUEST_WORKFLOW_SPROUT";

/**
 * Consume startup hints once. Plain pi's first words are a file token,
 * or the words themselves for a pi spawned from another machine. A
 * sprout's seed comes beside them, as the node sets it for the plain pi
 * it starts; a host hands its own hints, a seed among them if it has one.
 * The words a variable holds were set by a start and never typed, so
 * they are a start's own, under its header.
 *
 * QUEST_WORKFLOW_ORCHESTRATE is taken out of the environment and read by
 * nothing: the launcher's Orchestrate entry sets it until that entry is
 * taken out, and no child should inherit it meanwhile. Until 16 December
 * it marked the hypha the session loaded.
 */
export function launchHints(ref?: SessionRef): LaunchHints {
	const host = hosted();
	if (host) return host.hints(requireSession(ref));
	const questId = process.env.QUEST_WORKFLOW_AUTOLOAD_ID;
	const firstWordsToken = process.env.QUEST_WORKFLOW_FIRST_WORDS;
	const firstWords = startsOwn(
		process.env.QUEST_WORKFLOW_FIRST_TEXT || undefined,
	);
	const sprout = process.env[SPROUT_SEED] || undefined;
	delete process.env[SPROUT_SEED];
	delete process.env.QUEST_WORKFLOW_AUTOLOAD_ID;
	delete process.env.QUEST_WORKFLOW_ORCHESTRATE;
	delete process.env.QUEST_WORKFLOW_FIRST_WORDS;
	delete process.env.QUEST_WORKFLOW_FIRST_TEXT;
	return {
		questId,
		firstWordsToken,
		...(firstWords ? { firstWords } : {}),
		...(sprout ? { sprout } : {}),
	};
}
