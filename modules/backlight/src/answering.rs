//! How the daemon answers what it hears: the light and the warmth read,
//! the switch and the night, the relay starting, a wake, the lid, a screen
//! coming or going, and the steps each level takes toward what it wants.

use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use zbus::Connection;

use crate::beside;
use crate::dbus::{Refused, RelayProxy, relay_for, set_warmth};
use crate::evening::local_minute;
use crate::night::Place;
use crate::panel::Panel;
use crate::pick::{Change, Unpicked, pick_toward};
use crate::screen::Screen;
use crate::switch::Said;
use crate::warmth::{WHITE, Warmth};
use crate::{Backlight, PANEL_RESTS, RELAY_RESTS, ask, kept_say, night, switch, wall, write_whole};

/// How often the clock is looked at for the evening's dimming: each look
/// takes it a thirtieth of the way in, which gathers until it's worth the
/// light's own least move (steer.rs) before the screen moves.
const EVENING_LOOKS: Duration = Duration::from_mins(1);

impl Backlight<'_> {
    /// The light changed. The first light heard teaches the curve the
    /// brightness the screen already has. The keyboard's level isn't read
    /// here: on a Dell each read is a firmware call, which fails under a
    /// build's memory pressure, and the light sensor reports ten times a
    /// second. It's read when a step is due (`keyboard_step`), which is where
    /// a level Joel set with the key has to win.
    pub(crate) fn heard(&mut self, lux: f64) {
        let shown = self.screen.level_of(self.seen);
        if self.follow.heard(lux, shown, Instant::now()) {
            self.keep();
        }
        if let Some((keys, _)) = &mut self.keyboard {
            keys.heard(lux, Instant::now());
        }
        self.warm(|warmth, now| warmth.light(lux, now));
    }

    /// The room's light changed warmth.
    pub(crate) fn warmed(&mut self, kelvin: f64) {
        self.warm(|warmth, now| warmth.room(kelvin, now));
    }

    /// Serves Joel's say over the warmth, where there's a warmth to set,
    /// starting from what he last said. Gives the bus it's served on and
    /// what he says through it: whether it follows the room, and whether
    /// the night light is on.
    pub(crate) async fn serve_switch(&mut self) -> Option<(Connection, Said)> {
        let warms = self.warmth.is_some().then(|| {
            let follows = kept_say(&self.switch);
            if !follows {
                eprintln!("<6>the screen keeps its own white, as Joel said");
            }
            self.night.on = kept_say(&self.night.switch);
            if !self.night.on {
                eprintln!("<6>the night light is off, as Joel said");
            }
            follows
        });
        if let Some(follows) = warms {
            self.warm(|warmth, now| warmth.follow_the_room(follows, now));
        }
        match switch::serve(warms.map(|follows| (follows, self.night.on))).await {
            Ok(served) => Some(served),
            Err(error) => {
                eprintln!("<4>can't take Joel's picks and say over the screen: {error}");
                None
            }
        }
    }

    /// Joel picked a brightness through the bus: it's written here, after
    /// any step on its way has landed, and learned as any pick is. The
    /// steps written, or why none were, for the asker.
    pub(crate) async fn picked(&mut self, change: Change) -> Result<u32, String> {
        let session = &self.session;
        let name = &self.screen.name;
        let set = |steps| async move { session.set_brightness("backlight", name, steps).await };
        let why = match pick_toward(&self.screen, &mut self.seen, change, set).await {
            Ok(steps) => {
                self.chose(steps);
                return Ok(steps);
            }
            Err(Unpicked::Unread(error)) => format!("can't read the backlight: {error}"),
            Err(Unpicked::Unset(error)) => format!("can't set Joel's pick: {error}"),
        };
        eprintln!("<4>{why}");
        Err(why)
    }

    /// Joel said whether the night light is on: it's kept, and the night
    /// is looked at again at once.
    pub(crate) fn night_switched(&mut self, on: bool) {
        if self.night.on == on {
            return;
        }
        self.night.on = on;
        if on {
            eprintln!("<6>the night light is on, as Joel said");
        } else {
            eprintln!("<6>the night light is off, as Joel said");
        }
        if let Err(error) = write_whole(&self.night.switch, switch::kept(on)) {
            eprintln!("<4>can't keep Joel's say over the night light: {error}");
        }
        self.look_at_night();
    }

    /// What the night light wants now, where whereabouts says the laptop
    /// is, given to the warmth, with when to look again; with no place
    /// known, or the light off, it wants the screen's own white.
    fn look_at_night(&mut self) {
        let place = fs::read_to_string(&self.night.whereabouts)
            .ok()
            .and_then(|text| Place::read(&text));
        let now = wall();
        let plan = place.map(|place| night::plan(now, place, self.night.white));
        if plan.is_some() != self.night.plan.is_some() {
            if plan.is_some() {
                eprintln!("<6>the night light follows the sun where the laptop is");
            } else {
                eprintln!("<5>the night light waits to know where the laptop is");
            }
        }
        self.night.plan = plan;
        let next = plan.map_or(now + night::UNPLACED, |plan| plan.next);
        let wait = u64::try_from(next - now).unwrap_or_default();
        self.night.due = Some(Instant::now() + Duration::from_millis(wait));
        let kelvin = match plan {
            Some(plan) if self.night.on => plan.kelvin,
            _ => WHITE,
        };
        // Said as the evening's ease begins and the morning's ends, rather
        // than for each of its fifty steps.
        if (kelvin < WHITE) != (self.night.wants < WHITE) {
            if kelvin < WHITE {
                eprintln!(
                    "<6>the night light warms the screen toward {} K",
                    self.night.white
                );
            } else {
                eprintln!("<6>the night light gives the screen back its own white");
            }
        }
        if kelvin != self.night.wants {
            self.night.beside.look_now(Instant::now());
        }
        self.night.wants = kelvin;
        if let Some((warmth, _)) = &mut self.warmth {
            warmth.night(kelvin, Instant::now());
        }
        // Said even when the warmth holds, since the night's times moved.
        self.say_warmth();
    }

    /// Joel said whether the warmth follows the room: it's kept, and the
    /// screen goes to the room's warmth or back to its own white.
    pub(crate) fn switched(&mut self, follows: bool) {
        if self
            .warmth
            .as_ref()
            .is_some_and(|(warmth, _)| warmth.follows() == follows)
        {
            return;
        }
        if follows {
            eprintln!("<6>the screen's warmth follows the room again, as Joel said");
        } else {
            eprintln!("<6>the screen goes back to its own white, as Joel said");
        }
        if let Err(error) = write_whole(&self.switch, switch::kept(follows)) {
            eprintln!("<4>can't keep Joel's say over the warmth: {error}");
        }
        self.warm(|warmth, now| warmth.follow_the_room(follows, now));
    }

    /// A program that keeps its own colours came to the front, or none is
    /// there now (front.rs): while one is, the screens hold their own white
    /// and their brightness, and after it they follow again.
    pub(crate) fn in_front(&mut self, keeps: Option<String>) {
        let held = keeps.is_some();
        if held == self.night.beside.keeps_white() {
            return;
        }
        match keeps {
            Some(program) => eprintln!(
                "<6>{program} keeps its own colours, so the screens hold their own white and \
                 brightness"
            ),
            None => eprintln!("<6>the screens' white and brightness follow again"),
        }
        let now = Instant::now();
        self.follow.keep_still(held);
        self.night.beside.keep_white(held, now);
        // Told directly rather than through `warm`, which would take the
        // glide for one toward the room's light.
        if let Some((warmth, _)) = &mut self.warmth {
            warmth.keep_white(held, now);
        }
        self.say_warmth();
    }

    /// Tells the shell how the warmth stands, when that changed: the
    /// warmth, whether it follows the room, whether a sensor sees colour
    /// and the room's settled colour while the screen follows it (warmth.rs
    /// says why it's settled first), and the night light, on or
    /// off, its white, and the sunset and sunrise of the night under way
    /// or the next, or null for both while where
    /// the laptop is isn't known.
    fn say_warmth(&mut self) {
        let Some((warmth, _)) = &self.warmth else {
            return;
        };
        let (sunset, sunrise) = self
            .night
            .plan
            .and_then(|plan| plan.night)
            .map_or(("null".into(), "null".into()), |night| {
                (night.sunset.to_string(), night.sunrise.to_string())
            });
        let room = warmth
            .room_white()
            .map_or_else(|| "null".into(), |kelvin| kelvin.to_string());
        let text = format!(
            "{{\"kelvin\": {}, \"followsTheRoom\": {}, \"seesColour\": {}, \"roomWhite\": {room}, \
             \"nightLight\": {}, \"nightWhite\": {}, \"sunset\": {sunset}, \
             \"sunrise\": {sunrise}}}\n",
            warmth.stands(),
            warmth.follows(),
            self.sees,
            self.night.on,
            self.night.white,
        );
        if self.noted.as_deref() == Some(text.as_str()) {
            return;
        }
        match write_whole(&self.note, &text) {
            Ok(()) => self.noted = Some(text),
            Err(error) => eprintln!("<4>can't tell the shell the screen's warmth: {error}"),
        }
    }

    /// What sets the warmth started again, at its own white.
    pub(crate) fn relay_started(&mut self) {
        if self.warmth.is_some() {
            eprintln!("<6>the screens' warmth started again at {WHITE} K");
        }
        self.relay_down = None;
        self.night.beside.forget(Instant::now());
        self.warm(Warmth::reset);
    }

    /// Sets each screen beside the panel that hasn't it to the night
    /// light's white, or its own by day (beside.rs), and says when the
    /// night first reaches one. A screen niri isn't showing yet is asked
    /// again at the next look; any other refusal lets them all be a while.
    async fn warm_beside(&mut self, now: Instant) {
        let Some((_, relay)) = &self.warmth else {
            return;
        };
        let bus = relay.inner().connection().clone();
        self.night.beside.looked(now);
        let panel = self.screen.connector();
        let shown = beside::shown(Path::new("/sys/class/drm"), panel.as_deref());
        let kelvin = if self.night.beside.keeps_white() {
            WHITE
        } else {
            self.night.wants
        };
        for screen in self.night.beside.owed(&shown, kelvin, now) {
            let answer = match relay_for(&bus, &screen).await {
                Ok(relay) => ask::twice(ask::MOMENT, || set_warmth(&relay, kelvin)).await,
                Err(error) => Some(Err(Refused::Else(error.to_string()))),
            };
            let why = match answer {
                Some(Ok(())) => {
                    if self.night.beside.took(&screen, kelvin) && kelvin < WHITE {
                        eprintln!("<6>the night light warms {screen} toward {kelvin} K");
                    }
                    continue;
                }
                Some(Err(Refused::NotShown)) => {
                    self.night.beside.missed(&screen, now);
                    continue;
                }
                Some(Err(Refused::Else(why))) => why,
                None => "wl-gammarelay-rs didn't answer".to_owned(),
            };
            eprintln!("<4>can't warm {screen}, so the screens beside the panel are let be: {why}");
            self.night.beside.rest(now + RELAY_RESTS);
            return;
        }
    }

    /// Tells the warmth of a change, and says when that starts a glide.
    fn warm(&mut self, change: impl FnOnce(&mut Warmth, Instant)) {
        let Some((warmth, _)) = &mut self.warmth else {
            return;
        };
        let idle = warmth.going().is_none();
        change(warmth, Instant::now());
        // Going back to white when Joel asked is said where he asked.
        if let (true, Some(to), true) = (idle, warmth.going(), warmth.follows()) {
            eprintln!("<6>warms the screens toward {to} K for the room's light");
        }
        self.say_warmth();
    }

    /// Takes the next step of the warmth's glide, once it's due.
    async fn warmth_step(&mut self, now: Instant) {
        if self.relay_down.is_some_and(|until| now < until) {
            return;
        }
        let Some((warmth, relay)) = &mut self.warmth else {
            return;
        };
        let Some(kelvin) = warmth.step(now) else {
            return;
        };
        let relay: &RelayProxy = relay;
        let refused = match ask::twice(ask::MOMENT, || set_warmth(relay, kelvin)).await {
            Some(Ok(())) => {
                warmth.set(kelvin, now);
                return;
            }
            Some(Err(refused)) => refused,
            None => Refused::Else("wl-gammarelay-rs didn't answer".to_owned()),
        };
        // Where the compositor can't hold gamma, every one of the night's
        // fifty steps would ask again and fail: what sets the warmth is let
        // be until it starts again by itself, or a while has passed, since
        // nothing but a set starts it on the bus. A panel that isn't showing
        // is looked at again sooner, since it shows again unannounced.
        let rest = match refused {
            Refused::NotShown => {
                eprintln!("<5>the panel isn't showing, so its warmth waits for it");
                PANEL_RESTS
            }
            Refused::Else(why) => {
                eprintln!("<4>can't set the screens' warmth, so it's let be a while: {why}");
                RELAY_RESTS
            }
        };
        warmth.abandon();
        self.relay_down = Some(now + rest);
    }

    /// Reads the keyboard's level, which its key may have changed unheard,
    /// says when Joel set it, and gives it.
    fn keyboard_read(&mut self) -> Option<u32> {
        let (keys, keyboard) = self.keyboard.as_mut()?;
        match keyboard.level() {
            Ok(level) => {
                if keys.saw(level) {
                    eprintln!(
                        "<6>the keyboard light is at {level} of {}, as set",
                        keyboard.max
                    );
                }
                Some(level)
            }
            Err(error) => {
                eprintln!("<4>can't read {}: {error}", keyboard.name);
                None
            }
        }
    }

    /// Sets the keyboard's light once the light has held (follow.rs).
    async fn keyboard_step(&mut self, now: Instant) {
        // The level is read only when there's a change to make, since each
        // read is a firmware call and this runs with every screen step.
        if !self
            .keyboard
            .as_ref()
            .is_some_and(|(keys, _)| keys.is_due(now))
        {
            return;
        }
        // Unread, the level can't be known to be anybody's but Joel's, so
        // what the light asked for is let go.
        let Some(was) = self.keyboard_read() else {
            if let Some((keys, _)) = &mut self.keyboard {
                keys.forget();
            }
            return;
        };
        let lux = self.follow.lux().unwrap_or_default();
        let Some((keys, keyboard)) = &mut self.keyboard else {
            return;
        };
        let Some(level) = keys.due(now) else {
            return;
        };
        eprintln!("<6>follows {lux:.0} lux with the keyboard light at {level}");
        if let Err(error) = self
            .session
            .set_brightness("leds", &keyboard.name, level)
            .await
        {
            eprintln!("<4>can't set the keyboard light: {error}");
            keys.unset(was);
        }
    }

    /// The machine woke. The night's next look is counted on a clock that
    /// stops while it sleeps, so the sun is looked at again now rather
    /// than up to an hour late.
    pub(crate) fn woke(&mut self) {
        self.night.due = Some(Instant::now());
    }

    /// logind says the lid opened or shut (panel.rs).
    pub(crate) fn lid(&mut self, shut: bool) {
        if let Some(shut) = self.lid.said(shut, Instant::now()) {
            self.lid_is(shut);
        }
    }

    /// The laptop's own panel, looked at while logind says the lid is shut:
    /// lit, the compositor has seen the lid used, so it's open.
    fn look_at_panel(&mut self, now: Instant) {
        let lit = self.panel.as_ref().is_some_and(Panel::lit);
        if let Some(shut) = self.lid.looked(lit, now) {
            if !shut {
                eprintln!("<6>the lid's switch says shut, but its own screen is lit for someone");
            }
            self.lid_is(shut);
        }
    }

    /// The lid opened or shut, and the light heard is the lid's until it
    /// opens (follow.rs).
    fn lid_is(&mut self, shut: bool) {
        if let Some((keys, _)) = &mut self.keyboard {
            keys.lid(shut);
        }
        self.warm(|warmth, now| warmth.lid(shut, now));
        // A lid opening is most often a wake, heard before logind says so.
        if !shut {
            self.woke();
        }
        if !self.follow.lid(shut) {
            return;
        }
        if shut {
            eprintln!("<6>the lid is shut, so the light it hears is its own");
        } else {
            eprintln!("<6>the lid is open");
        }
        self.say_level(self.screen.level_of(self.seen));
    }

    /// The brightness was written. Unless this daemon wrote it, Joel picked
    /// it.
    pub(crate) fn screen_changed(&mut self) -> io::Result<()> {
        if let Some(steps) = pick_heard(&self.screen, &mut self.seen, self.wrote)? {
            self.chose(steps);
        }
        Ok(())
    }

    /// Joel picked this brightness: any move stops, the curve learns it for
    /// the light there is, unless the lid is shut, and the shell is told.
    fn chose(&mut self, steps: u32) {
        self.wrote = None;
        let level = self.screen.level_of(steps);
        if let Some(lux) = self.follow.chose(level) {
            if self.follow.holding() {
                self.keep_floor();
                eprintln!(
                    "<6>holds {:.0}% for the evening, and dims no further at {lux:.0} lux",
                    level * 100.0
                );
            } else {
                self.keep();
                eprintln!("<6>learns {:.0}% for {lux:.0} lux", level * 100.0);
            }
        }
        if let Err(error) = write_whole(&self.chosen, &format!("{level:.3}\n")) {
            eprintln!("<4>can't tell the shell about the pick: {error}");
        }
        self.say_level(level);
    }

    /// Tells the shell the level the screen settled at, the light it was
    /// heard in, what the curve asks for that light, and whether the screen
    /// follows the light now, a fact a line, its name and its value apart
    /// by a tab, as the desk's facts are (`$XDG_RUNTIME_DIR/backlight-now`,
    /// read by Screens' Brightness).
    fn say_level(&mut self, level: f64) {
        let heard = self.follow.lux().map_or_else(String::new, |lux| {
            let asks = self.follow.asks(lux);
            format!("lux\t{lux:.0}\nasks\t{asks:.3}\n")
        });
        let following = if self.follow.following() { "yes" } else { "no" };
        let text = format!("level\t{level:.3}\n{heard}following\t{following}\n");
        if self.level_said.as_deref() == Some(text.as_str()) {
            return;
        }
        match write_whole(&self.now_file, &text) {
            Ok(()) => self.level_said = Some(text),
            Err(error) => eprintln!("<4>can't tell the shell the screen's level: {error}"),
        }
    }

    /// Keeps what the curve has learned, for the next time the daemon starts.
    fn keep(&self) {
        if let Err(error) = write_whole(&self.learned, &self.follow.curve().write()) {
            eprintln!("<4>can't keep what was learned: {error}");
        }
    }

    /// Keeps what Joel set in the evening, beside the curve, so the evening
    /// never dims past it there after a restart either.
    fn keep_floor(&self) {
        let Some(floor) = self.follow.floor() else {
            return;
        };
        if let Err(error) = write_whole(&self.learned.with_file_name("evening"), &floor.write()) {
            eprintln!("<4>can't keep what was set in the evening: {error}");
        }
    }

    /// When to step next (follow.rs).
    pub(crate) fn wake(&self) -> Option<Instant> {
        let keys = self.keyboard.as_ref().and_then(|(keys, _)| keys.wake());
        let warmth = self.warmth.as_ref().and_then(|(warmth, _)| warmth.wake());
        // A glide waits on what sets the warmth while it's let be.
        let warmth = match self.relay_down {
            Some(until) => warmth.map(|due| due.max(until)),
            None => warmth,
        };
        let night = self.warmth.as_ref().and(self.night.due);
        let beside = self.warmth.as_ref().and(self.night.beside.wake());
        [
            self.follow.wake(Instant::now()),
            keys,
            warmth,
            night,
            beside,
            self.evening_due,
            self.lid.wake(),
        ]
        .into_iter()
        .flatten()
        .min()
    }

    /// What tonight's evening leaves of the brightness by the local clock
    /// now, given to the light's following, with the clock and rhythm's
    /// profile looked at again in a minute. Said as the clock's evening
    /// begins and as its morning ends, and when what it follows moves,
    /// rather than at each minute's step.
    fn look_at_evening(&mut self, now: Instant) {
        let Some(tonight) = self.evening.as_mut() else {
            self.evening_due = None;
            return;
        };
        let (evening, follows) = tonight.look();
        if let Some(follows) = follows {
            eprintln!("<6>{follows}");
        }
        let share = local_minute(wall()).map_or(1.0, |minute| evening.share(minute));
        let was = self.follow.clock();
        if (share < 1.0) != (was < 1.0) {
            if share < 1.0 {
                eprintln!("<6>the evening eases the screen dimmer");
            } else {
                eprintln!("<6>the morning gives the screen back its brightness");
            }
        }
        let shown = self.screen.level_of(self.seen);
        self.follow.dims(share, shown, now);
        self.evening_due = Some(now + EVENING_LOOKS);
    }

    /// Starts the move the light asked for once it's due, and takes the next
    /// step of the move under way.
    pub(crate) async fn step(&mut self) {
        let now = Instant::now();
        if self.warmth.is_some() && self.night.due.is_some_and(|due| due <= now) {
            self.look_at_night();
        }
        if self.warmth.is_some() && self.night.beside.wake().is_some_and(|due| due <= now) {
            self.warm_beside(now).await;
        }
        if self.evening_due.is_some_and(|due| due <= now) {
            self.look_at_evening(now);
        }
        if self.lid.wake().is_some_and(|due| due <= now) {
            self.look_at_panel(now);
        }
        self.keyboard_step(now).await;
        self.warmth_step(now).await;
        let from = self.screen.level_of(self.seen);
        if let Some(to) = self.follow.start(from, now) {
            let lux = self.follow.lux().unwrap_or_default();
            eprintln!(
                "<6>follows {lux:.0} lux from {:.0}% to {:.0}%",
                from * 100.0,
                to * 100.0
            );
        }
        let Some(level) = self.follow.step(now) else {
            return;
        };
        let session = &self.session;
        let name = &self.screen.name;
        let taken = step_toward(
            &self.screen,
            &mut self.seen,
            &mut self.wrote,
            level,
            |steps| async move { session.set_brightness("backlight", name, steps).await },
        )
        .await;
        match taken {
            Stepped::Picked(steps) => self.chose(steps),
            Stepped::There => {}
            Stepped::Wrote(steps) => {
                // The move's last step is where the level settles.
                if !self.follow.moving() {
                    self.say_level(self.screen.level_of(steps));
                }
            }
            Stepped::Unread(error) => {
                eprintln!("<4>can't read the backlight: {error}");
                self.follow.abandon();
            }
            Stepped::Unset(error) => {
                eprintln!("<4>can't set the backlight: {error}");
                self.follow.abandon();
            }
        }
    }
}

/// What a step of a move did.
#[derive(Debug)]
pub(crate) enum Stepped {
    /// A pick had landed since the last step, so the move stops for it.
    Picked(u32),
    /// The panel was already at the step.
    There,
    /// The step was written.
    Wrote(u32),
    /// The panel couldn't be read.
    Unread(io::Error),
    /// logind wouldn't set the step.
    Unset(zbus::Error),
}

/// The pick the panel shows, if it moved since it was last `seen` to a
/// level this daemon didn't write, `seen` kept as it now reads.
fn pick_heard(screen: &Screen, seen: &mut u32, wrote: Option<u32>) -> io::Result<Option<u32>> {
    let steps = screen.brightness()?;
    if steps == *seen {
        return Ok(None);
    }
    *seen = steps;
    Ok((Some(steps) != wrote).then_some(steps))
}

/// One step of a move toward `level`, written through `set`: a pick that
/// landed since the last step, and isn't heard yet, stops the move rather
/// than being stepped over.
async fn step_toward<F, Set>(
    screen: &Screen,
    seen: &mut u32,
    wrote: &mut Option<u32>,
    level: f64,
    set: Set,
) -> Stepped
where
    Set: FnOnce(u32) -> F,
    F: Future<Output = zbus::Result<()>>,
{
    match pick_heard(screen, seen, *wrote) {
        Ok(Some(steps)) => return Stepped::Picked(steps),
        Ok(None) => {}
        Err(error) => return Stepped::Unread(error),
    }
    let steps = screen.steps_for(level);
    if steps == *seen {
        return Stepped::There;
    }
    *wrote = Some(steps);
    match set(steps).await {
        Ok(()) => Stepped::Wrote(steps),
        Err(error) => Stepped::Unset(error),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    /// A panel of 100 steps at `steps`, in a folder gone when the test is.
    struct Panel(PathBuf);

    impl Panel {
        fn at(test: &str, steps: u32) -> Self {
            let root =
                std::env::temp_dir().join(format!("answering-{}-{test}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            let dir = root.join("stand-in");
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("type"), "raw\n").unwrap();
            fs::write(dir.join("max_brightness"), "100\n").unwrap();
            fs::write(dir.join("brightness"), format!("{steps}\n")).unwrap();
            Panel(root)
        }

        fn screen(&self) -> Screen {
            Screen::find(&self.0).unwrap().unwrap()
        }

        fn write(&self, steps: u32) {
            fs::write(self.0.join("stand-in/brightness"), format!("{steps}\n")).unwrap();
        }
    }

    impl Drop for Panel {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[tokio::test]
    async fn a_pick_before_a_step_stops_the_move() {
        let kept = Panel::at("before", 80);
        let panel = &kept;
        let screen = panel.screen();
        let (mut seen, mut wrote) = (80, None);
        panel.write(70);
        let taken = step_toward(&screen, &mut seen, &mut wrote, 0.5, |steps| async move {
            panel.write(steps);
            Ok(())
        })
        .await;
        assert!(
            matches!(taken, Stepped::Picked(70)),
            "the move took {taken:?}"
        );
    }

    // Joel's pick asked while the daemon's step is on its way to logind, as
    // brightnessctl's landed in the desktop-shows-then-rests flake
    // (cf136512128a), there written over by the step unheard. Asked of the
    // daemon, it's heard only in the main loop's next turn (main.rs), so
    // it's written once the step has landed, as here, and the panel ends
    // at it, with the watch that wakes after hearing nothing to take for a
    // pick of its own. That the loop takes one turn at a time is its
    // select's, which this doesn't run.
    #[tokio::test]
    async fn a_pick_written_once_a_step_has_landed_is_where_the_panel_ends() {
        let kept = Panel::at("during", 80);
        let panel = &kept;
        let screen = panel.screen();
        let (mut seen, mut wrote) = (80, None);
        let write = |steps| async move {
            panel.write(steps);
            Ok(())
        };
        let taken = step_toward(&screen, &mut seen, &mut wrote, 0.5, write).await;
        assert!(
            matches!(taken, Stepped::Wrote(50)),
            "the step took {taken:?}"
        );
        let picked = pick_toward(&screen, &mut seen, Change::To(70), write).await;
        assert!(matches!(picked, Ok(70)), "the pick took {picked:?}");
        assert_eq!(
            screen.brightness().unwrap(),
            70,
            "Joel's pick was stepped over"
        );
        assert_eq!(
            pick_heard(&screen, &mut seen, wrote).unwrap(),
            None,
            "the daemon's own write of his pick is heard again as another"
        );
        let picked = pick_toward(&screen, &mut seen, Change::Up(5), write).await;
        assert!(
            matches!(picked, Ok(75)),
            "brighter from what the panel shows took {picked:?}"
        );
    }
}
