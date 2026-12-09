// What locked-node-recalls-vm-test.py asks a mycelium node over its socket, as
// the portal asks it: the hello every client opens with, then one ask whose id
// is 2, and the line the node answers that ask with, printed as it came. A node
// that never answers fails the run rather than leaving the test to wait on it.
// Run as: node THIS SOCKET ASK
import { connect } from "node:net";

// Longer than the node gives its reader, which is ten seconds where an ask
// names no time.
const PATIENCE_MS = 60_000;
const NO_ANSWER = 2;
const ASKED = 2;
const [socket, ask] = process.argv.slice(2);

setTimeout(() => {
  process.stderr.write(`${socket} gave no answer in ${PATIENCE_MS} ms\n`);
  process.exit(NO_ANSWER);
}, PATIENCE_MS).unref();

const answer = await new Promise((done, fail) => {
  const node = connect(socket, () => node.write(`{"id":1,"ask":"hello"}\n${ask}\n`));
  let heard = "";
  node.on("data", (data) => {
    heard += data;
    const lines = heard.split("\n");
    heard = lines.pop();
    const answered = lines.find((line) => JSON.parse(line).id === ASKED);
    if (answered !== undefined) {
      node.end();
      done(answered);
    }
  });
  node.on("error", fail);
});
process.stdout.write(`${answer}\n`);
