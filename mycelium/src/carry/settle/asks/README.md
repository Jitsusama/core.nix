# Asking `pi-carry` to Settle: What Is Kept of Its Answer

What `../asks.rs` keeps in files of their own, each a module of it:

- `left_unwhole.rs`: the carries a node counted as left unwhole,
  written down a line a carry in `left-unwhole.jsonl` so each stays
  counted however old: read once and held, a line added as a carry
  is first counted, the file made anew as one leaves, and 256 kept
  at the most.
- `recorded.rs`: what `pi-carry` said of the carry as it ended,
  whole or not, kept a line a carry in `carried-whole.jsonl`, and
  which carries are unwhole, no settling saying their session whole
  elsewhere, by those lines alone.
