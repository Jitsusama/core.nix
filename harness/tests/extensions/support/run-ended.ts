/**
 * The messages pi gives as a run ends, for the cases of what a run's
 * end told the person: a line of theirs and the session's last
 * message, ended as `stopReason` says, on `text` or on no words.
 */
export function runEndedOn(stopReason: string, text: string): unknown[] {
	return [
		{ role: "user", content: "carry on" },
		{
			role: "assistant",
			stopReason,
			content: text === "" ? [] : [{ type: "text", text }],
		},
	];
}
