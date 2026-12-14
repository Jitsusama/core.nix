/**
 * What the agent's shell runs with, offered by the extensions that know.
 *
 * The shell workflow builds the bash tool, but it does not know which
 * quest is loaded, and the quest workflow should not have to build a
 * shell to say where scratch goes. So an extension offers variables
 * here under its own name, and the shell reads every offer as each
 * command starts. An offer is a function rather than a value, so it
 * describes the session as it stands when the command runs: loading
 * another quest moves the next command's scratch with it.
 *
 * Only the agent's commands see these. pi itself, the person's shell
 * and anything a command exports for itself are left as they were.
 */

import { type SessionRef, sessionSlot } from "../../core/session/index.ts";

/** Variables for the next command, or undefined to offer none now. */
export type ShellEnvironmentOffer = () =>
	| Readonly<Record<string, string>>
	| undefined;

const offers = (ref?: SessionRef) =>
	sessionSlot(
		"pi:shell-environment:v1",
		ref,
		() => new Map<string, ShellEnvironmentOffer>(),
	);

/** Offer variables under `name`, or withdraw the offer with undefined. */
export function offerShellEnvironment(
	name: string,
	offer: ShellEnvironmentOffer | undefined,
	ref?: SessionRef,
): void {
	if (offer) offers(ref).set(name, offer);
	else offers(ref).delete(name);
}

/**
 * Every offer's variables, merged in the order they were offered. An
 * offer that throws is left out: a command runs without one variable
 * rather than not at all.
 */
export function offeredShellEnvironment(
	ref?: SessionRef,
): Record<string, string> {
	const merged: Record<string, string> = {};
	for (const offer of offers(ref).values()) {
		try {
			Object.assign(merged, offer());
		} catch {
			// One extension's broken offer must not stop every command.
		}
	}
	return merged;
}

/**
 * The variables through which git and ssh hand a question to an askpass
 * program, set so that neither does.
 */
export const NO_ASKPASS: Readonly<Record<string, string>> = {
	GIT_ASKPASS: "",
	SSH_ASKPASS: "",
	SSH_ASKPASS_REQUIRE: "never",
};

/**
 * What the agent's commands run with.
 *
 * `true` as the editor keeps the message git already has (a merge, a
 * revert, `rebase --continue`) and fails fast where it has none, such as
 * a commit without `-m`. As the sequence editor it runs a rebase todo as
 * written, so `rebase -i --autosquash` works and a hand-edited todo has
 * to be passed in, which is the only way an agent could edit one anyway.
 *
 * An empty `GIT_ASKPASS` ends git's search for a prompt program there,
 * before `core.askpass` and `SSH_ASKPASS`, and `GIT_TERMINAL_PROMPT`
 * stops the terminal prompt after it, so a missing credential fails at
 * once. Credential helpers run before either, so a signed-in host is
 * unaffected. `SSH_ASKPASS_REQUIRE=never` does the same for ssh's own
 * passphrase and host key questions. A signing agent that asks for a
 * PIN asks from its own process, which none of this reaches.
 */
export const WITHOUT_INTERACTION: Readonly<Record<string, string>> = {
	GIT_EDITOR: "true",
	GIT_SEQUENCE_EDITOR: "true",
	EDITOR: "true",
	VISUAL: "true",
	PAGER: "cat",
	GIT_PAGER: "cat",
	GH_PAGER: "cat",
	MANPAGER: "cat",
	GIT_TERMINAL_PROMPT: "0",
	...NO_ASKPASS,
};
