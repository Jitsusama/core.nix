# The marks every surface draws from, looked up by meaning, each with a
# stand-in a console font can draw. The set is pi's, which chose marks the
# monospace font has so columns stay aligned. The theme module's glyphs
# option starts from it (home.nix), and the guide draws from it too, since
# it runs where no account's theme is (../guide/theme.nix). Long because
# it's one table: each mark, its stand-in and what it means, and the
# drawing of those the margin shows.
#
# A mark the margin's corner shows is drawn as well (`drawn`): an SVG path
# on a 12 by 12 grid, filled even-odd, every one touching the grid's top and
# bottom and centred across it. A font's glyph is drawn for text's size and
# goes to mush at half the gap, where these are drawn; the same drawing
# grows, whole, when Now opens.
{ lib }:
let
  # A mark from the icon font by its code point, since an editor may not
  # show one.
  nerd = import ./nerd.nix { inherit lib; };
  # The margin's animals' drawings, each 24 pixels square and in shades,
  # kept in a file of their own for their length.
  animals = import ./animals.nix;
  # The made things that stand in the gap as themselves, drawn as the
  # animals are, in a file of their own beside them.
  things = import ./things.nix;
  # A drawing of several shapes, each its own part of the path.
  drawing = lib.concatStringsSep " ";
  # A struck mark is the mark with a gap cut along one side of the slash,
  # and the slash, as flat outlines worked out once. A slash filled even-odd
  # over the mark flips the mark under it instead, which at the margin's
  # size reads as neither.
in
{
  cursor = {
    glyph = "▸";
    console = ">";
    means = "the current row or choice";
  };
  separator = {
    glyph = "·";
    console = ".";
    means = "a gap between two fields on one line";
  };
  complete = {
    glyph = "◆";
    console = "*";
    means = "done, approved, passed";
  };
  pending = {
    glyph = "◇";
    console = "o";
    means = "waiting, unanswered, not started";
  };
  active = {
    glyph = "◈";
    console = "@";
    means = "in progress, the mode in use";
  };
  failed = {
    glyph = "✕";
    console = "x";
    means = "failed, rejected, an error";
  };
  on = {
    glyph = "●";
    console = "*";
    means = "a mode that's on, a state worth seeing";
  };
  stopped = {
    glyph = "■";
    console = "#";
    means = "a mode or a run that's stopped";
  };
  queued = {
    glyph = "◦";
    console = "o";
    means = "accepted, nothing spent on it yet";
  };
  running = {
    glyph = "→";
    console = ">";
    means = "sent away and working";
  };
  done = {
    glyph = "✓";
    console = "v";
    means = "finished well";
  };
  cancelled = {
    glyph = "−";
    console = "-";
    means = "stopped by someone, neither passed nor failed";
  };
  rule = {
    glyph = "─";
    console = "-";
    means = "a line between sections";
  };
  light_rule = {
    glyph = "┄";
    console = "-";
    means = "a lighter line, within a section";
  };
  synced = {
    glyph = nerd "f021";
    console = "S";
    means = "input goes to every pane at once";
  };
  fullscreen = {
    glyph = nerd "f0b2";
    console = "F";
    means = "one thing fills the space";
  };
  floating = {
    glyph = nerd "f2d0";
    console = "W";
    means = "something floats above the layout";
  };
  lidOpen = {
    glyph = nerd "f06ca";
    console = "c";
    means = "staying awake only while the lid is open";
  };
  awake = {
    glyph = nerd "f0176";
    console = "C";
    means = "the machine is kept from sleeping";
    # A mug, the grid's full height on its own, since a saucer drawn under a
    # cup read as a line of its own beneath it.
    drawn = drawing [
      "M0 0H9V9A3 3 0 0 1 6 12H3A3 3 0 0 1 0 9Z"
      "M9 2H10A2 3 0 0 1 10 8H9V6.5H10A0.5 1.5 0 0 0 10 3.5H9Z"
    ];
  };
  waiting = {
    glyph = nerd "f116b";
    console = "N";
    means = "notices came and went unseen";
    # A bell, its clapper below.
    drawn = drawing [
      "M6 0C8.8 0 10 2.4 10 5V8L12 10H0L2 8V5C2 2.4 3.2 0 6 0Z"
      "M4.5 10.5H7.5A1.5 1.5 0 0 1 4.5 10.5Z"
    ];
  };
  # The Do Not Disturb key, as the moon a Mac keyboard prints on its Focus
  # key: the key's own print, where the bell is how things stand.
  quietKey = {
    glyph = nerd "f00a0";
    console = "z";
    means = "the key that holds notices, or lets them show";
  };
  quiet = {
    # The bell struck through, since the bell asleep, with its small z,
    # reads as a plain bell at the margin's size, beside the notices'.
    glyph = nerd "f009b";
    console = "Q";
    means = "notices are held, not shown";
    # In the gap's corner it's the moon, since night is when nothing
    # rings: the bell struck through is a sign to learn, and a moon isn't.
    pixels = things.moon;
    # Waiting's bell, struck through.
    drawn = drawing [
      "M4.2 0.4 L3.7 0.7 L3.3 1.1 L2.95 1.55 L11.4 10 L12 10 L10 8 L10 5 L9.95 4.35"
      "L9.9 3.75 L9.75 3.1 L9.6 2.55 L9.35 2 L9.05 1.5 L8.7 1.1 L8.3 0.7 L7.8 0.4 L7.25 0.2"
      "L6.65 0.05 L6 0 L5.35 0.05 L4.75 0.2Z M0 10 L7.15 10 L2 4.85 L2 8Z M4.95 11.55"
      "L5.25 11.8 L5.6 11.95 L6 12 L6.4 11.95 L6.75 11.8 L7.05 11.55 L7.3 11.25 L7.45 10.9"
      "L7.5 10.5 L4.5 10.5 L4.55 10.9 L4.7 11.25Z M12 10.6 L1.4 0 L0 1.4 L10.6 12Z"
    ];
  };
  ringing = {
    glyph = nerd "f009f";
    console = "!";
    means = "letting notices show again";
  };
  dictating = {
    glyph = nerd "f05cb";
    console = "D";
    means = "dictation hears what's said, to type it";
  };
  muted = {
    glyph = nerd "f036d";
    console = "M";
    means = "the microphone hears nothing";
    # The microphone on its stand, struck through.
    drawn = drawing [
      "M4.75 0.35 L4.5 0.5 L4.25 0.75 L4 1 L3.85 1.25 L3.7 1.55 L3.55 2.1 L1.4 0 L0 1.4"
      "L10.6 12 L12 10.6 L9.6 8.2 L10 7.55 L10.25 7.05 L10.4 6.55 L10.45 6.05 L10.5 5.5"
      "L9 5.5 L8.9 6.3 L8.6 7 L8.5 7.1 L8.15 6.75 L8.4 6.15 L8.5 5.5 L8.5 2.15 L8.4 1.85"
      "L8.3 1.55 L8.15 1.25 L8 1 L7.75 0.75 L7.5 0.5 L7.25 0.35 L6.95 0.2 L6.65 0.1 L6.35 0"
      "L6 0 L5.65 0 L5.35 0.1 L5.05 0.2Z M2 7.55 L2.25 8 L2.55 8.4 L2.9 8.8 L3.35 9.1"
      "L3.75 9.4 L4.25 9.65 L4.75 9.8 L5.25 9.95 L5.25 10.5 L3 10.5 L3 12 L9 12 L9 11.85"
      "L7.65 10.5 L6.75 10.5 L6.75 9.95 L7.05 9.85 L5.6 8.45 L5.2 8.4 L4.5 8.1 L3.9 7.6"
      "L3.4 7 L3.1 6.3 L3.05 5.9 L2.65 5.5 L1.5 5.5 L1.55 6.05 L1.6 6.55 L1.75 7.05Z"
    ];
  };
  call = {
    glyph = nerd "f03f2";
    console = "T";
    means = "a call is under way, and Calls, what can be done about one";
    # In the gap's corner it's the microphone, its lamp lit, since a call
    # is what hears him.
    pixels = things.microphone;
    # A handset.
    drawn = drawing [
      "M0 2.5L2.5 0L5.5 3L4 4.5C4.8 6.3 5.7 7.2 7.5 8L9 6.5L12 9.5L9.5 12"
      "C4.5 11.5 0.5 7.5 0 2.5Z"
    ];
  };
  # Someone Joel can call, and the star a favourite of his wears, filled
  # once they are one and outlined for letting one go.
  person = {
    glyph = nerd "f0004";
    console = "p";
    means = "someone Joel can call";
  };
  markedAway = {
    glyph = nerd "f0012";
    console = "a";
    means = "the desktop marks Joel away from it, so the bell and the knock are held";
    # The moon in the gap's corner, as quiet's is: either way nothing
    # rings, and the corner stands one moon for both.
    pixels = things.moon;
    # The person, a head over shoulders, struck through as the bell and
    # the microphone are: one way of saying held, on every mark it's said
    # of.
    drawn = drawing [
      "M8.6 2.6 L8.55 3.1 L8.4 3.6 L8.15 4.05 L7.85 4.45 L7.45 4.75 L7 5 L6.55 5.15 L3.45 2.05"
      "L3.6 1.6 L3.85 1.15 L4.15 0.75 L4.55 0.45 L5 0.2 L5.5 0.05 L6 0 L6.5 0.05 L7 0.2"
      "L7.45 0.45 L7.85 0.75 L8.15 1.15 L8.4 1.6 L8.55 2.1Z"
      "M10.9 9.5 L10.75 9.2 L10.35 8.6 L9.9 8.05 L9.35 7.55 L8.75 7.15 L8.35 6.95Z"
      "M9.15 12 L3.95 6.8 L3.9 6.85 L3.25 7.15 L2.65 7.55 L2.1 8.05 L1.65 8.6 L1.25 9.2"
      "L0.9 9.85 L0.7 10.55 L0.55 11.25 L0.5 12Z M12 10.6 L1.4 0 L0 1.4 L10.6 12Z"
    ];
  };
  favourite = {
    glyph = nerd "f04ce";
    console = "*";
    means = "someone Joel keeps first, and making them so";
  };
  notFavourite = {
    glyph = nerd "f04d2";
    console = "*";
    means = "letting a favourite go back among the rest";
  };
  joinCall = {
    glyph = nerd "f0659";
    console = "+";
    means = "joining a call already under way";
  };
  hangUp = {
    glyph = nerd "f03f5";
    console = "_";
    means = "leaving a call";
  };
  openRoom = {
    glyph = nerd "f081c";
    console = "#";
    means = "opening a room others can join a call in";
  };
  sharing = {
    glyph = nerd "f1483";
    console = "V";
    means = "another program sees the screen";
    # In the gap's corner, a screen with its lamp lit.
    pixels = things.screen;
    # A screen on its stand.
    drawn = drawing [
      "M0 0H12V8.5H0Z M1.5 1.5V7H10.5V1.5Z"
      "M5.25 8.5H6.75V10.5H5.25Z M3 10.5H9V12H3Z"
    ];
  };
  recording = {
    glyph = nerd "f0ec2";
    console = "R";
    means = "the screen is being recorded";
    # The screen in the gap's corner, as sharing's is: either way what's
    # on it is seen, and the corner stands one screen for both.
    pixels = things.screen;
    # The dot every recorder lights.
    drawn = "M0 6A6 6 0 1 0 12 6A6 6 0 1 0 0 6Z";
  };
  # A webcam, unlike the camera that stands for taking a picture, and its
  # console letter K, since C is awake's.
  camera = {
    glyph = nerd "f05a0";
    console = "K";
    means = "a program has a camera open";
    # In the gap's corner, a camera set up on its tripod, its lamp lit.
    pixels = things.camera;
    # A camera, its lens cut out.
    drawn = drawing [
      "M0 3H3L4 0H8L9 3H12V12H0Z"
      "M3.5 7.5A2.5 2.5 0 1 0 8.5 7.5A2.5 2.5 0 1 0 3.5 7.5Z"
    ];
  };
  playing = {
    glyph = nerd "f075a";
    console = "P";
    means = "music is playing";
    drawn = "M1 0L11 6L1 12Z";
  };
  # What music, or anything else that runs on, is asked to do.
  pause = {
    glyph = nerd "f03e4";
    console = "=";
    means = "pausing what's playing";
  };
  # The play key, which pauses too, as keyboards print it.
  playPause = {
    glyph = nerd "f040e";
    console = "p";
    means = "playing what's paused, or pausing what's playing";
  };
  next = {
    glyph = nerd "f04ad";
    console = ">";
    means = "going on to the next track";
  };
  previous = {
    glyph = nerd "f04ae";
    console = "<";
    means = "going back to the track before";
  };
  # What music is kept in, each its own mark, so a playlist and an album
  # tell apart at a glance in a list that mixes them.
  playlist = {
    glyph = nerd "f0cb8";
    console = "=";
    means = "a playlist of songs someone keeps";
  };
  album = {
    glyph = nerd "f0025";
    console = "o";
    means = "an album, an artist's songs released together";
  };
  artist = {
    glyph = nerd "f0803";
    console = "a";
    means = "someone who makes music";
  };
  show = {
    glyph = nerd "f0994";
    console = "s";
    means = "a show, its episodes, as a podcast";
  };
  # How a player plays on, as the Media place sets it.
  shuffle = {
    glyph = nerd "f049d";
    console = "x";
    means = "a player choosing its tracks out of order";
  };
  loop = {
    glyph = nerd "f0456";
    console = "o";
    means = "a player starting a track or its list again once it ends";
  };
  position = {
    glyph = nerd "f0996";
    console = "|";
    means = "where a player is in its track";
  };
  playSpeed = {
    glyph = nerd "f08ff";
    console = "*";
    means = "how fast a player plays its track";
  };
  resume = {
    glyph = nerd "f040a";
    console = "P";
    means = "starting something stopped again: a track, a watch or a guard";
  };
  ask = {
    glyph = nerd "f0369";
    console = "?";
    means = "asking for more: a cap raised, or an override";
  };
  retry = {
    glyph = nerd "f0450";
    console = "~";
    means = "checking something again, as a network that wants a sign-in";
  };
  capitals = {
    glyph = nerd "f0632";
    console = "A";
    means = "caps lock is on";
    # Caps lock's own key: the arrow up, on its bar.
    drawn = "M6 0L12 6H8.5V9H3.5V6H0Z M3.5 10.5H8.5V12H3.5Z";
  };
  layer = {
    glyph = nerd "f0328";
    console = "L";
    means = "the keyboard is locked on another layer";
    # One layer above another.
    drawn = "M6 0L12 3.5L6 7L0 3.5Z M0 8.5L1.75 7.5L6 10L10.25 7.5L12 8.5L6 12Z";
  };
  layerOff = {
    glyph = nerd "f0329";
    console = "l";
    means = "letting the keyboard back off its locked layer";
  };
  low = {
    glyph = nerd "f0083";
    console = "B";
    means = "the battery is running low";
    # In the gap's corner, a battery with the last of its charge at its
    # foot.
    pixels = things.battery;
    # A battery standing, a little left at its foot.
    drawn = "M4 0H8V1.5H10V12H2V1.5H4Z M3.5 3H8.5V8.5H3.5Z";
  };
  disk = {
    glyph = nerd "f02ca";
    console = "D";
    means = "a disk is short of room, a writer was frozen, or nothing watches it";
    # A store, as a cylinder with a band.
    drawn = drawing [
      "M0 2A6 2 0 0 1 12 2V10A6 2 0 0 1 0 10Z"
      "M0 5A6 2 0 0 0 12 5V6.5A6 2 0 0 1 0 6.5Z"
    ];
  };
  processor = {
    glyph = nerd "f061a";
    console = "P";
    means = "the processor: how busy it is, its cores, its clock and its heat";
  };
  memory = {
    glyph = nerd "f035b";
    console = "M";
    means = "the memory: what's used, what's waiting for it and what holds it";
  };
  firmware = {
    glyph = nerd "f0697";
    console = "f";
    means = "a device's firmware: its version, and an update offered for it";
  };
  update = {
    glyph = nerd "f06b0";
    console = "U";
    means = "a machine's system updating: to its configuration's main, and how it last ended";
  };
  heat = {
    glyph = nerd "f050f";
    console = "H";
    means = "how hot the machine's parts run, and how often the processor slowed to cool";
  };
  fan = {
    glyph = nerd "f0210";
    console = "F";
    means = "a fan: how fast it turns, and how hard it's driven";
  };
  lag = {
    glyph = nerd "f051f";
    console = "W";
    means = "the desktop or its apps have waited on the same thing a while";
    # An hourglass.
    drawn = "M1 0H11V1.5L7 6L11 10.5V12H1V10.5L5 6L1 1.5Z";
  };
  spend = {
    glyph = nerd "f01c1";
    console = "$";
    means = "AI spend wants a look: a cap near or reached, a burn, or nothing watching it";
    # A price tag.
    drawn = "M0 0H7L12 6L7 12H0Z M2 5H4V7H2Z";
  };
  # A gauge reading low, as a car's fuel does: what's left before the
  # limit, not what it costs.
  tokens = {
    glyph = nerd "f0875";
    console = "T";
    means = "the AI tokens run out soon at this rate, or have run out until they reset";
    # A dial, its needle cut out from the middle toward the left, as a fuel
    # gauge reads near empty.
    drawn = drawing [
      "M0 6A6 6 0 1 0 12 6A6 6 0 1 0 0 6Z"
      "M6.23 5.56L5.77 6.44L1.57 4.24L2.03 3.36Z"
    ];
  };
  # What a glance at the desktop reads each value by (the launcher's foot),
  # so a number says what it's of without a word.
  charge = {
    glyph = nerd "f0079";
    console = "+";
    means = "the battery's charge";
  };
  charging = {
    glyph = nerd "f0084";
    console = "=";
    means = "the battery charging";
  };
  wireless = {
    glyph = nerd "f05a9";
    console = "w";
    means = "joined to a network through the air";
  };
  wired = {
    glyph = nerd "f0200";
    console = "e";
    means = "joined to a network by a cable";
  };
  traffic = {
    glyph = nerd "f04e1";
    console = "%";
    means = "what the network carries in and out, and how fast";
  };
  offline = {
    glyph = nerd "f05aa";
    console = "X";
    means = "joined to no network, or leaving the one joined";
  };
  volume = {
    glyph = nerd "f057e";
    console = "s";
    means = "how loud sound goes out";
  };
  # The sound keys, as keyboards print them.
  louder = {
    glyph = nerd "f075d";
    console = "+";
    means = "turning the sound up";
  };
  quieter = {
    glyph = nerd "f075e";
    console = "-";
    means = "turning the sound down";
  };
  silent = {
    glyph = nerd "f0581";
    console = "_";
    means = "sound goes nowhere: muted, or nothing to play it";
  };
  cost = {
    glyph = nerd "f0114";
    console = "c";
    means = "what AI use has cost";
  };
  more = {
    glyph = "…";
    console = "~";
    means = "something cut short, or more hidden";
  };
  prompt = {
    glyph = "❯";
    console = ">";
    means = "where a shell's keys go next";
  };
  root = {
    glyph = "#";
    console = "#";
    means = "where a shell's keys go next, reaching everything";
  };
  elsewhere = {
    glyph = "@";
    console = "@";
    means = "on another machine, named after it";
  };
  # A screen joined to a network, so a machine kitty reaches over SSH wears
  # a mark of its own rather than an address's @ (VKCF3Z, 2026-11-08):
  # md-console_network, f08a9; f0c74 beside it is a neutral face.
  sshMachine = {
    glyph = nerd "f08a9";
    console = ">";
    means = "a machine reached over SSH";
  };
  branch = {
    glyph = nerd "f418";
    console = "b";
    means = "a git branch, named after it";
  };
  # The Super key, drawn as the system's own logo, as its keyboards' Super
  # keys print theirs.
  superKey = {
    glyph = nerd "f313";
    console = "S";
    means = "the Super key, in a chord";
  };
  # A swipe on the touchscreen, by the way it goes, in a chord.
  swipeUp = {
    glyph = nerd "f0740";
    console = "^";
    means = "a swipe up";
  };
  swipeDown = {
    glyph = nerd "f073d";
    console = "v";
    means = "a swipe down";
  };
  swipeLeft = {
    glyph = nerd "f073e";
    console = "<";
    means = "a swipe to the left";
  };
  swipeRight = {
    glyph = nerd "f073f";
    console = ">";
    means = "a swipe to the right";
  };
  shell = {
    glyph = nerd "f09ac";
    console = "N";
    means = "a development shell is loaded";
  };
  # A branch's changes and its upstream have no marks here: the prompt,
  # Neovim and pi write them in git's own notation (* + ? and arrows with
  # counts), and Neovim marks a buffer not yet written with Vim's [+].
  locked = {
    glyph = nerd "f03ef";
    console = "%";
    means = "can be read but not changed";
  };
  hidden = {
    glyph = "•";
    console = "*";
    means = "a character of a secret, hidden as it's typed";
  };
  caution = {
    glyph = nerd "f071";
    console = "!";
    means = "a warning: worth a look, though nothing failed";
  };
  note = {
    glyph = nerd "f05a";
    console = "i";
    means = "something to know, asking nothing";
  };
  suggestion = {
    glyph = nerd "f0eb";
    console = "?";
    means = "a way it could be better";
  };
  # A robot rather than π, which names the program running agents, not
  # what they are; AI's spend wears it too (Joel, 2026-10-24).
  agent = {
    glyph = nerd "f06a9";
    console = "p";
    means = "an agent, or what AI use has cost: a pi session, or one paired with this editor";
    # Something said that wants an answer.
    drawn = drawing [
      "M1 0H11A1 1 0 0 1 12 1V8A1 1 0 0 1 11 9H6.5L3 12V9H1A1 1 0 0 1 0 8V1"
      "A1 1 0 0 1 1 0Z"
    ];
  };
  # The agent's robot drawn in outline: one an agent sent away to work for
  # it. It was the running arrow, which Joel couldn't read as anything
  # (2026-10-25: "i have no clue what the arrow glyph with x running even
  # means").
  subagent = {
    glyph = nerd "f167a";
    console = "s";
    means = "a subagent: an agent another sent away to work for it, alone or in a fleet";
  };
  # A dot inside a ring (U+25C9, the fisheye): a cell at work is a filled
  # dot on mycelium's map, so this is a cell seen through the window. The
  # portal opens its terminal's title with it, which is how the launcher
  # knows a terminal the portal runs in (launcher/KeyLayers.js), so it is a
  # character of the mono face that nothing else begins a title with, and
  # one every locale draws a square wide. Not the agent's mark: that is
  # the session, and this is the window on it, whichever cell it shows.
  portal = {
    glyph = "◉";
    console = "O";
    means = "the portal: the one window on a cell, whichever cell it shows";
  };
  # The shapes an orchestration's network is drawn by, the same on its row
  # in Agents as on mycelium's map, so Joel knows one by its shape wherever
  # it's drawn (VKCF3Z, 2026-11-14). Each is the icon font's solid shape at
  # one weight. The star is the code font's rather than the favourite's,
  # since a favourite is someone kept first and a network's star only says
  # which network.
  shapeSquare = {
    glyph = nerd "f0764";
    console = "#";
    means = "an orchestration's network, drawn as a square";
  };
  shapeTriangle = {
    glyph = nerd "f0536";
    console = "^";
    means = "an orchestration's network, drawn as a triangle";
  };
  shapePlus = {
    glyph = nerd "f11ec";
    console = "+";
    means = "an orchestration's network, drawn as a plus";
  };
  shapeHexagon = {
    glyph = nerd "f02d8";
    console = "H";
    means = "an orchestration's network, drawn as a hexagon";
  };
  shapeCircle = {
    glyph = nerd "f0765";
    console = "O";
    means = "an orchestration's network, drawn as a circle";
  };
  shapeStar = {
    glyph = nerd "eb59";
    console = "*";
    means = "an orchestration's network, drawn as a star";
  };
  # The icon font has no down triangle at the others' size, so it's the
  # triangle turned a half turn about its ink's middle (VKCF3Z, 2026-11-14).
  # The text-form selector after it draws nothing, and makes it a glyph of
  # its own that a mark drawing it knows to turn (Mark.qml).
  shapeDownTriangle = {
    glyph = nerd "f0536" + nerd "fe0e";
    turned = true;
    console = "v";
    means = "an orchestration's network, drawn as a down triangle";
  };
  # A person with a clock: something the agents can't go on without until
  # Joel has done it.
  waitsOnJoel = {
    glyph = nerd "f0b56";
    console = "W";
    means = "what the agents have waiting on Joel, for him to do";
  };
  # An in-tray with things in it: For You, the one place what's for Joel
  # lands, apart from the to-dos in it, which keep the person with a clock,
  # and from mail's envelope and notices' bell. A person with a star would
  # read as a favourite, which people's starred contacts already wear
  # (VKCF3Z, 2026-11-08).
  forYou = {
    glyph = nerd "f1296";
    console = "Y";
    means = "For You: what wants Joel, weighed, in one place, and the place holding it";
    # The margin's one mark for what waits on Joel: a sheet over an
    # in-tray, its slot a U. Filled, as the bell it took the place of was,
    # since an outline beside filled marks reads as left on rather than
    # wanting him; on whole units, so it lands on the pixel grid, its gaps
    # two units, so they hold open at 1.5, where two sheets and a shallow
    # slot read as a padlock (Joel's pick, VKCF3Z, 2026-11-09). The
    # launcher keeps the font's tray, drawn among its own glyphs.
    drawn = drawing [
      "M2 0H10V3H2Z"
      "M0 5H3V8H9V5H12V12H0Z"
    ];
  };
  # The same tray emptied, for For You holding nothing.
  forYouEmpty = {
    glyph = nerd "f1294";
    console = "Y";
    means = "For You holding nothing, now or later";
    # The cat asleep in the empty tray, a z above it (nothingFound's).
    pixels = [
      ".....###"
      ".......#"
      ".#.#.###"
      ".###...."
      ".######."
      "########"
      "#......#"
      ".######."
    ];
  };
  # An eye: For You's looks as a kind, in :filter's menu; a look's own row
  # wears its target's mark.
  look = {
    glyph = nerd "f06d0";
    console = "L";
    means = "something a session points Joel at to see";
  };
  # A flask: For You's landings to try, as a kind.
  toTry = {
    glyph = nerd "f0096";
    console = "T";
    means = "a landing whose line asks Joel to try something";
  };
  thinking = {
    glyph = nerd "f09d1";
    console = "t";
    means = "how hard an agent thinks, in its level's colour";
  };
  # The launcher's things, each by what it is, as its vocabulary names
  # them (modules/quickshell/launcher/words/).
  category = {
    glyph = nerd "f04fc";
    console = "#";
    means = "a category of the launcher's things, such as computer or ai";
  };
  # A place of the launcher's wears its own mark, as Desktop wears the
  # desktop's and Machine the computer's, so three at home aren't one tag.
  network = {
    glyph = nerd "f0317";
    console = "n";
    means = "the network: what this machine is joined to, and what's on it";
  };
  # The mycelium's networks, each by what it's for, as Agents lists them
  # under Networks: cells joined as a graph's nodes are, rather than the
  # network this machine is joined to.
  networks = {
    glyph = nerd "f104a";
    console = "N";
    means = "the mycelium's networks: what its cells share";
  };
  repository = {
    glyph = nerd "f0ccf";
    console = "r";
    means = "a repository, and the network of the cells working in it";
  };
  group = {
    glyph = nerd "f0849";
    console = "g";
    means = "a group its cells named and joined, and its network";
  };
  # An ear, since a receptor is the mycelium's sense of what's outside it:
  # it takes in Slack, mail or a host's changes and says nothing back.
  # Not the microphone, which is sound, nor a network's mark, which is
  # what cells share among themselves.
  receptor = {
    glyph = nerd "f07c5";
    console = "e";
    means = "a receptor: what takes in one outside source for the cells";
  };
  # A plug rather than a bolt, since the bolt is energy as a unit and the
  # battery is the one thing Power holds (VKCF3Z, 2026-11-09).
  power = {
    glyph = nerd "f06a5";
    console = "p";
    means = "power: the battery, the profile, and how a session ends";
  };
  command = {
    glyph = nerd "f018d";
    console = ">";
    means = "a command typed with what it takes, such as ip and an address";
  };
  windows = {
    glyph = nerd "f05b2";
    console = "w";
    means = "the windows open, or going to one";
  };
  workspace = {
    glyph = nerd "f11d9";
    console = "W";
    means = "a workspace, or moving a window to one";
  };
  below = {
    glyph = nerd "f03cc";
    console = "+";
    means = "a new window of a program";
  };
  copy = {
    glyph = nerd "f018f";
    console = "c";
    means = "copying something to the clipboard";
  };
  paste = {
    glyph = nerd "f0192";
    console = "v";
    means = "pasting into the window the launcher opened over";
  };
  close = {
    glyph = nerd "f05ad";
    console = "x";
    means = "closing a window";
  };
  forget = {
    glyph = nerd "f01fe";
    console = "-";
    means = "forgetting what's kept: the clipboard's copies, a network or a paired device";
  };
  # Filled, with lines on it, since an outline among filled marks reads
  # as an empty checkbox (VKCF3Z, 2026-11-02).
  clipboard = {
    glyph = nerd "f014d";
    console = "C";
    means = "the clipboard and what it's kept";
    # A board under its clip, filled as the glyph is, its lines cut out of
    # it: in the margin while a copied password waits to clear. Its board
    # is the grid's full width and its clip half of it, so it never reads
    # as the low battery, narrower under a narrower cap and hollow.
    drawn = drawing [
      "M1 1.5H3V0H9V1.5H11V12H1Z"
      "M3 4.5H9V5.75H3Z"
      "M3 7H9V8.25H3Z"
      "M3 9.5H7V10.75H3Z"
    ];
  };
  notifications = {
    glyph = nerd "f009c";
    console = "N";
    means = "the notifications of the session, seen or missed";
  };
  emoji = {
    glyph = nerd "f01f5";
    console = ":";
    means = "emoji, to type";
  };
  shortcuts = {
    glyph = nerd "f097b";
    console = "K";
    means = "every layer's shortcuts";
  };
  # The shortcuts' layers and groups that no mark above means already.
  desktop = {
    glyph = nerd "f01c4";
    console = "d";
    means = "the desktop: its windows, columns, workspaces and screens, and the windows' place";
  };
  touchscreen = {
    glyph = nerd "f0d76";
    console = "~";
    means = "the touchscreen's swipes";
  };
  columns = {
    glyph = nerd "f056d";
    console = "|";
    means = "a column of windows, or moving one";
  };
  launcher = {
    glyph = nerd "f0349";
    console = "/";
    means = "the launcher and the margin, finding what's there";
  };
  home = {
    glyph = nerd "f02dc";
    console = "~";
    means = "the launcher's first place, where it opens";
  };
  brightness = {
    glyph = nerd "f00e0";
    console = "*";
    means = "how bright the screen is, or the lights";
  };
  dimmer = {
    glyph = nerd "f00de";
    console = ".";
    means = "turning the screen's brightness down";
  };
  # White balance under a bulb, since the screen's white leans toward the
  # room's light as a camera's does.
  warmth = {
    glyph = nerd "f05a6";
    console = "~";
    means = "the screen's warmth, whatever holds it";
  };
  # A waning crescent moon, for the warmth that comes with sunset: the
  # night sky's own moon with stars is the clear night's.
  nightLight = {
    glyph = nerd "f0f65";
    console = "c";
    means = "the night light, warming the screen from sunset to sunrise";
  };
  lamp = {
    glyph = nerd "f095f";
    console = "*";
    means = "the desk light, and its warmth";
  };
  session = {
    glyph = nerd "f033e";
    console = "L";
    means = "the session: locking it, or ending it";
  };
  keyboard = {
    glyph = nerd "f030c";
    console = "k";
    means = "a keyboard: its layout, layers, keys and lights, or one paired";
    # Two rows of keys over a space bar, cut from one board.
    drawn = drawing [
      "M1.5 0 L0.95 0.1 L0.45 0.45 L0.1 0.95 L0 1.5 L0 10.5 L0.1 11.05 L0.45 11.55 L0.95 11.9"
      "L1.5 12 L10.5 12 L11.05 11.9 L11.55 11.55 L11.9 11.05 L12 10.5 L12 1.5 L11.9 0.95"
      "L11.55 0.45 L11.05 0.1 L10.5 0Z M1.75 2 L3.75 2 L3.75 4 L1.75 4Z M5 4 L5 2 L7 2 L7 4Z"
      "M8.25 4 L8.25 2 L10.25 2 L10.25 4Z M1.75 7 L1.75 5 L3.75 5 L3.75 7Z M5 7 L5 5 L7 5 L7"
      "7Z M8.25 7 L8.25 5 L10.25 5 L10.25 7Z M3 10 L3 8.25 L9 8.25 L9 10Z"
    ];
  };
  flash = {
    glyph = nerd "f0241";
    console = "!";
    means = "flashing a light to find what it's on, such as a keyboard";
  };
  # One screen rather than several, since most of what wears it is one
  # display, and the desktop's display shortcuts wore one already.
  display = {
    glyph = nerd "f0379";
    console = "D";
    means = "a display, or the displays";
    # A screen on its stand.
    drawn = drawing [
      "M0.6 0.1 L0.3 0.3 L0.1 0.6 L0 1 L0 7.5 L0.1 7.9 L0.3 8.2 L0.6 8.4 L1 8.5 L5.25 8.5"
      "L5.25 10.5 L3 10.5 L3 12 L9 12 L9 10.5 L6.75 10.5 L6.75 8.5 L11 8.5 L11.4 8.4 L11.7"
      "8.2 L11.9 7.9 L12 7.5 L12 1 L11.9 0.6 L11.7 0.3 L11.4 0.1 L11 0 L1 0Z M1.5 7 L1.5 1.5"
      "L10.5 1.5 L10.5 7Z"
    ];
  };
  bluetooth = {
    glyph = nerd "f00af";
    console = "B";
    means = "Bluetooth and what's paired by it";
    # Bluetooth's own rune, for a device of no kind it knows.
    drawn = drawing [
      "M4.6 6 L2.15 7.9 L2.95 8.95 L5.2 7.2 L5.2 12 L9.85 8.45 L6.75 6 L9.85 3.55 L5.2 0 L5.2"
      "4.8 L2.95 3.05 L2.15 4.1Z M6.55 4.45 L6.55 2.7 L7.7 3.55Z M6.55 7.55 L7.7 8.45 L6.55"
      "9.3Z"
    ];
  };
  # Bluetooth's rune sounding out, as the radio does while it looks.
  nearby = {
    glyph = nerd "f00b0";
    console = "?";
    means = "the Bluetooth devices the radio hears nearby, to find one to pair";
  };
  bluetoothOff = {
    glyph = nerd "f00b2";
    console = "b";
    means = "Bluetooth turned off";
  };
  capture = {
    glyph = nerd "f0100";
    console = "P";
    means = "capturing the screen, a window, a region or the camera";
  };
  now = {
    glyph = nerd "f00f0";
    console = "!";
    means = "what wants Joel and what's on, now";
  };
  people = {
    glyph = nerd "f000e";
    console = "P";
    means = "the people Joel deals with, and People, which holds them";
  };
  saver = {
    glyph = nerd "f032a";
    console = "s";
    means = "the power saver profile";
    # An upright leaf on its stem, its vein cut out and stopping short of
    # the stem, since one running into it split the leaf in two.
    drawn = drawing [
      "M6 0C11 3 11 7.5 6.6 9.7V12H5.4V9.7C1 7.5 1 3 6 0Z"
      "M5.5 3H6.5V8H5.5Z"
    ];
  };
  balanced = {
    glyph = nerd "f05d1";
    console = "=";
    means = "the balanced power profile";
  };
  performance = {
    glyph = nerd "f14de";
    console = "^";
    means = "the full performance power profile";
    # A rocket standing up, as the icon font's launching one is: its nose at
    # the grid's top, a window cut through its body, a fin each side, and its
    # flame reaching the grid's bottom, apart from the body so the two read
    # as two at the margin's size. Speed keeps the gauge, which meant both.
    drawn = drawing [
      (
        "M6 0C8 1.5 8.5 4 8.5 6.5L8.5 9L3.5 9L3.5 6.5C3.5 4 4 1.5 6 0Z"
        + "M7 4.5A1 1 0 1 0 5 4.5A1 1 0 1 0 7 4.5Z"
      )
      "M3.5 6.5L1.5 9L1.5 10.5L3.5 9.5Z"
      "M8.5 6.5L10.5 9L10.5 10.5L8.5 9.5Z"
      "M4.5 9.75L7.5 9.75L6 12Z"
    ];
  };
  suspend = {
    glyph = nerd "f04b2";
    console = "z";
    means = "suspending the machine";
  };
  logout = {
    glyph = nerd "f0343";
    console = "<";
    means = "logging out";
  };
  reboot = {
    glyph = nerd "f0453";
    console = "r";
    means = "rebooting the machine";
  };
  poweroff = {
    glyph = nerd "f011";
    console = "o";
    means = "powering the machine off";
  };
  # What the launcher's own line and its empty list wear.
  greeting = {
    glyph = nerd "f0674";
    console = "*";
    means = "the launcher saying what it can do, before anything's typed";
  };
  # Where a list has nothing to show, the cat does instead (`pixels`),
  # still, in a pose for what the nothing is: reading when a find comes up
  # empty, asleep in For You's empty tray (forYouEmpty's), sitting by any
  # other empty list. Each is 8 cells square and drawn in whole pixels, so
  # it's sharp at 1.5 as at 2. The margin's cat is the same cat drawn
  # finer and in shades (sitting's, below), since it has a gap's height to
  # stand in where these have a line of type's.
  nothingFound = {
    glyph = nerd "f02a0";
    console = "?";
    means = "nothing answers what was typed";
    # Reading: sitting's head over an open book, its two pages rising
    # from the spine, wider than the head (VKCF3Z, e5239c50).
    pixels = [
      ".#...#.."
      ".#####.."
      ".#.#.#.."
      ".#####.."
      "........"
      ".##.##.."
      "#..#..#."
      "#######."
    ];
  };
  nothingHere = {
    glyph = nerd "f011b";
    console = "-";
    means = "a list with nothing in it yet";
    # Sitting, tail curled up beside it, waiting with him.
    pixels = [
      "#...#..."
      "#####..."
      "#.#.#..."
      "#####..."
      ".###...."
      "#####..#"
      "#####..#"
      "#######."
    ];
  };
  # The margin's cat sitting, facing him: the empty places' cat drawn
  # finer, 24 pixels square and in a few shades of the voice with a dark
  # outline (animals.nix), since the gap it sits in holds that many of the
  # screen's pixels and more, and a one-bit stamp of 8 cells has no face
  # (Joel, 2026-12-14: "higher fidelity pixel art, and preferly in a few
  # shades"). Its tail curls up beside it, and its ink keeps the two
  # columns at its left clear, where a paw raised that way goes. The paw is
  # its glyph, as every pose's of the margin's cat.
  sitting = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.sitting;
  };
  # The margin's cat stretching as the screen unlocks, held about half a
  # second before it sits (2RCBOJ, 0f55b755): head low, forearms flat
  # out in front, rump high and tail up. Its head is in profile, one eye
  # and two ears, since it faces along the ground. The paw is its glyph,
  # as curled's, since both are only ever the margin's cat.
  stretching = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.stretching;
  };
  # The margin's cat asleep after a minute with no keys: curled alone,
  # nose to tail, eye shut, a z above it as forYouEmpty's. No tray, since
  # the tray means nothing is waiting for Joel (VKCF3Z, 151281bb).
  curled = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.curled;
  };
  # The margin's cat leaning into a hand, a pointer resting on it (VKCF3Z,
  # b8fc852e): sitting's body and tail, its head a pixel toward its tail's
  # side and a pixel down, eyes shut in two arches, which is its purr.
  # Leaning left is the same head a pixel the other way, drawn too rather
  # than cut from this one, so the body and tail under it never move.
  leaning = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.leaning;
  };
  leaningLeft = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.leaningLeft;
  };
  # The margin's cat walking between windows, four strides in profile
  # facing along the ground as stretching's head does: both pairs of legs
  # apart (A), the forelegs gathered (C), both gathered (B), then the
  # forelegs apart again (D), so each pair is apart two strides and
  # gathered two and the hind pair steps a stride behind the fore
  # (RSCH-20261113-24R2QV's rule 4). The tail's tip sways a pixel every
  # two strides. Its body holds still across the four, so the walk steps
  # rather than jitters (2RCBOJ, ee5a4b12); B is also how it stands. The
  # fore pair keeps to the columns left of the hind pair's, outline and
  # all, so a stride changes one pair's columns and no other.
  walkingA = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.walkingA;
  };
  walkingB = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.walkingB;
  };
  walkingC = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.walkingC;
  };
  walkingD = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.walkingD;
  };
  # The margin's cat at a run, a gallop in four drawings (Joel, 2026-12-14:
  # "dashing around", "chasing after whichever window is active"): gathered,
  # its back arched and its feet bunched under it (A); launched, its hind
  # feet pushing off and its forelegs lifted (B); in flight, stretched out
  # fore and aft (C); and landed, its forefeet planted and its hind legs
  # still up behind (D). Its body rises and falls across the four, as a
  # gallop's does and a walk's must not, so they're its own poses rather
  # than strides of the walk, each covering a bound of ground.
  runningA = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.runningA;
  };
  runningB = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.runningB;
  };
  runningC = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.runningC;
  };
  runningD = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.runningD;
  };
  # Standing in profile as walking's B, its face turned out to him: the
  # sitting cat's head on the standing body, for when it has something to
  # show him rather than somewhere to go.
  lookingOut = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.lookingOut;
  };
  # The margin's cat rising into the air across a gap, or onto a window's
  # side: the first of a leap's three drawings, stretched out long, its forelegs reaching ahead and its hind legs
  # thrown back, its tail streaming up behind, so a leap never reads as
  # a stride or a climb (Joel, 2026-11-13: "when crossing across gaps
  # between windows, the kitty should jump"). It keeps walking's head
  # and a body two rows thick, as lit as the other poses, since one drawn
  # thin with a leg a pixel wide read as a spider at its size (VKCF3Z,
  # 44b79227).
  leaping = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.leaping;
  };
  # A leap's top: its back arched and its legs folded under, a compact
  # ball between the stretch of the rise and the reach of the fall, as
  # a leap's top is drawn in five beats (RSCH-20261113-24R2QV, finding 3).
  tucked = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.tucked;
  };
  # A leap's fall, and every drop and fall to a floor: its forelegs
  # reaching down for the ground ahead, its hind legs and tail trailing
  # up behind, so the way down reads apart from the way up.
  falling = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.falling;
  };
  # The sitting cat with a forepaw raised beside its head, batting at its
  # yarn, on its tail's side; battingLeft is the same paw on its other
  # side, in the two columns sitting keeps clear, so only the paw moves
  # whichever way it swats.
  batting = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.batting;
  };
  battingLeft = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.battingLeft;
  };
  # Held up by the scruff in Joel's hand, facing him as sitting does: its
  # head at the top, the body hanging loose and a little wider below it,
  # forelegs out, hind legs and tail straight down. Still the whole time
  # it's held, since a hand-held cat hangs rather than sways (VKCF3Z,
  # 9ead6710).
  scruffed = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.scruffed;
  };
  # Crouched to pounce: ears up and eye forward, paws flat, rump raised
  # behind, unlike stretching, whose head is down. Its tail is a short tip
  # over its rump, inside its outline: one drawn out behind it poked past
  # a mark's ink as a stray pixel when it perched on one (VKCF3Z, f355f9f4).
  pouncing = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.pouncing;
  };
  # The sitting cat moving a little while Joel types, each held a few
  # hundred ms (2RCBOJ, ffa36f8a), so each changes one thing of
  # sitting's and the cat never shifts: an ear folded, the tail's tip
  # curled the other way, the eyes shut.
  earFlick = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.earFlick;
  };
  tailSwish = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.tailSwish;
  };
  blinking = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.blinking;
  };
  # The sitting cat at play while Joel pauses (VKCF3Z, eb64260b), its body
  # and tail as sitting's so it never shifts: looking about, its eyes and
  # nose a pixel away from its tail, a glance rather than a turned head,
  # which at this size keeps its face; and grooming, its head dipped a
  # pixel and eyes shut, a forepaw raised to its mouth, which blinking
  # between two lowers as it licks.
  lookingAbout = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.lookingAbout;
  };
  grooming = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.grooming;
  };
  # More of the sitting cat's own doings (Joel, 2026-12-14: "licking
  # herself, scratching"), its body and tail still sitting's: licking, the
  # paw a little lower and its tongue out on it, which grooming's raised
  # paw alternates with; washing, the paw drawn up over its cheek and eye;
  # scratching, a hind leg brought up behind its ear, high (A) and a stroke
  # lower (B), its head tipped into it and its eyes shut in pleasure; and
  # yawning, its eyes shut and its mouth wide.
  licking = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.licking;
  };
  washing = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.washing;
  };
  scratchingA = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.scratchingA;
  };
  scratchingB = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.scratchingB;
  };
  yawning = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.yawning;
  };
  # The margin cat's ball of yarn, a thing of its own rather than the cat:
  # a ball nine pixels high on the ground line, its windings shaded across
  # it, and its loose end leaving its side to lie flat along the ground
  # behind it, so it reads as yarn at 1x rather than a note beside the
  # bar's music (VKCF3Z, edf2b2c2). It's drawn in the cat's square of 24,
  # so it stands on the cat's ground line. The icon font has no yarn, so its glyph is
  # the round ball with a seam (the tennis ball's).
  yarn = {
    glyph = nerd "f0507";
    console = "o";
    means = "the margin cat's ball of yarn";
    pixels = animals.yarn;
  };
  # The yarn rolling, drawn rolling left as the cat's profiles face: its
  # windings turned one way and then the other, a drawing for each stretch
  # of ground it covers, so it turns as it goes rather than sliding, and
  # its loose end trailing behind it.
  yarnRollingA = {
    glyph = nerd "f0507";
    console = "o";
    means = "the margin cat's ball of yarn";
    pixels = animals.yarnRollingA;
  };
  yarnRollingB = {
    glyph = nerd "f0507";
    console = "o";
    means = "the margin cat's ball of yarn";
    pixels = animals.yarnRollingB;
  };
  # The margin cat's string (Joel, 2026-12-14: "chasing string"), a thing
  # of its own as its yarn is: a thread lying in waves along the ground
  # line with a tassel at its end, the end that leads as it's drawn away,
  # to the left as the cat's profiles face. Wriggling, its waves fall one
  # way and then the other, a drawing for each stretch of ground it
  # covers. The icon font has no string, so its glyph is the sine wave.
  string = {
    glyph = "∿";
    console = "~";
    means = "the margin cat's string";
    pixels = animals.string;
  };
  stringWigglingA = {
    glyph = "∿";
    console = "~";
    means = "the margin cat's string";
    pixels = animals.stringWigglingA;
  };
  stringWigglingB = {
    glyph = "∿";
    console = "~";
    means = "the margin cat's string";
    pixels = animals.stringWigglingB;
  };
  # The margin's puppy, a second animal beside the cat, drawn as it visits
  # the cat (modules/margin-cat/MarginCatPuppy.js); its own answers to the
  # mouse come after the cat peeks in (WCJQSG, d62dc771). Sitting faces him: a flat crown, its ears
  # flaring off it and hanging down to the muzzle either side where the
  # cat's stand in points, and its tail up beside it. It's stockier than the cat,
  # so its poses are held to its own sitting. Its glyph is the dog glyph, its
  # poses sharing it as the cat's share the paw.
  puppySitting = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySitting;
  };
  # A play bow in profile, facing along the ground as the cat's walk does:
  # head low, forelegs flat, rump and tail high, which reads as play.
  puppyBowing = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBowing;
  };
  # Walking in the cat's four strides, so its paws are seen moving as the
  # cat's are: both pairs apart (A), the forelegs gathered (C), both
  # gathered (B), then the forelegs apart again (D), the hind pair stepping
  # a stride behind the fore, and its short tail held up. Its round head
  # and hanging ear, shaded darker than its coat, keep it from reading as
  # the cat.
  puppyWalkingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWalkingA;
  };
  puppyWalkingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWalkingB;
  };
  puppyWalkingC = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWalkingC;
  };
  puppyWalkingD = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWalkingD;
  };
  # The puppy bringing him something: standing as its walk's B, a letter
  # held in its mouth, light against its coat; and up on its hind legs,
  # its forepaws out on the edge before it, asking to be looked at.
  puppyCarrying = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyCarrying;
  };
  puppyPawsUp = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPawsUp;
  };
  # A letter lying on the window's top edge beside the cat, one for each
  # thing that's for Joel (Joel, 2026-12-14, of the letters, the puppy
  # and the corner's things: "i actually like that quite a bit more than
  # what i have now"): an envelope seen flat, its flap a V and its seal in
  # the voice. It lies low, 11 rows on the ground line, so the puppy's
  # forepaws rest on its top edge.
  letter = {
    glyph = nerd "f05f0";
    console = "l";
    means = "something for Joel, lying on the ledge beside the margin's cat";
    pixels = things.letter;
  };
  # The padlock, as locked's is, beside anything typed that stays hidden.
  secret = {
    glyph = nerd "f023";
    console = "%";
    means = "where a secret is typed: a password or a passphrase";
  };
  # Filled, as the clipboard's is, rather than an outline.
  program = {
    glyph = nerd "f08c6";
    console = "a";
    means = "a program, where it has no glyph of its own";
  };
  # The things Bluetooth pairs with, by the kind each says it is, and what's
  # done with them. Headphones and a speaker wear no Bluetooth badge, since
  # Sound shows the wired ones with the same marks and Bluetooth's own list
  # already says how they're joined.
  headphones = {
    glyph = nerd "f02cb";
    console = "h";
    means = "headphones";
    # Two cups on their band, drawn whole so a pair running low is
    # theirs in the margin (pieces/Devices.qml), as is each kind below.
    drawn = drawing [
      "M1.7 5.15 L1.95 4.3 L2.35 3.55 L2.9 2.9 L3.55 2.35 L4.3 1.95 L5.15 1.7 L6 1.6 L6.85"
      "1.7 L7.7 1.95 L8.45 2.35 L9.1 2.9 L9.65 3.55 L10.05 4.3 L10.3 5.15 L10.4 6 L10.35 6.5"
      "L9.4 6.5 L9 6.6 L8.7 6.8 L8.5 7.1 L8.4 7.5 L8.4 11 L8.5 11.4 L8.7 11.7 L9 11.9 L9.4 12"
      "L11 12 L11.4 11.9 L11.7 11.7 L11.9 11.4 L12 11 L12 7.5 L11.95 7.2 L12 6 L11.9 4.85"
      "L11.55 3.7 L11 2.65 L10.25 1.75 L9.35 1 L8.3 0.45 L7.15 0.1 L6 0 L4.85 0.1 L3.7 0.45"
      "L2.65 1 L1.75 1.75 L1 2.65 L0.45 3.7 L0.1 4.85 L0 6 L0.05 7.2 L0 7.5 L0 11 L0.1 11.4"
      "L0.3 11.7 L0.6 11.9 L1 12 L2.6 12 L3 11.9 L3.3 11.7 L3.5 11.4 L3.6 11 L3.6 7.5 L3.5"
      "7.1 L3.3 6.8 L3 6.6 L2.6 6.5 L1.65 6.5 L1.6 6Z"
    ];
  };
  headset = {
    glyph = nerd "f02ce";
    console = "h";
    means = "a headset: headphones with a microphone";
    # The headphones, shorter, a microphone on its boom under one cup.
    drawn = drawing [
      "M1.95 4.3 L2.35 3.55 L2.9 2.9 L3.55 2.35 L4.3 1.95 L5.15 1.7 L6 1.6 L6.85 1.7 L7.7"
      "1.95 L8.45 2.35 L9.1 2.9 L9.65 3.55 L10.05 4.3 L10.3 5.15 L10.35 5.5 L9.4 5.5 L9 5.6"
      "L8.7 5.8 L8.5 6.1 L8.4 6.5 L8.4 9 L8.5 9.4 L8.7 9.7 L9 9.9 L9.4 10 L11 10 L11.4 9.9"
      "L11.7 9.7 L11.9 9.4 L12 9 L12 6 L11.9 4.85 L11.55 3.7 L11 2.65 L10.25 1.75 L9.35 1"
      "L8.3 0.45 L7.15 0.1 L6 0 L4.85 0.1 L3.7 0.45 L2.65 1 L1.75 1.75 L1 2.65 L0.45 3.7 L0.1"
      "4.85 L0 6 L0 9 L0.1 9.4 L0.3 9.7 L0.6 9.9 L1.05 10 L1.05 11.25 L1.1 11.55 L1.25 11.8"
      "L1.5 11.95 L1.8 12 L5 12 L5 10.5 L2.55 10.5 L2.55 10 L3 9.9 L3.3 9.7 L3.5 9.4 L3.6 9"
      "L3.6 6.5 L3.5 6.1 L3.3 5.8 L3 5.6 L2.6 5.5 L1.65 5.5 L1.7 5.15Z M6.3 10.55 L6 10.5"
      "L5.7 10.55 L5.45 10.7 L5.3 10.95 L5.25 11.25 L5.3 11.55 L5.45 11.8 L5.7 11.95 L6 12"
      "L6.3 11.95 L6.55 11.8 L6.7 11.55 L6.75 11.25 L6.7 10.95 L6.55 10.7Z"
    ];
  };
  microphone = {
    glyph = nerd "f036c";
    console = "m";
    means = "a microphone, or anything else sound is heard through";
  };
  speaker = {
    glyph = nerd "f04c3";
    console = "s";
    means = "a speaker, or anything else sound plays through";
    # A cabinet, its cone and its tweeter cut out.
    drawn = drawing [
      "M3 0 L2.45 0.1 L1.95 0.45 L1.6 0.95 L1.5 1.5 L1.5 10.5 L1.6 11.05 L1.95 11.55 L2.45"
      "11.9 L3 12 L9 12 L9.55 11.9 L10.05 11.55 L10.4 11.05 L10.5 10.5 L10.5 1.5 L10.4 0.95"
      "L10.05 0.45 L9.55 0.1 L9 0Z M7 2.75 L6.9 3.15 L6.7 3.45 L6.4 3.65 L6 3.75 L5.6 3.65"
      "L5.3 3.45 L5.1 3.15 L5 2.75 L5.1 2.35 L5.3 2.05 L5.6 1.85 L6 1.75 L6.4 1.85 L6.7 2.05"
      "L6.9 2.35Z M8.5 7.5 L8.3 8.45 L7.75 9.25 L6.95 9.8 L6 10 L5.05 9.8 L4.25 9.25 L3.7"
      "8.45 L3.5 7.5 L3.7 6.55 L4.25 5.75 L5.05 5.2 L6 5 L6.95 5.2 L7.75 5.75 L8.3 6.55Z"
    ];
  };
  mouse = {
    glyph = nerd "f037d";
    console = "m";
    means = "a mouse or a tablet";
    # A mouse from above, its wheel cut out.
    drawn = drawing [
      "M9.45 2.3 L8.65 1.1 L7.45 0.3 L6 0 L4.55 0.3 L3.35 1.1 L2.55 2.3 L2.25 3.75 L2.25 8.25"
      "L2.55 9.7 L3.35 10.9 L4.55 11.7 L6 12 L7.45 11.7 L8.65 10.9 L9.45 9.7 L9.75 8.25 L9.75"
      "3.75Z M6.75 4.25 L6.7 4.55 L6.55 4.8 L6.3 4.95 L6 5 L5.7 4.95 L5.45 4.8 L5.3 4.55"
      "L5.25 4.25 L5.25 2.75 L5.3 2.45 L5.45 2.2 L5.7 2.05 L6 2 L6.3 2.05 L6.55 2.2 L6.7 2.45"
      "L6.75 2.75Z"
    ];
  };
  gamepad = {
    glyph = nerd "f0297";
    console = "g";
    means = "a game controller";
    # A controller held by its grips, its shoulder buttons on top, its
    # pad and two buttons cut out.
    drawn = drawing [
      "M1.45 0.2 L1.3 0.45 L1.25 0.75 L1.25 1.85 L0.75 2.25 L0.2 3.05 L0 4 L0 6 L0.2 6.95"
      "L0.75 7.75 L1 7.95 L0.7 10.45 L0.75 11 L1 11.45 L1.4 11.85 L1.95 12 L2.45 11.95 L2.95"
      "11.7 L3.3 11.3 L3.5 10.8 L3.75 8.5 L8.25 8.5 L8.5 10.8 L8.7 11.3 L9.05 11.7 L9.55"
      "11.95 L10.05 12 L10.6 11.85 L11 11.45 L11.25 11 L11.3 10.45 L11 7.95 L11.25 7.75 L11.8"
      "6.95 L12 6 L12 4 L11.8 3.05 L11.25 2.25 L10.75 1.85 L10.75 0.75 L10.7 0.45 L10.55 0.2"
      "L10.3 0.05 L10 0 L8.5 0 L8.2 0.05 L7.95 0.2 L7.8 0.45 L7.75 0.75 L7.75 1.5 L4.25 1.5"
      "L4.25 0.75 L4.2 0.45 L4.05 0.2 L3.8 0.05 L3.5 0 L2 0 L1.7 0.05Z M10.7 4.5 L10.65 4.8"
      "L10.45 5.05 L10.2 5.25 L9.9 5.3 L9.6 5.25 L9.35 5.05 L9.15 4.8 L9.1 4.5 L9.15 4.2"
      "L9.35 3.95 L9.6 3.75 L9.9 3.7 L10.2 3.75 L10.45 3.95 L10.65 4.2Z M4.6 4.6 L4.6 5.9"
      "L3.95 5.9 L3.95 6.55 L2.65 6.55 L2.65 5.9 L2 5.9 L2 4.6 L2.65 4.6 L2.65 3.95 L3.95"
      "3.95 L3.95 4.6Z M9.25 5.8 L9.3 6.1 L9.25 6.4 L9.05 6.65 L8.8 6.85 L8.5 6.9 L8.2 6.85"
      "L7.95 6.65 L7.75 6.4 L7.7 6.1 L7.75 5.8 L7.95 5.55 L8.2 5.35 L8.5 5.3 L8.8 5.35 L9.05"
      "5.55Z"
    ];
  };
  thermostat = {
    glyph = nerd "f0393";
    console = "t";
    means = "a thermostat, which heats and cools a home to what it's set to";
  };
  television = {
    glyph = nerd "f0502";
    console = "v";
    means = "a television";
  };
  phone = {
    glyph = nerd "f011c";
    console = "t";
    means = "a phone";
    # A phone standing, its screen and its button cut out.
    drawn = drawing [
      "M4 0 L3.45 0.1 L2.95 0.45 L2.6 0.95 L2.5 1.5 L2.5 10.5 L2.6 11.05 L2.95 11.55 L3.45"
      "11.9 L4 12 L8 12 L8.55 11.9 L9.05 11.55 L9.4 11.05 L9.5 10.5 L9.5 1.5 L9.4 0.95 L9.05"
      "0.45 L8.55 0.1 L8 0Z M8 1.75 L8 9.25 L4 9.25 L4 1.75Z M6.65 10.6 L6.6 10.85 L6.45"
      "11.05 L6.25 11.2 L6 11.25 L5.75 11.2 L5.55 11.05 L5.4 10.85 L5.35 10.6 L5.4 10.35"
      "L5.55 10.15 L5.75 10 L6 9.95 L6.25 10 L6.45 10.15 L6.6 10.35Z"
    ];
  };
  computer = {
    glyph = nerd "f0322";
    console = "l";
    means = "a computer: this one, as Machine, or another paired";
    # A tower, its two bays and its light cut out.
    drawn = drawing [
      "M3.5 0 L3.1 0.1 L2.8 0.3 L2.6 0.6 L2.5 1 L2.5 11 L2.6 11.4 L2.8 11.7 L3.1 11.9 L3.5 12"
      "L8.5 12 L8.9 11.9 L9.2 11.7 L9.4 11.4 L9.5 11 L9.5 1 L9.4 0.6 L9.2 0.3 L8.9 0.1 L8.5"
      "0Z M8 2 L8 3.25 L4 3.25 L4 2Z M4 4.5 L8 4.5 L8 5.75 L4 5.75Z M6.85 9.15 L6.9 9.5 L6.85"
      "9.85 L6.65 10.15 L6.35 10.35 L6 10.4 L5.65 10.35 L5.35 10.15 L5.15 9.85 L5.1 9.5 L5.15"
      "9.15 L5.35 8.85 L5.65 8.65 L6 8.6 L6.35 8.65 L6.65 8.85Z"
    ];
  };
  # A cube's outline, a computer boxed up inside this one, rather than a
  # monitor, which is a screen's (VKCF3Z, 2026-11-08); on the console a
  # bracket, the box's side, which no other mark is.
  vm = {
    glyph = nerd "f01a7";
    console = "[";
    means = "a VM: a computer run as a program on this one";
  };
  connect = {
    glyph = nerd "f00b1";
    console = "+";
    means = "connecting to a device, or pairing with it";
  };
  # Bluetooth's own glyph struck through, as bluetoothOff is, since a
  # device let go is one Bluetooth no longer reaches.
  disconnect = {
    glyph = nerd "f033a";
    console = "-";
    means = "letting a connected device go";
  };
  # A tunnel's own pair, so WARP's switch never reads as Bluetooth's
  # (VKCF3Z, 2026-11-08).
  tunnelOn = {
    glyph = nerd "f0318";
    console = "+";
    means = "connecting a tunnel such as WARP";
  };
  tunnelOff = {
    glyph = nerd "f0319";
    console = "-";
    means = "letting a tunnel go";
  };
  password = {
    glyph = nerd "f0306";
    console = "k";
    means = "what a network or a device asks to let it in: a password, an account, a passkey";
  };
  trust = {
    glyph = nerd "f0483";
    console = "t";
    means = "trusting a network: finding others on it, and being found";
  };
  accessPoint = {
    glyph = nerd "f0003";
    console = "a";
    means = "the access points a network is heard from";
    # A point with two waves going out each side, as the Home Network's
    # nodes send, for the margin while something ails it.
    drawn = drawing [
      "M4.5 6A1.5 1.5 0 1 0 7.5 6A1.5 1.5 0 1 0 4.5 6Z"
      "M8.47 3.53A3.5 3.5 0 0 1 8.47 8.47L7.59 7.59A2.25 2.25 0 0 0 7.59 4.41Z"
      "M3.53 3.53A3.5 3.5 0 0 0 3.53 8.47L4.41 7.59A2.25 2.25 0 0 1 4.41 4.41Z"
      "M10 0A10 10 0 0 1 10 12L8.37 12A8.75 8.75 0 0 0 8.37 0Z"
      "M2 0A10 10 0 0 0 2 12L3.63 12A8.75 8.75 0 0 1 3.63 0Z"
    ];
  };
  tunnel = {
    glyph = nerd "f0582";
    console = "v";
    means = "a tunnel to another network, such as a VPN";
    # A tunnel's mouth with its road's lane going in, for the margin while
    # something ails the work network.
    drawn = drawing [
      "M0 12V6A6 6 0 0 1 12 6V12H10.25V6A4.25 4.25 0 0 0 1.75 6V12Z"
      "M5.25 8H6.75V12H5.25Z"
    ];
  };
  signIn = {
    glyph = nerd "f0342";
    console = ">";
    means = "signing in: to a network's page, or to an account";
    # An arrow going in at a door.
    drawn = drawing [
      "M6 0H12V12H6V10.5H10.5V1.5H6Z"
      "M0 5.25H4V6.75H0Z"
      "M4 2.5L7.5 6L4 9.5Z"
    ];
  };
  # What Joel's password managers keep, each entry by its kind, as
  # 1Password sorts its items, so a card never reads as a login. Each is a
  # kind every password manager has, or one of 1Password's own categories;
  # a kind no mark here names wears `entry`. Each one's console stand-in is
  # its own among them, so a list of entries on the console still tells
  # the kinds apart; an identity's mark is `identityCard`, since identity
  # is the glossary's word for who Joel is on a machine.
  passwords = {
    glyph = nerd "f1574";
    console = "J";
    means = "what Joel's password managers keep, and the place holding it";
  };
  login = {
    glyph = nerd "f000b";
    console = "l";
    means = "a login a password manager keeps: an account's name and its password";
  };
  storedPassword = {
    glyph = nerd "f07f5";
    console = "*";
    means = "a password a password manager keeps on its own, with no account's name";
  };
  paymentCard = {
    glyph = nerd "f019b";
    console = "$";
    means = "a payment card a password manager keeps";
  };
  secureNote = {
    glyph = nerd "f11d7";
    console = "n";
    means = "a note a password manager keeps";
  };
  identityCard = {
    glyph = nerd "f0dab";
    console = "I";
    means = "who Joel is, as a password manager keeps it: his name, address and numbers";
  };
  sshKey = {
    glyph = nerd "f030b";
    console = "k";
    means = "an SSH key a password manager keeps";
  };
  apiCredential = {
    glyph = nerd "f109b";
    console = "a";
    means = "a credential for a service's API a password manager keeps";
  };
  # The database with its lock, since the plain database is data's, how
  # much there is, and this is a sign-in kept for one.
  database = {
    glyph = nerd "f0aaa";
    console = "d";
    means = "a database's address and sign-in a password manager keeps";
  };
  server = {
    glyph = nerd "f048b";
    console = "s";
    means = "a server's address and sign-in a password manager keeps";
  };
  router = {
    glyph = nerd "f0469";
    console = "r";
    means = "a wireless router's name and passwords a password manager keeps";
  };
  bankAccount = {
    glyph = nerd "f0070";
    console = "b";
    means = "a bank account a password manager keeps";
  };
  emailAccount = {
    glyph = nerd "f01f1";
    console = "@";
    means = "an email account's servers and sign-in a password manager keeps";
  };
  driversLicence = {
    glyph = nerd "f010b";
    console = "c";
    means = "a driver's licence a password manager keeps";
  };
  outdoorLicence = {
    glyph = nerd "f023a";
    console = "f";
    means = "a hunting or fishing licence a password manager keeps";
  };
  softwareLicence = {
    glyph = nerd "f0fc3";
    console = "Y";
    means = "a program's licence a password manager keeps";
  };
  membership = {
    glyph = nerd "f0e0d";
    console = "m";
    means = "a membership a password manager keeps";
  };
  passport = {
    glyph = nerd "f07e3";
    console = "p";
    means = "a passport a password manager keeps";
  };
  rewardProgram = {
    glyph = nerd "f0e44";
    console = "g";
    means = "a reward program's card a password manager keeps";
  };
  socialSecurityNumber = {
    glyph = nerd "f088f";
    console = "#";
    means = "a social security or social insurance number a password manager keeps";
  };
  medicalRecord = {
    glyph = nerd "f06ef";
    console = "+";
    means = "a medical record a password manager keeps";
  };
  cryptoWallet = {
    glyph = nerd "f0584";
    console = "w";
    means = "a crypto wallet's recovery words and addresses a password manager keeps";
  };
  keptFile = {
    glyph = nerd "f0221";
    console = "Z";
    means = "a file a password manager keeps as an entry of its own";
  };
  entry = {
    glyph = nerd "f0b8d";
    console = "E";
    means = "an entry a password manager keeps of a kind no other mark names";
  };
  # What's inside an entry and holds them: its one-time code, a clock's
  # padlock since it lapses, and the vault its manager keeps it in.
  oneTimeCode = {
    glyph = nerd "f097f";
    console = "t";
    means = "an entry's one-time code, which lapses when its period ends";
  };
  vault = {
    glyph = nerd "f0a6a";
    console = "v";
    means = "where a password manager keeps a set of entries, as 1Password's vaults";
  };
  # A network card, not the cable, since an address is a card's whether it
  # joins through the air or by wire.
  card = {
    glyph = nerd "f08ae";
    console = "n";
    means = "a network card, by its hardware address";
  };
  # A network's signal in four bars, then the same with a padlock for one
  # that asks for a password; the first of each is none heard.
  signal0 = {
    glyph = nerd "f092f";
    console = "0";
    means = "a network heard, its signal no bars";
  };
  signal1 = {
    glyph = nerd "f091f";
    console = "1";
    means = "a network heard, its signal one bar";
  };
  signal2 = {
    glyph = nerd "f0922";
    console = "2";
    means = "a network heard, its signal two bars";
  };
  signal3 = {
    glyph = nerd "f0925";
    console = "3";
    means = "a network heard, its signal three bars";
  };
  signal4 = {
    glyph = nerd "f0928";
    console = "4";
    means = "a network heard, its signal four bars";
  };
  lockedSignal0 = {
    glyph = nerd "f092c";
    console = "0";
    means = "a network with a password, its signal no bars";
  };
  lockedSignal1 = {
    glyph = nerd "f0921";
    console = "1";
    means = "a network with a password, its signal one bar";
  };
  lockedSignal2 = {
    glyph = nerd "f0924";
    console = "2";
    means = "a network with a password, its signal two bars";
  };
  lockedSignal3 = {
    glyph = nerd "f0927";
    console = "3";
    means = "a network with a password, its signal three bars";
  };
  lockedSignal4 = {
    glyph = nerd "f092a";
    console = "4";
    means = "a network with a password, its signal four bars";
  };
  # A display's settings, and turning one off; turning one on wears the
  # display's own glyph, as the radios' do.
  displayOff = {
    glyph = nerd "f0d90";
    console = "_";
    means = "a display turned off, or turning one off";
  };
  scale = {
    glyph = nerd "f06ed";
    console = "+";
    means = "how large a display draws things";
  };
  refresh = {
    glyph = nerd "f095b";
    console = "~";
    means = "how often a display draws itself again";
  };
  variableRefresh = {
    glyph = nerd "f18f2";
    console = "~";
    means = "a display drawing as often as what it shows asks";
  };
  resolution = {
    glyph = nerd "f0a24";
    console = "#";
    means = "how many dots a display draws, across and down";
  };
  rotation = {
    glyph = nerd "f0475";
    console = "r";
    means = "which way up a display is turned";
  };
  newWorkspace = {
    glyph = nerd "f11da";
    console = "+";
    means = "a new workspace, made by moving a window to it";
  };
  # What a notice's program offers on it, and what's done with one.
  reply = {
    glyph = nerd "f045a";
    console = "<";
    means = "replying to a message, from its notice or its row";
  };
  replyAll = {
    glyph = nerd "f045b";
    console = "<";
    means = "replying to everyone a mail went to or was copied to";
  };
  offer = {
    glyph = nerd "f0ce0";
    console = ">";
    means = "doing what a notice's program offers on it";
  };
  read = {
    glyph = nerd "f01ef";
    console = "o";
    means = "marking a notice read";
  };
  unread = {
    glyph = nerd "f0b92";
    console = "*";
    means = "marking a notice unread";
  };
  dismiss = {
    glyph = nerd "f0a91";
    console = "x";
    means = "letting a notice go";
  };
  timed = {
    glyph = nerd "f1862";
    console = "t";
    means = "on for a while, then off by itself";
  };
  # What a copy is, so a link, a path or a number stands out from the text
  # around it; a copy of plain text wears the clipboard's.
  lines = {
    glyph = nerd "f09aa";
    console = "=";
    means = "text of several lines";
  };
  link = {
    glyph = nerd "f0337";
    console = "/";
    means = "a link to somewhere";
  };
  email = {
    glyph = nerd "f01f0";
    console = "@";
    means = "an email address";
  };
  path = {
    glyph = nerd "f0224";
    console = "/";
    means = "a file, or where one is";
  };
  folder = {
    glyph = nerd "f0256";
    console = "/";
    means = "a folder";
  };
  filter = {
    glyph = nerd "f0233";
    console = "v";
    means = "which files a program shows, as it offers them";
  };
  option = {
    glyph = nerd "f1542";
    console = "~";
    means = "a choice a program offers about what it opens or saves";
  };
  order = {
    glyph = nerd "f04ba";
    console = "=";
    means = "the order a folder's files are listed in, and choosing it";
  };
  marked = {
    glyph = nerd "f0e29";
    console = "+";
    means = "a file marked to be opened with others, and opening them";
  };
  recent = {
    glyph = nerd "f02da";
    console = "r";
    means = "what a program had open lately, or what Joel had with someone";
  };
  picture = {
    glyph = nerd "f02e9";
    console = "p";
    means = "a picture";
  };
  document = {
    glyph = nerd "f0219";
    console = "d";
    means = "a document, read as a page";
  };
  book = {
    glyph = nerd "f05da";
    console = "b";
    means = "a document of pages, turned one by one";
  };
  film = {
    glyph = nerd "f0381";
    console = "v";
    means = "a video, and what plays one";
  };
  web = {
    glyph = nerd "f059f";
    console = "w";
    means = "the web, and what browses it";
  };
  chat = {
    glyph = nerd "f0b79";
    console = "c";
    means = "people talking in writing, and where they do";
    # A speech bubble, its tail below at the left, and a dot at its corner
    # saying some of it waits, drawn as the mail's envelope is.
    drawn = drawing [
      "M0 3H7.5V4.5H1.5V9H10.5V5.5H12V10.5H4.5L1.5 12H0Z"
      "M10 0A2 2 0 0 1 10 4A2 2 0 0 1 10 0Z"
    ];
  };
  brush = {
    glyph = nerd "f00e3";
    console = "p";
    means = "painting on a picture, and what edits one";
  };
  # A curve with its handles, as a path is drawn in shapes and paths.
  vector = {
    glyph = nerd "f0559";
    console = "d";
    means = "drawing in shapes and paths, and what draws so";
  };
  # What an answer in the field is about, by what was asked.
  number = {
    glyph = nerd "f03a0";
    console = "#";
    means = "a number, or a sum worked out";
  };
  swatch = {
    glyph = nerd "f14fb";
    console = "#";
    means = "a colour, shown in itself";
  };
  currency = {
    glyph = nerd "f0116";
    console = "$";
    means = "money, from one currency to another";
  };
  date = {
    glyph = nerd "f00ed";
    console = "d";
    means = "a date: today, or the day it is somewhere";
  };
  # A month's page, for the calendar itself, apart from a meeting on it,
  # so the program and what it holds don't wear one mark (VKCF3Z,
  # 2026-11-02).
  calendar = {
    glyph = nerd "f0e17";
    console = "d";
    means = "the calendar, the program holding Joel's meetings";
  };
  # A calendar with a person on it, since a meeting is a day with others.
  meeting = {
    glyph = nerd "f0ed7";
    console = "m";
    means = "a meeting on Joel's calendar";
    # A calendar page on its two rings, its day marked.
    drawn = drawing [
      "M2.5 0H4V2H2.5Z"
      "M8 0H9.5V2H8Z"
      "M0 2H12V12H0Z"
      "M1.5 5H10.5V10.5H1.5Z"
      "M3 6.5H6V9H3Z"
    ];
  };
  # A calendar page with lines on it, for what's written of a meeting.
  meetingDetails = {
    glyph = nerd "f00f5";
    console = "i";
    means = "seeing a meeting's details: when, its call, who's going";
  };
  # A calendar page with a minus, for a meeting taken off everyone's.
  cancelMeeting = {
    glyph = nerd "f0d5c";
    console = "x";
    means = "cancelling a meeting Joel holds, for everyone asked";
  };
  # A calendar page with an arrow onward, for a meeting taken to a later
  # time.
  moveMeeting = {
    glyph = nerd "f1135";
    console = ">";
    means = "moving a meeting to another time, for everyone on it";
  };
  # Answering an invitation, each a calendar marked as the answer is, so
  # the three read as one choice.
  going = {
    glyph = nerd "f00ef";
    console = "y";
    means = "answering a meeting's invitation yes";
  };
  maybeGoing = {
    glyph = nerd "f0692";
    console = "?";
    means = "answering a meeting's invitation maybe";
  };
  notGoing = {
    glyph = nerd "f00f4";
    console = "n";
    means = "answering a meeting's invitation no";
  };
  # Mail, closed as it comes, and the two ways out of the mail that wants
  # Joel: ticked once it's read, and dropped into the archive.
  mail = {
    glyph = nerd "f01ee";
    console = "@";
    means = "mail in Joel's Google account, and the place holding it";
    # A closed envelope, a dot at its corner saying some of it waits.
    drawn = drawing [
      "M0 3H7.5V4.5H1.5V10.5H10.5V5.5H12V12H0Z"
      "M1.5 4.5H3.3L6 6.3L8.7 4.5H10.5L6 7.8Z"
      "M10 0A2 2 0 0 1 10 4A2 2 0 0 1 10 0Z"
    ];
  };
  writeMail = {
    glyph = nerd "f0ee3";
    console = "w";
    means = "writing a new mail to someone, in Mail's own window";
  };
  readMail = {
    glyph = nerd "f0ab1";
    console = "o";
    means = "whether mail is read, the switch that marks it read or unread";
  };
  archive = {
    glyph = nerd "f1259";
    console = "a";
    means = "archiving mail, out of the inbox";
  };
  attachment = {
    glyph = nerd "f03e2";
    console = "&";
    means = "a file attached to a meeting or a mail";
  };
  saveCopy = {
    glyph = nerd "f01da";
    console = "v";
    means = "keeping a copy of a file in Downloads";
  };
  googleDocument = {
    glyph = nerd "f0dc8";
    console = "d";
    means = "a document in Joel's Google account, and Docs, which opens it";
  };
  googleSpreadsheet = {
    glyph = nerd "f09f7";
    console = "s";
    means = "a spreadsheet in Joel's Google account, and Sheets, which opens it";
  };
  googlePresentation = {
    glyph = nerd "f0428";
    console = "p";
    means = "a presentation in Joel's Google account, and Slides, which opens it";
  };
  clock = {
    glyph = nerd "f0150";
    console = "o";
    means = "the time somewhere, and how far it's ahead of here or behind";
  };
  # A server on its network, since the plain server is a password manager's
  # sign-in for one, and this is one the clock asks the time of (VKCF3Z,
  # 2026-11-08).
  timeServer = {
    glyph = nerd "f0631";
    console = "s";
    means = "a server the clock is kept by";
  };
  # An alarm clock, since a timer is a span counted down to a ring, where
  # duration's stopwatch is only how long something takes.
  timer = {
    glyph = nerd "f0020";
    console = "T";
    means = "a timer, counting down to when it rings";
    # The alarm clock the Timers place wears, filled as its neighbours in
    # the margin are, since an outline read lighter and busier beside them:
    # its two bells clear of the face, and the hands, at three o'clock, cut
    # out of it.
    drawn = drawing [
      "M0 2.6A2.6 2.6 0 0 1 2.6 0V2.6Z"
      "M9.4 0A2.6 2.6 0 0 1 12 2.6H9.4Z"
      "M1 7A5 5 0 1 0 11 7A5 5 0 1 0 1 7Z"
      "M5.4 4H6.6V6.4H8.5V7.6H5.4Z"
    ];
  };
  # The filled stopwatch, since duration's outline is only how long
  # something takes, where this one counts up while Joel watches.
  stopwatch = {
    glyph = nerd "f13ab";
    console = "W";
    means = "the stopwatch, counting up from when it was started, with its laps";
  };
  # A flag, as one drops at the end of each stretch (VKCF3Z, 2026-11-08).
  lap = {
    glyph = nerd "f023b";
    console = "L";
    means = "a lap of the stopwatch, and Lap, which marks one";
  };
  zone = {
    glyph = nerd "f01e7";
    console = "z";
    means = "a time zone";
  };
  location = {
    glyph = nerd "f034e";
    console = "@";
    means = "where the laptop is";
  };
  # What's measured, for a measure from one unit to another.
  distance = {
    glyph = nerd "f046d";
    console = "|";
    means = "how long or how far: metres, miles";
  };
  mass = {
    glyph = nerd "f05a1";
    console = "m";
    means = "how heavy: grams, pounds";
  };
  capacity = {
    glyph = nerd "f01ab";
    console = "u";
    means = "how much something holds: litres, cups";
  };
  area = {
    glyph = nerd "f0fe6";
    console = "#";
    means = "how much ground or surface: square metres, acres";
  };
  speed = {
    glyph = nerd "f04c5";
    console = ">";
    means = "how fast: kilometres an hour, knots";
  };
  data = {
    glyph = nerd "f01bc";
    console = "b";
    means = "how much data: bytes, bits";
  };
  duration = {
    glyph = nerd "f051b";
    console = "t";
    means = "how long it takes: seconds, days";
  };
  energy = {
    glyph = nerd "f140b";
    console = "e";
    means = "how much energy: joules, calories";
  };
  pressure = {
    glyph = nerd "f029a";
    console = "p";
    means = "how hard something presses: pascals, bars";
  };
  angle = {
    glyph = nerd "f0937";
    console = "<";
    means = "how wide an angle: degrees, radians";
  };
  temperature = {
    glyph = nerd "f050f";
    console = "c";
    means = "how hot or cold: Celsius, Fahrenheit";
  };
  # What AI spend found and how it stands.
  urgent = {
    glyph = nerd "f0028";
    console = "!";
    means = "wanting Joel now, as a cap reached does";
  };
  trend = {
    glyph = nerd "f012a";
    console = "~";
    means = "something found in how a figure has moved";
  };
  fine = {
    glyph = nerd "f012c";
    console = "v";
    means = "nothing wants a look: all is well, or marked as expected";
  };
  report = {
    glyph = nerd "f0215";
    console = "=";
    means = "a report, to read in full";
  };
  # The weather, by day and by night where the sky looks different.
  sunny = {
    glyph = nerd "f0599";
    console = "o";
    means = "a clear sky by day";
  };
  clearNight = {
    glyph = nerd "f0594";
    console = "c";
    means = "a clear sky by night";
  };
  partlyCloudy = {
    glyph = nerd "f0595";
    console = "o";
    means = "some cloud by day";
  };
  partlyCloudyNight = {
    glyph = nerd "f0f31";
    console = "c";
    means = "some cloud by night";
  };
  cloudy = {
    glyph = nerd "f0590";
    console = "m";
    means = "a sky covered in cloud, or weather unknown";
  };
  fog = {
    glyph = nerd "f0591";
    console = "=";
    means = "fog";
  };
  showers = {
    glyph = nerd "f0f33";
    console = "'";
    means = "a little rain, or showers, by day";
  };
  rain = {
    glyph = nerd "f0597";
    console = "'";
    means = "rain, and the hours it's likely";
  };
  pouring = {
    glyph = nerd "f0596";
    console = "\"";
    means = "heavy rain";
  };
  sleet = {
    glyph = nerd "f067f";
    console = ",";
    means = "rain or drizzle that freezes";
  };
  snow = {
    glyph = nerd "f0598";
    console = "*";
    means = "snow";
  };
  heavySnow = {
    glyph = nerd "f0f36";
    console = "*";
    means = "heavy snow";
  };
  thunder = {
    glyph = nerd "f0593";
    console = "z";
    means = "thunderstorms";
  };
  hail = {
    glyph = nerd "f067e";
    console = "z";
    means = "thunderstorms with hail";
  };
  wind = {
    glyph = nerd "f059d";
    console = "~";
    means = "the wind";
  };
}
