// Keeps the process waiting while a turn is under way. Two gateway tools called at once as a
// session's first step left the headless process with nothing to wait on, and it ended with
// code 0 before the second answered. A timer holds it open until the agent ends.
export default function (pi: any) {
	let timer: any;
	pi.on("agent_start", async () => {
		if (!timer) timer = setInterval(() => {}, 1000);
	});
	pi.on("agent_end", async () => {
		if (timer) clearInterval(timer);
		timer = undefined;
	});
}
