// The harness's own closing instruction for a summary of a given size (lib/compaction/summary.ts),
// as the compaction host asks it: instruction.mjs <harness> <replacedTokens> <hasPreviousSummary 0|1>
const [harness, replaced, previous] = process.argv.slice(2);
const { summaryInstruction, SUMMARY_SPAN } = await import(`${harness}/lib/compaction/summary.ts`);
// pi's cap on a summary is 0.8 of the reserve, which this machine sets at 64,000.
console.log(JSON.stringify({
  instruction: summaryInstruction({ hasPreviousSummary: previous === "1",
    length: { replacedTokens: Number(replaced), maxOutputTokens: 51200 } }),
  span: SUMMARY_SPAN }));
