# A stand-in for niri's chords: two bound, one with no Super, and one only
# in a comment, which binds nothing (chord = "Super+Q";).
{
  binds = [
    {
      chord = "Super+L";
      does = "lock the screen";
    }
    {
      chord = "Print";
      does = "take a screenshot";
    }
    # { chord = "Super+Q"; does = "quit"; }
  ];
}
