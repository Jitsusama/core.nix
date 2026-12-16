/**
 * How long a session asks its provider to keep its prompt cached, where
 * its environment doesn't say.
 *
 * pi asks for five minutes unless `PI_CACHE_RETENTION` says `long`, and
 * reads that name at each request. A session rests longer than five
 * minutes between many of its turns, and under five minutes it writes
 * its whole context anew after each such rest: on one cloud machine's
 * day to 15 December, 89 of the 92 turns that followed five idle
 * minutes wrote more than they read. pi bills an hour's write at twice
 * base input against the model's own five-minute rate
 * (`cache-prices.ts`), which is dearer for a session that never rests
 * that long and far cheaper for one that does.
 *
 * The name was given by each machine's own start of a pi, and a start
 * that left it out ran at five minutes unseen: a cloud machine's
 * sessions did until 15 December, and a session already held there
 * took the mended start only by being moved. So the harness asks for
 * the hour itself where the environment names nothing, and an
 * environment that says anything, five minutes or an empty value
 * included, is left to say it.
 */

/** The name pi reads a session's cache retention from. */
const NAME = "PI_CACHE_RETENTION";

/**
 * What to set that name to in `env`, or nothing where `env` already
 * names it.
 */
export function retentionWhereUnnamed(
	env: Readonly<Record<string, string | undefined>>,
): "long" | undefined {
	return env[NAME] === undefined ? "long" : undefined;
}
