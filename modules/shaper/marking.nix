# The rules in shaper.nft's postrouting chain that mark bulk saying nothing for itself as
# CS1, written as they are there, for jitsusama.shaper.marks to leave out and its check to
# find.
[
  "ct mark and 0x07000000 == 0x01000000 ip dscp cs0 ip dscp set cs1"
  "ct mark and 0x07000000 == 0x01000000 ip6 dscp cs0 ip6 dscp set cs1"
]
