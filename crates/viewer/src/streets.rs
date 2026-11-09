//! Building streets: `R` turns build mode on or off. In it the segment of the lattice nearest the
//! cursor that a street may be built along ([`game::StarterCity::buildable`]) is drawn dashed, and a
//! click picks it or lets it go; Enter builds the picked segments by [`Game::build`], Escape lets
//! them go. Before building, the readout gives what they cost ([`Game::build_cost`]) and a
//! forecast made off the frame: the city laid again with them open ([`Game::laying`]) against the
//! city as it is, the vehicles a day on the new streets, the change in vehicle-km a day beside
//! homes and in the level the average dwelling hears, and every link shaded by the vehicles a day
//! it gains or loses. A click on a street built or being built asks to demolish it, Enter
//! confirming; a click on the ring at a built street's end switches its junction between signals
//! and giving way ([`Game::set_control`]). Streets being built are drawn hatched, with the time
//! left before they open. The city is laid again off the frame
//! ([`Game::set_laying_off_frame`]). Like the rest of the viewer it models nothing; every colour
//! and size is a drawing choice.

use std::thread::{self, JoinHandle};

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use game::{BudgetDefaults, Control, Game, NoiseExposureDefaults, Segment, StreetBuildingDefaults, StreetCostDefaults};
use sim_core::network::LinkId;

use crate::City;

/// Pixels the mouse may move between press and release for the press to count as a click.
const CLICK_SLOP: f32 = 5.0;
/// Pixels from a segment or a junction the cursor may be and still reach it.
const REACH_PIXELS: f32 = 14.0;
/// Metres of a dash, and of a dash and its gap, of a segment drawn dashed.
const DASH: (f32, f32) = (6.0, 10.0);
/// Metres between the hatches of a street being built.
const HATCH: f32 = 8.0;
/// Where along a link the forecast matches it to a link of the city as it is.
const ALONG: f64 = 0.4;

/// A forecast being made off the frame.
type Forecasting = JoinHandle<Result<Outlook, String>>;

/// What the cursor reaches in build mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    /// A segment a street may be built along.
    Open(Segment),
    /// A segment built or being built.
    Built(Segment),
    /// A lattice point a built street's junction is laid at, or will be.
    Junction([usize; 2]),
}

/// The forecast for building some segments: the vehicles a day on the new streets, the
/// vehicle-km a day beside homes and the average dwelling's level, dB, as the city is and with
/// them open; and each link of the city with them open, its ends, by the change in its vehicles
/// a day.
#[derive(Debug, Clone)]
pub struct Outlook {
    pub on_new: f64,
    pub beside_homes: (f64, f64),
    pub lden: (f64, f64),
    pub links: Vec<([f64; 2], [f64; 2], f64)>,
}

#[derive(Resource)]
pub struct Streets {
    pub on: bool,
    building: StreetBuildingDefaults,
    costs: StreetCostDefaults,
    noise: NoiseExposureDefaults,
    /// The segments picked to build, in order.
    pub picked: Vec<Segment>,
    /// A segment built or being built, asked to be demolished.
    pub demolishing: Option<Segment>,
    /// What the cursor reaches.
    pub hover: Option<Target>,
    /// The forecast running, for the segments it was started on, and the last made.
    running: Option<(Vec<Segment>, Forecasting)>,
    pub forecast: Option<(Vec<Segment>, Result<Outlook, String>)>,
    /// Why the last change was refused, if it was.
    pub refused: Option<String>,
    /// How far the mouse has moved since the left button went down, px.
    drag: f32,
}

impl Streets {
    /// The defaults under `root` building reads.
    pub fn load(root: &std::path::Path) -> Result<Self, String> {
        Ok(Streets {
            on: false,
            building: StreetBuildingDefaults::load(root)?,
            costs: BudgetDefaults::load(root)?.streets,
            noise: NoiseExposureDefaults::load(root)?,
            picked: Vec::new(),
            demolishing: None,
            hover: None,
            running: None,
            forecast: None,
            refused: None,
            drag: 0.0,
        })
    }

    /// Acts on a click on `target`: picks an open segment or lets it go, asks to demolish a built
    /// one, or switches a junction's control.
    pub fn click(&mut self, game: &mut Game, target: Target) {
        self.refused = None;
        match target {
            Target::Open(s) => {
                self.demolishing = None;
                if let Some(i) = self.picked.iter().position(|&p| p == s) {
                    self.picked.remove(i);
                } else {
                    self.picked.push(s);
                }
            }
            Target::Built(s) => {
                self.picked.clear();
                self.demolishing = Some(s);
            }
            Target::Junction(p) => {
                let next = match game.city().control(p) {
                    Control::Signals => Control::GiveWay,
                    Control::GiveWay => Control::Signals,
                };
                self.refused = game.set_control(p, next).err();
            }
        }
    }

    /// Builds the picked segments, or demolishes the one asked; refused, with the picked kept,
    /// where the game refuses it.
    pub fn enter(&mut self, game: &mut Game) {
        if let Some(s) = self.demolishing.take() {
            self.refused = game.demolish(&[s]).err();
        } else if !self.picked.is_empty() {
            self.refused = game.build(&self.picked, &self.building).err();
            if self.refused.is_none() {
                self.picked.clear();
            }
        }
    }

    /// Lets the picked segments and the demolishing go.
    pub fn cancel(&mut self) {
        self.picked.clear();
        self.demolishing = None;
        self.refused = None;
    }

    /// Takes the forecast once made, and starts one for the picked segments if the last was
    /// for others and the city would build them.
    pub fn forecast_on(&mut self, game: &Game) {
        if self.running.as_ref().is_some_and(|(_, job)| job.is_finished()) {
            let (picked, job) = self.running.take().expect("checked above");
            self.forecast = Some((picked, job.join().unwrap_or_else(|_| Err("the forecast's thread panicked".into()))));
        }
        let made = self.forecast.as_ref().is_some_and(|(p, _)| *p == self.picked);
        if self.running.is_some() || made || self.picked.is_empty() || game.city().build_refusal(&self.picked).is_some() {
            return;
        }
        let (now, then) = match (game.laying(&[]), game.laying(&self.picked)) {
            (Ok(now), Ok(then)) => (now, then),
            (Err(e), _) | (_, Err(e)) => {
                self.forecast = Some((self.picked.clone(), Err(e)));
                return;
            }
        };
        let noise = self.noise.clone();
        let job = thread::spawn(move || Ok(outlook(&now.join()?, &then.join()?, &noise)));
        self.running = Some((self.picked.clone(), job));
    }

    /// The readout's lines while build mode is on, or streets are being built.
    pub fn text(&self, game: &Game) -> Option<String> {
        let mut s = String::new();
        let works = game.works();
        if let Some(opens) = works.iter().map(|w| w.1).min_by(f64::total_cmp) {
            let left = (opens - game.lens().time()).max(0.0);
            s.push_str(&format!(
                "\nstreets being built: {} segments, the first open in {}h {:02}m",
                works.len(),
                (left / 3600.0) as u32,
                (left / 60.0 % 60.0) as u32
            ));
        }
        if game.is_laying() {
            s.push_str("\nlaying the city again...");
        }
        if self.on {
            s.push_str("\nbuild mode: click a dashed segment to pick it, Enter builds, Esc lets go; click a street built to demolish it, a ringed junction to switch its control");
            if let Some(d) = self.demolishing {
                s.push_str(&format!("\ndemolish the street from {:?} to {:?}? Enter demolishes, Esc keeps it", d.a, d.b));
            }
            if !self.picked.is_empty() {
                let city = game.city();
                s.push_str(&format!(
                    "\n{} segments picked: {:.0} lane-metres, {:.0} dollars of {} at the price of {:?}",
                    self.picked.len(),
                    city.lane_metres(&self.picked),
                    game.build_cost(&self.picked, &self.costs, &self.building),
                    self.costs.year,
                    self.building.stand_in
                ));
                if let Some(e) = city.build_refusal(&self.picked) {
                    s.push_str(&format!("; not yet buildable: {e}"));
                } else {
                    s.push_str(&match &self.forecast {
                        Some((p, Ok(o))) if *p == self.picked => format!(
                            "\nforecast: {:.0} vehicles a day on the new streets; beside homes {:.0} to {:.0} vehicle-km a day; the average dwelling hears {:.2} to {:.2} dB Lden",
                            o.on_new, o.beside_homes.0, o.beside_homes.1, o.lden.0, o.lden.1
                        ),
                        Some((p, Err(e))) if *p == self.picked => format!("\nforecast refused: {e}"),
                        _ => "\nforecast: laying...".to_string(),
                    });
                }
            }
        }
        if let Some(e) = &self.refused {
            s.push_str(&format!("\nrefused: {e}"));
        }
        (!s.is_empty()).then_some(s)
    }
}

/// The forecast from the city as it is, `now`, to the city with streets open, `then`, by `noise`.
pub fn outlook(now: &Game, then: &Game, noise: &NoiseExposureDefaults) -> Outlook {
    let (a, b) = (now.vehicles_a_day(), then.vehicles_a_day());
    let (g, h) = (now.lens().meso().graph(), then.lens().meso().graph());
    let ends = |g: &sim_core::network::LaneGraph, l: usize| {
        (g.junction(g.link(LinkId(l)).from).position, g.junction(g.link(LinkId(l)).to).position)
    };
    let mut on_new = 0.0;
    let links = (0..h.link_count())
        .map(|l| {
            let (p, q) = ends(h, l);
            let x = [p[0] + ALONG * (q[0] - p[0]), p[1] + ALONG * (q[1] - p[1])];
            // The link of the city as it is that runs the same way through the same point.
            let was = (0..g.link_count()).find(|&k| {
                let (r, s) = ends(g, k);
                let on = (0..2).all(|i| x[i] >= r[i].min(s[i]) - 1e-6 && x[i] <= r[i].max(s[i]) + 1e-6);
                on && (s[0] - r[0]) * (q[0] - p[0]) + (s[1] - r[1]) * (q[1] - p[1]) > 0.0
            });
            let gained = b[l].0 + b[l].1 - was.map_or(0.0, |k| a[k].0 + a[k].1);
            if was.is_none() {
                on_new += b[l].0 + b[l].1;
            }
            (p, q, gained)
        })
        .collect();
    let beside = |game: &Game, day: &[(f64, f64)]| {
        let g = game.lens().meso().graph();
        game.streets_beside_homes().iter().map(|l| (day[l.0].0 + day[l.0].1) * g.link(*l).length / 1e3).sum::<f64>()
    };
    let lden = |game: &Game| crate::speed::heard(game, noise).map_or(f64::NAN, |h| h.0);
    // A street both ways is two links, each counted.
    Outlook { on_new: on_new / 2.0, beside_homes: (beside(now, &a), beside(then, &b)), lden: (lden(now), lden(then)), links }
}

/// What the cursor at `p` reaches, within `reach` metres: a junction of a built street first,
/// then the nearest segment open, built or being built.
pub fn reached(game: &Game, p: Vec2, reach: f32) -> Option<Target> {
    let city = game.city();
    let at = |q: [usize; 2]| plan(city.point(q));
    let junction = joints(game)
        .into_iter()
        .map(|q| (q, at(q).distance(p)))
        .filter(|&(_, d)| d <= reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(q, _)| Target::Junction(q));
    junction.or_else(|| {
        let open = city.buildable().into_iter().map(Target::Open);
        let built = city.built.iter().chain(&city.works).map(|&s| Target::Built(s));
        open.chain(built)
            .map(|t| {
                let (Target::Open(s) | Target::Built(s)) = t else { unreachable!() };
                (t, segment_distance(p, at(s.a), at(s.b)))
            })
            .filter(|&(_, d)| d <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(t, _)| t)
    })
}

/// The lattice points of a street built or being built that are, or will be, junctions, but
/// not the founded streets' junctions, in order: a street goes on through a point where it
/// meets nothing and bends not.
fn joints(game: &Game) -> Vec<[usize; 2]> {
    let city = game.city();
    let all: Vec<Segment> = city.built.iter().chain(&city.works).copied().collect();
    let junction = |q: [usize; 2]| {
        let at: Vec<&Segment> = all.iter().filter(|s| s.a == q || s.b == q).collect();
        city.on_street(q) || at.len() != 2 || (at[0].a[0] == at[0].b[0]) != (at[1].a[0] == at[1].b[0])
    };
    let mut points: Vec<[usize; 2]> = all.iter().flat_map(|s| [s.a, s.b]).filter(|&q| !city.founded_junction(q) && junction(q)).collect();
    points.sort();
    points.dedup();
    points
}

/// How far `p` is from the segment `a` to `b`.
fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = if ab.length_squared() > 0.0 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
    p.distance(a + ab * t)
}

fn plan(p: [f64; 2]) -> Vec2 {
    Vec2::new(p[0] as f32, p[1] as f32)
}

/// Whether build mode is on, to keep a click from inspecting as well.
pub fn building(streets: Option<Res<Streets>>) -> bool {
    streets.is_some_and(|s| s.on)
}

pub struct StreetsPlugin;

impl Plugin for StreetsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (act, draw.after(crate::step)));
    }
}

/// `R` turns build mode on or off; in it the cursor reaches, a click acts, Enter builds or
/// demolishes and Escape lets go. The forecast is taken or started every frame.
#[allow(clippy::too_many_arguments)]
fn act(
    input: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    mut city: ResMut<City>,
    mut streets: ResMut<Streets>,
    window: Query<&Window, With<PrimaryWindow>>,
    cam: Query<(&Camera, &GlobalTransform, &Projection)>,
) {
    if input.just_pressed(KeyCode::KeyR) {
        streets.on = !streets.on;
        if !streets.on {
            streets.cancel();
        }
    }
    streets.forecast_on(&city.game);
    if !streets.on {
        streets.hover = None;
        return;
    }
    if input.just_pressed(KeyCode::Escape) {
        streets.cancel();
    }
    if input.just_pressed(KeyCode::Enter) {
        streets.enter(&mut city.game);
    }
    let (Ok(w), Ok((camera, at, projection))) = (window.single(), cam.single()) else { return };
    let scale = match projection {
        Projection::Orthographic(o) => o.scale,
        _ => 1.0,
    };
    let cursor = w.cursor_position().and_then(|c| camera.viewport_to_world_2d(at, c).ok());
    streets.hover = cursor.and_then(|p| reached(&city.game, p, REACH_PIXELS * scale));
    if mouse.just_pressed(MouseButton::Left) {
        streets.drag = 0.0;
    } else if mouse.pressed(MouseButton::Left) {
        streets.drag += motion.delta.length();
    }
    if mouse.just_released(MouseButton::Left) && streets.drag <= CLICK_SLOP {
        if let Some(t) = streets.hover {
            streets.click(&mut city.game, t);
        }
    }
}

fn draw(city: Res<City>, streets: Res<Streets>, mut gizmos: Gizmos) {
    let game = &city.game;
    let c = game.city();
    let at = |q: [usize; 2]| plan(c.point(q));
    let half = (c.grid.street_width() / 2.0) as f32;
    // Streets being built, hatched across their width.
    let works = Color::srgb(0.95, 0.65, 0.15);
    for s in &c.works {
        let (a, b) = (at(s.a), at(s.b));
        let (u, len) = ((b - a).normalize_or_zero(), a.distance(b));
        let across = u.perp() * half;
        gizmos.line_2d(a + across, b + across, works);
        gizmos.line_2d(a - across, b - across, works);
        let mut x = HATCH / 2.0;
        while x < len {
            let m = a + u * x;
            gizmos.line_2d(m - across - u * half / 2.0, m + across + u * half / 2.0, works);
            x += HATCH;
        }
    }
    if !streets.on {
        return;
    }
    // A built street's junctions: yellow for signals, white for giving way.
    for q in joints(game) {
        let colour = match c.control(q) {
            Control::Signals => Color::srgb(0.95, 0.85, 0.2),
            Control::GiveWay => Color::srgb(0.95, 0.95, 0.95),
        };
        let r = if streets.hover == Some(Target::Junction(q)) { half * 1.6 } else { half * 1.2 };
        gizmos.circle_2d(at(q), r, colour);
    }
    let picked = Color::srgb(0.3, 0.85, 0.95);
    for s in &streets.picked {
        let (a, b) = (at(s.a), at(s.b));
        let across = (b - a).normalize_or_zero().perp() * half;
        gizmos.line_2d(a + across, b + across, picked);
        gizmos.line_2d(a - across, b - across, picked);
    }
    if let Some(s) = streets.demolishing {
        let (a, b) = (at(s.a), at(s.b));
        let across = (b - a).normalize_or_zero().perp() * half;
        gizmos.line_2d(a + across, b - across, Color::srgb(0.95, 0.2, 0.2));
        gizmos.line_2d(a - across, b + across, Color::srgb(0.95, 0.2, 0.2));
    }
    match streets.hover {
        Some(Target::Open(s)) => {
            let (a, b) = (at(s.a), at(s.b));
            let (u, len) = ((b - a).normalize_or_zero(), a.distance(b));
            let mut x = 0.0;
            while x < len {
                gizmos.line_2d(a + u * x, a + u * (x + DASH.0).min(len), Color::srgb(0.85, 0.9, 0.95));
                x += DASH.1;
            }
        }
        Some(Target::Built(s)) => gizmos.line_2d(at(s.a), at(s.b), Color::srgb(0.95, 0.4, 0.35)),
        _ => {}
    }
    // The forecast's links, each just right of its middle, red where it gains and blue where it
    // loses, the brighter the more.
    if let Some((p, Ok(o))) = &streets.forecast {
        if *p != streets.picked {
            return;
        }
        let top = o.links.iter().map(|l| l.2.abs()).fold(0.0, f64::max);
        for &(a, b, gained) in &o.links {
            if top <= 0.0 || gained.abs() < 1e-3 * top {
                continue;
            }
            let (a, b) = (plan(a), plan(b));
            let right = -(b - a).normalize_or_zero().perp() * half / 2.0;
            let x = (gained.abs() / top) as f32;
            let colour = if gained > 0.0 { Color::hsl(0.0, 0.9, 0.3 + 0.35 * x) } else { Color::hsl(210.0, 0.9, 0.3 + 0.35 * x) };
            gizmos.line_2d(a + right, b + right, colour);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_click_picks_an_open_segment_and_enter_builds_the_ring() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut streets = Streets::load(&root).expect("defaults");
        let ring = game.city().ring();
        let c = game.city().clone();
        let mid = |s: Segment| (plan(c.point(s.a)) + plan(c.point(s.b))) / 2.0;
        assert_eq!(reached(&game, mid(ring[0]), 5.0), Some(Target::Open(ring[0])));
        for &s in &ring[..2] {
            streets.click(&mut game, Target::Open(s));
        }
        streets.click(&mut game, Target::Open(ring[1]));
        assert_eq!(streets.picked, vec![ring[0]]);
        assert!(streets.text(&game).is_none_or(|t| !t.contains("picked")), "shown only in build mode");
        streets.on = true;
        assert!(streets.text(&game).is_some_and(|t| t.contains("1 segments picked") && t.contains("not yet buildable")));
        streets.enter(&mut game);
        assert!(streets.refused.is_some() && streets.picked == vec![ring[0]] && game.works().is_empty());
        streets.cancel();
        for &s in &ring {
            streets.click(&mut game, Target::Open(s));
        }
        streets.enter(&mut game);
        assert_eq!((streets.refused.clone(), streets.picked.len(), game.works().len()), (None, 0, 32));
        assert!(streets.text(&game).is_some_and(|t| t.contains("streets being built: 32 segments, the first open in 24h 00m")));
        assert_eq!(reached(&game, mid(ring[0]), 5.0), Some(Target::Built(ring[0])));
        // A built street's corner switches its control; demolishing asks first.
        let corner = joints(&game)[0];
        assert_eq!(reached(&game, plan(game.city().point(corner)), 5.0), Some(Target::Junction(corner)));
        let was = game.city().control(corner);
        streets.click(&mut game, Target::Junction(corner));
        assert!(streets.refused.is_none() && game.city().control(corner) != was);
        streets.click(&mut game, Target::Built(ring[0]));
        assert_eq!(streets.demolishing, Some(ring[0]));
        streets.cancel();
        assert_eq!((streets.demolishing, game.works().len()), (None, 32));
    }

    #[test]
    fn the_ring_s_forecast_carries_traffic_and_quietens_the_homes() {
        let root = pack::repo_root().expect("repo root");
        let game = Game::load(&root).expect("starter city");
        let streets = Streets::load(&root).expect("defaults");
        let ring = game.city().ring();
        let now = game.laying(&[]).unwrap().join().unwrap();
        let then = game.laying(&ring).unwrap().join().unwrap();
        let o = outlook(&now, &then, &streets.noise);
        assert!(o.on_new > 1000.0, "{:.0} vehicles a day on the ring", o.on_new);
        assert!(o.beside_homes.1 < o.beside_homes.0 && o.lden.1 < o.lden.0, "{o:?}");
        assert_eq!(o.links.len(), then.lens().meso().graph().link_count());
        assert!(o.links.iter().any(|l| l.2 < 0.0) && o.links.iter().any(|l| l.2 > 0.0));
    }
}
