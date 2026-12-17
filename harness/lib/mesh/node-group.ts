/**
 * A mesh group as its node names it, and back. A node writes groups
 * its own way in what it tells and serves, so whatever compares a
 * message with the node's record of it reads both by one name. It
 * asks the node nothing, and so stands apart from what does.
 */

/**
 * The node's name for a mesh group: a peer's `@4UHC5Q` is
 * `peer.4uhc5q`, and `#quest/4uhc5q` is `quest.4uhc5q`.
 */
export function nodeGroupOf(group: string): string {
	return group.startsWith("@")
		? `peer.${group.slice(1).toLowerCase()}`
		: group.replace(/^#/, "").replaceAll("/", ".").toLowerCase();
}

/** The mesh's name for a node group, the other way from {@link nodeGroupOf}. */
export function meshGroupOf(group: string): string {
	const address = group.startsWith("peer.") ? group.slice(5) : undefined;
	return address !== undefined && !address.includes(".")
		? `@${address.toUpperCase()}`
		: `#${group.replaceAll(".", "/")}`;
}
