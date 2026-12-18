/**
 * Only the first answer to a question of our own can pass the thread
 * and repeat limits. Count a turn asked of pi, not a message seen:
 * a stopped sender or a paused session may have had no turn at all.
 */
import { isRecord } from "../../../lib/internal/record.ts";
import type { Heed } from "../../../lib/mesh/attention.ts";
import type { Message } from "../../../lib/mesh/message.ts";
import {
	answersQuestion,
	depthOf,
	type Self,
} from "../../../lib/mesh/thread.ts";
import type { Entry } from "../glances.ts";
import type { Heeded, MeshState } from "./mesh.ts";

/** The decision alone, never the words it was made on. */
export const ANSWER_TURN = "mesh-answer-turn";

/** Track which questions already started a turn, including before reload. */
export function createAnswerTurns(m: MeshState) {
	const turned = new Set<string>();
	const read = (id: string) => m.transport.read(id);
	function recover(branch: readonly Entry[]) {
		turned.clear();
		for (const { type, customType, data } of branch) {
			if (type !== "custom" || customType !== ANSWER_TURN || !isRecord(data))
				continue;
			if (data.turn === true && typeof data.re === "string")
				turned.add(data.re);
		}
	}

	// Several answers can arrive together. Only one gets the exception,
	// and none spends it until the delivery asks for a turn.
	function arrival(self: Self) {
		const pending = new Set<string>();
		const replies = new Set<string>();
		function damp(message: Message, raised: Heed, earlier: readonly Message[]) {
			const { re, intent } = message;
			if (
				re !== undefined &&
				!message.proposes &&
				answersQuestion(message, read, self)
			) {
				replies.add(message.id);
				if (raised.attention === "turn") {
					const first = !turned.has(re) && !pending.has(re);
					pending.add(re);
					if (first && (intent === "fyi" || intent === "finding"))
						return raised;
				}
			}
			return m.damper.damp(
				message,
				raised,
				depthOf(message, read),
				Date.now(),
				earlier,
			);
		}
		function record(all: readonly Heeded[], held: string | undefined) {
			for (const { message, heed } of all) {
				const { id, re } = message;
				if (re === undefined || !replies.has(id)) continue;
				const asks = heed.attention === "turn";
				const turn = asks && !held;
				if (turn) turned.add(re);
				m.pi.appendEntry(ANSWER_TURN, {
					id,
					re,
					turn,
					why: asks && held ? held : heed.why,
				});
			}
		}
		return { damp, record };
	}
	return { recover, arrival };
}
