# The marks every surface draws from, looked up by meaning, each with a
# stand-in a console font can draw. The set is pi's, which chose marks the
# monospace font has so columns stay aligned. The theme module's glyphs
# option starts from it (home.nix), and the guide draws from it too, since
# it runs where no account's theme is (../guide/theme.nix). Long because
# it's one table: each mark, its stand-in and what it means, and for one
# drawn in pixels its drawing, or where its drawing is kept.
{ lib }:
let
  # A mark from the icon font by its code point, since an editor may not
  # show one.
  nerd = import ./nerd.nix { inherit lib; };
  # The margin's animals' drawings, each 32 pixels square and in shades,
  # kept in a file of their own for their length.
  animals = import ./animals.nix;
  # The made things that stand in the gap as themselves, drawn as the
  # animals are, in a file of their own beside them.
  things = import ./things.nix;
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
  };
  waiting = {
    glyph = nerd "f116b";
    console = "N";
    means = "notices came and went unseen";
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
  };
  call = {
    glyph = nerd "f03f2";
    console = "T";
    means = "a call is under way, and Calls, what can be done about one";
    # In the gap's corner it's the microphone, its lamp lit, since a call
    # is what hears him.
    pixels = things.microphone;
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
  };
  recording = {
    glyph = nerd "f0ec2";
    console = "R";
    means = "the screen is being recorded";
    # The screen in the gap's corner, as sharing's is: either way what's
    # on it is seen, and the corner stands one screen for both.
    pixels = things.screen;
  };
  # A webcam, unlike the camera that stands for taking a picture, and its
  # console letter K, since C is awake's.
  camera = {
    glyph = nerd "f05a0";
    console = "K";
    means = "a program has a camera open";
    # In the gap's corner, a camera set up on its tripod, its lamp lit.
    pixels = things.camera;
  };
  playing = {
    glyph = nerd "f075a";
    console = "P";
    means = "music is playing";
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
  };
  layer = {
    glyph = nerd "f0328";
    console = "L";
    means = "the keyboard is locked on another layer";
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
  };
  disk = {
    glyph = nerd "f02ca";
    console = "D";
    means = "a disk is short of room, a writer was frozen, or nothing watches it";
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
  };
  spend = {
    glyph = nerd "f01c1";
    console = "$";
    means = "AI spend wants a look: a cap near or reached, a burn, or nothing watching it";
  };
  # A gauge reading low, as a car's fuel does: what's left before the
  # limit, not what it costs.
  tokens = {
    glyph = nerd "f0875";
    console = "T";
    means = "the AI tokens run out soon at this rate, or have run out until they reset";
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
  };
  # The same tray emptied, for For You holding nothing.
  forYouEmpty = {
    glyph = nerd "f1294";
    console = "Y";
    means = "For You holding nothing, now or later";
    # The cat asleep in the empty tray, a z above it (nothingFound's): the
    # margin's cat curled as she sleeps there, in the tray seen from its
    # front, its wall over her paws and her chin on its rim.
    pixels = animals.trayed;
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
  };
  bluetooth = {
    glyph = nerd "f00af";
    console = "B";
    means = "Bluetooth and what's paired by it";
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
  # other empty list. She's the margin's cat herself, in her 32 square and
  # her shades (animals.nix) and at her size there (PixelMark.qml), where
  # these were a stamp of 8 cells in one hue that had no face (Joel,
  # 2026-12-14: "i want to have my kitty cat in higher fidelity pixel
  # art"; and: "we need to spend an insane amount of attention on every
  # pixel of her and of everything else"): the cat he sees over his
  # windows is the one that waits with him where a list is empty.
  nothingFound = {
    glyph = nerd "f02a0";
    console = "?";
    means = "nothing answers what was typed";
    # Reading: sitting, her head bowed and her eyes down on an open book
    # lying before her, its pages rising from the spine and a few lines
    # of words on each.
    pixels = animals.reading;
  };
  nothingHere = {
    glyph = nerd "f011b";
    console = "-";
    means = "a list with nothing in it yet";
    # Sitting, tail curled up beside it, waiting with him: sitting's own
    # drawing.
    pixels = animals.sitting;
  };
  # The margin's cat sitting, facing him, as she does in the launcher's
  # empty places too: 32 pixels square, in which she sits 28 tall, and in eight
  # shades of the voice with a dark outline (animals.nix), since the gap
  # it sits in holds that many of the screen's pixels and more, and a
  # one-bit stamp of 8 cells has no face (Joel, 2026-12-14: "higher
  # fidelity pixel art, and preferly in a few shades"; and of that cat
  # drawn 24 square, a pixel of the screen each: "I want the kitty to look
  # cuter, and details to be better"). Its tail curls up beside it, and it
  # keeps a column clear either side, so a lean never meets its square's
  # edge, and those left of its chest, under its cheek, where a paw reached
  # out that way goes. The paw is its glyph, as every pose's of the
  # margin's cat.
  sitting = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.sitting;
  };
  # The margin's cat stretching, as the screen unlocks, after a yawn or by
  # itself while he reads (2RCBOJ, 0f55b755): a bow, her fore legs flat
  # out along the ground and her chin on them, her chest low, her rump
  # high over hind legs bent at the hock, her tail up and curled forward.
  # She goes into it and comes out of it, never snapped to it (Joel,
  # 2026-12-14: "the current cat will sometimes go into a cat stretch and
  # it looks very unnatural"): from standing her fore paws step out (A),
  # her chest sinks and her arms reach (B), she's down, she pushes a
  # little deeper, eyes shut and claws out (Deep), and rises the way she
  # came. She leans back as she bows, so her head draws back from her
  # paws a pixel a drawing while her hind feet stay where they stood. The
  # paw is its glyph, as curled's, since both are only ever the margin's
  # cat.
  stretching = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.stretching;
  };
  stretchingA = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.stretchingA;
  };
  stretchingB = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.stretchingB;
  };
  stretchingDeep = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.stretchingDeep;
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
  # The margin's cat walking between windows, in profile, her head turned
  # a little toward him so both eyes show. Her walk is eight drawings: the
  # four strides her code steps by (A, C, B, D, in that order) and, after
  # each, the drawing between it and the next, named for it (AOn, COn, BOn
  # and DOn). Each leg takes the eight in turn, planted ahead, drawn under
  # her, pushed behind, then lifted and carried through, the near hind
  # first, the near fore a quarter of the walk behind it and the far pair
  # half a walk off those, as a cat's walk goes. Her legs are three
  # pixels thick, never a line (Joel, 2026-12-14: "diagonal lined legs
  # does not look nice"), and no part of her is carried stiff: she dips
  # as a fore paw lands, her head nods a drawing after, and her tail sways
  # the eight through ("i want more action in each part of her body, i
  # don't want any part of her to look stiff when she is moving"). This
  # replaces the walk whose body held still while one pair of feet
  # stepped (2RCBOJ, ee5a4b12), which read as stiff once she was drawn
  # this large.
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
  walkingAOn = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.walkingAOn;
  };
  walkingBOn = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.walkingBOn;
  };
  walkingCOn = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.walkingCOn;
  };
  walkingDOn = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.walkingDOn;
  };
  # The margin's cat standing, all four paws under her, as she turns her
  # head, thinks or settles before she sits: drawn where her code holds
  # the stride she stands in (B), so a stop is a stand and not a stride
  # frozen.
  standing = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.standing;
  };
  # The margin's cat half turned, between facing Joel as she sits and in
  # profile as she stands or crouches: sat on her haunches still, her
  # chest up over straight fore legs, her head wider than in profile and
  # narrower than facing him, both eyes whole, her tail half lifted. She's
  # drawn so for a moment as she gets up and as she sits down, so neither
  # is snapped to (Joel, 2026-12-14: "ensure every frame transition looks
  # beautiful").
  halfTurned = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.halfTurned;
  };
  # The margin's cat sat facing him with her tail swung behind her, in the
  # middle of her square: what she's drawn as for a moment between sitting
  # turned one way and turned the other, so her tail is carried round her
  # rather than jumping from one side to the other, and she shifts over in
  # two short steps rather than one (Joel, 2026-12-14: "I want to make sure
  # that things don't ever just pop into view"; 2026-12-15: "i want to make
  # sure all motions are smooth and look right").
  turnedAbout = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.turnedAbout;
  };
  # The margin's cat at a run, a gallop in four drawings (Joel, 2026-12-14:
  # "dashing around", "chasing string"), only for what it chases: gathered,
  # its back arched and its feet bunched under it (A); launched, its hind
  # feet pushing off, its chest rising, its forelegs reaching and its tail
  # streaming behind (B); in flight, stretched out fore and aft (C); and
  # landed, its forefeet planted, its head low, its rump and tail thrown
  # up and its hind legs still tucked under it (D). Its body rises, tips
  # and falls across the four, as a gallop's does and a walk's must not,
  # so they're its own poses rather than strides of the walk, each
  # covering a bound of ground; and it's her whole trunk that tips, as
  # deep in flight as it is standing (Joel, 2026-12-14: "the cat's
  # geometry is off, like it is getting squished down"). Her head keeps
  # near level through the four, her ears' tips within two rows from one
  # to the next, as a running cat's does: launched she's low over her
  # push, and in flight she holds her head up over her reach, where it
  # fell six rows between the two ("ensure every frame transition looks
  # beautiful"). Each is drawn whole inside its square.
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
  # side: the first of a leap's three drawings, her trunk tipped nose up,
  # her forelegs reaching ahead and her hind legs trailing where they
  # pushed off, her tail streaming behind, so a leap never reads as a
  # stride or a climb (Joel, 2026-11-13: "when crossing across gaps
  # between windows, the kitty should jump"). She keeps walking's head
  # and her whole trunk, as deep as it is standing: drawn long and flat
  # she read as pressed down rather than risen (Joel, 2026-12-14: "the
  # cat's jump looks very low and also seems like the cat's geometry is
  # off, like it is getting squished down"). And she's drawn low in her
  # square, eight rows clear over her ears, so there's room over her to
  # rise in a gap no deeper than she is tall.
  leaping = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.leaping;
  };
  # A leap's top: level, her forelegs reaching ahead and her hind legs
  # folded under her, her eyes open on where she'll land, between the
  # tip up of the rise and the tip down of the fall, as a leap's top is
  # drawn in five beats (RSCH-20261113-24R2QV, finding 3).
  tucked = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.tucked;
  };
  # A leap's fall, and every drop and fall to a floor: her trunk tipped
  # nose down, her forelegs reaching down for the ground ahead, her hind
  # legs and tail trailing up behind, so the way down reads apart from
  # the way up.
  falling = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.falling;
  };
  # The sitting cat batting, its left fore paw off the ground and joined to
  # it at its shoulder in each, so it's its own leg that swings (Joel,
  # 2026-12-15: "the batting does not look like her paw is attached to
  # her"): batting, the paw up beside its cheek on the side away from its
  # tail; battingMid, half way down; battingLeft, out low from its chest,
  # which is also how it bats its yarn; and battingRight, its right fore
  # paw up beside its other cheek, for a swat toward its tail.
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
  battingMid = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.battingMid;
  };
  battingRight = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.battingRight;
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
  # Shaking a fall off on her feet, in profile as she landed, the two a
  # shake goes between (Joel, 2026-12-15: "the self cleaning looks
  # bizarre", which the one washing drawing she froze in after a fall
  # still was): her stand, her eyes shut, her head and ears tossed toward
  # her shoulder in one and away in the other, her tail whipped to the
  # other side of each and the fur along her back stood up in tufts that
  # change places. Her feet stay where they are.
  shakingA = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.shakingA;
  };
  shakingB = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.shakingB;
  };
  # Crouched to pounce: ears up and eye forward, paws flat, rump raised
  # behind, unlike stretching, whose head is down; three rows down from
  # standing, a gathering rather than a flattening. Its tail is a short
  # tip over its rump, inside its outline: one drawn out behind it poked
  # past a mark's ink as a stray pixel when it perched on one (VKCF3Z,
  # f355f9f4).
  pouncing = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.pouncing;
  };
  # Head first over the end of a window's top and down its side, in six
  # drawings, her body bent over its corner in each so no drawing of her
  # level or upright is ever swung a quarter turn there (Joel, 2026-12-15:
  # "i do fine her wrapping around window corners looking stupid"). Each is
  # drawn against the corner, the window to its lower right, and
  # modules/margin-cat/MarginCatPosed.js's ROUNDS says where in its square
  # the corner is, each a step on from the one before so she's never seen
  # to jump between two (Joel, 2026-12-16: "the corners are better, but
  # not good enough"). A: crouched at the end, a fore paw let down past
  # it. B: her head tipped a third of the way down past it and her fore
  # paws on the side under her chin. C: her head down past the top and a
  # fore leg down the side. D: her fore half down the side, her back bent
  # over the corner, her hind paws still on the top. E: her rump come to
  # the corner and tipping over it, one hind paw on the top. F: all of her
  # down the side but the hind paw still hooked on the top. Turned over
  # its diagonal each is the same corner come up over, her head first onto
  # the top.
  roundingA = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.roundingA;
  };
  roundingB = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.roundingB;
  };
  roundingC = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.roundingC;
  };
  roundingD = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.roundingD;
  };
  roundingE = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.roundingE;
  };
  roundingF = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.roundingF;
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
  # Her eye on what lies by her paws, her yarn or a butterfly come down (Joel,
  # 2026-12-14: "action in every part of her body"): sitting's body and tail,
  # or tailSwish's in the second, so she never shifts and her tail's tip
  # twitches as she stares; her face turned toward it and down, her near eye
  # a pixel over and her far eye, nose and mouth two, each a row lower, where
  # she stared straight out at Joel past the thing she was about to bat.
  eyeing = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.eyeing;
  };
  eyeingSwish = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.eyeingSwish;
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
  # pixel and eyes shut, its left fore paw off the ground and under its
  # mouth, joined to it at its side.
  lookingAbout = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.lookingAbout;
  };
  # The same glance the other way, her eyes and nose a pixel toward her
  # tail: at what comes along the ledge from that side, her puppy with a
  # letter.
  lookingOver = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.lookingOver;
  };
  grooming = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.grooming;
  };
  # More of the sitting cat's own doings (Joel, 2026-12-14: "licking
  # herself, scratching"), its body and tail still sitting's, and the limb
  # it lifts off the ground and joined to it in each (Joel, 2026-12-15:
  # "the self cleaning looks bizarre"): pawRaised, its left fore paw up in
  # front of its chest, which every one of these is gone into and come out
  # of by; licking, its head a pixel lower than grooming's and its tongue
  # out on the paw; washing, its head lower again and the paw drawn over
  # its eye, and washingUp, the paw at the top of that stroke, by its ear;
  # scratching, its left hind leg brought up its side to its cheek, high
  # (A) and a stroke lower (B), its head tipped into it and its eyes shut
  # in pleasure, and hindRaised, that leg half way up, its head still up
  # and its eyes open, which a scratch is gone into and come out of by;
  # and yawning, its eyes shut and its mouth wide.
  pawRaised = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.pawRaised;
  };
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
  washingUp = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.washingUp;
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
  hindRaised = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.hindRaised;
  };
  yawning = {
    glyph = nerd "f03e9";
    console = "m";
    means = "the margin's cat, in one of its own poses";
    pixels = animals.yawning;
  };
  # The margin cat's ball of yarn, a thing of its own rather than the cat:
  # a ball fourteen pixels across on the ground line, in the middle of its
  # square, lit from its upper left, wound in strands a pixel or so wide,
  # light and dark by turns: a bundle of them across its middle, pinched
  # where a cap of them wound another way lies over it each side, so it
  # reads as wound yarn at 1x. Its windings were broad bands with a belt
  # through them (Joel, 2026-12-16: "the yarn ball itself looks too much
  # like a soccer ball"). It's drawn at the cat's size, a pixel of its a pixel of
  # hers, under half her height as she sits, and stands on her ground
  # line (Joel, 2026-12-14: "we need to spend an insane amount of
  # attention on every pixel of her and of everything else"). No loose
  # end is drawn on it: the thread it pays out is yarnThread's, laid by
  # the shell from where it came to where it is (Joel, 2026-12-14:
  # "having a trailing string that stsays the same length makes no
  # sense"). The icon font has no yarn, so its glyph is the round ball
  # with a seam (the tennis ball's).
  yarn = {
    glyph = nerd "f0507";
    console = "o";
    means = "the margin cat's ball of yarn";
    pixels = animals.yarn;
  };
  # The yarn an eighth of a turn on from `yarn`, a quarter and three
  # eighths: its windings turned about its middle as a wheel's spokes
  # are, its light and shade staying where the lamp puts them, a drawing
  # for each stretch of ground it's on, so it turns as it goes rather
  # than sliding and lies as it stopped. Four are a half turn, which is
  # the whole of it, since its windings look the same turned end for end.
  # At each eighth every strand is level, upright or on a clean diagonal,
  # so none of them crawls as it turns.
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
  yarnRollingC = {
    glyph = nerd "f0507";
    console = "o";
    means = "the margin cat's ball of yarn";
    pixels = animals.yarnRollingC;
  };
  # A square's length of the yarn's thread lying slack along the ground
  # line, the same at both ends, so squares of it laid end to end are one
  # thread: the shell lays them from the edge the ball came out from to
  # the ball, so the thread is as long as the ball has rolled and winds
  # back up as it rolls back.
  yarnThread = {
    glyph = nerd "f0507";
    console = "o";
    means = "the margin cat's ball of yarn";
    pixels = animals.yarnThread;
  };
  # The ball as it unwinds, eleven pixels across, eight and five, turned
  # an eighth on each time: it pays its thread out as it falls, so it's
  # smaller the further it's gone (Joel, 2026-12-16: "it should unravel
  # and disappear off the edge of the window down to the bottom of the
  # screen where it disappears").
  yarnUnwindingA = {
    glyph = nerd "f0507";
    console = "o";
    means = "the margin cat's ball of yarn";
    pixels = animals.yarnUnwindingA;
  };
  yarnUnwindingB = {
    glyph = nerd "f0507";
    console = "o";
    means = "the margin cat's ball of yarn";
    pixels = animals.yarnUnwindingB;
  };
  yarnUnwindingC = {
    glyph = nerd "f0507";
    console = "o";
    means = "the margin cat's ball of yarn";
    pixels = animals.yarnUnwindingC;
  };
  # The margin cat's butterfly, a thing of its own as its yarn is, which
  # she runs after and never catches (Joel, 2026-12-14: "chasing
  # string"; and of the string that was drawn for it, a line lying in
  # waves: "there was also something that looked like a snake or
  # something? not a fan of that"). Perched, it's seen side on as she is,
  # facing left, its wings shut upright over its back as a butterfly holds
  # them and a beetle can't: a tall forewing with a spot, the hindwing's
  # lobe behind and below it, a thin body under them, its feelers out
  # ahead (Joel, 2026-12-15: "the butterflies resting state look like a
  # beetle"; 2026-12-16, of it seen from above with its wings spread on
  # the ground: "it often still reminds me of a beetle"). Pale against
  # her, thirteen pixels tall, under half her height.
  butterfly = {
    glyph = nerd "f1589";
    console = "%";
    means = "the margin cat's butterfly";
    pixels = animals.butterfly;
  };
  # Perched still, its wings parted a little, the far one showing behind
  # the near: the shell shows it a moment between longer holds of
  # `butterfly`, as one perched fans its wings.
  butterflyFanned = {
    glyph = nerd "f1589";
    console = "%";
    means = "the margin cat's butterfly";
    pixels = animals.butterflyFanned;
  };
  # Flying, it's seen from behind, where its four wings show: the upper
  # pair wide, the lower small, the notch between them that a butterfly
  # is known by, each wing spotted, its body thin and the darkest. Spread
  # flat here, fifteen pixels across; half up in `butterflyHalf`; and up
  # over its back in `butterflyUp`. The shell plays up, half, spread and
  # half by turns and lifts it off the ground line, so spread it's never
  # on the ground.
  butterflyOpen = {
    glyph = nerd "f1589";
    console = "%";
    means = "the margin cat's butterfly";
    pixels = animals.butterflyOpen;
  };
  butterflyHalf = {
    glyph = nerd "f1589";
    console = "%";
    means = "the margin cat's butterfly";
    pixels = animals.butterflyHalf;
  };
  butterflyUp = {
    glyph = nerd "f1589";
    console = "%";
    means = "the margin cat's butterfly";
    pixels = animals.butterflyUp;
  };
  # The margin's puppy, a second animal beside the cat, drawn as it visits
  # the cat (modules/margin-cat/MarginCatPuppy.js); its own answers to the
  # mouse come after the cat peeks in (WCJQSG, d62dc771). Sitting faces him
  # square on, at the cat's size and in her shades: a round crown, a blaze
  # down the middle of its brow, a pale muzzle and a dark nose, its ears
  # hanging down to the muzzle either side where the cat's stand in
  # points. It's stockier than the cat, so its poses are held to its own
  # sit, three quarters round (checks.nix). Its glyph is the dog glyph, its
  # poses sharing it as the cat's share the paw.
  # Sat, it's on its haunches (Joel, 2026-12-17 23:10Z: "the puppy currently has
  # way less care and attention than the kitty in so many ways, timing, sizing,
  # animation quality"): they're out either side of its chest, 21 columns where its
  # stand square on is 15, its hind paws beside its fore paws and its tail a knob up
  # on its far haunch. Every sit of its has that body and its top on row 9, facing
  # or three quarters round, so sat it's as lit as stood and no sit is another
  # size; it sat on its stand's body, a head on a post, at 81 to 90% of its stand,
  # its tops on rows 9, 11 and 12. Facing, its head is a row taller in the crown
  # and a row of chest shows under its chin.
  puppySitting = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySitting;
  };
  # Its play bow to the cat, in profile, facing along the ground as the
  # cat's walk does, at her size: its fore legs out flat ahead of it, its
  # chest down, its rump and tail high, its head up off its paws with an
  # ear lifted and its eyes on her, which reads as play.
  puppyPlayBowing = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPlayBowing;
  };
  # Life in his visit to her (Joel, 2026-12-15 19:39Z: "i want more attention on the
  # dog"), so he's never one drawing held: his play bow with his tail swung over his
  # back, to wag between the two; sat side on with his tail swung up off the ground,
  # the same; and turning about on the spot, his rump swung round so his trunk is
  # short and his tail stands up behind his head, drawn facing each way in turn.
  puppyPlayBowingWag = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPlayBowingWag;
  };
  puppySettlingWag = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySettlingWag;
  };
  puppyTurning = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyTurning;
  };
  # Waiting beside a letter while somebody waits on his answer, sat at ease as a dog sits
  # and waits (Joel, 2026-12-14, of the paws-up pose: "it looks weird. i want something
  # cuter and less awkward looking"): the first of it drawn at the cat's size and in her
  # shades, its head turned a little toward the letter, a blaze down its brow, a pale
  # muzzle, its ears hanging and its tail up behind it.
  puppyWaiting = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWaiting;
  };
  # The puppy's trot at the cat's size and in her shades, which it visits the cat in
  # and brings the letters in (Joel, 2026-12-14, of its old walk, four drawings on
  # legs a pixel thick: "the puppy while walking looks like shit"): eight drawings a
  # stride, in the order they're shown, each fore leg going
  # with the hind leg across from it, its trunk dipping as a pair lands, its head
  # nodding and its ear flopping after, and its tail wagging. Its nose stays at one
  # column through all eight, so what it carries is set down where it was carried to.
  puppyTrottingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyTrottingA;
  };
  puppyTrottingAOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyTrottingAOn;
  };
  puppyTrottingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyTrottingB;
  };
  puppyTrottingBOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyTrottingBOn;
  };
  puppyTrottingC = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyTrottingC;
  };
  puppyTrottingCOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyTrottingCOn;
  };
  puppyTrottingD = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyTrottingD;
  };
  puppyTrottingDOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyTrottingDOn;
  };
  # The same trot carrying, and no letter drawn in it (Joel, 2026-12-14 19:46Z, of a
  # small envelope in its mouth that became the full letter once set down: "I don't
  # like how its size changees though, the letter should remain the same size"): the
  # letter is the ledge's own drawing (things.nix), one size from the moment it's
  # seen, laid OVER the puppy so none of it is hidden (Joel, 2026-12-16 16:33Z: "he
  # holds a letter smaller than the ones that are put down"; under it its end was
  # hidden). Its head is up three rows, so the letter hangs clear of the ledge, its top
  # edge the line of its mouth, its nose over it and the paper before its chest. The
  # letter's ink's top right pixel goes at its mouth: column 10 of the
  # drawing's 32 in every one, row 18, and row 19 in AOn and COn, where its trunk dips.
  # The letter rides that dip and nothing else, so it never swings loose of the jaw.
  puppyCarryingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyCarryingA;
  };
  puppyCarryingAOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyCarryingAOn;
  };
  puppyCarryingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyCarryingB;
  };
  puppyCarryingBOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyCarryingBOn;
  };
  puppyCarryingC = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyCarryingC;
  };
  puppyCarryingCOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyCarryingCOn;
  };
  puppyCarryingD = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyCarryingD;
  };
  puppyCarryingDOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyCarryingDOn;
  };
  # Square to him between facing one way and the other while it carries, its head up
  # and its tail behind, its top ink the veers' either side of it (row 7), so he doesn't
  # dip as he turns. Here too the letter is laid OVER it, the middle of its top edge at
  # column 16, row 19, right under its chin: from the front its chest is behind what it
  # holds.
  puppyCarryingFacing = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyCarryingFacing;
  };
  # Square to him between facing one way and the other with nothing on him: stood, as
  # the two above are, his head where puppyVeering has it either side (its top on row
  # 11) and his tail's end by his flank. He turned through his sit square on
  # (puppyWaiting), two rows taller and his haunches out: a bob down and up in 13 frames
  # (Joel, 2026-12-17 23:10Z: "way less care and attention than the kitty in so many
  # ways, timing, sizing, animation quality").
  puppyFacing = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyFacing;
  };
  # Setting the letter down, stopped on all four paws: its head a row lower, the
  # mouth at column 10, row 19 (A), then at row 21, where a letter's top edge is
  # when it lies on the ledge (B). Picking one up is B and then A.
  puppyLoweringA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyLoweringA;
  };
  puppyLoweringB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyLoweringB;
  };
  # Stopped out of its trot, all four paws under it and its mouth shut: what a trot
  # ends on, rather than a stride held.
  puppyStanding = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyStanding;
  };
  # From standing down to its nose-push, so neither is swapped for the other: its
  # head two rows lower a drawing and a column back, its fore paws sliding out (A),
  # its chest following and its eyes on the letter (B), its fore legs flat (C), and
  # then puppyNosingA.
  puppyCrouchingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyCrouchingA;
  };
  puppyCrouchingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyCrouchingB;
  };
  puppyCrouchingC = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyCrouchingC;
  };
  # Alive while it sits and waits: its tail swung in and up (Wag), and its ears
  # lifted a row with it (Perked), each puppyWaiting but for that.
  puppyWaitingWag = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWaitingWag;
  };
  puppyWaitingPerked = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWaitingPerked;
  };
  # Tucking a letter under the pile: its chest down behind it and its rump up (A),
  # then its nose pushed on to where its trot carried it (B).
  puppyNosingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyNosingA;
  };
  puppyNosingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyNosingB;
  };
  # Sat with nothing in its jaws, three quarters round: puppyOffering with its jaws
  # shut, on its top's row, and so each of its own (Breath, Flicked, Lidded, Shut,
  # Wag). It was a half-sit three rows lower, its head still along the ledge, and
  # the puppy by her was held in it as its sit, a smaller dog than the one that
  # offers a letter.
  puppySettling = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySettling;
  };
  # The puppy's mailbag (Joel, 2026-12-15 19:39Z: "i also think he should have like a
  # mailbag and follow after the kitty when I move windows"): a canvas bag, shut, its flap
  # dipping to a cream clasp and its lowest row the darker canvas, a base under it. It's ONE
  # drawing, 20 pixels by 12, the same pixels laid on the ledge here, at columns 5 to 24 of
  # its square, and in every drawing he has it in (Joel, 2026-12-17 23:10Z: "Even his bag
  # changes sizes when it is on or off him"). It's bigger than a letter's 18 by 11 both ways
  # (2026-12-16 06:19Z: "the mailbag is smaller than the letters"), so a letter stood behind
  # it is hidden, and its lip is its near edge at column 5. No letters stand in its mouth:
  # they were five rows that came and went as he took it up, and the pile beside it says
  # what it holds. It's canvas (the shades `%` and `&`) and not his coat's colour. The icon
  # font's glyph for it is the bag.
  mailbag = {
    glyph = nerd "f0e10";
    console = "b";
    means = "the margin's puppy's mailbag, set down on the ledge";
    pixels = animals.mailbag;
  };
  # His trot with his bag on: the trot's eight drawings, each with the bag across his back
  # at columns 12 to 31 of his square, eight of its rows over his back's line and four
  # lapping his trunk, and a girth two pixels wide from its foot down his barrel, so he's a
  # dog with a big pack on, his chest, belly and four legs whole under it and his head and
  # ear before it, and not a box with a head (Joel, 2026-12-16 19:24Z: "the bag on his
  # back doesn't look great"). It's on his near side wherever it's by him, so all of it past
  # his head is in sight and his tail is behind it, its tip up over the bag only as he
  # wags: on the bag's face his tail read as a badge, and the bag as a smaller one than it
  # lies (2026-12-17 23:10Z: "Even his bag changes sizes when it is on or off him"). It
  # lags his stride: where his trunk dips a row (AOn, COn) it stays up, and it comes down a row the drawing after (BOn, DOn). He comes and goes in
  # these, so the bag is never seen to appear (Joel, 2026-12-14: "things don't ever just pop
  # into view, I want them to be brought in").
  puppyPostingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingA;
  };
  puppyPostingAOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingAOn;
  };
  puppyPostingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingB;
  };
  puppyPostingBOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingBOn;
  };
  puppyPostingC = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingC;
  };
  puppyPostingCOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingCOn;
  };
  puppyPostingD = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingD;
  };
  puppyPostingDOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingDOn;
  };
  # Turning about with his bag on, stood square on to him as puppyWaiting is, the bag whole
  # behind him at the columns he wears it side on (12 to 31) and seen where he isn't, so it
  # stays where it is as he turns under it: its top is the veers' either side of it, row 10,
  # so he neither dips nor loses his bag as he turns.
  puppyPostingAbout = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingAbout;
  };
  # Taking his bag up and setting it down, between the bag laid on the ledge and his sit
  # with it on (puppyPostingSat). He stands over where it lies, his column 12 on its near
  # edge, and it's on his near side, every pixel of it before him: in A his head is low
  # past its near end and his back and tail show over its top. His near foreleg stands on
  # the ledge before its near edge (columns 7 to 11), braced forward from his chest where
  # his head is up (B), so he's a dog stood half behind his bag, reaching into it, and
  # not a head on a box; no paw is up on it (Joel, 2026-12-14 16:52Z, of two paws up on
  # a letter: "it looks weird"). Under him it was a sliver
  # past his rump, and so a smaller bag than the one he'd laid (the same words of
  # Joel's as the trot's). It goes on by way of his sit, so it's never hidden
  # behind him and then on his back in one drawing (Joel, 2026-12-17 23:10Z: "way less
  # care and attention than the kitty"; a drawing with it half way up his far side did
  # that): sat with it on, the bag lies where it's laid, so he sits down against it and
  # gets up wearing it. Setting it down is the same way back. Squatting and Settling are
  # his squat and his half-sit with nothing on him, over the bag where it lies: his
  # squat's own drawing, and puppyPostingSittingDown's with the bag not yet come up off
  # the ledge.
  puppyShoulderingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyShoulderingA;
  };
  puppyShoulderingSettling = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyShoulderingSettling;
  };
  puppyShoulderingSquatting = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyShoulderingSquatting;
  };
  # Coming in with the letter somebody waits on already in his jaws and his pack on:
  # puppyCarrying's eight strides, head, jaws and the letter's place as there (column
  # 10, row 18, and row 19 in AOn and COn), with his pack on as in the puppyPosting
  # stride of the same name. No letter is drawn in them: it's the ledge's, laid under
  # him.
  puppyBearingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingA;
  };
  puppyBearingAOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingAOn;
  };
  puppyBearingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingB;
  };
  puppyBearingBOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingBOn;
  };
  puppyBearingC = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingC;
  };
  puppyBearingCOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingCOn;
  };
  puppyBearingD = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingD;
  };
  puppyBearingDOn = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingDOn;
  };
  # Getting his bag off with his mouth full: stood as he carries (puppyCarryingB's head
  # and jaws, the letter at column 10, row 18), in B the bag lies as it's laid, at columns
  # 12 to 31 of his square and whole before him, so it's the one bag as he steps off.
  # It comes off by way of his sit, as it goes on: with the letter held, Settling is
  # puppyBearingSittingDown's with the bag lying as it's laid, the letter's top edge on
  # row 20 ending at column 9, and Squatting is this head and these jaws on his bare
  # squat, the letter where B has it.
  puppyUnslingingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyUnslingingB;
  };
  puppyUnslingingSettling = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyUnslingingSettling;
  };
  puppyUnslingingSquatting = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyUnslingingSquatting;
  };
  # Turning about with both: square to him between a stride one way and a stride the
  # other, puppyCarryingFacing's head and jaws, his top ink the veers' either side of
  # it (row 7), and the letter laid OVER him where that one has it (the middle of its
  # top edge at column 16, row 19), right under his chin. The bag is whole behind him at
  # the columns he wears it, its far end seen past his head and clear of the letter, so
  # neither is lost as he turns.
  puppyBearingAbout = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingAbout;
  };
  # His gallop with a letter held and his pack on, for a far way in with somebody
  # waiting: puppyBolting's legs, pack, ear and tail under puppyBearingA's head, which
  # goes as puppyBolting's does, so the letter's place is the carry's (column 10, row
  # 18) in D and in B, a row higher in A (row 17) and a row lower in C (row 19).
  puppyRushingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyRushingA;
  };
  puppyRushingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyRushingB;
  };
  puppyRushingC = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyRushingC;
  };
  puppyRushingD = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyRushingD;
  };
  # His canter with a letter held: puppyBoltingUpright under puppyBearingA's head, the
  # letter's place the carry's (column 10, row 18).
  puppyRushingUpright = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyRushingUpright;
  };
  # Sat up offering a letter to Joel, for what waits on him (Joel, 2026-12-15 19:39Z:
  # "he just starees at me"): his three-quarter sit, never square on, his head up as he
  # carries, a row down and two columns in over his chest, his jaws a row apart for
  # the letter, on the haunches puppySitting has. Wag is the same but for his tail,
  # swung in and up.
  puppyOffering = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyOffering;
  };
  puppyOfferingWag = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyOfferingWag;
  };
  # Alive at rest with his bag off (Joel, 2026-12-15 19:39Z: "he just starees at me";
  # 2026-12-16 19:24Z: "he still needs a lot of refinement"), each his sit but for the
  # one thing named. A blink: his lids half down, the glint a row lower (Lidded), then
  # his eyes shut to a line (Shut). A breath: his head and shoulders a row up and his
  # chest a row taller under them, his seat and paws where they were (Breath). Front
  # on, his head canted, its left side a row up and its right a row down (Tilted).
  # Lying, he dozes with the same lids (puppyLyingLidded, puppyLyingShut), and he goes
  # from his sit straight down to lying and back without standing: his head lower and
  # his fore paws slid out under it (puppySlidingA), then his chest nearly on the ledge
  # and one fore paw out along it (puppySlidingB).
  # An ear's twitch: it lifts at its root as both do in puppyWaitingPerked, a row up, a
  # cell wider and two rows shorter, his near ear side on (Flicked) and one ear front
  # on with the other hanging (Cocked).
  puppyLyingLidded = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyLyingLidded;
  };
  puppyLyingShut = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyLyingShut;
  };
  puppyOfferingBreath = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyOfferingBreath;
  };
  puppyOfferingFlicked = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyOfferingFlicked;
  };
  puppyOfferingLidded = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyOfferingLidded;
  };
  puppyOfferingShut = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyOfferingShut;
  };
  puppySettlingBreath = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySettlingBreath;
  };
  puppySettlingFlicked = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySettlingFlicked;
  };
  puppySettlingLidded = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySettlingLidded;
  };
  puppySettlingShut = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySettlingShut;
  };
  puppySlidingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySlidingA;
  };
  puppySlidingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySlidingB;
  };
  puppyWaitingBreath = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWaitingBreath;
  };
  puppyWaitingCocked = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWaitingCocked;
  };
  puppyWaitingLidded = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWaitingLidded;
  };
  puppyWaitingShut = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWaitingShut;
  };
  puppyWaitingTilted = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWaitingTilted;
  };
  # Things of his own to do while he waits (Joel, 2026-12-15 19:39Z: "i want more
  # attention on the dog"), each side on or three quarters round: looking up at her
  # on the window above, his nose over his eyes, his crown a row under his sit's as
  # his head tips back; lying with his chin on his forepaws; and scratching his ear,
  # eyes shut, his near haunch down and his far hind paw up to it, a row lower in B.
  puppyLookingUp = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyLookingUp;
  };
  puppyLying = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyLying;
  };
  puppyScratchingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyScratchingA;
  };
  puppyScratchingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyScratchingB;
  };
  # His gallop with his pack on, for a long way after her (Joel, 2026-12-15 19:39Z:
  # "follow after the kitty when I move windows"), all of him moving in each drawing as
  # all of her does (2026-12-17 23:10Z: "way less care and attention than the kitty"):
  # it was puppyPostingA over four pairs of legs. A pushes off his hind legs, his head a
  # row up and his ear swung back; B is stretched out, his trunk and pack a row lower,
  # his head level and his ear streaming flat; C lands on his forelegs, his head a row
  # down and his ear thrown up; D gathers all four under him, his back arched and his
  # pack a row up on it. His pack is the one bag, moved and never redrawn.
  puppyBoltingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBoltingA;
  };
  puppyBoltingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBoltingB;
  };
  puppyBoltingC = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBoltingC;
  };
  puppyBoltingD = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBoltingD;
  };
  # His canter's one drawing of its own, for the paces between his trot and his gallop
  # (Joel, 2026-12-16 19:24Z: "not racing across the screen"): his gallop's D, A and C
  # with this for B, where he's upright with his trunk and pack level and reaches 22
  # columns paw to paw where B flat out reaches 27, his head level and his ear swung back.
  # His leg is six rows, too short to hold a foot down through a drawing at that pace.
  puppyBoltingUpright = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBoltingUpright;
  };
  # Drawings between his others, so none is swapped for the next (Joel, 2026-12-16
  # 06:19Z: "the puppy needs more attention on the quality of its animations and
  # natural flow of what it does"). Stood out of a trot his tail goes the other way
  # once before it's still: plain, with his bag on, and with his bag and a letter
  # (at column 10, row 18, as a stride has it).
  puppyStandingWag = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyStandingWag;
  };
  puppyPostingWag = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingWag;
  };
  puppyBearingWag = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingWag;
  };
  # Three quarters round, between a stride and the drawing he turns about in: his
  # head come round to him, his trunk still side on. Plain; with a letter in his
  # jaws, its top edge ending at column 10, row 18, as a stride has it; with his
  # bag on, across his back where a stride has it, behind his head and tail; and
  # with both.
  puppyVeering = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyVeering;
  };
  puppyCarryingVeering = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyCarryingVeering;
  };
  puppyPostingVeering = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingVeering;
  };
  puppyBearingVeering = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingVeering;
  };
  # His haunches going down, between puppyStanding and puppySettling, stood where
  # he stands; and half risen with the letter, between puppyOffering and
  # puppyCarryingB, its top edge ending at column 11, row 19.
  puppySquatting = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySquatting;
  };
  puppyOfferingRising = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyOfferingRising;
  };
  # At his bag's mouth, the bag stood in front of him with its lip at his column
  # 11: his head down at the lip, then drawn back over planted legs with the
  # letter. And a letter held as a stride holds it, a foreleg reaching forward
  # and then drawn back, for sweeping one off the edge.
  puppyTuggingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyTuggingA;
  };
  puppyTuggingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyTuggingB;
  };
  puppySweepingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySweepingA;
  };
  puppySweepingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySweepingB;
  };
  # The breath in his nosing, his tail eased a row; and stood with his head lifted
  # to her.
  puppyNosingEasing = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyNosingEasing;
  };
  puppyLookingOver = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyLookingOver;
  };
  # His way onto her top where its end is out in the screen's middle, and off it
  # (Joel, 2026-12-16 06:19Z: "i see things like balls and butterflies
  # disappearing at a window edge instead of a screen edge"): fallen in from over
  # the screen's top with his legs out and his ear flown up, his legs down for
  # the ground, squashed onto it, and sprung up off it with his fore legs tucked.
  # Falling he's one size (Joel, 2026-12-17 23:10Z: "sizing, animation quality"):
  # legs out he was 359 lit and legs down 428, a fifth bigger and his head four
  # rows higher between two drawings of one fall; they're 385 and 412, a row apart.
  puppyDroppingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyDroppingA;
  };
  puppyDroppingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyDroppingB;
  };
  puppyLanding = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyLanding;
  };
  # Fallen with the letters as the top they lie on goes from under them (Joel,
  # 2026-12-16 06:19Z: "the puppy needs more attention on the quality of its
  # animations and natural flow of what it does"), his bag laid by: off his sit,
  # side on or facing, his ears and tail flown up and a fore paw out, his head
  # where his sit has it, so a letter in his jaws lies as it lay; then down on
  # his haunches, his head two rows low, his ears still up behind it and his tail
  # flat along the ground. Sat and level through a fall he hung as if on a wire.
  puppySettlingFalling = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySettlingFalling;
  };
  puppySettlingLanding = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySettlingLanding;
  };
  puppyWaitingFalling = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWaitingFalling;
  };
  puppyWaitingLanding = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWaitingLanding;
  };
  # Shaking that fall off where he landed (the same words of Joel's), sat as he fell,
  # side on or facing: two drawings each, his head tossed a column toward his shoulder
  # and then a column away, his eyes squeezed to a line, the ear on the side he tosses
  # from flung out level and the other hanging, two tufts on his crown changing places,
  # and his tail's knob and a tuft on his haunch a beat behind his head, his body and
  # his feet still. In B the flung ear's tip or the knob's lies a column past his sit's
  # ink, columns 4 to 27, which touches nothing. Landed, he sat up as if he hadn't
  # fallen, where she shakes.
  puppySettlingShakingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySettlingShakingA;
  };
  puppySettlingShakingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySettlingShakingB;
  };
  puppyWaitingShakingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWaitingShakingA;
  };
  puppyWaitingShakingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyWaitingShakingB;
  };
  puppySpringing = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppySpringing;
  };
  # The same four with his pack on, and with his pack and a letter, its top edge ending
  # at column 10 and at row 19, 18, 21 and 15 in turn; and after each four his gather
  # before the spring, his rump down under his pack as puppySquatting's is, the letter
  # where he stands with it.
  puppyPostingDroppingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingDroppingA;
  };
  puppyPostingDroppingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingDroppingB;
  };
  puppyPostingLanding = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingLanding;
  };
  puppyPostingSpringing = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingSpringing;
  };
  puppyPostingSquatting = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingSquatting;
  };
  puppyBearingDroppingA = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingDroppingA;
  };
  puppyBearingDroppingB = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingDroppingB;
  };
  puppyBearingLanding = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingLanding;
  };
  puppyBearingSpringing = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingSpringing;
  };
  puppyBearingSquatting = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingSquatting;
  };
  # His wind-up before his first stride with his pack on, and with his pack and a letter
  # waited (Joel, 2026-12-17 23:10Z: "timing, sizing, animation quality"): the jump's squat
  # held there read as a nod. His head is his stand's, on its rows; his back and the bag on
  # it are two rows down, his haunch low and out behind hind feet tucked under it, his chest
  # one slope from his jaw to forelegs four rows long. His feet are two columns forward of
  # his stand's, so laid two pixels back they stay where he stood.
  puppyPostingGathering = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingGathering;
  };
  puppyBearingGathering = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingGathering;
  };
  # And over the gap from the screen's edge to her top's end where that's about
  # his own length: one bound with nothing on, as his gallop's second drawing is
  # with his bag.
  puppyBounding = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBounding;
  };
  # His jump over the gap between two tops with his bag on, as hers is drawn: stretched
  # rising, tucked over the top, reaching as he comes down (Joel, 2026-12-16 16:33Z: "the
  # puppy, when moving across windows, needs to jump like the kitty instead of
  # disappearing and reappearing"), with his body in it and not his legs alone (Joel,
  # 2026-12-14, of her: "i don't want any part of her to look stiff when she is moving").
  # Each is his jump as he's drawn with nothing on, under his bag: low in its square, 14
  # rows clear over him, so what plays it can lift it as high as her leap goes where a
  # window's top is his own height under the screen's. His legs are folded or stretched
  # along the last three rows and not hung under him, and the bag is across his back on
  # the same rows in all three (14 to 25), so it doesn't bob in the air: a hind leg
  # trails under its far end as he stretches, both fore paws are out ahead as he
  # reaches, his tail over it.
  puppyPostingLeaping = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingLeaping;
  };
  puppyPostingTucked = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingTucked;
  };
  puppyPostingReaching = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingReaching;
  };
  # Two more for a long bound, up from under a top over the screen's edge and away
  # down over it, where one of the three held twenty frames and more read as a glide
  # (Joel, 2026-12-16 19:24Z: "he still needs a lot of refinement"). Rising stands
  # ahead of Leaping: his head and chest two rows up, his ear streaming back, his
  # tail level, his fore paws tucked and a hind leg driving down behind. Falling
  # stands after Reaching: his rump up, his ear and tail lifted, his hind paws
  # trailing high and his fore legs down ahead. His bag is level across his back in
  # both. Twelve and eleven rows are clear over them, fewer than over the three:
  # they're shown only well under a top's level, so nothing lifts him by them.
  puppyPostingRising = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingRising;
  };
  puppyPostingFalling = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingFalling;
  };
  # The same three with a letter in his jaws too, its top edge at row 21, 21 and 22 in
  # turn, riding his head, which is up as he carries here, 11 rows clear over him.
  puppyBearingLeaping = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingLeaping;
  };
  puppyBearingTucked = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingTucked;
  };
  puppyBearingReaching = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingReaching;
  };
  # Him sat with his bag, waiting in sight while she climbs where he can't follow yet (a
  # dog that waits sits), and a sit is a dog made taller, not longer: he's puppyOffering
  # with his jaws shut, its head rows, chest, fore legs and haunches, four columns nearer
  # his front so his nose is on column 0. His back is upright, so his bag has come down
  # off it to stand on the ledge by him, on his near side, the same 20 by 12 and every
  # pixel of it in sight, his haunch and his tail behind it. Sitting down is half way: his
  # head a row lower and a column less far over, the bag half way down. The wag lifts his
  # tail's tip up over the bag's top, behind his back.
  puppyPostingSittingDown = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingSittingDown;
  };
  puppyPostingSat = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingSat;
  };
  puppyPostingSatWag = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingSatWag;
  };
  # The same three with a letter in his jaws, which are apart as in puppyOffering: the
  # letter's top edge is on row 19 and ends at column 8 (row 20, column 9 sitting down),
  # so it lies past his square's near edge as it does there.
  puppyBearingSittingDown = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingSittingDown;
  };
  puppyBearingSat = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingSat;
  };
  puppyBearingSatWag = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingSatWag;
  };
  # Sat so and looking up at her as she goes over him (Joel, 2026-12-16 06:19Z: "the
  # puppy needs more attention on the quality of its animations and natural flow of what
  # it does"): puppyLookingUp's head on that sit, his nose over his eyes and his eyes on
  # the rows they're on as he sits; with a letter his chin is bitten for it, the letter's
  # top edge on row 18 and ending at column 7.
  puppyPostingSatLooking = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingSatLooking;
  };
  puppyBearingSatLooking = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingSatLooking;
  };
  # His blink where he sits with his pack, with a letter and without, as he blinks with
  # it off: lids half down (Lidded), then shut to a line (Shut), his eyes alone.
  puppyBearingSatLidded = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingSatLidded;
  };
  puppyBearingSatShut = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyBearingSatShut;
  };
  puppyPostingSatLidded = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingSatLidded;
  };
  puppyPostingSatShut = {
    glyph = nerd "f0a43";
    console = "d";
    means = "the margin's puppy, in one of its own poses";
    pixels = animals.puppyPostingSatShut;
  };
  # A letter lying on the window's top edge beside the cat, one for each
  # thing that's for Joel (Joel, 2026-12-14, of the letters, the puppy
  # and the corner's things: "i actually like that quite a bit more than
  # what i have now"): an envelope seen flat, its flap a V and its seal in
  # the voice. It lies low, 11 rows on the ground line, under the puppy's
  # chin where it sits waiting beside one.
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
  };
  headset = {
    glyph = nerd "f02ce";
    console = "h";
    means = "a headset: headphones with a microphone";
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
  };
  mouse = {
    glyph = nerd "f037d";
    console = "m";
    means = "a mouse or a tablet";
  };
  gamepad = {
    glyph = nerd "f0297";
    console = "g";
    means = "a game controller";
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
  printer = {
    glyph = nerd "f042a";
    console = "p";
    means = "a printer, with its ink and the pages it has printed";
  };
  # A door with its padlock, since the padlock alone is locked's and the
  # session's.
  doorLock = {
    glyph = nerd "f10af";
    console = "d";
    means = "a door lock, with its bolt and battery";
  };
  phone = {
    glyph = nerd "f011c";
    console = "t";
    means = "a phone";
  };
  computer = {
    glyph = nerd "f0322";
    console = "l";
    means = "a computer: this one, as Machine, or another paired";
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
  };
  tunnel = {
    glyph = nerd "f0582";
    console = "v";
    means = "a tunnel to another network, such as a VPN";
  };
  signIn = {
    glyph = nerd "f0342";
    console = ">";
    means = "signing in: to a network's page, or to an account";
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
