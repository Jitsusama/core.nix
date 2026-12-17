/**
 * The model this machine starts a session on where the start names
 * none: the provider and model pi's settings hold as its default.
 *
 * A role whose candidates the machine can ask none of runs there, so a
 * start that names a role is never worse off than one that names
 * nothing. Settings that name no default, or only half of one, give
 * nothing: pi then chooses by its own order of providers, which
 * nothing here can ask it for.
 *
 * pi takes a lock to read its settings, gives up after about 200 ms and
 * then hands back none, saying so only in its errors. Sessions started
 * together read them together, so a read pi says failed is tried again,
 * and one that still fails is thrown: settings that couldn't be read
 * are never taken for settings that name no default. Only the
 * account's count: a folder's own that can't be read are left out, as
 * pi leaves them out.
 */

import { getAgentDir, SettingsManager } from "@earendil-works/pi-coding-agent";

/** A model by its provider and id. */
export interface NamedModel {
	readonly provider: string;
	readonly id: string;
}

/** How long to wait before each further try at settings pi couldn't read. */
const READ_PAUSE_MS = 100;

/** How many times settings pi couldn't read are tried. */
const READ_TRIES = 4;

/** Waits `ms` without yielding, since the settings are read synchronously. */
function pause(ms: number): void {
	Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
}

/**
 * The default model the settings a pi started in `cwd` reads name: the
 * account's, with the folder's own laid over them only where the
 * folder is `trusted`, as pi lays them.
 */
export function machineDefault(
	cwd: string,
	trusted: boolean,
	agentDir: string = getAgentDir(),
	pauseMs: number = READ_PAUSE_MS,
): NamedModel | undefined {
	let failure = "";
	for (let tried = 0; tried < READ_TRIES; tried++) {
		if (tried > 0) pause(pauseMs);
		const settings = SettingsManager.create(cwd, agentDir, {
			projectTrusted: trusted,
		});
		const unread = settings
			.drainErrors()
			.find((error) => error.scope === "global");
		if (unread !== undefined) {
			failure = unread.error.message;
			continue;
		}
		const provider = settings.getDefaultProvider();
		const id = settings.getDefaultModel();
		return provider !== undefined && id !== undefined
			? { provider, id }
			: undefined;
	}
	throw new Error(`pi's settings couldn't be read: ${failure}`);
}
