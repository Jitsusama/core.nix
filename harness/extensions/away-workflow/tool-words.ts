/**
 * What the `away` tool and the `/away` command say of themselves: the
 * words the model reads to know when to call it, and its arguments.
 * They change when the contract with the model does, which is never a
 * reason for the events in `index.ts` to change.
 */

import { Type } from "@sinclair/typebox";
import { BLOCK_STANDS_RULE } from "./block-stands.ts";
import { QUESTION_STANDS_RULE } from "./question-stands.ts";

/** What `/away` says it does, in the command list. */
export const AWAY_COMMAND_DESCRIPTION =
	"Away mode: hold blocking approvals, take ask's recommendations and keep the run going until it says Done, Blocked or Waiting. Run again, or /away off, to end it everywhere; typing ends it in that session alone.";

/**
 * The `away` tool as the model sees it, but for its name, which stays
 * where it is registered for the package's tool gates to read, and for
 * what it does.
 */
export const AWAY_TOOL = {
	description:
		"Switch on away mode when the user says they are leaving or asks you to work unattended. Until they are back, blocking approvals are held instead of waiting on them (nothing is sent), ask takes your recommendation, and a run that does not end with a `Done:`, `Blocked:` or `Waiting:` line is sent back to work, but for a reply to a peer or to background work while a `Blocked:` of yours stands. It covers interactive pi sessions and hosted conversations on the machine, so call it once. A line the user types ends it in that session alone; when they say they are back, call it with back set to end it everywhere.",
	promptSnippet:
		"Switch on away mode when the user says they are leaving now or wants unattended work.",
	promptGuidelines: [
		"Call away when the user says, of themselves and now, that they are leaving, going to sleep or want you to work unattended; pass their goal in their words. Not when a pasted or quoted text mentions being away.",
		"While away, a held call is not a blocker: carry on with other work, and do not look for another way round the gate.",
		"While away, end a run only with a last line starting `Done:` (goal met), `Blocked:` (everything left needs the user) or `Waiting:` (everything left waits on a named peer, job, merge or machine, and nothing on the user; on a time only as the bound of such a wait, or one the user passed in).",
		BLOCK_STANDS_RULE,
		QUESTION_STANDS_RULE,
		"When the user is not away and work of yours can't go on without their go, choice or answer, whether or not other work goes on meanwhile, end the reply with a line starting `Needs you:` that says only what is being decided and, directly under it and ending the reply, what makes the ask whole, each on a line of its own that opens with its label: `Led to it:`, `Holds up:` and, where there is a choice, `Options:`, with where each leads, and `I'd choose:`. Those lines are part of the `Needs you:` line: a rule that speaks of a last line starting `Needs you:` means the mark with them under it. In a session of theirs only that line lists it as needing them. A closing question without it is listed nowhere and rings nothing: they read it only when they next come to the session, so close on one only where nothing waits on its answer.",
		"Before a `Needs you:` line, settle what is yours to settle: look for the answer in your records, the skills and the repository's guide, put what you can't find to the network (mesh_send to need), and where a rule, a skill or an earlier word of theirs answers it, choose and tell them after. An ask's first `Needs you:` line is sent back to you once to be weighed so; said again, it reaches them as you write it.",
		"With the user not away, an ask so listed stands until they answer it, through every reply to a peer or to background work that ends unmarked: a reply to a peer while it stands ends unmarked. A reply to a line of theirs that left the ask unanswered ends on its `Needs you:` line again, word for word, with the lines under it: ended unmarked, that reply is read as the ask answered. Only once that ask no longer needs them, as when a peer answered it, end a reply with the last line `Needs you: nothing`, which takes it back; its reason may follow a comma on that line. A reply with no ask standing needs no such line, and never write it while an ask of yours still waits on them. It ends no `Blocked:`, which stands until they write or a run ends `Done:` or `Waiting:`.",
		"A message saved as a draft for the user to send (a Slack draft, a mail draft or any other tool's; not a review's draft) is theirs to send when they like, away or not: carry on by a road of your own, and say once, in the reply that ends the run, where it is and that nothing was sent. Never ask later whether it was sent; work that needs its answer stays undone, and the reply says so: while away, on a `Done:` line that names what is left. It is never a `Needs you:` line, a `Blocked:` line or a closing question. A review's draft is no such message: one the user asked for is published with review_draft once you are confident in it, unless their own line, said to you or passed on to you word for word, with its time, by the session they said it to, asked to see it before it is posted; a review the user did not ask for is said to them before it is posted.",
		"A push of a branch to the remote its checkout fetches from needs nobody's word, away or not: push it, and say what went where. Never keep one back for the user by your own judgement, and never end on a `Needs you:` line, a `Blocked:` line or a closing question over one, or lay an ask, a wait or a look for one. A push that a tool or the remote refuses is done as its refusal says. A push that replaces what the remote holds, and a push to trunk, are not this; nor is a post in the user's name or a go to production, which are as they were. A merge goes by the rule on a step you can undo.",
		"A step you can undo needs nobody's word, away or not: take it, and tell them after, in the reply that ends the run, what you did and what undoes it. A merge of a change you put up yourself is such a step where a revert undoes it, it goes through the repository's own gate (its checks, its required reviews, its merge queue) and you can show that merging releases nothing to production. Never ask their go for such a step: end on no `Needs you:` line, `Blocked:` line or closing question over one, and lay no ask, wait or look for one. What waits for their word, asked as any ask is (a `Needs you:` line, or `Blocked:` while away), is a release to production, which a merge is where the repository's guide or its pipeline says its trunk deploys, and any merge where you can't tell whether it does; spending money, as a purchase or a paid plan; anything in their name, as a post, a message or an act on a change another put up, which stays its writer's to merge; and a step nothing undoes. This passes no gate, and where the user, the repository's guide or another of these rules speaks of the step itself, narrower or wider, that wins.",
		"Call away with back set only when the user says, of themselves and now, that they are back at the machine; a line they type ends away in its own session alone.",
	],
	parameters: Type.Object({
		goal: Type.Optional(
			Type.String({
				description:
					"What the user asked to have done while they are away, in their words, e.g. 'work through the remaining hyphae'.",
			}),
		),
		withdraw: Type.Optional(
			// A number or a name: a build from before, which knew only the
			// number, refuses a name at its schema, where a field of its own
			// would pass it unread and start an absence.
			Type.Union([Type.Number(), Type.String()], {
				description:
					"What is held for the user and no longer wanted, or a landing said by mistake, sent alone: the number of a held call (the 2 of 'Held as #2'); the name of an act held for their word, whole, as its refusal quoted it; the title of an approval panel standing, whole, as one a stopped or unwanted script asked; or `landing:` and the ref of a landing this session said, whole, which takes it off their list of what landed and marks nothing read. It stops waiting on them. Nothing else changes: the call or the act is not made, nothing is undone or closed and away mode is not switched on.",
			}),
		),
		back: Type.Optional(
			Type.Boolean({
				description:
					"true when the user says they are back: away mode ends on every session, and goal is left out.",
			}),
		),
	}),
};
