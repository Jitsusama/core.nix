/**
 * How `gh` says its host failed rather than answered, and what whoever
 * asked is told of it.
 *
 * A host that breaks says so three ways through `gh`, and none of them
 * names the host or says what to do next: a status of its own breaking,
 * an answer with no body, and a GraphQL query that died inside it,
 * which carries no status at all. On 17 December a session was answered
 * the third five times in two minutes for one pull request, and another
 * the second five times for a pull request it never got to make, while
 * no pull request was made on the repository for nearly eleven minutes
 * and the host's status page read all operational. Each asked again at
 * once, since nothing said that asking again at once could not help.
 *
 * Only `gh`'s own words on stderr are read. On a failure stdout is the
 * host's body, or a diff, and what somebody wrote there is not `gh`
 * saying so.
 */

/**
 * What `gh` says on stderr, and all it says, of an answer it could
 * not read as JSON: one with no body, or one cut short.
 */
const UNREAD_ANSWER = "unexpected end of JSON input";

/**
 * What those words mean, said after them on their own line, since
 * some callers keep a failure's first line alone. They name neither
 * the host nor what became of the call, so three merges on 10 December
 * read as this side failing while the host was failing, and none said
 * that a write may have gone through all the same. Most of gh's calls
 * are reads, so the sentence says that only of a call that was to
 * change something.
 */
const UNREAD_ANSWER_MEANS =
	"gh could not read the host's answer, which held nothing or was cut short: that is the host or the way to it failing, not what was asked of it. If this was to change something there, it may have changed it all the same, so read it back before asking again.";

/** A status of the host's own breaking, as `gh` says one: `(HTTP 502)`. */
const HOST_BROKE = /\bHTTP 5\d\d\b/;

/**
 * What GitHub's GraphQL says of a query that died inside it, a timeout
 * or a fault of its own by its own words, with no status to read.
 */
const QUERY_DIED = "Something went wrong while executing your query";

/** What a status of breaking, or a query that died, means. */
const HOST_BROKE_MEANS =
	"That is the host failing, not its answer to what was asked. If this was to change something there, it may have changed it all the same, so read it back before asking again.";

/**
 * What to do next, said after either. A host that fails for a moment
 * answers the next call, and one that goes on failing has done so for
 * five minutes and more, so the one call more is worth making and a
 * third at once is not.
 */
const HOST_FAILING_NEXT =
	"Ask once more, and where that fails the same way leave five minutes before the next.";

/**
 * What `heard`, all `gh` said on stderr of a call that failed, means
 * where it says the host failed, and what to do next; nothing where it
 * says no such thing, as of a refusal.
 */
export function hostFailingMeans(heard: string): string | undefined {
	if (heard.includes(UNREAD_ANSWER)) {
		return `${UNREAD_ANSWER_MEANS} ${HOST_FAILING_NEXT}`;
	}
	if (HOST_BROKE.test(heard) || heard.includes(QUERY_DIED)) {
		return `${HOST_BROKE_MEANS} ${HOST_FAILING_NEXT}`;
	}
	return undefined;
}

/**
 * Whether `said`, the words a failed command was thrown with, say the
 * host failed: they carry what {@link hostFailingMeans} added, which
 * nothing else writes.
 */
export function saidHostFailing(said: string): boolean {
	return said.includes(HOST_FAILING_NEXT);
}
