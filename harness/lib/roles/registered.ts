/**
 * Whether this process's pi was given the roles as models, and so
 * whether a pi started beside it may be started on one.
 *
 * A role named as a model, `role/find`, is a model only where the
 * harness registered it with pi (extensions/model-roles-workflow/
 * started.ts), which a pi from before virtual models can't be asked
 * to do: the harness loads there all the same, and a pi started on a
 * role ends at once. So a session starts another on a role only once
 * its own pi was given them.
 *
 * The mark is one for the process, since the extension that registers
 * the roles and the one that starts a session are loaded as module
 * instances of their own.
 */

import { processGlobal } from "../internal/process/process-global.ts";

/** The process's one mark of whether its pi holds the roles. */
const mark = () =>
	processGlobal("agentic-harness.roles.registered.v1", () => ({
		registered: false,
	}));

/** Say whether this process's pi was given the roles as models. */
export function rolesRegistered(registered = true): void {
	mark().registered = registered;
}

/** Whether this process's pi holds the roles as models. */
export function rolesHeld(): boolean {
	return mark().registered;
}
