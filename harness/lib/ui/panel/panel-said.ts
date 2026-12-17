/**
 * A prompt said rather than drawn, for a session whose pi draws nothing
 * (lib/internal/session/no-screen.ts).
 *
 * With no screen there is nothing to mount, so the prompt is raised as
 * the session's want at once, carrying everything a window would need
 * to draw it: its line, the choices its asker named, and its panel
 * whole, the title and every line of its content
 * (lib/internal/session/said-panel.ts). Its answer comes back by the
 * want's id, as an answer given from a launcher does, and is taken as
 * if picked or typed at a screen.
 *
 * A prompt whose asker named its choices is said by `promptSingle`: a
 * question (extensions/ask-workflow). Its want says the question whole
 * in its own words too, so a reader that knows no panel shows what the
 * choices answer, as it does for a session with a screen.
 *
 * A gate names no choices, only the keys its panel takes, and
 * `promptSingle` answers one as cancelled, as it always has. Its asker
 * says it as an approval itself ({@link approvalSaid}), with the whole
 * of what it asks in words: a reader that draws no panel shows those
 * beside the choices, so nobody approves beside a title alone. Its
 * choices are going ahead, as Enter on its panel does, and each of the
 * gate's own actions by its key.
 *
 * An answer is taken only where it names the raising it answers
 * (wants.ts): with no screen the want is all its person was shown, so
 * one naming none could be an answer to a prompt said before this one.
 * An approval's is taken only on its node's vouch besides
 * (lib/guardian/approval-vouch.ts).
 *
 * Not said yet, so not answerable from away: a note beside a choice
 * or an action, and Escape. A turn that stops, a session that ends or a caller that
 * closes the prompt still brings it down answered as Escape would. A
 * prompt said beneath another of its kind is not read until that one
 * is answered, and the time its caller gives it runs from when it was
 * raised all the same.
 */

import type { ExtensionContext, Theme } from "@earendil-works/pi-coding-agent";
import { asksGiver, givenAtWindow } from "../../internal/session/given-by.ts";
import { panelSaid } from "../../internal/session/said-panel.ts";
import { TAKEN, UNREAD, UNVOUCHED } from "../../internal/session/took.ts";
import {
	type GivenAnswer,
	sessionWants,
	type WantAsk,
	type Wants,
	wantId,
} from "../../internal/session/wants.ts";
import { optionValue } from "../option-list.ts";
import { ENTER_ACTION } from "../prompt/prompt-single.ts";
import { HSCROLL_CONTENT_WIDTH, SCROLLBAR_GUTTER } from "../scroll-region.ts";
import type { PromptResult, SinglePromptConfig } from "../types.ts";
import { trackPanel } from "./panel-registry.ts";
import { onPanelScreen, screenRows } from "./panel-screen.ts";

/** The line a prompt with no title is waited on with. */
export const UNTITLED_WANT = "Waiting for your answer";

/**
 * What picking `answer` in a prompt whose asker named its choices
 * answers, if it can: the choice as an option picked, or the person's
 * words as typed into the option that opens an editor.
 */
export function pickedOf(
	config: SinglePromptConfig,
	answer: GivenAnswer,
): PromptResult | undefined {
	if ("value" in answer) return { type: "option", value: answer.value };
	const editor = config.options?.find((one) => one.opensEditor);
	if (!editor) return undefined;
	return {
		type: "option",
		value: optionValue(editor),
		editorText: answer.other,
	};
}

/**
 * Say a single prompt as the session's want, a question with the
 * choices `ask` names and its panel whole, and answer what an answer
 * to that want picks, or null once its turn stops, its session ends or
 * its caller closes it.
 */
export function promptSaid(
	ctx: ExtensionContext,
	config: SinglePromptConfig,
	ask: WantAsk,
	wants: Wants = sessionWants(),
): Promise<PromptResult | null> {
	return said(ctx, config, wants, {
		kind: "question",
		ask,
		asked: config.want?.asked,
		picked: (given) => pickedOf(config, given),
		// A question's pick runs nothing, so it is taken by its name.
		vouched: () => true,
	});
}

/** The value going ahead is offered by, where a gate is said as an approval. */
const APPROVE = "approve";

/**
 * Say a gate as the session's want, an approval with its panel whole:
 * going ahead and each of the gate's own actions are its choices, and
 * `whole` is what it asks in words, for a reader that draws no panel.
 * It answers what an answer to that want picks, as Enter or that
 * action's key would on its panel, or null once its turn stops, its
 * session ends or its caller closes it. A pick runs or stops a
 * guarded call, so this raising takes one only where it was given at
 * a window of its person's own (`givenAtWindow`), and stands on any
 * other.
 */
export function approvalSaid(
	ctx: ExtensionContext,
	config: SinglePromptConfig,
	whole?: string,
	wants: Wants = sessionWants(),
): Promise<PromptResult | null> {
	const actions = config.actions ?? [];
	return said(ctx, config, wants, {
		kind: "approval",
		ask: {
			choices: [
				{ value: APPROVE, label: "Approve" },
				...actions.map(({ key, label }) => ({ value: key, label })),
			],
		},
		asked: whole,
		picked: (given) => {
			if (!("value" in given)) return undefined;
			const key = given.value === APPROVE ? ENTER_ACTION : given.value;
			return { type: "action", key };
		},
		vouched: givenAtWindow,
		raised: asksGiver,
	});
}

/** What a prompt is said as: its kind, its choices, its words and what a pick answers. */
interface Saying {
	readonly kind: "question" | "approval";
	readonly ask: WantAsk;
	/** The whole of what it asks, in words. */
	readonly asked: string | undefined;
	/** What `given` answers the prompt's caller, if it answers anything. */
	readonly picked: (given: GivenAnswer) => PromptResult | undefined;
	/** Whether the answer being taken was given where this prompt takes one. */
	readonly vouched: () => boolean;
	/** Told the want's id and the raising's count, once it is raised. */
	readonly raised?: (id: string, raised: number) => void;
}

/** Raise `config` as the want `saying` describes, with its panel whole. */
function said(
	ctx: ExtensionContext,
	config: SinglePromptConfig,
	wants: Wants,
	{ kind, ask, asked, picked, vouched, raised }: Saying,
): Promise<PromptResult | null> {
	const stop = AbortSignal.any(
		[ctx.signal, config.closer?.signal].filter(
			(signal): signal is AbortSignal => signal !== undefined,
		),
	);
	if (stop.aborted) return Promise.resolve(null);
	const panel = panelSaid(config.title, bodyOf(config, ctx.ui.theme));
	return new Promise((resolve) => {
		let lower: (() => void) | undefined;
		const settle = (result: PromptResult | null): void => {
			stop.removeEventListener("abort", cancel);
			forget();
			lower?.();
			resolve(result);
		};
		const cancel = (): void => settle(null);
		// Recorded with the session's panels, so its end closes this one too.
		const forget = trackPanel(cancel);
		stop.addEventListener("abort", cancel, { once: true });
		lower = wants.raise(
			kind,
			config.want?.said ?? config.title ?? UNTITLED_WANT,
			new Date(),
			{
				...ask,
				panel,
				take: (given) => {
					const result = picked(given);
					if (!result) return UNREAD;
					if (!vouched()) return UNVOUCHED;
					settle(result);
					return TAKEN;
				},
			},
			asked,
		);
		const name = wants.namedAs?.(lower);
		if (name) raised?.(wantId(kind, name.since), name.raised);
		config.closer?.shown?.();
	});
}

/**
 * The prompt's content, laid at the width that wraps and cuts nothing,
 * so each line is said as written and whoever draws it wraps it. Laid
 * as on a screen that wide: prose is held to the screen it is drawn on
 * (content-renderer.ts), which with none would be the terminal its
 * host was started in.
 */
function bodyOf(config: SinglePromptConfig, theme: Theme): string[] {
	return onPanelScreen(
		{ rows: screenRows(), columns: HSCROLL_CONTENT_WIDTH + SCROLLBAR_GUTTER },
		() => config.content(theme, HSCROLL_CONTENT_WIDTH),
	);
}
