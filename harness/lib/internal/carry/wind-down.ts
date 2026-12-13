/**
 * Waiting for a session to be between runs before it is carried.
 *
 * A carry is asked while its session may still be in a run, and it
 * takes nothing until that run has ended. It waits no longer than a
 * bound, since a run that never ends would otherwise hold the carry,
 * and the session it turned away, for good. What the bound costs is a
 * carry that gives up where a run takes longer than it to end.
 */

/** How long an ended run may take to wind down before the carry gives up. */
const WIND_DOWN_MS = 30_000;

/** How often winding down is looked at. */
const WIND_DOWN_LOOK_MS = 100;

/**
 * Waits until `session` is between runs, or throws once it isn't
 * within `within` milliseconds, thirty seconds unless said.
 */
export async function woundDown(
	session: { isIdle(): boolean },
	within = WIND_DOWN_MS,
): Promise<void> {
	const until = Date.now() + within;
	while (!session.isIdle()) {
		if (Date.now() >= until) {
			throw new Error(`its run didn't end within ${within / 1000} s.`);
		}
		await new Promise((done) => setTimeout(done, WIND_DOWN_LOOK_MS));
	}
}
