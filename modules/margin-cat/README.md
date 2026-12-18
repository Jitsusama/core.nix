# The Margin Cat, Explained

What explains how the margin's cat and its puppy work, for a session
whose work needs it. What a session must hold to, Joel's words and the
cases that hold them, is in `AGENTS.md`, beside this.

## Her Corners, Her Step Down and Her Reach Up

What mends Joel's words of 2026-12-15 19:39Z, "i do fine her wrapping around
window corners looking stupid, and when she climbs down the side of something
and drops to a window below, it looks very sloppy", and how each part is
drawn.

Round a corner she was one rigid drawing snapped a quarter turn about its own middle, so
for a moment she stood out from the window like a board. She's now drawn bent over the
corner itself, in six drawings (`roundingA` to `roundingF` in `modules/theme/animals.nix`),
a part more of her round it in each, from a fore paw let down past the edge to all of her on
the side but a hind paw. Each is
set against the window's own corner (`Posed.rounding`), so the corner stays where it's drawn
under her and she's never slid along in a drawing. Going down she crouches at the edge
first. Coming up she climbs till her head is past the corner and comes over in the same
six, turned over the corner's diagonal: head first onto the top, a hind paw last off the
side. Walked or climbed up to, the corner takes her as long as the ground her square goes
at her pace, and the walk or climb either side of it doesn't ease to a stop.

Till 2026-12-16 there were three, and the corner took as long as her own length of ground.
Joel, that day: "the corners are better, but not good enough". Two things were behind it.
The drawings were well apart: her head dropped twelve pixels between two of them, her body
swung from level to upright between the last two, and her tail went from straight up to a
curl to straight out. And her square goes her width along the top and her height down the
side, twice her own length, so she went round at twice the pace she walks: a flick. Three
drawings are drawn between the old ones now (a fore paw let down past the edge from her
crouch; her head down past the top with a fore leg down the side; her rump come to the
corner and tipping over it, a hind paw still on the top), and the first old one's tail is
half as tall, so it no longer stands out from the side like a pole as she comes up. At her
pace the corner takes about half a second on his laptop, each drawing about 76 ms, where it
took a quarter second. From a stand each drawing has 110 ms as before.

That left a lunge at each end of a corner. Her stride stopped where her square was clear of
the corner and the first drawing bent over it was set ten pixels on, so the middle of her
ink went 13 pixels in one frame into her crouch going down, 8 into the first bent drawing
coming up, and 9 and 10 out of the last into her climb and her walk, where it goes 2 a
frame striding and 2 to 6 from one bent drawing to the next. Come to a corner in her stride
she now strides on to where those drawings begin and from where they end (`STRIDES` in
`MarginCatPosed.js`): going down she walks on till her head's as far past the top's end as
her crouch leans out, her fore paws at its edge, and climbs on down from five pixels short
of clear of the top; coming up she climbs four pixels further before she bends over, and
walks on from six short of clear of the side, a hind paw at the corner. Each of the four is
4 to 5 pixels now. The corner is that much less ground for her square, so at her pace it
takes about 0.4 s going down and 0.37 s coming up on his laptop, each drawing about 60 ms.
From a stand at a top's end she still goes into her crouch from where she stood. No drawing
bent over a corner shows under 33 ms, two frames at 60 Hz, however fast she comes to it.
Known wrong: where the gap leaves a cell of air under her feet (`MarginCat.air`), which his
laptop's doesn't, she still steps that cell down and across from her walk into her crouch.

A drawing set against a corner has her square over the window's, so a case that keeps her
out of a window's face judges those frames by her ink (`tests/Seated.js`'s `faced`).

Down a side she went on past where it ends, on the air beside the gap under its window,
then let go stiff, slid level through the air and walked on. She now climbs down only as
far as the side goes. From there to the ledge under it, her own height below, or from
beside a ledge level with her across a lane no wider than she is, she steps down onto it in
three drawings she had, each planted where it's drawn and never slid (`Posed.alights`): she
dives off the side, reaches for the ledge with her forepaws and lands on it crouched.
Climbed down to in her stride, it takes her as long as that much ground at her pace and
she walks on; from a stand she lands first.

The same way taken up was as stiff: off the end of a ledge in a gap she slid out level
through the air, snapped upright beside the gap with nothing to cling to and climbed from
there. She now reaches up onto the side over the ledge in four drawings she had, each
planted (`Posed.boards`): stretched out past the ledge's end, upright with her belly to
the side and never her back, reaching for it, then on it in a stride of her climb. She
goes out and comes upright before she goes up, so nothing of her crosses the corner of the
window over her, and walked up to in her stride it's at her pace. Only a gap no taller
than she is, as his laptop has, is taken so.

Set off again while she was set against a corner, as when he moves the keys on before
she's round it, she was taken for a cat a window had grown into: shoved out of it crouched,
slid and snapped onto her new way, which goes against "things don't ever just pop into
view" (2026-12-14) as much as his words above. A frame of hers set against a corner now
says what's left of it (`Posed.remains`), and a walk set off from there finishes it first
(`Falls.finishes`): the drawings left, planted where they were, each for as long as it
had left, under half a second in all. Then she goes her new way from where the corner
ends, turning about there if it's back the way she came. A corner bent over, a step down
and a reach up are all finished so. Where the window under her closed or moved from under
the corner, she's still shoved clear, grabs or falls as before.

## The Puppy's Mail Round

The walk he said the first of was four drawings on legs a pixel thick, so
for a day the puppy never walked: it and the letters came up from behind
the windows' edge where they would lie. He saw that too, and it's gone:
nothing on the ledge appears. Nor does the puppy come out of bare
desktop at her window's corner (Joel, 2026-12-15: "i hate how he just
appears when the kitty picks a spot"): it comes from off the screen, its
mailbag on its back, one of three ways (`MarginCatRounds.js`'s
`passes`). It comes along her top wherever that reaches the screen's
edge, and from above only where no way does.

The pile lies on the side it can run in by. She sits at the middle of
her top, so both sides had the room and the pile was ever on her right:
on a lone column, whose right end is out in the screen, it dropped in
every time (Joel, 2026-12-16 19:24Z: "the puppy is not racing across
the screen, he jumps up and down from the top"). With none lying the
ledge is laid on the side whose way reaches the screen's edge, her own
top's or a top's beside it, and by the nearer edge where both do
(`Comes.sided`); a pile lying is never moved across her.

A window alone on its workspace has no top between it and either edge:
his niri sets it mid-glass (`always-center-single-column`), a half 384
of the puppy's pixels from each edge of his laptop's screen, two
thirds 267 and a third 501. There it comes in one bound from past the
screen's edge onto her top's end, in the air from its first drawing
at ten pixels a frame, the pace it flies at and not its run's
(`Trots.FLIES`), 42 frames for the half, 30 for two thirds and
54 for the third, and goes out by one off that end (`Comes.bounds`).
It's the jump it makes between two
tops with no cap on its frames. On a top-row window the screen's top
is right over it and it never leaves by that, so its arc starts low
rather than fly flat, which read as a thing fired along a wire: it
comes over the edge 100 pixels under her top's level for the half, 31
for two thirds, and leaps up onto her top's end, its peak late and no
higher than its drawing clears; out is the same turned about, a small
rise and then away down over the edge (`Trots.arcs`). It falls at the
weight of its other jumps, but for the third, which at that would
come from 204 pixels under: there its fall is lighter and it comes
from 117. A rise or fall of over twenty frames is shared between two
drawings, so none is held half a second (`Trots.aired`). It lands into
its run with no drawing held and eases out of the ten it flew at,
eight pixels the first frames and on down through its bolt's six, no
frame faster than the one before (`Trots.alit`; E6N55C, 2026-12-18:
"ease 10, 8, 6 and on down to his halt"); going out it's at its bolt
by her top's end (`Trots.banded`) and pushes off into the ten. Landed
from any jump its legs turn as it eases: its gather for a drawing's
hold, then its gallop's four in turn, three frames or four each, up to
the next push of the gallop its strides count back from its stop
(`Trots.strode`; until 2026-12-18 it held the gather until that push,
eleven frames over 60 pixels, a slide on one pose). Either
side of the air no drawing is shown under three frames: one it would
be in for less is its neighbour's (`Trots.launched`). A side with
ground all the way is taken before a bound, and no
bound passes a window that stands between her top and that edge. The
bound is no further than 502 pixels of the glass nor longer than
0.9 s: past that, a third alone on his desk, and beside a floating
window, the pile is laid as before and it comes from above.

At rest her screen hears her own tile and the keys' alone, so a way
over another window's top has to be asked for: where her own top
reaches no edge (`Comes.seeks`) the ledge says it `scouts`, her screen
wants every tile for as long (`MarginCat.travels`), and the way is
planned once they're heard or 400 ms on, as it would have been without
them. On two halves her own top reaches an edge and nothing is asked.

- Her top reaches the screen's edge: it's in from behind that, at its
  gallop with no stand where its way is further than its trot's two
  ends (128 of its pixels), down to her pace for the last 64 and a
  drawn halt; the widest top on his laptop is two and a half seconds.
- Her top ends within a width and a half of the puppy's from the edge,
  as a full-width column does on his laptop, 32 pixels short: it starts
  past the screen's edge and bounds over the gap in its gallop's
  stretched-out drawing, lifted a quarter of its height at the middle,
  three pixels a frame or its way's pace there, and comes down through the
  gallop's landing and gather into its trot. Galloping, it stays in the
  air until the gallop's own count lands it, so no drawing is skipped.
- Anywhere else, and where a bound's landing would leave it no ground
  to slow on: it drops in from over the screen's top, whole inside her top,
  beside its end or no further than two of its widths from where the bag
  goes. It gathers speed all the way, 150 ms for a fall of its own
  height and by the root of the height past that, never over 0.6 s, so a
  long fall is a fast one; it lands in a squash, is up out of it onto
  its feet and trots to her, its wag kept for its hail beside her.

It goes out the same ways: a gather and a push off into the bound, or a
gather and a spring up until it's whole over the screen's top. Only the
puppy and the letter in its jaws are drawn past her top, and only on
those ways (`lifted` and `past`, which `MarginCatPosts.js`'s `strode`
says and `MarginCatLedge.qml` draws by); the letters and the bag stay
within it. The drop and the spring are the theme's own drawings, with
the bag on or with a letter in its jaws too: legs out, legs down for the
ground, squashed onto it, gathered, sprung. A drop makes a coming for
one letter 8.4 seconds wherever she sits on her top, and with the
longest fall 8.9, its letter lying still by 5.2 and 5.6; over the edge
it's the old trot's time and at most a fifth of a second more. No
coming's news is over 8.5 seconds: from the far end of a
wide top the trot ran to 9.2, and there it drops in now.

It trots along her top, stops over two shorter steps where the bag
goes, its tail going on a drawing as it stops, and sets the bag down.

The bag goes on and comes off through its sit, its own size and in
sight all the way (Joel, 2026-12-17: "Even his bag changes sizes when
it is on or off him"; it popped onto its back in one drawing). Setting
it down it squats with the bag on, sits, and the bag slides down its
near side to the ground where it stays, whole before its haunch; it
rises out of it through its half-sit and its squat, bare, behind the
bag where it lies, a foreleg planted on the ledge before the bag's near
edge and no paw up on it. Taking it up is that backwards: it sits down
against the bag and gets up wearing it.
Seven drawings each way (`Rounds.SLINGS`), each four frames but the sat
one, held ten, about a quarter of a second more than the two drawings
it had. Worn, its head is before the bag and its body and tail behind
it, the tail's tip up over it as it wags; in each of the seven the bag
is on its near side, every pixel of it in sight where it lies (under
the puppy it was a sliver, and so a smaller bag). No bag is carried
over it as a drawing of its own: the worn bag's pixels land on the laid
bag's, and the ledge's own bag goes as
the first of the seven takes it up and comes back as the last has set
it down. A letter in its jaws stays there, following its head down and
up (`Rounds.SLINGS.jaws`).

The bag is one canvas pack, 20 pixels by 12, the same pixels laid and
worn, wider and taller than a letter (Joel, 2026-12-16: "the mailbag is
smaller than the letters"; 2026-12-17: "Even his bag changes sizes when
it is on or off him"). Worn, it rides across the puppy's back, eight
rows over its back's line and four lapping (2026-12-16 19:24Z: "the bag
on his back doesn't look great");
it comes down the puppy's near side as its head goes down, and
lies over the puppy from then on, and over the pile (`MarginCatRow.qml`,
held by the view's case), so the lying bag is seen whole wherever the
puppy stands and a letter tugged out comes from under its lip. Two
things are drawn before the bag. One is its head, the 20 columns of it,
in the drawings it crouches back and noses a letter in with: its head is
over the bag's place there, and under the bag all that showed of the
nudge was its tail (Joel, 2026-12-14: "i like the puppy nudging the
lteters in"); its body stays behind the bag, so nothing changes side.
The other is a letter in its jaws, drawn
over the puppy and the bag, whole: under the puppy the end at its chest
was hidden, up to a fifth of its ink, and it read as a smaller letter
than the laid ones (Joel, 2026-12-16 16:33Z). With its bag on, the
letter is drawn two pixels further out the way it faces than where its
jaws are (`MarginCatHolds.js`), so two columns of its chest show between
the letter's end and the bag: the two met edge to edge and read as one
shape, the bag the larger for it. Three quarters round and sat looking
up it's one pixel, and square on to him none, the letter laid over it.
Only the drawing moves: the ledge hands the row the letter so and keeps
where its jaws are, which every script plans from. Sat holding a letter out
it sits eight pixels further out than at ease (`Posts.OFFERS`), so the
letter is two clear pixels off the bag; on a top with less than 110
pixels out from her middle it holds it out from its seat, the letter
over the bag's last six columns. The puppy stands over the bag's
place to put it on and take it off, and a step nearer her for what goes
in and comes out, its head down at the bag's mouth: it tugs a letter out
from under the lip to the ground under its nose, two pixels a frame.
Drawn under the puppy, as it was until 18 December, the bag showed
three of its 20 columns past the puppy's rump while it stood there, so
it seemed to shrink to nothing and grow back; over it, the bag hides
the puppy's hind feet and the foot of its haunch instead.

The letters it has brought come out from under the bag's lip by a tug:
its head goes right down to the lip and it draws back over planted
legs, and they come only while it draws, in one tug for a letter and
two for a fan of them (`MarginCatMail.js`'s `tugs`). They come one
behind another as they'll lie, and stop once the last is clear of the
lip: none goes further by itself, and none is lifted only to be set
down where it lies. Then the puppy sinks back off them
into its crouch, eight pixels as it goes down, with no trot run
backwards, its three drawings twelve frames down and twelve up again
where each was twenty-four and hers is seven (`Mail.HELD.noses`;
E6N55C, 2026-12-18), and shoves them home together with its nose on the last: to
her side where none lay, and else under the pile's outer edge until a
sliver of each shows, so the pile never looks like toppling. It's two or
three shoves of unequal length, the longest first, its nose gliding with
the letter, and it eases off it for a breath after each (Joel, 2026-12-16: "the puppy needs more
attention on the quality of its animations and natural flow of what it
does"). Once it's in, no laying takes over seven seconds.

Then it goes to its seat in one arc: turned about, out past its seat
a pixel a frame, each stride's drawing kept over four of them
(`Trots.PACES`), and turned to her as it sits, stood square on to him
for one drawing of each turn (`puppyFacing`, `Mail.turns`) and never
held so (Joel, 2026-12-15: "he just starees at me"). That drawing was
its front-on sit until 18 December, so it bobbed down and up through
each turn. At two pixels a drawing held four frames, a quarter of
her walk's pace, it was over two seconds from the row laid to its seat,
a third of her whole walk between two windows (E6N55C, 2026-12-18:
"slower than she is for no reason a dog has"). It
turns through a step and never on the spot (`Mail.TURNED`): turning
away its body is none, one and two pixels on over the turn's three
drawings and its trot is whole from the first stride; coming round it
is one, two and two on, and down, where it used to pivot, creep, trot,
creep and pivot. With a letter in its jaws it turns the same, and with
its bag on wherever a trot begins or ends in a turn (`Rounds.about`):
as it turns from her to go, to run after her or along its top, and as
it comes round to her after a way in by her other side, at a column's
end, and where her seat moved along its top. Only with her to watch
first, and up from its sit as it waits, does it turn where it stands.
Turned from her to go by the air with no room for a trot to where it
would spring from, it springs from where the turn leaves it: it crept
those two pixels. It
sits side on, turned to her and the pile, wags, and looks up at her.

Sat there it's alive and never busy (Joel, 2026-12-16: "he still needs
a lot of refinement"; `MarginCatRests.js`). One thing each rest, the
rests 2.5 to 6 seconds and never on a beat. At ease most are small: a
blink, shut quicker than it opens, two, an ear's twitch, up and back and one time in
three twice, or a breath, which is one drawing in, a hold of under a
second with no frame drawn, and one drawing out, about one rest in
five, since at this size a breath is a sigh. About one in four is
larger: a wag, a look up at her, a scratch, or lying down, which is a
slide from its sit, its fore paws out under its head and its chest
down after them, never a stand. A dog that lies down stays down: at
its first rest its lids go half down and stay so most of a second, a
rest of their own with no frame drawn, since lids that droop in a
blink's time are a blink, and then shut, a doze held as one drawing,
for 25 seconds at the least. Then, at one rest in six, so mostly
after half a minute to a minute, it stirs: its lids half up for half
a second, its eyes open, and up through its slide the other way
about. For a letter, her leaving or a hail its eyes open at once and
it's up. After a larger one its next is small and its rest from the
longer half, so no two come back to back. Holding a letter
out it blinks and breathes the same, the letter a row up with its
mouth on the breath, and wags about once a minute and never within 25
seconds of its last, since a letter held out must not nag. All of it
clocks about 165 frames a minute at ease and 136 with a letter out,
where its idles before clocked 504 and 226. She sets off as one
plays, and it's cut at the next drawing it may stop at (`Posts.cut`,
`Rests.leaves`): its look up at her is left that frame for its sit,
its scratch at its next leg raised, its two blinks, twitches or wags
at the sit between them, so none holds its pack over 20 frames, a
third of a second, where its look held it 80 and it packed 0.8
seconds late one time in four (E6N55C, 2026-12-18).

Its head goes after her as she plays in sight of it, sat at ease: up at
her once her square is 20 pixels over her ground and down under 8; and
about on its seat once her middle is 24 pixels past its own, through
the square-on drawing for five frames, back once she's 8 short of it.
Turned about it does only the small things; looking up, none; and
anything new that's wanted turns it back to the pile first. Its wag
at a stop is kept for its hail beside her and for its waits; the
fixed times of its round, a wait's sit-down and wags, a landing and a
squat, are spread by a roll for each showing, a fifth either way or a
frame; and a long shove of the pile is slower in its first drawing and
over its last two pixels. Called from lying it gets up as a dog does,
back through its slide and on to its feet (`Mail.rises`): its chest
up, its rump up, 26 frames. Known wrong: holding a letter out its head
doesn't go after her; sat with its bag on it blinks as it waits
(`Waits.blinks`) and has no breath.

With somebody waiting it comes in with that letter in its jaws already,
its bag on, shrugs the bag off its back with its jaws never letting go,
and sits up holding the letter out inside 2.7 seconds of getting
there; a forepaw sweeps the others out of the bag, drawn back
as they start under its lip and reached as they go, on them until the
last lies still, and only then does it turn to go and sit
(`MarginCatFollows.js`'s `sweeps`, the rake it packs with played the
other way). Those that come later, as it sits holding one out, it
fetches (Joel, 2026-12-14: "I want them to be brought in"): up with
the letter in its jaws, to its bag at a hurry, the same sweep, and back
to its seat at its own pace to hold the letter out again, three
seconds in all, the new one lying still after 1.1 (`Posts.slips`).
They slid out by themselves while it wagged at its seat, 25 pixels
off. What else comes on its way to the bag goes out under the one
sweep; and from its seat it fetches no more than once in ten seconds
(`Posts.fetches`), so a burst of letters is one trip and never a puppy
shuttling: the ones that wait are in its bag, unseen, for those
seconds. A pile that waited to close up, its top letters dealt
with while its jaws were full, closes up under the same sweep, two
pixels a frame with them, so they lie where the pile's next letters do
however often letters go and come. Come by her other side, it turns to her
where the bag goes with both, the letter laid over it for the one
drawing square on. Where it has no way in, her top ending short of the bag's place, or
its bag is on beside her with no letter held, that letter is the first
thing out of the bag. It backs no more than eight pixels: for a longer
way it turns about and trots forwards. A letter he reads or answers is
gone at once, the one in the puppy's jaws back into the bag, and one
gesture of its nose closes the pile up to her side, once its jaws are
free. With no letter left it takes its bag up and trots out by the
pile's end.

When she sets off for another window it goes after her, so it reads as
following and not as leaving and coming back (Joel, 2026-12-15: "follow
after the kitty when I move windows"; `MarginCatFollows.js`). It packs
the moment she sets off: up off its seat and to the bag at its trot, a
pixel a frame between its first two steps and its last two, where
beside the pile it steps two pixels a drawing held four frames; one
rake of its forepaw takes the pile in; and the bag goes on, in under
1.9 seconds. Where her way is so short that she has sat at her new seat
before its bag is on, the row waits where it lay, never drawn by her
with no run of its seen (Joel, 2026-12-15: "i hate how he just appears
when the kitty picks a spot"), and it sets off from there
(`Letters.lays`). It's her setting off that it packs at, not her seat
being said: where niri lays her window out anew under her as she plays,
or as she sits through a slow frame, her seat is said elsewhere a while
before she goes, and the row lingers as it lay (`Grounds.lingers`, by
her screen's `walking`; until 2026-12-18 it packed at that word and
sprang off over the screen's top beside a cat who played on and was
seated again where she was).

Where her way there is all along level tops and over the gaps between,
it runs after her in sight (Joel, 2026-12-16: "the puppy, when moving
across windows, needs to jump like the kitty instead of disappearing
and reappearing"). Her screen says her seat to be, the ms till she sits
on it and the tops her plan crosses (`doing.bound`). Packed, it stands
with its bag on; in that turn the ledge is drawn at her seat to be and
the puppy counted from there with no step of its own, drawn past her
top's end to the screen's edge (`Follows.heads`), and it sets off after
her (`Follows.runs`): turned to her first where it faced away, then
along the tops to the bag's place by her seat, 44 pixels out, where it
halts with one wag, its hail, and lays the pile out again as ever. As
she crouches back 110 ms before her first stride and stands 180 ms
after her last, so does it on any way longer than a trot beside the
pile (`Trots.SETS`): a crouch two pixels back for seven frames before
its first stride from a stand, in its wind-up's own drawing (its eyes
level, its rump down, its feet where they stood: `Rounds.ALOFT`'s
`winds`; its jump's squat read as a dip of its head), that stride
drawn where it stood so nothing moves over two pixels; none out of a
turn through a step or a
landing, which are their own ways in; and stood eleven frames after
its last stride before its hail, on a coming too. It
jumps each gap where she jumped it, in her shape and time: off the
ground as its drawing comes over the further top's end, down as it's
whole on the nearer, rising, tucked for a fifth of it about the top and
reaching down, ten pixels up and 64 over the ground in 19 frames from
its trot, then its landing. From its
run of four pixels a frame up a gap between tops is taken in its
stride (`Follows.strides`; E6N55C, 2026-12-18): off its push,
its flying drawing over the gap four pixels up, down on its forelegs
three frames, gathered and on, no frame slower than it came. At its
run, where the gap nearest her lies on his thirds, that is a bound in
three, its push as long as its flight and its forelegs down four
frames, since one drawing held a quarter of a second there would read
as a slide. It stood seven frames in its landing at each gap, stopped
dead from its race, and squatted and hopped a second from her, the
stutter in the one place he looks (a real niri, 2026-12-18). In over
the screen's edge it comes in that stride too. Its
pack hangs across its trunk, so nothing stands over its head and the
three have eleven rows clear over each with a letter in its jaws: on
his laptop a top window's top is one of its squares under the screen's,
and it rises its whole arc all the same (`Follows.LEAPS`), from the
ground up with no step as it leaves, held where it would pass those
rows so its head is never cut off. A case reads the rows off the
drawings, so a redrawn pack can't leave the rule behind. While
she walks it trails her at her walk's pace (`Trots.hers`): two of its
pixels a frame on his laptop's screen and three on his desk's, where a
pixel of its is two thirds of one, its trot's drawings turning by the
ground so no foot skates. Where she's more than 108 pixels ahead as she
walks it runs first, to close, at its canter's four pixels a frame
from as near as his laptop's halves leave it and its gallop from
further, and is down to its trot at her heel by 108, where its trot down to its halt begins as she
sits (`Follows.HEEL`, `Follows.trails`; E6N55C, 2026-12-18: "a dog that
hurries to catch her up and then falls in behind her"). It kept
whatever gap its pack left it until then, up to 240 pixels, and halted
a second and a half after she sat. By what her plan said it's never within 62 pixels of
her and stops no sooner than a quarter of a second after she sits;
where that needs it, it stands and watches her go first, its tail
wagging now and then. How long it stands is found by halving between
none and her whole walk, each way made once (`Rests.fewest`, in
`Follows.paces` and `Leaps.bides`): tried four frames at a time, a long
slow walk of hers held the shell's main thread nine seconds on his
laptop (2026-12-18), and two cases count the tries. No plan holds that
thread, which hears his keys, a frame: a turn of it makes sixty hundreds
of pixels of way at the most (`Rests.ROOM`, `Rests.kept`), a plan cut
short there is made on next frame from what it keeps (`Rests.slices`, the
ledge's `slice`), and it's shown when whole, for her as she was at its
first turn: behind her by the frames it took, seven for a slow walk or a
way round a stack, never ahead (E6N55C, 2026-12-18: "no one stretch of
his planning over a frame"). Once she has sat it gallops to 64 pixels short of
its stop, no pile lying there yet. It gallops once in a run: of closing
first and of trotting till she sits, it takes the way that's there
sooner. Her plan is only
a plan, so the view holds it in the drawing it's in, never in the air,
wherever its next would be nearer her than the bag's place
(`MarginCatWaits.js`'s `crowds()`). The pile lies on the side it comes
from, since it never passes her. On his laptop's two halves, she
walking 6.5 seconds from one seat to the other, it halts eight tenths
of a second after she sits, the pile is laid 2.9 seconds after she
sits and it's sat 4.5 after, 11 seconds from her setting off where
those were 1.6, 3.8, 6.4 and 12.9. Where she changes her mind as it
runs, bound for another seat or for none it can run to, its run is cut
short on her ground and never in the air, and never as a dead stop
(E6N55C, 2026-12-18): from its canter it's gathered at her pace for
four frames, then down through its halt's two pixels, one and one, as
from its trot, twelve pixels on or four and no nearer that seat than
the bag's place; stood then with no wag, a third of a second in all,
and it's set after her anew from there (`strays()`, `Follows.stops`), so
it never runs on past her to a seat she left for another.

Where niri scrolls the strip under its run, the keys gone on to a
column off the glass, its run stands (Joel, 2026-12-16 19:24Z: "the
puppy is not racing across the screen, he jumps up and down from the
top"). The window her seat is counted from is the witness, said by her
screen with its id (`sat`): moved across in its column, at its top and
its size, it's a scroll (`Waits.scrolled`), and all the ledge keeps of
the screen goes over by that one vector in the turn it's heard
(`Waits.shifted`), so what it's about stands against the tops, nothing
cut and nothing planned anew, an arc over a gap landing where it would
have. The whole ledge is drawn a lag short of there, closing on niri's
spring (`aside`), by her screen where she rides. Nothing is settled
until her screen has said her way anew, a report or two and a tenth of
a second at most (`stale()`), and it's held in its drawing meanwhile.
A run isn't cut while any of it is off the glass: it plays on, so the
puppy runs into sight by its own run, and is cut once it's whole in
sight. Only where its run ends with it wholly off the glass is it taken
as gone, to come in along the tops from that edge. Sat by her row as
her window rides, she carries it herself (`Letters.reads`), and all
else the ledge keeps goes with it; wholly off the glass too, two steps
of the keys at a tap, where the row is gone only once it's out of
sight, to come as a first time along the tops.

Off for a seat that's said, the seat she left may be nowhere, its
window scrolled off the glass, and the ground the ledge is drawn on
stands all the same (a real niri, 2026-12-17: six of six such changes
lost the puppy, to come anew by the air). Caught by a scroll as she
walked off, she rides it, the row hers no longer: nothing is settled
while she rides, so what the puppy was about plays on beside the
strip, off the glass with it where that goes, and it's set after her
from there as she walks on. Her way is said anew by then from the top
she's over, or as a walk in from the glass's edge, so the top it packed
on is none of hers: that top is ground to run from all the same, before
hers where it's a leap from them, with the tiles between where none
are said (`Waits.grounds`), and it runs into sight by its own run.
Known wrong: a column opened, closed or resized beside hers as it runs
moves the tops by more than one vector, which it takes as her mind
changed.

Where her way climbs or drops, as to a stack's lower window, the next
column's or a floating one, it can't climb as she does, and it goes
after her in sight all the same, by a leap from top to top
(`MarginCatHops.js` finds the way, `MarginCatLeaps.js` plays it). Her
screen says every tile on the glass beside her seat to be, one cut by
the glass as far as it's seen (`doing.bound.tiles`), and the seen part
of a cut top is ground as a whole one is, where it's 64 of the
puppy's pixels wide. Packed, the ledge is drawn at her seat to be
and the puppy counted from there, `lifted` as far as its own top is
over hers or under it.

It waits at the end of its own top its way leaves by
(`MarginCatWaits.js`), so its run there is over before she lands: down
a stack on the laptop it halts beside her 4.1 s after she's whole on
her new top by either end, where waiting where it packed took 6.6. By
the other end than hers it goes at its own gaits and, at a column's
end, turns to face the window as its hop back wants. By hers it goes
after her at her pace, the bag's place behind her while any of her
square is on its top, and on to the very end at an easy trot once
she's a whole square clear of the corner, so its square and hers
never touch as she goes over it (`Waits.clears`): a dog goes to the
edge and looks after the cat. There it waits turned the way she
went, four pixels short at a column's end, where its turn to face
the window takes it on. The view holds it the same where she tarries
(`crowds`). It sits with its bag on where her plan
has a second and a half left or more, since a dog that waits sits,
and stands for less. Nothing it does there is by the clock (Joel,
2026-12-16: "natural flow of what it does"): its head goes up after
her as her square rises 20 pixels over its top and level under 8
(`Waits.looks`), it blinks at most of its rests, and it wags once as
she's whole on her new top, which is its "now", gets up and goes
(`Waits.hails`, `Leaps.goes`). It sits tall before its pack, and a
letter in its jaws goes with them, a row lower and two pixels on as
it sits (`Waits.SAT`'s `jaws`, typed from the drawings). Every hold
of its wait is one the script may stop at, and the want's key changes
as her square is whole on her new top, so it's away within a tenth of
a second. Where she turns back to a seat on the top it waits on, the
ledge is drawn there and it runs to her along that top
(`Hops.back`); for another window its way is found again from where
it sits; with no way it goes by the air (`Leaps.quits`).

Between the rows of its own column, and between a top and another
column's at another level, up or down, it goes round by the screen's edge
(`Comes.rounds`, `Leaps.goes`): she climbs the side because she has
claws, and a dog goes round. It sprang a window's height straight up
beside the side, one drawing all the way, a thing hoisted on a wire,
and fell as far the same (a real niri, 2026-12-17; Joel, 2026-12-16
19:24Z: "the puppy is not racing across the screen"). Where its own
top and hers both reach the same edge of the screen, each over its own
end, along level tops or in its one bound (`Comes.edged`), it waits
130 pixels short of that end, its run-up, turned out, and never past
her: she on its own ground yet before that place, as on the floor
where they fell together, it stops the bag's place short of her on
its side and takes the run-up it has (under her top it may pass, she
up on it); once she's whole
on her new top it gallops out over the edge at its level and in at
hers, straight on to the bag's place, and the pile is laid on that
side of her. It's off the glass for as long as its bolt would take
over the height between where it went out and where it comes in, never
under 0.3 s nor over 0.8 (`Leaps.HIDES`): 0.8 s between his laptop's
two rows on his halves and where it bounds from a stack alone, its
bolt taking longer than that over either height,
since out at the foot and in at the head a fifth of a second later is
two dogs. Of two edges it takes the nearer. Off her ground, or whole
past her top's end, it's drawn anywhere across the screen
(`MarginCatLedge.qml`'s `reach`): waiting on the next column's top to
go round down, it was cut away at her top's end, gone five seconds (a
real niri, 2026-12-18).

Up from a ground that reaches no edge, as the lower row of a stack in a
middle column, it sprang a window's height beside the side. It never
springs so far up: up is always by going round (E6N55C, 2026-12-18).
As she sets off it goes to its row's end at its canter from its
wind-up (`Leaps.canters`), off the end in its stride with no stop and
no squat, one arc that rises its stride's four pixels over the gap
and goes on down it to the floor in its drop's drawings, never still
in the air (`Hops.sinks`, `Leaps.sails`), lands at its race with no stand and no
slow start, and is out over the screen's edge and in at her level in
one run, seen running all the way but its time off the glass
(`Leaps.through`): no sit, no stand and no hail under her level. On
his laptop's thirds that run is 6.3 s after 2.5 s of packing, so with
her set off from the middle of her column, whole on her top at 6.1 s,
it's by her 2.7 s after, where its spring took 4.6; with her sat by
the corner, up at 4.2 s, 4.6 s after. A breath early for that, up to
1.2 s, it stands at its row first, turned to look the way she went
where its back was to her, and then goes it in one (`Leaps.LINGERS`):
on his thirds it missed by four frames, sat on the floor and was by
her three seconds after she sat (a real niri, 2026-12-18), and a bound
nearer her common plan, 5.7 to 6.5 s after its pack, would flip it
between the two on a hitch. Only
where it would be by her sooner than that does it wait: on the floor, at its run-up
short of the screen's edge, the last place in sight before its round
(`Leaps.drops`), sat and looking up at her, its way found anew from
there, and out once she's whole on her top; it's off its row's end
the one way it has, waiting or not. Stopped short of its
row's end for her, she on its ground yet, it waits there and goes the
whole way once she's up. Where her own top reaches no edge either, and
down a middle column's stack, it hops yet:

- Down or up its own column it goes to the column's end that's the
  shorter way round, turns to face the window and squats with no stand
  between, up from its sit there in 19 frames, and hops
  back off the end, five pixels up; falls or springs beside the
  window's side facing it, in the margin there; and comes in forward on
  the next top's end. It never moves backward but in that one hop. It
  may so come to her other side than the one it stood on, and the pile
  is laid there, between them. It's in under the window over a lower
  top only at the fall's foot, in two frames, and out from under it as
  it springs in two, no higher there than its drawing has rows clear
  (`Leaps.UNDER`): over six its head was behind that window's corner.
- To the next column where no edge serves both tops it goes forward all
  the way (down, it fell a window's height in the gap where an edge
  would serve, until 2026-12-18): off the inner end of its top, down or
  up beside the next column's side in the gap, onto that top's end; level tops between
  it jumps as in its run.
- To or from a window that floats it goes in one arc, of at most 1.3
  seconds and 480 pixels across, from as near where it stands as leaves
  it a leap of 64, down as near the bag's place as that leap is easy.
  That arc alone crosses a window's face.

A hop beside a side takes what its height gives, up to 1.9 seconds. A
fall of over half a second is drawn as its drop from above, bag and
tail trailing up, landed through its landing with the bag settling;
before a spring it gathers seven frames, as she crouches. Each drawing rises no
further than its ink stays under the screen's top. On her top its last
run is its run after her as on any top. On his laptop it halts beside
her about 4.1 seconds after she's whole on her new top down a stack
and 4.0 from the next column's top to a lower window, all of it
seen. Where her mind changes as it waits, for a way it can't go by from
its top, it's up from its seat and springs out from where it stands
(`Leaps.quits`). Known wrong: its trot to the end it waits at is one
step that can't be cut short, stood there its head doesn't go after
her, and it's held mid-stride while she tarries behind it on its top;
a hop of over 1.9 seconds, a top under 64 pixels wide on its
way or more than one arc to a floating window, and it goes by the air;
and its own top closed under it as it waits there apart from her
isn't handled (afoot on the ledge's level it falls, below).

The row keeps the ground under it as windows change
(`MarginCatGrounds.js`). The ledge knew its top only as the tile it
was drawn on: her window taken into a column, that tile was gone
though the column's upper row lay under the pile, and the puppy sprang
off the screen's top from it; her window closed, pile and puppy hung
in the air or behind the window grown into the place (a real niri,
2026-12-17). Her screen says her own tile always and the rest only
while somebody asks, so the ledge asks for every tile wherever the
tile it's drawn on is no longer hers (`astray`, through `scouts`),
and judges nothing until they're heard:

- Another top under the row at its level is its own, and the puppy's
  way is found from it; under all of the row but half the puppy's
  square at an end is under it (`Grounds.SHORT`). At a quarter of his
  square the row fell alone from beside her, she up on that top yet
  at her play and nine pixels of the puppy past its end (a real niri,
  2026-12-18; E6N55C: "a fall is only for ground truly gone"). She fallen or ridden to a seat on another
  level with no way said, that seat is her seat to be
  (`Grounds.leaves`), so it goes after her by the edge or the tops.
- While she's there with no seat said, sat or on a wander along her
  top and not leaving (`Grounds.stays`), as for the moment niri takes
  her window into a column, the row lies as it lay and nothing is
  packed, for as long as that lasts and by no clock: a slow niri is no
  reason to take the pile away. Heard, with no top under it at its
  level, its ground is gone and that beats the hold: it falls. Away,
  in the overview or a shared screen, it's gone with her as ever.
- The puppy packed and on its feet on the ledge's level, nothing laid,
  is all there is of the row (`Grounds.afoot`), and its own square is
  what's asked a top, on the last of a way round to her too. Its top
  standing as she sits unsaid, its run to her plays on to its halt
  (the ledge's `strays` counts her sat unsaid as no change of mind).
  Its top gone, it falls at once where it is,
  stood with its bag on (`Grounds.halted`), in its drop, by itself and
  onto the highest ground under it, and is held there, the floor
  being nobody's tile, until her seat is said; then it goes on by the
  ways there are. On a real niri under load (2026-12-17) it was gone
  in that frame, and then ran on, hailed and stood where no window
  was.
- With no top under it and she gone from her seat, the row falls as
  one piece (`Grounds.falls`): letters, laid bag and puppy keep their
  places to one another and go down beside her, at her height however
  she comes down and at her fall's weight left to themselves, the puppy
  in its seated fall, and land where she does, it down on its
  haunches seven frames, shaking the fall off over her 320 ms where
  it's sat with its jaws free (six turns of two drawings, its body
  and feet still, `Grounds.thuds`; stood, lying, packed or holding a
  letter out it has no shake), and then as it was. A lying letter so moves
  with its ground gone, all of the row at one speed, and no other way
  but by the puppy. Where she leaves the row's side on her way down it
  falls on by itself to the top or the floor under her seat. The fall
  waits on no blink: she falls at once, in front of the window grown
  into the place, and the row is one piece with her.
- Landed where she sits, as on the floor of a workspace left empty,
  it lies as it lay. Landed on the floor with a window left, which is
  no seat, the puppy packs there and goes round by the screen's edge
  to her top (`Comes.rounds`, its ground the floor).

The row is on her window and goes where her window goes (Joel,
2026-12-16 06:19Z: "instead of staying fixed on the window it is
perched on, same with the dog & mail &etc"). Her own window moved
with her on it, put out of its stack or made another size, she rides
it to where it rests on niri's own spring and her screen says she's
`borne`; for as long as it does, the ledge is drawn as far from her
as it lay, in the turn she's there (`Grounds.borne`, the ledge's
`rides()`), so at her place where she rode from her seat, and
once more the turn she's set down, niri's slide ending between two
frames. Strolled off her seat as the ride began, the row drawn at
her place leapt that far in one frame, past her window's edge (a real
niri, 2026-12-18: 120 px, the letter out of sight, the bag cut in
half); set down so far off her seat that it isn't the row's, the
puppy lays out anew by its standing ways. Letters, bag and puppy keep
their places to her, what the
puppy was about plays on, nothing falls and nothing is packed, and a
puppy afoot on her top rides it too. A real niri, 2026-12-18: put out
of its stack with her on it, her window left the row to fall to the
floor. A fall is for ground truly gone: a window closed. Her screen
says `borne` in the turn it plans the ride, also where she was on a
walk already (`Shown.borne`, by the plan's first beat until a frame
steps it): said a turn late, the ledge heard the tiles moved first
and the row fell as she rode. Taken back
into a column it rides in the same, since her screen keeps the tiles
that last held her window while niri parks its tile (a real niri,
2026-12-18: letters and puppy as far out from her before, through and
after, nothing packed). Known wrong: where she can't be borne (her
window's new place inside another or off the screen, or she'd set off
already) she drops to the floor and walks to her seat, and the puppy
packs and goes after her as before; and a puppy waiting apart on a
top of its own doesn't ride hers. A puppy afoot that rode with her
runs on along her top to the bag's place and lays out there (a real
niri, 2026-12-18): set down a hair off her seat it found no way along
it, and sprang off by the screen's top.

Walking along her window's top as it is put out of its stack she
rides it too, on her window whatever her beat (E6N55C, 2026-12-18),
and a step short of her seat is set down at her seat:
`MarginCatFalls.js`'s `rides` finds her window by the row she stood
on. Put out to the right with every tile heard, as on a walk, it took
the column she left for hers and she rode nothing: she fell to the
floor a pixel short of her seat, the puppy afoot after her (a real
niri, 2026-12-18). The windows as they were are the ones her screen
kept as her seat last moved, and taken into the stack her own window's
word came before the window over it was told shrunk: kept across hers
still, nothing of them held her where she stood, and she fell the
same with that lookup mended (a real niri, the same day). `rides`
parts such rows first, as a walk's own are (`unlapped`). And niri
tells the put-out in four words, her window's new column number a
word before its new place: kept from that word her window is a column
of its own where it lay, under the one it was stacked with, the first
column there holds no row at her top, and she fell again (the same
niri, each word of its tiles printed). `rides` makes columns of one
left and right the one stack they were first (`stacked`). Known
wrong: no real niri has played this mend.

Her window made another size where it stands, she sat at her seat,
she rides its middle and the row rides with her, nothing packed (a
real niri, 2026-12-18: his width key through a half, two thirds and a
third beside a neighbour, she, letter and puppy 117 px a press as they
stood; on a lone column, which niri keeps centred, nothing moves). Off
her seat, as on a stroll, she keeps her share across it and walks the
rest, and it packs then. Her window made narrower than the row is no
ground gone: her seat is level with it yet, and it goes to her along
her top. Nor is her own
window moved from under them both, her seat said on it elsewhere and
she not yet off with it: the row holds where she sits until she goes
(`Grounds.reads`; a real niri at a sixteenth of its pace, 2026-12-18:
taken back into its stack, the tiles were heard before she rode, and
pile, bag and puppy fell to the floor and shook). Known wrong: she
walks off instead of riding there, and the row falls then; a
row part off the glass is judged by the part on it; and a window
between her top's end and both edges leaves the puppy no round from
the floor, and it springs; its top is asked only as her screen says
the tiles anew, so a top that stands under it and ends short of its
halt lets it run on off its end; and waiting apart on a top of its
own that's closed, it stands there yet.

On a move between workspaces the row rides off with the one she left
(below), and the puppy comes in behind her on the next
(`MarginCatComes.js`): once she's whole on her new seat's top and
walking to it, the ledge is drawn at her seat to be on the side she
came from, and it's in over that end of her top, in the jump it makes
from top to top where the top ends a gap short of the screen's edge,
its bag on and the letter somebody waits on in its jaws. It trails her
at her pace, never within 62 pixels of her as she walks and held by
the view where she tarries (`crowds`), halts at the bag's place under
a second after she sits, and lays the pile out. It's unseen until its
way keeps that distance, so she's some 94 pixels along her top as it
appears. Known wrong: where the end she came by is out in the screen,
her seat is too near it for the pile, or she's sat before it's told,
it comes only once she sits, as with new mail: over her top's end, or
along the tops (below); and no case runs what her screen hands the
ledge on a real move.

With new mail, or come after a workspace slid off with it, where the
pile's end of her top is out in the screen it comes to her along the
tops (`Comes.enters`, `Comes.arrives`; Joel, 2026-12-16 19:24Z: "the
puppy is not racing across the screen, he jumps up and down from the
top"). It's in over the screen's edge on the pile's side in its jump,
onto the top that ends within a bound of that edge, the nearest her
top's height first; it lands at its gallop with no stand, takes each
gap between tops in a jump and unlevel tops by a hop beside a side, as
it goes after her on them (`Hops.heads`), and comes down through its
trot for the last 64 pixels to its halt at the bag's place, the letter
somebody waits on in its jaws all the way. On his laptop it halts 2.9
seconds after the mail came along two halves; across three windows
side by side it was 3.2 on a real niri (2026-12-18), with the creep its
stops had then.
A way of over six seconds isn't taken (`Comes.LONGEST`, a cap and not
its pace): then, as where no top ends beside that edge, it drops in
beside her as above. Onto a stack's lower window from the next column
it's in along them in 5.6 seconds, where the creep made that 6.1 and a
drop from above. Its laying out after is under 2.6
seconds however many the letters, so the last of them lies still, or
the one somebody waits on is held out, inside the 8.5 seconds no
coming's news may take. Known wrong: its way in
is one stretch nothing cuts short until it's on her top; and gone
after her by the air it drops yet.

Where no top serves so, or where her next top has no room for it on the
side it comes by, it goes after her by
the air: with the bag on it springs from
where the bag was with no turn and no wag, gone in about 2.5 seconds
(2.3 with the letter somebody waits on in its jaws). It waits over
the screen's top, unseen, and drops at
the bag's place beside her new seat so its feet touch down a quarter of
a second after she sits; its landing is its hail, which she glances at.
The bag comes off at once, the pile comes out in one tug, two for a
fan, and one shove of its nose takes it home: laid about 2.4 seconds
after she sat, and then it goes to its seat as ever. With a letter
waited on it lands with that in its jaws, sweeps the rest out and
hurries to its seat with it: held out inside 2.6 seconds of her
sitting. On a long walk of hers the pile is away for her walk and two
seconds more, the puppy out of sight; onto a stack's lower window it
lands up to 0.6 s after her. The ledge
asks for this (`Letters.wants`' `after`) as she's off for another
window or sat there, and not along the top it stands on.

Where there's no room over her top under the screen's, or she's lifted
off her seat in his hand, it packs the slow way: the pile slid in
under the lip one letter after another under its lowered head, the bag
taken up onto its back. The letter somebody waits on stays in its jaws
(Joel, 2026-12-14: "i need to have some indication that something needs
me"): it gets up, goes to the bag with it and rakes the pile in under
the lip with a forepaw, reached and drawn back, twice for a long way,
so the pile is gathered up by a puppy that came for it and never by
itself; it shrugs the bag on with its jaws
never letting go, and it goes, comes and walks along her top with both,
so that letter is out of his sight only for as long as the puppy is. It
stands
with the bag on until she's off its top, so it never passes her, and goes out by the end on the
side she left by. At her new top it comes in by the end on the side she
came from, once she has sat, passing behind her where the pile lies on her
other side, sets the bag down and lays out again what he's seen laid
already, as it laid them the first time. Where the end on her side is
over six seconds off, it takes the pile's. Called away mid-round, it
stops at its next rest and packs from there, never mid-gesture.

Where her seat only moves along the top it stands on and she walks to it,
as off her seat with her window resized or moved under her, it goes
nowhere: it packs, waits with its bag on until
she sits, and walks to her along the top, turning about with its bag on
where she's behind it, never out behind an end and in again. It sets off
and stops over shorter steps, at her trot between, and lays out again
where the bag goes; the pile lies next on the side it stands on, where
that has room for it. A seat that moves again as it walks is followed
from where the bag goes, its bag on yet. Another window's top, another
ground line, or a top it stood past the end of, unseen, it leaves and
comes to by their ends as before.

Within 240 pixels of the pile nothing of it moves over two pixels a
frame (`AGENTS.md`'s bar). Further off than that it goes at her chase's
pace, four pixels a frame, past 480 pixels at its bolt, six, and on a
long way, 42 pixels further off yet, it races at eight, 480 a second
and 24 pixels a drawing, its fastest over the ground (E6N55C,
2026-12-18: at ten until then its drawings turned too slowly for the
ground under them, and at six all the way it was no dog that races,
Joel, 2026-12-16: "the puppy is not racing across the screen"), so no
way in is over six seconds on his laptop's top: 5.1 from the far end
of the widest. On his desk's screen, where a
pixel of its is two thirds of one of the screen's, those three are
six, nine and twelve, as fast to the eye on both, as her walk is
(`Trots.far`'s `glass`, which the view says from its pixel). Past 240
pixels it runs in four drawings the theme has of it with its bag on,
off in the first from whichever stride its trot was in and down to its
trot from the last, each shown three frames: its gallop's from its
bolt up, and short of that its canter's, the same four but the stretched one, upright in its
place (`Mail.DRAWN.canters`; E6N55C, 2026-12-18: "trot to 2 px a
frame, the canter at 3 to 5, the gallop at 6"). Its trot's drawings
skated there until 2026-12-16. No stride's drawing is shown under
50 ms anywhere, its hurried steps beside a stand three frames each
(`Trots.BRISK`) and its stride's drawing four where it goes a pixel a
frame beside the pile (`Trots.PACES`). Hurrying after her, the pile in its bag and none
where it stops, it keeps her pace to four pixels of its stop
(`Trots.BRAKES`) and steps those in three drawings, eleven frames, and
sets off the same: the pile's own bands there, twelve pixels stepped
and sixteen at a pixel a frame, were most of a second at each stop
(E6N55C, 2026-12-18: "at a quarter it reads as wading"), so its last
64 pixels are 41 frames where they were 56.

Moved to another workspace and back before the slide is done, the row
rides home with the workspace she left and goes on as it lay, the puppy
from the drawing it was held on (`MarginCatLetters.js`'s `slid()`, on her
screen's `doing.back`). Her screen says the slide over a call before it
says she's no longer moving, and the row was gone at once there until
2026-12-16.

Every case above holds the rule the round is planned with. That the view
asks it rightly, `MarginCatLedge.qml` reading what her screen hands it,
is held by `tests/margin-cat-ledge-view.qml`, which plays the ledge
through Quickshell from the account's own files
(`the-ledge-plays-what-her-screen-hands-it`): her setting off starts its
pack, her sitting its drop, a slide of the ground holds the row, a row
ridden home is kept, it's drawn past her top's end only on its way
in, and her setting off along level tops has it pack, stand and run
after her over the gap, held behind her where she tarries. It runs on
the clock, so it holds what was planned and how things
stand at each rest, and counts no frames. What her screen hands the
ledge is `MarginCatScreen.qml`'s, and needs niri.

## The Puppy's Visit at Play

The puppy's visit at play waits while a letter lies and until it has
trotted out after the last, since there is one puppy and it's by its
mail, and one called to its mail mid-visit fades where it played and
trots in with its bag.

Its visit at play keeps its way in and out, since her play stays, and the walk
he said that of is gone: four drawings on legs a pixel thick, 24 pixels square
beside a cat of 32. It trots in eight drawings at her size and in her shades,
each fore leg going with the hind leg across from it, its trunk dipping as a
pair lands, its head nodding, its ear flopping and its tail wagging, so no part
of it is carried stiff, which the theme's check holds each drawing to
(`every-puppy-pose-reads-as-one-puppy`). It stops on all four paws, bows to her
with its fore legs out and its rump high, and sits turned three quarters
her way as she answers. Her yarn is drawn at her size too, a third bigger than it was.
Whether the trot looks right now, his eye says on his own screen.

By her each pose of it was once one drawing held and then swapped for
the next (Joel, 2026-12-15 19:39Z: "i want more attention on the dog"):
it stood, held one bow most of a second, was sat a frame later and sat
frozen a second more, then faced the other way mid-trot. The guide says
how it's brought from each into the next now.

Up from its bow, and up from its sit, it stood side on for a drawing
before it turned, so in a quarter of a second it swung side on, three
quarters round and side on again (Joel, 16 December: "the puppy needs
more attention on the quality of its animations and natural flow of what
it does"). It rises from each straight into its stand three quarters
round (`puppyTurning`) now: from its bow to sit by her, and from its sit
to turn the other way and go.

Its turn about was that drawing facing her and then facing away, one
mirrored step. It goes through its head square on now (`puppyVeering`,
as its round's turn does): its head comes round to the front with its
body still the way it came, its body swings round under its head, and
its head goes on round the way it's going, each 70 ms, 310 ms from its
sit to its first stride. Its head is square on to him for 140 ms of
that, passing, and it's never sat so.

All its way in and all its way off she sat looking straight out past it,
so it came and went looked at by nobody. Her eyes go to it now for the
last second and a half of its way in, before her ear flicks as it stops;
and they follow it through its turn and a second and a half of its way
off, then she looks out front again (`MarginCatPuppy.followed`). Only
her eyes move, in the two drawings she glances along her ledge in, so
it's small: whether it reads at his laptop's size is his to say.

Until 2026-12-16 it came out from behind the end of her room and went
back behind it, which on a top that ends out in the screen was a puppy
cut off in open desktop (Joel, 06:19Z: "i see things like balls and
butterflies disappearing at a window edge instead of a screen edge").
`MarginCatPuppy.comes` now picks its way by where her room ends:

- at the screen's edge, it trots in from just past that edge, as before;
- at her top's own end, within its length and a half of the screen's
  edge, as his full-width columns' are with their 32-pixel gap, it comes
  from past the screen's edge and bounds the gap in one drawing
  (`puppyBounding`), a quarter of its height over the ground at the most;
- anywhere else (a window out in the screen, or room cut short by what
  she keeps off), it drops in beside the end from wholly over the
  screen's top, as her yarn does: its legs out, then down for the ground,
  squashed as it lands, one swing of its tail, and off in a whole stride.

It leaves the way it came: out over her top's end and the screen's
edge, from its stand into its gallop; where that end is out in the
screen, over the gap to the top beside and along the tops to the edge,
a jump over each gap (`Comes.exits`, `Comes.departs`); with no top
beside, in one bound off her top's end where the edge is within it;
and only where neither reaches the edge, by a gather and a spring back
up over the top. A fall of its own height takes 150 ms and none takes
over 600, so the drop adds 0.78 s to its coming at the most and 0.69 s to
its going; on his laptop, her top 32 pixels under the screen's, a third
of a second and a quarter. It never moves along as it falls, and the
room it's drawn within reaches the screen's edge only where it comes by
that edge. The mail round's puppy still comes from behind his room's
end; that's the ledge's to mend, with the same drawings and their bagged
twins.

## Her Glance at Her Puppy

On his mail round the puppy hails her as it comes to her, and looks up
at her from its seat now and then. Until 2026-12-16 she sat through
both looking straight out at Joel, so the two shared a window's top and
no scene (Joel, 06:19Z: "the puppy needs more attention on the quality
of its animations and natural flow of what it does"). Now she glances
its way: her eyes go a pixel toward the side the ledge lies on
(`lookingOver` to her right, `lookingAbout` to her left), the rest of
her as she sat, for as long as it hails her and 0.9 s at the least,
since its hail in passing is a quarter of a second and her eyes would
only flicker. She glances only sat at rest and watched: never going,
at play, stretching, in his hand or asleep, and the glance moves
nothing, so it ends no rest and starts no walk.

She tells it where she's going, too. The puppy followed her only once
she sat, so on a long way of hers (a window's side climbed whole is
seven seconds) the ledge lay empty for her walk and its own after
(Joel, 15 December: "follow after the kitty when I move windows"). Her
way is planned whole before her first step, so in the turn she sets off
for another window the ledge is handed her seat to be and the
milliseconds till she sits on it (`doing.bound`, from
`MarginCatShown.js`'s `bound()`), and again each time the way is
planned anew. It's null while she sits or plays, and on a workspace's
slide until niri has said her new column. Under the launcher's card her
clock is held and the time isn't said again, so she sits later than
told by as long as the card was up. With them go that seat's tile
(`bound.column`) and, for a walk, the tops her plan crosses in order
(`bound.tops`, from `tops()`), her own first and her seat's last: null
where her way is anything but walks along level tops and leaps over the
gaps between, so a climb, a fall, a top at another height or a floating
window says none, and so does a workspace's move. With those goes
every tile of her workspace any of which is on the glass, cut to it
(`bound.tiles`, from `glass()`), from the left and down each stack, so where her way is
a climb the puppy can still go by other tops, leap by leap. All are as
her plan had them, the tiles where niri will bring them to rest. What
the puppy makes of them is the ledge's. The same list is said beside
`bound` whatever she does (`doing.tiles`), sat too and never null, an
empty list where no tile is on the glass: the puppy's first
coming goes along those tops from the screen's edge (Joel, 2026-12-16
19:24Z: "the puppy is not racing across the screen, he jumps up and
down from the top").

## Her Yarn

Her yarn rolled in from behind her window's edge on a thread held there,
and went back behind it; it and her butterfly were drawn only within her
room, so each was cut off at a window's side with the desktop showing on
past it (Joel, 16 December: "i see things like balls and butterflies
disappearing at a window edge instead of a screen edge", and "the ball of
yarn should drop down from above and then when knocked off the side it
should unravel and disappear off the edge of the window down to the
bottom of the screen where it disappears").

Both are drawn over the whole screen now. The butterfly flies in over the
screen's edge and off over it. The yarn drops in from wholly over the
screen's top, two cells short of her paws, and bounces twice, lower each
time, wound and with no thread (`MarginCatYarn.js`'s `dropsIn()`). She
eyes it, bats it, leaps on it and pins it as before. Then her paw keeps
the thread's end where the ball's middle lay, and the ball pays its
thread out behind it (`sentOff()`): it rolls to her window's side,
slowing till its middle is over the corner, tips over, and falls beside
the window to under the screen's bottom, through the theme's three
unwinding drawings, smaller each, its thread lying from her paw along the
top and hanging down the side to it. Once it's gone she sets her paw
down, and the thread's end runs after it along the top and down the
side. The play is three seconds of rolling at the most, however wide her
window is.

The ball turns as a wheel does, an eighth of a turn a drawing, forward as
it rolls one way and back the other: a belt of strands through its middle
turns with it, level, rising, upright, falling, with its other windings
lying across the belt.

Where her window's side is at the screen's edge or past it, as his
full-width columns' are, there's no side in view to fall down: the ball
rolls off the screen's edge and its thread runs off after it along the
top. What she keeps off (the letters, the corner's things) limits only
where the ball comes to lie; sent off, it rolls over them. Known wrong:
it falls through a window lower down that it meets on its way, and one
floating over the side it falls down; the puppy on his mail round still
goes behind his room's edge, where at play he bounds or drops in (The
Puppy's Visit at Play).

## Her Butterfly

At rest it perches side on, its wings shut upright over its back. Its
body and its two feelers were drawn in the outline's dark, which the
gap's ground swallows, so what showed was a pale shape with no head; and
flying, its wings-up drawing was one pale slab a side with a line down
the middle, as a beetle's wing cases are from above (Joel, 16 December:
"the butterfly looks better, but still not good enough. it often still
reminds me of a beetle").

Perched, it has a teal body under its wings now, two feet, and two short
feelers with a lighter tip each reaching out before its head; its fore
wing is rounder and a row taller, over a hind wing shown whole. Wings up,
it is drawn as its other two beats are, an upper and a lower wing a side
with a waist between, only narrower, so no drawing of its beat is a slab.

Shown the drawings with nothing said of what they are, one reader took
the perched one for a butterfly or a moth first (60 in a hundred, a snail
or a sprout after), a second took the three of its beat for one (80 in a
hundred, the narrow one alone "a small X, a bow tie"), and a third, at
his laptop's size, was sure or fairly sure of each but the narrow one.
None said a beetle. Known wrong: perched, its body and feet can read as a
stem it sits on; and whether it is a butterfly to him is his to say, so
that stays owed.

## The Drawings Between Her Poses

Between her sit, where she faces him, and anything in profile, her whole
head, her trunk and her tail were somewhere else from one frame to the
next. In `halfTurned` she's still sat, her head half round and between
the two sizes, her chest up off her haunch, her tail half lifted. Any
stand or crouch that follows her sit or one of her sat poses is drawn so
for its first four frames, and any that her sit follows for its last
four, wherever she walks, climbs, hops or pounces. Where she sets off
walking or running straight from a sat pose, as after her butterfly or up
to her yarn, or stops into one, with no stand between, it's that sat
pose's own last four frames, or first. A hold too short to show its own
drawing besides keeps its own. Into a stretch and out of it, where each
drawing is held an eighth of a second, it's held as long as the rest.

Sat, she's drawn turned the way she last went, her tail to that side of
her; turned the other way her tail is on the other side and she's six
columns over in her square. So wherever she turned about, to play the
other way, to walk back from a play or to follow his keys back, her tail
jumped across her and she jumped over with it. In `turnedAbout` she
faces him in the middle of her square, her tail swung behind her. A
route's first hold, where she sat turned the other way before it, opens
on it, ahead of its half turn where it has one: four frames, or two where
the hold is too short for four and its half turn both. A sat hold closes
on it where the beat after faces the other way. A play began turned left
whichever way she sat; it begins turned the way she sat now.

## The Side of a Window Past the Screen's Edge

Joel's columns are the screen's width less a gap each side, and the gaps
are as wide as she is. niri lays the next column a gap past the one in
view, so its near side is at the screen's very edge: the strip she
climbs beside the window in view is that window's side and the side of
the one out of sight alike. Her routes took either, whichever the search
came to first, and on the one out of sight she climbed with her paws to
the screen's edge and leapt the gap at its top (Joel, 16 December: "i
still see the cat climbing up the side of the screen instead of the
window often"). A side is one she can hang by only where some of its
window shows (`MarginCatLedges.js`'s `hangs()`): her routes from the
floor and across a gap, her way up from under the screen, the corners
and feet she catches between workspaces, a corner grabbed in a fall and
the side she's taken to hang by when a walk is cut short all ask it.
Caught in a lane between two windows that both show, she still keeps the
side she's drawn turned to.

Down such a side to a seat on the floor she drops the last of it, and
she walked the floor from there a quarter turn round, as she had hung:
she drops on her feet now. And a seat on the floor was taken for one on
the tops, so she walked the top to over it and then straight down the
window's face; she goes round by a side.

Two more moments had her paws to the screen's edge on the right side.
Come along the floor to under it, she walked into the strip with her
back to the window, crouched and sprang as she stood, and was drawn
reared against the screen's edge for a tenth of a second before she
twisted round to climb. She turns to the window first now, a turn of
its own as at a route's start, then crouches and springs paws to it
(`MarginCatPaths.js`'s `ontoSide()`). And come in from the workspace
above she peered in over the screen's top, by a top's corner, hung as
her last heading had her, which at a corner by the screen's edge was
with her feet to that edge, for more than a second before she dropped.
She hangs there as on the side she came down by
(`MarginCatStacked.js`'s `below()`).

## A Workspace Going Up or Down Under Her

Joel, 16 December: "the cat still stays fixed on the screen when moving
workspaces instead of staying fixed on the window it is perched on, same
with the dog & mail &etc". Two things were behind it.

Under three fingers niri holds a screen's workspaces between two, and
said nothing of it till they lifted, so she, the puppy, her toys and the
mail stayed on the glass as her window went. niri is patched to say it
(`modules/niri/says-a-dragged-switch.patch`): how far below its rest the
workspace in front is drawn, and how fast, while his fingers hold it and
once more as they lift. The windows daemon keeps that word beside a
dragged view's and the shell hands it on (`Niri.switchDragged`). All of
them are drawn that far down (`MarginCatCarried.js`'s `liftHeard()` and
`dragFrame()`; the screen's `lifted`). Let go, it springs to nought from
where it was and as fast, and where he let go onto another workspace it
adds to the move that workspace's word sets off: niri's spring is
linear, so the two together are the one slide niri draws. The word of
his letting go and the word of the next workspace come by two watches
and in either order, so a lift still held as the workspace changes is
let go as it was last said, and a word of its letting go that comes
after is dropped. The patched niri runs from his next sign-in after the
update that carries it; until then nothing is said and nothing changes.

By a key she has always ridden her window off and walked in over the
next. What stood beside her did not: her play was halted, so the yarn
and the puppy faded where they stood on the glass, and the ledge's mail
went at once. They ride off now with the workspace she left, drawn as
far off as niri's slide has carried it (`MarginCatStacked.js`'s
`leftBy()`; the screen's `rodeOff`), and are dropped once the slide has
them out of sight. The ledge is told the ground under it slides
(`doing.sliding`, true through a held swipe too) and holds its row as it
lay for that long (`MarginCatLetters.js`'s `rides()`; the ledge's
`slides()`): it settles nothing, the puppy's clock is stopped on the
drawing it was on, and its idles wait. In the turn the slide ends the
row is settled again, not a turn later, when it would be drawn once
where it lay with nothing sliding it. Where she moved to another
workspace as it slid she's read as moving yet (`slid()`), so the row is
gone and the puppy's following begins from her next seat, even where
that seat is where her last was; a swipe let go back where it began is
no move, and the puppy goes on from the drawing it was held on.

A jump of several workspaces at once, to one by its number or to a
session picked in the launcher, was taken as a move of one. niri slides
past all between in the one spring (its `monitor.rs`), so the workspace
she left goes that many times as far in the same while: on a jump of
three she and what rode off went a third as fast as her window, which
left them behind it on the glass. The screen says how many now (`way`,
the count down, under nought up), and she, her toys, the puppy and the
mail go as far (`moves()`'s `lift`, `leftBy()`).

Two workspaces down by two presses, the second before the first slide
was done, dropped what was riding off where the slide had it, and put
the ledge back on the glass to ride off a second time. A second move
has niri drop the first slide where it is and spring from rest there to
the workspace it goes to now (its `monitor.rs`), so that is what she and
what rides off do: on from where the first slide had them, to as many
workspaces off as theirs then is (`ranBefore()` says where and how
many; `moves()`'s `lift` and `leftBy()` take it as `before`). They were
drawn as the two slides added, which ran what rode off ahead of its
window, and she set off as from rest, so the two parted by what was
left of the first slide. Her way on is laid from the window she rode,
as far down as the first slide had it (`MarginCatTiles.js`'s
`lowered()`; the screen's `spaceLeft` stays the workspace she was on),
where it was laid from the workspace she only passed. Moved back instead, they ride home with their
workspace (`backHome()`): what rode off stands where it stood, what her
halted play left there goes as a play cut short does, and she sits
where she sat, or walks on to a seat that moved, where she had been
sent across a gap from the workspace she never reached. A move begun
once the slide before is done sets off from rest, as it did. Ridden
home, the ledge is told so (`doing.back`) a step before it's told the
slide is over: in that turn she still reads as moving, which the ledge
takes for her going to another window, and her puppy would pack to
follow her from a row that never left. It holds until her next move
between workspaces sets off. Under the launcher's card she's put on
her seat at once and what rode off is dropped, so nothing is told.

Known wrong, and owed: niri's spring keeps no speed from the slide it
drops (its own FIXME), and should that be mended there this follows
it; home again after a move the ledge's row is gone at once, as after
any move; under the
launcher's card they go at once, as no frame of the slide is asked
there; asleep, in the overview or on a workspace two screens share she
is still held to the glass; and nothing rides in with the window she
arrives on, where the puppy's following begins as it did.

## What a Change of Drawing Costs

Inside a walk of hers the shell's own thread ran at a fifth of a core on Joel's laptop, half
of it under a frame's step, and his keys landed late (2026-12-18: a chord 55 ms behind his
fingers). The step itself was not the cost. Each drawing was a `Repeater` whose model was the
drawing's runs of one shade, a new list at each change, so Qt let go every rectangle and made
them all again: 238 to 254 for a drawing of her walk, 177 to 231 for one of the puppy's, eight
drawings to a stride, about a thousand rectangles a second. Run in Qt's engine over her eight
walking drawings, a change cost 8 to 10.6 ms.

Now a drawing that changes is a `PixelCells` (`modules/quickshell/PixelCells.qml`): it keeps
the last twelve drawings it showed laid, each in a place of its own, and only shows one and
hides the rest, 0.04 ms a change by the same run. A drawing is known by its rows' text, since
a turned drawing is a new list each time it's turned, the laid bag's among them. Her own
drawing, the yarn's, the butterfly's and the visiting puppy's are each one on her screen, and
every drawing of the ledge's row is one (`MarginCatRow.qml`'s `Drawn`). Past twelve the one
shown longest ago gives way (`Pixels.kept`), and is laid again when it next comes.

Known wrong, and owed: it's not measured on his laptop yet; a drawing's first showing costs
what every showing did; a dozen laid drawings to each thing is about 3,000 rectangles held for
her and as many for her puppy; and what a frame's step still wakes that makes nothing (the
ledge's `doing`, her report) is not cut by this.
