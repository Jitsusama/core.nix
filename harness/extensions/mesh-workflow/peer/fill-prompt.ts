/**
 * A steer's fill: the person's words put in the prompt, unsent, for
 * them to read and send.
 */

import type { ExtensionContext } from "@earendil-works/pi-coding-agent";

/**
 * Put the person's words in the prompt, unsent, for them to read and
 * send: what a to-do's drawer fills when it brings this session forward.
 * A prompt they were already typing in is left as it is, and the words
 * shown beside it, so nothing of theirs is lost.
 */
export function fillPrompt(
	ctx: ExtensionContext | undefined,
	text: string,
): void {
	if (!ctx?.hasUI) return;
	if (ctx.ui.getEditorText().trim() === "") {
		ctx.ui.setEditorText(text);
		return;
	}
	ctx.ui.notify(
		`Your prompt already has words in it, so this was left out of it: ${text}`,
		"info",
	);
}
