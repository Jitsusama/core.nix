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
 * Only a prompt whose asker named its choices is said: a question
 * (extensions/ask-workflow). Its want says the question whole in its
 * own words too, so a reader that knows no panel shows what the
 * choices answer, as it does for a session with a screen. A gate names
 * no choices and is not said yet: saying one would offer its approval
 * to every reader of the want, and one that draws no panel would offer
 * it beside a title alone. Until an approval's choices reach only a
 * reader that drew what they approve, a gate with no screen answers as
 * cancelled, as it always has.
 *
 * An answer is taken only where it names the raising it answers
 * (wants.ts): with no screen the want is all its person was shown, so
 * one naming none could be an answer to a prompt said before this one.
 *
 * Not said yet, so not answerable from away: a note beside a choice,
 * and Escape. A turn that stops, a session that ends or a caller that
 * closes the prompt still brings it down answered as Escape would. A
 * prompt said beneath another of its kind is not read until that one
 * is answered, and the time its caller gives it runs from when it was
 * raised all the same.
 */

import type { ExtensionContext, Theme } from "@earendil-works/pi-coding-agent";
import { panelSaid } from "../../internal/session/said-panel.ts";
import { TAKEN, UNREAD } from "../../internal/session/took.ts";
import {
	type GivenAnswer,
	sessionWants,
	type WantAsk,
	type Wants,
} from "../../internal/session/wants.ts";
import { optionValue } from "../option-list.ts";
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
			"question",
			config.want?.said ?? config.title ?? UNTITLED_WANT,
			new Date(),
			{
				...ask,
				panel,
				take: (given) => {
					const result = pickedOf(config, given);
					if (result) settle(result);
					return result ? TAKEN : UNREAD;
				},
			},
			config.want?.asked,
		);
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
