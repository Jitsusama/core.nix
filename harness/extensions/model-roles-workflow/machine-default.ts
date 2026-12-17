/**
 * The model this machine starts a session on where the start names
 * none: the provider and model pi's settings hold as its default.
 *
 * A role whose candidates the machine can ask none of runs there, so a
 * start that names a role is never worse off than one that names
 * nothing. Settings that name no default, or only half of one, give
 * nothing: pi then chooses by its own order of providers, which
 * nothing here can ask it for.
 */

import { getAgentDir, SettingsManager } from "@earendil-works/pi-coding-agent";

/** A model by its provider and id. */
export interface NamedModel {
	readonly provider: string;
	readonly id: string;
}

/**
 * The default model the settings a pi started in `cwd` reads name, its
 * project's laid over the account's as pi lays them.
 */
export function machineDefault(
	cwd: string,
	agentDir: string = getAgentDir(),
): NamedModel | undefined {
	const settings = SettingsManager.create(cwd, agentDir);
	const provider = settings.getDefaultProvider();
	const id = settings.getDefaultModel();
	return provider !== undefined && id !== undefined
		? { provider, id }
		: undefined;
}
