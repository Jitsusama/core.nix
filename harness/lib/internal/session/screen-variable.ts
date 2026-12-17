/**
 * The variable a session is started with to say it has no screen of
 * pi's: its person's window is not pi's, reads the session from its
 * machine's node and draws what it finds there (no-screen.ts). It is
 * carried with the session (carried-environment.ts), so one started
 * with no screen comes back from a park, a restart or a move with
 * none. Apart from no-screen.ts, since the scripts that write a restart
 * run under plain node, where a session's cells aren't there to load.
 */

/** The variable that says a session has no screen of pi's: `none`. */
export const SCREEN_VARIABLE = "PI_SCREEN";

/** What the variable says for a session with no screen of pi's. */
export const NO_SCREEN = "none";

/**
 * Whether the environment `env`, a process's or a conversation's
 * launch, asks for a session with no screen of pi's. Any other value,
 * or none, leaves pi its screen.
 */
export function asksNoScreen(
	env: Readonly<Record<string, string | undefined>>,
): boolean {
	return env[SCREEN_VARIABLE] === NO_SCREEN;
}
