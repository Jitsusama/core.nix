/**
 * mesh_send's one line in the always-visible tool list, which names
 * every mesh tool. Kept apart from where the tools are registered, a
 * phrase a line, since heads that each changed one phrase of a single
 * string there could none of them be joined with another by git, and
 * each new tool's phrase lengthened a file every tool already shares.
 */

/**
 * The line a session reads of the mesh tools, each named once. A new
 * tool's phrase goes on a line of its own, before the closing one.
 */
export const SEND_SNIPPET = [
	"Message the other pi sessions on this machine;",
	"mesh_read, mesh_groups, mesh_join, mesh_leave and mesh_stop read the mesh and shape who hears what,",
	"mesh_wait says what waits on the person,",
	"mesh_sprout starts new work as a cell of its own,",
	"mesh_bearing reads the one bearing a group keeps or lays the next,",
	"mesh_recall finds which cell, live or ended, holds context you lack and says it in that cell's own words,",
	"mesh_settle says what this session holds of work it shares with another cell,",
	"mesh_sense sets up a receptor that watches (monitors) a pull request (PR), Slack, a meeting on the calendar, a call or a branch's head, main's or one by its name, rather than polling it,",
	"and mesh_end ends this session itself with its work unfinished, what it held put to its web first; no session ends another.",
].join(" ");
