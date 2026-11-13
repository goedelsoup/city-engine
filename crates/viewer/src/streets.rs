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
//! ([`Game::set_laying_off_frame`]).
//!
//! In build mode `X` switches between the lattice and points: by points a click places a point
//! where the cursor is, snapped across or up from the last where within reach of that line,
//! free at any other angle, and onto a street or junction within reach; a click on a point
//! placed lets it go, and Enter builds the street through them by
//! [`Game::build_street`], with the same cost and forecast ([`Game::laying_street`]) before. A
//! click on a street built by points asks to demolish it, and one on a junction it makes
//! switches its control ([`Game::set_control_at`]). Like the rest of the viewer it models
//! nothing; every colour and size is a drawing choice.

use std::thread::{self, JoinHandle};

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use game::{Control, Game, NoiseExposureDefaults, Segment, Street, StreetBuildingDefaults};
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
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// A segment a street may be built along.
    Open(Segment),
    /// A segment built or being built.
    Built(Segment),
    /// A lattice point a built street's junction is laid at, or will be.
    Junction([usize; 2]),
    /// A point on the plan, m, a street by points may be placed through: where the cursor is,
    /// snapped.
    Point([f64; 2]),
    /// A street built by points, or being built.
    Street(Street),
    /// A point on the plan, off the lattice, a street built by points makes a junction at.
    JunctionAt([f64; 2]),
}

/// What is picked to build: segments of the lattice, or a street by its points.
#[derive(Debug, Clone, PartialEq)]
pub enum Pick {
    Lattice(Vec<Segment>),
    Points(Street),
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
    /// Whether streets are built by points rather than along the lattice.
    pub by_points: bool,
    building: StreetBuildingDefaults,
    noise: NoiseExposureDefaults,
    /// The segments picked to build, in order.
    pub picked: Vec<Segment>,
    /// The points placed for a street by points, in order.
    pub points: Vec<[f64; 2]>,
    /// A segment built or being built, asked to be demolished.
    pub demolishing: Option<Segment>,
    /// A street built by points, or being built, asked to be demolished.
    pub demolishing_street: Option<Street>,
    /// What the cursor reaches.
    pub hover: Option<Target>,
    /// The forecast running, for what it was started on, and the last made.
    running: Option<(Pick, Forecasting)>,
    pub forecast: Option<(Pick, Result<Outlook, String>)>,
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
            by_points: false,
            building: StreetBuildingDefaults::load(root)?,
            noise: NoiseExposureDefaults::load(root)?,
            picked: Vec::new(),
            points: Vec::new(),
            demolishing: None,
            demolishing_street: None,
            hover: None,
            running: None,
            forecast: None,
            refused: None,
            drag: 0.0,
        })
    }

    /// What is picked to build: the segments, or the street through the points placed.
    pub fn pick(&self) -> Pick {
        if self.by_points {
            Pick::Points(Street { points: self.points.clone() })
        } else {
            Pick::Lattice(self.picked.clone())
        }
    }

    /// Whether something is picked to build.
    fn picked_any(&self) -> bool {
        if self.by_points {
            !self.points.is_empty()
        } else {
            !self.picked.is_empty()
        }
    }

    /// Why the city would not build what is picked, if it would not; a street by points needs
    /// two points first.
    fn refusal(&self, game: &Game) -> Option<String> {
        match self.pick() {
            Pick::Lattice(segments) => game.city().build_refusal(&segments),
            Pick::Points(street) => game.city().street_refusal(&street, self.building.limits()),
        }
    }

    /// Acts on a click on `target`: picks an open segment or lets it go, places a point or lets
    /// one go, asks to demolish a street built, or switches a junction's control.
    pub fn click(&mut self, game: &mut Game, target: Target) {
        self.refused = None;
        match target {
            Target::Open(s) => {
                self.demolishing = None;
                self.demolishing_street = None;
                if let Some(i) = self.picked.iter().position(|&p| p == s) {
                    self.picked.remove(i);
                } else {
                    self.picked.push(s);
                }
            }
            Target::Point(p) => {
                self.demolishing = None;
                self.demolishing_street = None;
                if let Some(i) = self.points.iter().position(|&q| q == p) {
                    self.points.remove(i);
                } else {
                    self.points.push(p);
                }
            }
            Target::Built(s) => {
                self.picked.clear();
                self.points.clear();
                self.demolishing = Some(s);
            }
            Target::Street(s) => {
                self.picked.clear();
                self.points.clear();
                self.demolishing_street = Some(s);
            }
            Target::Junction(p) => {
                let next = match game.city().control(p) {
                    Control::Signals => Control::GiveWay,
                    Control::GiveWay => Control::Signals,
                };
                self.refused = game.set_control(p, next).err();
            }
            Target::JunctionAt(at) => {
                let next = match game.city().control_at(at) {
                    Control::Signals => Control::GiveWay,
                    Control::GiveWay => Control::Signals,
                };
                self.refused = game.set_control_at(at, next).err();
            }
        }
    }

    /// Builds what is picked, or demolishes the street asked; refused, with the picked kept,
    /// where the game refuses it.
    pub fn enter(&mut self, game: &mut Game) {
        if let Some(s) = self.demolishing.take() {
            self.refused = game.demolish(&[s]).err();
        } else if let Some(s) = self.demolishing_street.take() {
            self.refused = game.demolish_street(&s).err();
        } else if self.picked_any() {
            self.refused = match self.pick() {
                Pick::Lattice(segments) => game.build(&segments, &self.building).err(),
                Pick::Points(street) => game.build_street(&street, &self.building).err(),
            };
            if self.refused.is_none() {
                self.picked.clear();
                self.points.clear();
            }
        }
    }

    /// Lets the picked segments, the points placed and the demolishing go.
    pub fn cancel(&mut self) {
        self.picked.clear();
        self.points.clear();
        self.demolishing = None;
        self.demolishing_street = None;
        self.refused = None;
    }

    /// Takes the forecast once made, and starts one for what is picked if the last was for
    /// something else and the city would build it.
    pub fn forecast_on(&mut self, game: &Game) {
        if self.running.as_ref().is_some_and(|(_, job)| job.is_finished()) {
            let (picked, job) = self.running.take().expect("checked above");
            self.forecast = Some((picked, job.join().unwrap_or_else(|_| Err("the forecast's thread panicked".into()))));
        }
        let pick = self.pick();
        let made = self.forecast.as_ref().is_some_and(|(p, _)| *p == pick);
        if self.running.is_some() || made || !self.picked_any() || self.refusal(game).is_some() {
            return;
        }
        let then = match &pick {
            Pick::Lattice(segments) => game.laying(segments),
            Pick::Points(street) => game.laying_street(street, &self.building),
        };
        let (now, then) = match (game.laying(&[]), then) {
            (Ok(now), Ok(then)) => (now, then),
            (Err(e), _) | (_, Err(e)) => {
                self.forecast = Some((pick, Err(e)));
                return;
            }
        };
        let noise = self.noise.clone();
        let job = thread::spawn(move || Ok(outlook(&now.join()?, &then.join()?, &noise)));
        self.running = Some((pick, job));
    }

    /// The readout's lines while build mode is on, or streets are being built.
    pub fn text(&self, game: &Game) -> Option<String> {
        let mut s = String::new();
        let works = game.works();
        let street_works = game.street_works();
        if let Some(opens) = works.iter().map(|w| w.1).chain(street_works.iter().map(|w| w.1)).min_by(f64::total_cmp) {
            let left = (opens - game.lens().time()).max(0.0);
            let by_points = if street_works.is_empty() { String::new() } else { format!(" and {} by points", street_works.len()) };
            s.push_str(&format!(
                "\nstreets being built: {} segments{by_points}, the first open in {}h {:02}m",
                works.len(),
                (left / 3600.0) as u32,
                (left / 60.0 % 60.0) as u32
            ));
        }
        if game.is_laying() {
            s.push_str("\nlaying the city again...");
        }
        if self.on {
            if self.by_points {
                s.push_str("\nbuild mode, by points: click to place a point, across or up from the last and onto a street within reach, click a point to let it go, Enter builds, Esc lets go, X back to the lattice; click a street built to demolish it, a ringed junction to switch its control");
            } else {
                s.push_str("\nbuild mode: click a dashed segment to pick it, Enter builds, Esc lets go, X builds by points; click a street built to demolish it, a ringed junction to switch its control");
            }
            if let Some(d) = self.demolishing {
                s.push_str(&format!("\ndemolish the street from {:?} to {:?}? Enter demolishes, Esc keeps it", d.a, d.b));
            }
            if let Some(d) = &self.demolishing_street {
                s.push_str(&format!("\ndemolish the street through {:?}? Enter demolishes, Esc keeps it", d.points));
            }
            if self.picked_any() {
                let city = game.city();
                match self.pick() {
                    Pick::Lattice(segments) => s.push_str(&format!(
                        "\n{} segments picked: {:.0} lane-metres, {:.0} dollars of {} at the price of new construction",
                        segments.len(),
                        city.lane_metres(&segments),
                        game.build_cost(&segments, &self.building),
                        self.building.year
                    )),
                    Pick::Points(street) => s.push_str(&format!(
                        "\n{} points placed, {:.0} m: {:.0} lane-metres, {:.0} dollars of {} at the price of new construction",
                        street.points.len(),
                        street.length(),
                        city.street_lane_metres(&street),
                        game.street_cost(&street, &self.building),
                        self.building.year
                    )),
                }
                if let Some(e) = self.refusal(game) {
                    s.push_str(&format!("; not yet buildable: {e}"));
                } else {
                    let pick = self.pick();
                    s.push_str(&match &self.forecast {
                        Some((p, Ok(o))) if *p == pick => format!(
                            "\nforecast: {:.0} vehicles a day on the new streets; beside homes {:.0} to {:.0} vehicle-km a day; the average dwelling hears {:.2} to {:.2} dB Lden",
                            o.on_new, o.beside_homes.0, o.beside_homes.1, o.lden.0, o.lden.1
                        ),
                        Some((p, Err(e))) if *p == pick => format!("\nforecast refused: {e}"),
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
    let lden = |game: &Game| game.noise_health(noise).map_or(f64::NAN, |h| h.average);
    // A street both ways is two links, each counted.
    Outlook { on_new: on_new / 2.0, beside_homes: (beside(now, &a), beside(then, &b)), lden: (lden(now), lden(then)), links }
}

/// What the cursor at `p` reaches, within `reach` metres: a junction of a built street first,
/// on the lattice or off it, then the nearest street built or being built, by segments or by
/// points, or the nearest segment open; and by points, with `placed` so far, where nothing is
/// reached, the point `p` snaps to ([`snapped`]).
pub fn reached(game: &Game, p: Vec2, reach: f32, by_points: Option<&[[f64; 2]]>) -> Option<Target> {
    let city = game.city();
    let at = |q: [usize; 2]| plan(city.point(q));
    let junction = joints(game)
        .into_iter()
        .map(|q| (Target::Junction(q), at(q).distance(p)))
        .chain(
            city.built_junctions()
                .into_iter()
                .filter(|&j| city.lattice_point(j).is_none())
                .map(|j| (Target::JunctionAt(j), plan(j).distance(p))),
        )
        .filter(|&(_, d)| d <= reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(t, _)| t);
    junction
        .or_else(|| {
            let open = if by_points.is_some() { Vec::new() } else { city.buildable() };
            let open = open.into_iter().map(|s| (Target::Open(s), segment_distance(p, at(s.a), at(s.b))));
            let built = city.built.iter().chain(&city.works).map(|&s| (Target::Built(s), segment_distance(p, at(s.a), at(s.b))));
            let streets = city.streets.iter().chain(&city.street_works).map(|s| {
                let d = s.points.windows(2).map(|w| segment_distance(p, plan(w[0]), plan(w[1]))).fold(f32::INFINITY, f32::min);
                (Target::Street(s.clone()), d)
            });
            open.chain(built).chain(streets).filter(|&(_, d)| d <= reach).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(t, _)| t)
        })
        .or_else(|| by_points.map(|placed| Target::Point(snapped(game, p, reach, placed))))
}

/// Where a point placed at `p`, m on the plan, goes, to the nearest millimetre. From the last of
/// `placed`, across or up where `p` is within `reach` of that line, and then along it onto the
/// first street it crosses within reach; any other way it is free, and snaps onto the nearest
/// stretch of street within reach square to it, and from there to a junction within reach along
/// that street. With no point placed yet it snaps the same way, free.
pub fn snapped(game: &Game, p: Vec2, reach: f32, placed: &[[f64; 2]]) -> [f64; 2] {
    let city = game.city();
    let reach = reach as f64;
    let mut q = [p.x as f64, p.y as f64];
    // The stretches of street there are: the founded streets across the city, and the streets
    // built or being built, by segments or by points.
    let (xs, ys) = city.lattice();
    let (width, height) = (
        city.grid.edge * 2.0 + (city.grid.columns - 1) as f64 * city.grid.block,
        city.grid.edge * 2.0 + (city.grid.rows - 1) as f64 * city.grid.block,
    );
    let founded = |line: &[f64]| line.iter().copied().enumerate().filter(|(i, _)| i % 2 == 1).map(|(_, v)| v).collect::<Vec<f64>>();
    let mut stretches: Vec<([f64; 2], [f64; 2])> = founded(&ys).into_iter().map(|y| ([0.0, y], [width, y])).collect();
    stretches.extend(founded(&xs).into_iter().map(|x| ([x, 0.0], [x, height])));
    stretches.extend(city.built.iter().chain(&city.works).map(|s| (city.point(s.a), city.point(s.b))));
    stretches
        .extend(city.streets.iter().chain(&city.street_works).flat_map(|s| s.points.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>()));
    let sub = |a: [f64; 2], b: [f64; 2]| [a[0] - b[0], a[1] - b[1]];
    let dist = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
    // Where the line through `at` along `u` crosses a stretch, nearest to `at` within reach.
    let crossing = |at: [f64; 2], u: [f64; 2]| {
        stretches
            .iter()
            .filter_map(|&(a, b)| {
                let v = sub(b, a);
                let det = u[0] * v[1] - u[1] * v[0];
                if det.abs() < 1e-9 {
                    return None;
                }
                let d = sub(a, at);
                let (s, r) = ((d[0] * v[1] - d[1] * v[0]) / det, (d[0] * u[1] - d[1] * u[0]) / det);
                (-1e-9..=1.0 + 1e-9).contains(&r).then(|| ([at[0] + s * u[0], at[1] + s * u[1]], s.abs()))
            })
            .filter(|&(_, d)| d <= reach)
            .min_by(|x, y| x.1.total_cmp(&y.1))
            .map(|(p, _)| p)
    };
    // The axes from the last point, the nearer first.
    let axis = placed.last().and_then(|&last| {
        let mut axes = [([1.0, 0.0], (q[1] - last[1]).abs()), ([0.0, 1.0], (q[0] - last[0]).abs())];
        axes.sort_by(|x, y| x.1.total_cmp(&y.1));
        axes.into_iter().find(|&(_, d)| d <= reach).map(|(u, _)| (last, u))
    });
    if let Some((last, u)) = axis {
        // Onto the axis, then along it onto the first street crossed within reach.
        let s = (q[0] - last[0]) * u[0] + (q[1] - last[1]) * u[1];
        q = [last[0] + s * u[0], last[1] + s * u[1]];
        if let Some(c) = crossing(q, u) {
            q = c;
        }
    } else {
        // Onto the nearest stretch square to it, then along it to a junction within reach.
        let onto = stretches
            .iter()
            .map(|&(a, b)| {
                let v = sub(b, a);
                let len2 = v[0] * v[0] + v[1] * v[1];
                let t = if len2 > 0.0 { (((q[0] - a[0]) * v[0] + (q[1] - a[1]) * v[1]) / len2).clamp(0.0, 1.0) } else { 0.0 };
                let foot = [a[0] + t * v[0], a[1] + t * v[1]];
                (foot, v, dist(q, foot))
            })
            .filter(|&(_, _, d)| d <= reach)
            .min_by(|x, y| x.2.total_cmp(&y.2));
        if let Some((foot, v, _)) = onto {
            let len = dist(v, [0.0, 0.0]);
            q = foot;
            if len > 0.0 {
                if let Some(c) = crossing(foot, [v[0] / len, v[1] / len]) {
                    q = c;
                }
            }
        }
    }
    q.map(|v| (v * 1e3).round() / 1e3)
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

/// `R` turns build mode on or off and `X` switches it between the lattice and points; in it the
/// cursor reaches, a click acts, Enter builds or demolishes and Escape lets go. The forecast is
/// taken or started every frame.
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
    if streets.on && input.just_pressed(KeyCode::KeyX) {
        streets.by_points = !streets.by_points;
        streets.cancel();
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
    let placed = streets.by_points.then(|| streets.points.clone());
    streets.hover = cursor.and_then(|p| reached(&city.game, p, REACH_PIXELS * scale, placed.as_deref()));
    if mouse.just_pressed(MouseButton::Left) {
        streets.drag = 0.0;
    } else if mouse.pressed(MouseButton::Left) {
        streets.drag += motion.delta.length();
    }
    if mouse.just_released(MouseButton::Left) && streets.drag <= CLICK_SLOP {
        if let Some(t) = streets.hover.clone() {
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
    let mut hatched = |a: Vec2, b: Vec2| {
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
    };
    for s in &c.works {
        hatched(at(s.a), at(s.b));
    }
    for s in &c.street_works {
        for w in s.points.windows(2) {
            hatched(plan(w[0]), plan(w[1]));
        }
    }
    if !streets.on {
        return;
    }
    // A built street's junctions: yellow for signals, white for giving way.
    let ring = |control: Control| match control {
        Control::Signals => Color::srgb(0.95, 0.85, 0.2),
        Control::GiveWay => Color::srgb(0.95, 0.95, 0.95),
    };
    for q in joints(game) {
        let r = if streets.hover == Some(Target::Junction(q)) { half * 1.6 } else { half * 1.2 };
        gizmos.circle_2d(at(q), r, ring(c.control(q)));
    }
    for j in c.built_junctions().into_iter().filter(|&j| c.lattice_point(j).is_none()) {
        let r = if streets.hover == Some(Target::JunctionAt(j)) { half * 1.6 } else { half * 1.2 };
        gizmos.circle_2d(plan(j), r, ring(c.control_at(j)));
    }
    let picked = Color::srgb(0.3, 0.85, 0.95);
    let mut kerbs = |a: Vec2, b: Vec2, colour: Color| {
        let across = (b - a).normalize_or_zero().perp() * half;
        gizmos.line_2d(a + across, b + across, colour);
        gizmos.line_2d(a - across, b - across, colour);
    };
    for s in &streets.picked {
        kerbs(at(s.a), at(s.b), picked);
    }
    for w in streets.points.windows(2) {
        kerbs(plan(w[0]), plan(w[1]), picked);
    }
    for &p in &streets.points {
        gizmos.circle_2d(plan(p), half / 2.0, picked);
    }
    let red = Color::srgb(0.95, 0.2, 0.2);
    let mut crossed = |a: Vec2, b: Vec2| {
        let across = (b - a).normalize_or_zero().perp() * half;
        gizmos.line_2d(a + across, b - across, red);
        gizmos.line_2d(a - across, b + across, red);
    };
    if let Some(s) = streets.demolishing {
        crossed(at(s.a), at(s.b));
    }
    if let Some(s) = &streets.demolishing_street {
        for w in s.points.windows(2) {
            crossed(plan(w[0]), plan(w[1]));
        }
    }
    match &streets.hover {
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
        Some(Target::Street(s)) => {
            for w in s.points.windows(2) {
                gizmos.line_2d(plan(w[0]), plan(w[1]), Color::srgb(0.95, 0.4, 0.35));
            }
        }
        Some(Target::Point(p)) => {
            gizmos.circle_2d(plan(*p), half / 2.0, Color::srgb(0.85, 0.9, 0.95));
            if let Some(&last) = streets.points.last() {
                gizmos.line_2d(plan(last), plan(*p), Color::srgb(0.85, 0.9, 0.95));
            }
        }
        _ => {}
    }
    // The forecast's links, each just right of its middle, red where it gains and blue where it
    // loses, the brighter the more.
    if let Some((p, Ok(o))) = &streets.forecast {
        if *p != streets.pick() {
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
        assert_eq!(reached(&game, mid(ring[0]), 5.0, None), Some(Target::Open(ring[0])));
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
        assert_eq!(reached(&game, mid(ring[0]), 5.0, None), Some(Target::Built(ring[0])));
        // A built street's corner switches its control; demolishing asks first.
        let corner = joints(&game)[0];
        assert_eq!(reached(&game, plan(game.city().point(corner)), 5.0, None), Some(Target::Junction(corner)));
        let was = game.city().control(corner);
        streets.click(&mut game, Target::Junction(corner));
        assert!(streets.refused.is_none() && game.city().control(corner) != was);
        streets.click(&mut game, Target::Built(ring[0]));
        assert_eq!(streets.demolishing, Some(ring[0]));
        streets.cancel();
        assert_eq!((streets.demolishing, game.works().len()), (None, 32));
    }

    #[test]
    fn by_points_a_click_places_a_point_snapped_onto_a_street_and_enter_builds_through_them() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut streets = Streets::load(&root).expect("defaults");
        streets.on = true;
        streets.by_points = true;
        // Built at once, so the test need not wait out the construction.
        streets.building.construction = 0.0;
        // Near the founded street at y = 200 the point snaps onto it; the next, up from the
        // first, snaps onto the street at y = 320.
        let first = reached(&game, Vec2::new(262.0, 203.0), 5.0, Some(&[]));
        assert_eq!(first, Some(Target::Point([262.0, 200.0])));
        streets.click(&mut game, first.unwrap());
        let second = reached(&game, Vec2::new(264.0, 318.0), 5.0, Some(&streets.points));
        assert_eq!(second, Some(Target::Point([262.0, 320.0])));
        streets.click(&mut game, second.unwrap());
        assert_eq!(streets.points, vec![[262.0, 200.0], [262.0, 320.0]]);
        assert!(
            streets.text(&game).is_some_and(|t| t.contains("2 points placed, 120 m") && !t.contains("not yet buildable")),
            "{:?}",
            streets.text(&game)
        );
        // A click on a point placed lets it go; placed again, Enter builds the street.
        streets.click(&mut game, Target::Point([262.0, 320.0]));
        assert_eq!(streets.points.len(), 1);
        assert!(streets.text(&game).is_some_and(|t| t.contains("not yet buildable")));
        streets.click(&mut game, Target::Point([262.0, 320.0]));
        streets.enter(&mut game);
        assert_eq!((streets.refused.clone(), streets.points.len(), game.street_works().len()), (None, 0, 1));
        assert!(streets.text(&game).is_some_and(|t| t.contains("0 segments and 1 by points")));
        // The street being built is reached, and asked to be demolished; let go, it stays.
        let street = Street { points: vec![[262.0, 200.0], [262.0, 320.0]] };
        assert_eq!(reached(&game, Vec2::new(263.0, 260.0), 5.0, Some(&[])), Some(Target::Street(street.clone())));
        streets.click(&mut game, Target::Street(street.clone()));
        assert_eq!(streets.demolishing_street, Some(street.clone()));
        streets.cancel();
        assert_eq!((streets.demolishing_street.clone(), game.street_works().len()), (None, 1));
        // Open, its junctions are on the founded streets, off the lattice, and ringed.
        game.set_speed(1.0);
        while !game.street_works().is_empty() {
            game.frame(0.01);
        }
        assert_eq!(reached(&game, Vec2::new(262.0, 201.0), 5.0, Some(&[])), Some(Target::JunctionAt([262.0, 200.0])));
        streets.click(&mut game, Target::JunctionAt([262.0, 200.0]));
        assert_eq!((streets.refused.clone(), game.city().control_at([262.0, 200.0])), (None, Control::GiveWay));
        assert_eq!(reached(&game, Vec2::new(263.0, 260.0), 5.0, Some(&[])), Some(Target::Street(street)));
        // A third point, and the next snaps across from it, within reach of that line, onto the
        // street just built; off that line it is free, and only a street within reach draws it.
        let placed = [[380.0, 230.0]];
        assert_eq!(snapped(&game, Vec2::new(264.0, 233.0), 5.0, &placed), [262.0, 230.0]);
        assert_eq!(snapped(&game, Vec2::new(264.0, 240.0), 5.0, &placed), [262.0, 240.0]);
        assert_eq!(snapped(&game, Vec2::new(300.0, 290.0), 5.0, &placed), [300.0, 290.0]);
        // Near a founded junction, with nothing placed, it snaps to the junction.
        assert_eq!(snapped(&game, Vec2::new(323.0, 317.0), 5.0, &[]), [320.0, 320.0]);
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
