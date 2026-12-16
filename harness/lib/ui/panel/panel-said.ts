/**
 * A prompt said rather than drawn, for a session whose pi draws nothing
 * (lib/internal/session/no-screen.ts).
 *
 * With no screen there is nothing to mount, so the prompt is raised as
 * the session's want at once, carrying everything a window would need
 * to draw it: its line, each thing it can be answered with, and its
 * panel whole, the title and every line of its content
 * (lib/internal/session/said-panel.ts). Its answer comes back by the
 * want's id, as an answer given from a launcher does, and is taken as
 * the key it stands for would be at a screen.
 *
 * What it can be answered with is what the prompt offers at a screen,
 * in the order it is drawn there: Enter's approval where the prompt
 * takes Enter, each action by its key, each option by its value. The
 * person's own words are taken where the prompt has somewhere to put
 * them: the option that opens an editor, else the redirect a prompt
 * with actions takes. A prompt whose asker named its choices says
 * those, as it does at a screen.
 *
 * Not said yet, so not answerable from away: a note beside a choice,
 * and Escape. A turn that stops, a session that ends or a caller that
 * closes the prompt still brings it down answered as Escape would, so
 * a gate fails closed.
 */

import type { ExtensionContext, Theme } from "@earendil-works/pi-coding-agent";
import { panelSaid } from "../../internal/session/said-panel.ts";
import {
	type GivenAnswer,
	sessionWants,
	type WantAsk,
	type WantChoice,
	type Wants,
} from "../../internal/session/wants.ts";
import { optionValue } from "../option-list.ts";
import { ENTER_ACTION } from "../prompt/prompt-single.ts";
import { HSCROLL_CONTENT_WIDTH } from "../scroll-region.ts";
import type { PromptResult, SinglePromptConfig } from "../types.ts";
import { trackPanel } from "./panel-registry.ts";

/** The line a prompt with no title is waited on with. */
export const UNTITLED_WANT = "Waiting for your answer";

/** What Enter's approval reads as among a prompt's choices. */
const APPROVE = "Approve";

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

/** Whether Enter approves in this prompt, as its footer says at a screen. */
function entersApprove(config: SinglePromptConfig): boolean {
	return config.actions !== undefined || config.options === undefined;
}

/**
 * Everything the prompt offers at a screen, as an ask says it: Enter's
 * approval, each action, then each option that opens no editor.
 */
function offeredBy(config: SinglePromptConfig): WantAsk {
	const choices: WantChoice[] = [
		...(entersApprove(config) ? [{ value: ENTER_ACTION, label: APPROVE }] : []),
		...(config.actions ?? []).map(({ key, label }) => ({ value: key, label })),
		...(config.options ?? [])
			.filter((option) => option.opensEditor !== true)
			.map((option) => ({
				value: optionValue(option),
				label: option.label,
				...(option.description === undefined
					? {}
					: { description: option.description }),
			})),
	];
	const words =
		config.actions !== undefined ||
		config.options?.some((option) => option.opensEditor === true) === true;
	return { choices, ...(words ? { allowOther: true } : {}) };
}

/**
 * What `answer` answers a prompt that says what it offers itself: the
 * key or the option its value names, an action before an option of the
 * same name, or the person's words where the prompt takes them.
 */
function answeredBy(
	config: SinglePromptConfig,
	answer: GivenAnswer,
): PromptResult | undefined {
	if ("other" in answer) {
		return (
			pickedOf(config, answer) ??
			(config.actions === undefined
				? undefined
				: { type: "redirect", note: answer.other })
		);
	}
	const { value } = answer;
	const enter = value === ENTER_ACTION && entersApprove(config);
	if (enter || config.actions?.some((action) => action.key === value)) {
		return { type: "action", key: value };
	}
	const option = config.options?.find(
		(one) => one.opensEditor !== true && optionValue(one) === value,
	);
	return option === undefined ? undefined : { type: "option", value };
}

/**
 * Say a single prompt as the session's want, its panel whole, and
 * answer what an answer to that want picks, or null once its turn
 * stops, its session ends or its caller closes it.
 */
export function promptSaid(
	ctx: ExtensionContext,
	config: SinglePromptConfig,
	wants: Wants = sessionWants(),
): Promise<PromptResult | null> {
	const stop = AbortSignal.any(
		[ctx.signal, config.closer?.signal].filter(
			(signal): signal is AbortSignal => signal !== undefined,
		),
	);
	if (stop.aborted) return Promise.resolve(null);
	const named = config.want?.ask;
	const ask = named ?? offeredBy(config);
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
			config.want?.kind ?? "approval",
			config.want?.said ?? config.title ?? UNTITLED_WANT,
			new Date(),
			{
				...ask,
				panel,
				take: (given) => {
					const result = named
						? pickedOf(config, given)
						: answeredBy(config, given);
					if (result) settle(result);
				},
			},
			config.want?.asked,
		);
		config.closer?.shown?.();
	});
}

/**
 * The prompt's content, laid at the width that wraps and cuts nothing,
 * so each line is said as written and whoever draws it wraps it.
 */
function bodyOf(config: SinglePromptConfig, theme: Theme): string[] {
	return config.content(theme, HSCROLL_CONTENT_WIDTH);
}
