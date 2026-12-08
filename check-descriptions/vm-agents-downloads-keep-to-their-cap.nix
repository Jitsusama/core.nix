''
  behind a router sharing 90 Mbit/s flow by flow under fq_codel, the shaper holds agents'
  downloads in a class of their own at 13.3 Mbit/s with its policer, from its start and again
  after a restart; a call coming down the empty line passes the CAKE by, loses at most a
  hundredth of its datagrams and waits at most two milliseconds longer, in whole-millisecond
  samples, than with the cap switched off; a git fetch from the background slice, as World's
  prefetch makes, is held near the cap through agents' queue while the call comes down beside
  it, losing at most a hundredth and waiting at most three milliseconds longer; and with the
  switch file there the jobs download past the cap, and once it's gone, to it, as the journal
  says after the switch
''
