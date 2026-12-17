/**
 * A session with the reading of its own pains on it, as the tests of
 * `own-pain-workflow` drive one: pi's events said to it by hand, and
 * what it was told read back. The seeded refusal is a pull request's
 * description refused for its shape.
 */

import { registerOwnPain } from "../../../../extensions/own-pain-workflow/reading.ts";
import { SORE_MESSAGE } from "../../../../extensions/own-pain-workflow/telling.ts";
import { fakePi } from "../../../support/fake-pi.ts";

/** The answer the seeded refusal gives. */
export const BODY_REFUSED =
	"⊘ This pull request body is not yet in the shape the github-pr-format skill\nsets for a reader who will not open the diff.";

/** pi's event for a call that ran and ended. */
export const ended = (toolName: string, text: string, isError = false) => ({
	type: "tool_execution_end",
	toolCallId: "call-1",
	toolName,
	result: { content: [{ type: "text", text }] },
	isError,
	durationMs: 12,
});

/** What a session is, where a case wants it other than mid-run with a mesh. */
interface Shape {
	readonly tools?: readonly string[];
	/** Whether its run has ended, as pi says it. */
	readonly idle?: boolean;
	/** Whether its run is being stopped. */
	readonly stopping?: boolean;
	/** Whether pi refuses its messages, as a pi the session replaced does. */
	readonly deaf?: boolean;
}

/** A session with the reading on it. */
export function session(id: string, shape: Shape = {}) {
	const tools = shape.tools ?? ["bash", "mesh_send"];
	const pi = fakePi({
		getActiveTools: () => [...tools],
		...(shape.deaf && {
			sendMessage: () => {
				throw new Error("stale");
			},
		}),
	});
	const reading = registerOwnPain(pi);
	const ctx = {
		sessionManager: { getSessionId: () => id },
		isIdle: () => shape.idle === true,
		signal: { aborted: shape.stopping === true },
	};
	/** pi saying `event`, back as soon as its handlers answer. */
	const hears = async (name: string, event: unknown) => {
		const answers: unknown[] = [];
		for (const handler of pi.recorded.handlers.get(name) ?? []) {
			answers.push(await handler(event, ctx));
		}
		return answers;
	};
	/** pi saying `event`, back once whatever it started is kept. */
	const says = async (name: string, event: unknown) => {
		const answers = await hears(name, event);
		await reading.counted();
		return answers;
	};
	return {
		pi,
		hears,
		says,
		counted: () => reading.counted(),
		/** The seeded refusal, met by this session. */
		refused: () =>
			says("tool_execution_end", ended("review_offer", BODY_REFUSED)),
		/** This session sending `text` by mesh_send, answered `answer`. */
		sends: (text: string, answer = "Sent as Q7BIQQ: 12:02 [428c19fc]") =>
			says("tool_result", {
				type: "tool_result",
				toolCallId: "call-2",
				toolName: "mesh_send",
				input: { intent: "question", to: "need", text },
				content: [{ type: "text", text: answer }],
				details: answer.startsWith("Sent")
					? { sent: true, reached: ["PPXNM0"] }
					: { sent: false },
				isError: false,
			}),
		/**
		 * This session's need, which the mesh answered `answer` and sent to
		 * no live cell: its result and then its end, each as the error the
		 * mesh gives such an answer as.
		 */
		unsent: async (input: { text: string; about?: string }, answer: string) => {
			await says("tool_result", {
				type: "tool_result",
				toolCallId: "call-2",
				toolName: "mesh_send",
				input: { intent: "question", to: "need", ...input },
				content: [{ type: "text", text: answer }],
				details: { sent: false },
				isError: true,
			});
			return says("tool_execution_end", ended("mesh_send", answer, true));
		},
		/** This session's bash running `command`, which printed `printed`. */
		runs: (command: string, printed = "", isError = false) =>
			says("tool_result", {
				type: "tool_result",
				toolCallId: "call-3",
				toolName: "bash",
				input: { command },
				content: [{ type: "text", text: printed }],
				details: {},
				isError,
			}),
		/** What this session was told, each as its words. */
		told: () =>
			pi.recorded.sent
				.filter((message) => message.customType === SORE_MESSAGE)
				.map((message) => String(message.content)),
	};
}

/** Five sessions met the seeded refusal, and `e` was told. */
export async function eTold() {
	const sessions = ["a", "b", "c", "d", "e"].map((id) => session(id));
	for (const { refused } of sessions) await refused();
	const told = sessions[4];
	if (told === undefined) throw new Error("no fifth session");
	return told;
}
