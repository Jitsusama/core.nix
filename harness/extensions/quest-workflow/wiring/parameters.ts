/**
 * The hypha tool's arguments: each one's name, type and what it means
 * to each action, in the words the tool says. They change when an
 * action takes a new argument or an old one comes to mean more.
 */

import { StringEnum } from "@earendil-works/pi-ai";
import { Type } from "@sinclair/typebox";
import { FENCED_AT_HOME } from "../../../lib/internal/fence/fence-begun.ts";
import { README_GAINS } from "../../../lib/internal/quest/documents/body-edits.ts";
import { STAYS_SAID } from "../../../lib/mesh/presence-stays.ts";
import { HYPHA_ACTIONS, RANK_ACTIONS } from "../actions.ts";

/** The hypha tool's arguments, which pi checks each call against. */
export const QUEST_PARAMETERS = Type.Object({
	action: StringEnum([...HYPHA_ACTIONS], {
		description: "`status` is `show`; a document's id answers its outline.",
	}),
	id: Type.Optional(
		Type.String({
			description:
				"The hypha, by its tag (F0BKO3) or long id, or a document, loaded or not (default: the focused document, else the README); comma-separated for rebranch, autolyse, regress and reopen-sessions. autolyse/regress: this session's own hypha is sealed, trees pruned; another's has its status swept and scratch folder removed (undo restores only status and priority). locate: any id or alias. undo: reverses this session's newest change.",
		}),
	),
	url: Type.Optional(
		Type.String({
			description:
				"germinate: seed the hypha from a Slack thread, GitHub PR or issue.",
		}),
	),
	title: Type.Optional(
		Type.String({
			description: `germinate: the hypha's title. colonise: the document's. section: the heading to replace or add, no emoji; a README adds only ${README_GAINS}. retitle: \`id\`'s new H1, else this session's hypha's. show: the section to read.`,
		}),
	),
	leading: Type.Optional(
		Type.String({
			description:
				"germinate, reclassify: a ramus's leading hypha. rebranch: the new one, or `null` for none.",
		}),
	),
	kind: Type.Optional(
		Type.String({
			description:
				"germinate, reclassify: hypha, ramus or anastomosis. forage, or colonise over forage's choice: plan, research, brief or report. inoculate: build, study, find, lead, chore, report, list or watch, which picks the model.",
		}),
	),
	note: Type.Optional(
		Type.String({
			description:
				"forage: what the document is about, or what sent it back. germinate: Summary prose. journal: the Journey entry, dated. inoculate: what the new session is for.",
		}),
	),
	body: Type.Optional(
		Type.String({
			description: "section: its new text, with no `## ` heading.",
		}),
	),
	reason: Type.Optional(
		Type.String({
			description:
				"regress, abort: why. mission: the word that changes one stated. inoculate: why fence none.",
		}),
	),
	priority: Type.Optional(
		Type.String({
			description:
				"A hypha's growth, front to rest: apical, vegetative (default), primordial, sclerotial or latent. feed/starve: straight to it, else one step. find: filter by it.",
		}),
	),
	status: Type.Optional(
		Type.String({
			description: "find: growing, paused, blocked, autolysed or regressed.",
		}),
	),
	ref: Type.Optional(
		Type.String({
			description:
				"alias-add/remove: comma-separated `type:value` (`github-pr:o/r#1`). need-add/remove: comma-separated, as inoculate's needs. tie/untie: comma-separated `cause:ID`, cause fuses, nourishes or draws; tie with none reads its web. budget: a provider, `none` or `inherit`; left out, it says which. tree-expand: the zone.",
		}),
	),
	query: Type.Optional(
		Type.String({
			description:
				"find: text in titles, ids, bodies, aliases. locate: what to resolve without `id`. tick/untick/show: an item by its number, text or start; show also lists the lines holding words no item reads, a Journey's too (`a|b` for either).",
		}),
	),
	since: Type.Optional(
		Type.String({
			description: "find: on or after this date (YYYY-MM-DD or ISO).",
		}),
	),
	until: Type.Optional(
		Type.String({
			description: "find: on or before this date. mission: what ends it.",
		}),
	),
	role: Type.Optional(
		Type.String({
			description:
				"who: Cast bullets by role. mission: keeper, owner or lead, for no end.",
		}),
	),
	name: Type.Optional(
		Type.String({
			description:
				"who: Cast bullets by name. session-attach/rename: the session's label.",
		}),
	),
	layout: Type.Optional(
		Type.String({
			description:
				"inoculate, reopen-sessions: window, tab or pane (default: the person's setting).",
		}),
	),
	terminal: Type.Optional(
		Type.String({
			description: "inoculate, reopen-sessions: kitty, tmux or one configured.",
		}),
	),
	host: Type.Optional(
		Type.String({
			description:
				"inoculate: attended or background, in this machine's shared pi host; takes no other machine.",
		}),
	),
	nesting: Type.Optional(
		Type.String({
			description:
				"inoculate, reopen-sessions: in nested terminals, innermost (default) or outermost.",
		}),
	),
	machine: Type.Optional(
		Type.String({
			description:
				"inoculate: the machine to start on, by name; held there, its window joins here.",
		}),
	),
	needs: Type.Optional(
		Type.Array(Type.String(), {
			description:
				"inoculate: what the machine must be, kind=value (e.g. reach=home), or cloud alone; the node picks one.",
		}),
	),
	fence: Type.Optional(
		Type.String({
			description: `inoculate, need-add/remove: fence or strict. Fence only for work needing no credentials of the person's, reading no stranger's text. inoculate: none, with reason; left out, a fresh session on the person's own machine starts fenced. ${FENCED_AT_HOME}`,
		}),
	),
	model: Type.Optional(
		Type.String({
			description:
				"inoculate: the new session's model, provider/id[:level] (default: this session's).",
		}),
	),
	thinking: Type.Optional(
		Type.String({
			description: "inoculate: its level, off to max.",
		}),
	),
	stays: Type.Optional(
		Type.String({
			description: `inoculate: ${STAYS_SAID}.`,
		}),
	),
	command: Type.Optional(
		Type.String({
			description:
				"inoculate: the command (default `pi`). It runs past every guard, so inoculate only what the user authorized.",
		}),
	),
	cwd: Type.Optional(
		Type.String({
			description:
				"Where inoculate starts (default: a reopened session's folder, else the hypha's newest tree), the repo tree-add cuts from, a path tree-adopt registers, or the tree tree-release and tree-expand act on.",
		}),
	),
	sessionId: Type.Optional(
		Type.String({
			description: "session-*: another session than this one.",
		}),
	),
	field: Type.Optional(
		Type.String({
			description:
				"find: the date since/until read: started, updated (default), due or eta.",
		}),
	),
	refType: Type.Optional(
		Type.String({
			description: "find: hyphae with an alias of this type (e.g. github-pr).",
		}),
	),
	pattern: Type.Optional(
		Type.String({
			description: "links: text in the link's value or URL.",
		}),
	),
	force: Type.Optional(
		Type.Boolean({
			description:
				"tree-release: only after it refuses, by whose say the refusal names; it loses uncommitted work. section: let a body drop most of a large section. reopen-sessions: reopen, not list, when the person asks.",
		}),
	),
	dryRun: Type.Optional(
		Type.Boolean({
			description:
				"Say what would change, doing nothing: rebranch, inoculate, reopen-sessions, budget-sweep, autolyse/regress of hyphae this session doesn't extend.",
		}),
	),
	answered: Type.Optional(
		Type.Boolean({
			description:
				"autolyse/regress: true where the person answered its row in a line to this session.",
		}),
	),
	limit: Type.Optional(
		Type.Integer({
			description:
				"list/find/who: most rows (default 25). necromass: most cells said (default 5).",
			minimum: 1,
		}),
	),
	offset: Type.Optional(
		Type.Integer({
			description: "list/find/who: rows to skip.",
			minimum: 0,
		}),
	),
});

/**
 * What the name the tool had takes, which no session is shown: the
 * same arguments, and the acts that ranked one hypha above another
 * with the hypha they place it against.
 */
export const KEPT_PARAMETERS = Type.Object({
	...QUEST_PARAMETERS.properties,
	action: StringEnum([...HYPHA_ACTIONS, ...RANK_ACTIONS]),
	target: Type.Optional(
		Type.String({
			description: "before/after: the hypha to position against.",
		}),
	),
});
