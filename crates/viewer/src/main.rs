//! A city in a window, the starter city unless a map under the repository is named: a thin Bevy front end over [`game::Game`], drawing what the game
//! holds and handing it the frame's real time, the camera's view and the speed the keys set. It
//! models nothing; every colour and size below is a drawing choice, never a value of the engine.
//!
//! Drag with the mouse or use the arrow keys to pan, scroll to zoom: the camera's view is the
//! game's [`View`], so the links wholly in sight run on micro and the rest on meso. Space pauses,
//! `]` and `[` step the speed up and down, `F` fits the whole city. Click a vehicle, a junction
//! or a link to inspect it, a link's pavement among it, Escape to let go. `E` shades links by
//! their non-exhaust PM2.5, `W` by the years their pavement would last at the rate traffic is
//! wearing it now. `L` shades the blocks by the rent their land earns in the quantitative city,
//! and rings those where the pro forma says new floor would pay for its land. `B` runs a round of
//! development: the ringed blocks' floor grows, and the game's trips and the prices follow. `M`
//! lists the city's budget, what it spends and takes in a year, each line in its own price
//! year's dollars and never summed across them, and its ledger, each price year's balance as the
//! lines are booked while the game's time passes and the streets built are paid for. `C` steps
//! a charge on the vehicles driving into the office blocks, and the game splits its trips again
//! under it. `S` steps the limit the
//! streets are signed with, and the cars, the trips and the noise at the façades follow; `H`
//! signs only the streets beside homes 30 km/h, or gives them back to the city's limit. `N` gives
//! the road noise the dwellings hear and the risk of heart disease it gives them, and what the
//! walking and cycling the trips make is worth to health. `R` turns
//! build mode on: a click picks segments of the lattice round the grid, the readout gives their
//! cost and a forecast of what they would carry and take off the homes, and Enter builds them;
//! the city is laid again off the frame, and streets being built are drawn hatched. `T` picks
//! one of the game's trials on how the lens's vehicles drive and `Y` flips it. Each crossing is
//! drawn white while it shows WALK and red while it shows DON'T WALK, and where a vehicle missed
//! its turn is ringed in magenta for ten game seconds, fading. `G` follows the vehicle clicked:
//! the camera keeps it centred, zoomed out at least far enough that its link is wholly in view,
//! so it stays on micro, until `G` again or it leaves micro. Vehicles
//! are shaded by their speed against the cars' desired speed on their link.
//!
//!     cargo run --release -p viewer [-- map.toml]

use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use game::{Game, View, LENS_MAX_SPEED};
use sim_core::micro::Vehicle;
use sim_core::network::{LaneGraph, LaneId, LinkId};

mod budget;
mod cordon;
mod health;
mod inspect;
mod pm25;
mod price;
mod speed;
mod streets;
mod trials;
mod wear;

/// The speeds `]` and `[` step through, game seconds a real second. Those above
/// [`LENS_MAX_SPEED`] leave every link to meso.
/// How long a missed turn stays marked, game s; a drawing choice, within the lens's
/// [`sim_core::lens::MISSES_KEPT`].
const MISS_SHOWN: f64 = 10.0;

const SPEEDS: [f64; 10] = [0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 60.0, 300.0, 1200.0];
/// Metres of a lane a stopped vehicle takes, only to shade a meso link by how full it is.
const SHADE_SPACING: f64 = 7.5;
/// Pixels a line of keyboard pan moves a second, at a scale of 1.
const PAN_RATE: f32 = 600.0;

#[derive(Resource)]
struct City {
    game: Game,
    /// The speed to go back to when unpaused.
    speed: f64,
    paused: bool,
    /// Game seconds the clock owed and dropped a real second, smoothed over recent frames.
    dropped: f64,
}

#[derive(Component)]
struct Hud;

/// The vehicle `G` keeps in view, if any.
#[derive(Resource, Default)]
struct Follow(Option<u64>);

/// Where `K` saves the city's map, under the repository root: in `target`, which git ignores, and
/// loaded again with `-- target/saved-city.toml`.
const SAVED: &str = "target/saved-city.toml";

/// The repository root `K` saves under, and what the last save said, if any.
#[derive(Resource)]
struct Save {
    root: std::path::PathBuf,
    said: Option<String>,
}

/// Writes the map of `game` as it stands ([`Game::map`]) to `file` under `root`.
fn save_map(game: &Game, root: &std::path::Path, file: &str) -> Result<(), String> {
    let map = game.map()?;
    let path = root.join(file);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, map).map_err(|e| e.to_string())
}

/// Saves the city's map on `K`.
fn save(input: Res<ButtonInput<KeyCode>>, city: Res<City>, mut save: ResMut<Save>) {
    if input.just_pressed(KeyCode::KeyK) {
        save.said = Some(match save_map(&city.game, &save.root, SAVED) {
            Ok(()) => format!("saved the map to {SAVED}; O opens it, as does the viewer started with -- {SAVED}"),
            Err(e) => format!("not saved: {e}"),
        });
    }
}

/// A city as the viewer holds it: the game, laying its changes off the frame, and every readout
/// and control over it, each opened on it as it loads.
struct Session {
    game: Game,
    pm: pm25::Pm25,
    wear: wear::Wear,
    prices: price::Prices,
    budget: budget::Budget,
    cordon: cordon::CordonControl,
    limit: speed::SpeedControl,
    health: health::Health,
    streets: streets::Streets,
}

/// The city of the map `file` under `root`, as the viewer holds it.
fn session(root: &std::path::Path, file: &str) -> Result<Session, String> {
    let mut game = Game::load_map(root, file, None)?;
    let (pm, wear) = (pm25::Pm25::load(root)?, wear::Wear::load(root, &game)?);
    let prices = price::Prices::load(root, &mut game)?;
    let budget = budget::Budget::load(root, &mut game)?;
    let cordon = cordon::CordonControl::new(&game);
    let limit = speed::SpeedControl::load(root, &game)?;
    let (health, streets) = (health::Health::load(root)?, streets::Streets::load(root)?);
    game.set_laying_off_frame(true);
    Ok(Session { game, pm, wear, prices, budget, cordon, limit, health, streets })
}

/// Opens the map `K` saved on `O`, in place of the city shown: every readout and control opened
/// on it again, nothing selected or followed, at the speed and pause the viewer had.
#[allow(clippy::too_many_arguments)]
fn open(
    input: Res<ButtonInput<KeyCode>>,
    mut commands: Commands,
    mut city: ResMut<City>,
    mut save: ResMut<Save>,
    mut selected: ResMut<inspect::Selected>,
    mut follow: ResMut<Follow>,
) {
    if !input.just_pressed(KeyCode::KeyO) {
        return;
    }
    match session(&save.root, SAVED) {
        Ok(s) => {
            let mut game = s.game;
            game.set_speed(if city.paused { 0.0 } else { city.speed });
            city.game = game;
            city.dropped = 0.0;
            commands.insert_resource(s.pm);
            commands.insert_resource(s.wear);
            commands.insert_resource(s.prices);
            commands.insert_resource(s.budget);
            commands.insert_resource(s.cordon);
            commands.insert_resource(s.limit);
            commands.insert_resource(s.health);
            commands.insert_resource(s.streets);
            (*selected, follow.0) = (inspect::Selected::None, None);
            save.said = Some(format!("opened the map saved to {SAVED}"));
        }
        Err(e) => save.said = Some(format!("not opened: {e}")),
    }
}

/// How much wider than the followed vehicle's link the view is kept; a drawing choice.
const FOLLOW_MARGIN: f32 = 1.15;

fn main() -> AppExit {
    let root = match pack::repo_root() {
        Ok(r) => r,
        Err(e) => {
            eprintln!("viewer: {e}");
            return AppExit::error();
        }
    };
    let map = std::env::args().nth(1).unwrap_or_else(|| "starter-city.toml".into());
    let session = match session(&root, &map) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("viewer: {e}");
            return AppExit::error();
        }
    };
    let speed = session.game.speed();
    App::new()
        .add_plugins(
            DefaultPlugins.set(WindowPlugin { primary_window: Some(Window { title: "city-engine".into(), ..default() }), ..default() }),
        )
        .insert_resource(ClearColor(Color::srgb(0.11, 0.12, 0.13)))
        .insert_resource(City { game: session.game, speed, paused: false, dropped: 0.0 })
        .insert_resource(session.pm)
        .insert_resource(session.wear)
        .insert_resource(session.prices)
        .insert_resource(session.budget)
        .insert_resource(session.cordon)
        .insert_resource(session.limit)
        .insert_resource(session.streets)
        .insert_resource(session.health)
        .init_resource::<Follow>()
        .insert_resource(Save { root, said: None })
        .add_plugins((
            inspect::InspectPlugin,
            pm25::Pm25Plugin,
            wear::WearPlugin,
            price::PricePlugin,
            budget::BudgetPlugin,
            cordon::CordonPlugin,
            speed::SpeedPlugin,
            streets::StreetsPlugin,
            health::HealthPlugin,
            trials::TrialsPlugin,
        ))
        .add_systems(Startup, setup)
        .add_systems(Update, (keys, save, open, camera, (step, draw, hud).chain()).chain())
        .run()
}

fn setup(mut commands: Commands, city: Res<City>) {
    let v = View::all(city.game.lens().micro().graph());
    let centre = Vec2::new(((v.min[0] + v.max[0]) / 2.0) as f32, ((v.min[1] + v.max[1]) / 2.0) as f32);
    commands.spawn((Camera2d, Transform::from_translation(centre.extend(0.0))));
    commands.spawn((
        Text::new(""),
        TextFont { font_size: 15.0, ..default() },
        TextColor(Color::srgb(0.9, 0.9, 0.9)),
        Node { position_type: PositionType::Absolute, top: Val::Px(10.0), left: Val::Px(12.0), ..default() },
        Hud,
    ));
}

/// Pause, speed and fit.
fn keys(
    input: Res<ButtonInput<KeyCode>>,
    mut city: ResMut<City>,
    mut fit: Query<(&mut Transform, &mut Projection), With<Camera2d>>,
    window: Query<&Window, With<PrimaryWindow>>,
) {
    if input.just_pressed(KeyCode::Space) {
        city.paused = !city.paused;
    }
    let at = SPEEDS.iter().position(|&s| s >= city.speed).unwrap_or(SPEEDS.len() - 1);
    if input.just_pressed(KeyCode::BracketRight) {
        city.speed = SPEEDS[(at + 1).min(SPEEDS.len() - 1)];
        city.paused = false;
    }
    if input.just_pressed(KeyCode::BracketLeft) {
        city.speed = SPEEDS[at.saturating_sub(1)];
        city.paused = false;
    }
    let want = if city.paused { 0.0 } else { city.speed };
    if want != city.game.speed() {
        city.game.set_speed(want);
    }
    if input.just_pressed(KeyCode::KeyF) {
        let (Ok((mut t, mut p)), Ok(w)) = (fit.single_mut(), window.single()) else { return };
        let v = View::all(city.game.lens().micro().graph());
        let size = Vec2::new((v.max[0] - v.min[0]) as f32, (v.max[1] - v.min[1]) as f32) * 1.1;
        t.translation = Vec3::new(((v.min[0] + v.max[0]) / 2.0) as f32, ((v.min[1] + v.max[1]) / 2.0) as f32, 0.0);
        if let Projection::Orthographic(o) = p.as_mut() {
            o.scale = (size.x / w.width()).max(size.y / w.height());
        }
    }
}

/// Pan and zoom, then hand the game what the camera sees as its view.
#[allow(clippy::too_many_arguments)]
fn camera(
    input: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    time: Res<Time>,
    window: Query<&Window, With<PrimaryWindow>>,
    mut cam: Query<(&mut Transform, &mut Projection), With<Camera2d>>,
    mut city: ResMut<City>,
    (selected, mut followed): (Res<inspect::Selected>, ResMut<Follow>),
) {
    let (Ok((mut t, mut p)), Ok(w)) = (cam.single_mut(), window.single()) else { return };
    let Projection::Orthographic(o) = p.as_mut() else { return };
    if input.just_pressed(KeyCode::KeyG) {
        followed.0 = match (followed.0, *selected) {
            (None, inspect::Selected::Vehicle(id)) => Some(id),
            _ => None,
        };
    }
    if mouse.pressed(MouseButton::Left) {
        t.translation.x -= motion.delta.x * o.scale;
        t.translation.y += motion.delta.y * o.scale;
    }
    let mut d = Vec2::ZERO;
    for (k, v) in
        [(KeyCode::ArrowLeft, Vec2::NEG_X), (KeyCode::ArrowRight, Vec2::X), (KeyCode::ArrowDown, Vec2::NEG_Y), (KeyCode::ArrowUp, Vec2::Y)]
    {
        if input.pressed(k) {
            d += v;
        }
    }
    t.translation += (d * PAN_RATE * o.scale * time.delta_secs()).extend(0.0);
    let notches = match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / 40.0,
    };
    if notches != 0.0 {
        o.scale = (o.scale * 0.9_f32.powf(notches)).clamp(0.02, 20.0);
    }
    if let Some(id) = followed.0 {
        match follow(&city.game, id, Vec2::new(w.width(), w.height()), o.scale) {
            Some((c, scale)) => (t.translation, o.scale) = (c.extend(0.0), scale),
            None => followed.0 = None,
        }
    }
    let half = Vec2::new(w.width(), w.height()) * o.scale / 2.0;
    let c = t.translation.truncate();
    let view = View { min: [(c.x - half.x) as f64, (c.y - half.y) as f64], max: [(c.x + half.x) as f64, (c.y + half.y) as f64] };
    if view != city.game.view() {
        city.game.set_view(view);
    }
}

fn step(time: Res<Time>, mut city: ResMut<City>) {
    let dt = time.delta_secs_f64();
    let f = city.game.frame(dt);
    if dt > 0.0 {
        city.dropped = 0.95 * city.dropped + 0.05 * f.tick.dropped / dt;
    }
}

/// Where a lane runs on the plan: its start and end, short of the junction boxes, with the
/// street's half-width taken from the city.
fn lane_ends(g: &LaneGraph, lane: LaneId, half: f64, width: f64) -> (Vec2, Vec2) {
    let l = g.lane(lane);
    let link = g.link(l.link);
    let (a, b) = (g.junction(link.from).position, g.junction(link.to).position);
    let (a, b) = (Vec2::new(a[0] as f32, a[1] as f32), Vec2::new(b[0] as f32, b[1] as f32));
    let u = (b - a).normalize_or_zero();
    // Traffic keeps right, lane 0 at the kerb.
    let right = Vec2::new(u.y, -u.x) * (half - (l.index as f64 + 0.5) * width) as f32;
    let trim = (half as f32).min((b - a).length() / 3.0);
    (a + u * trim + right, b - u * trim + right)
}

/// Where the camera goes to follow vehicle `id`: its drawn middle, at `scale` widened as far as
/// a window `size` px across must be to take in both ends of its link, by [`FOLLOW_MARGIN`], so
/// the link stays inside the lens; none once the vehicle is off micro.
fn follow(game: &Game, id: u64, size: Vec2, scale: f32) -> Option<(Vec2, f32)> {
    let micro = game.lens().micro();
    let (v, g, grid) = (micro.vehicle(id)?, micro.graph(), &game.city().grid);
    let (c, _, _) = vehicle_place(g, v, grid.street_width() / 2.0, grid.lane_width);
    let link = g.link(g.lane(v.lane).link);
    let reach = [link.from, link.to]
        .iter()
        .map(|&j| (Vec2::new(g.junction(j).position[0] as f32, g.junction(j).position[1] as f32) - c).abs())
        .fold(Vec2::ZERO, Vec2::max)
        * FOLLOW_MARGIN;
    Some((c, scale.max(2.0 * reach.x / size.x).max(2.0 * reach.y / size.y)))
}

/// Where a vehicle's middle is drawn, the way it points, and its drawn length.
fn vehicle_place(g: &LaneGraph, v: &Vehicle, half: f64, width: f64) -> (Vec2, Vec2, f32) {
    let (a, b) = lane_ends(g, v.lane, half, width);
    let along = (v.s / g.lane_length(v.lane)).clamp(0.0, 1.0) as f32;
    let u = (b - a).normalize_or_zero();
    let len = v.driver().length as f32 * (b - a).length() / g.lane_length(v.lane) as f32;
    (a.lerp(b, along) - u * len / 2.0, u, len)
}

fn speed_colour(v: f64, v0: f64) -> Color {
    let x = (v / v0).clamp(0.0, 1.0) as f32;
    Color::hsl(120.0 * x, 0.85, 0.55)
}

fn draw(city: Res<City>, pm: Res<pm25::Pm25>, wear: Res<wear::Wear>, mut gizmos: Gizmos) {
    let game = &city.game;
    let lens = game.lens();
    let micro = lens.micro();
    let g = micro.graph();
    let grid = &game.city().grid;
    let (half, width) = (grid.street_width() / 2.0, grid.lane_width);
    let t = micro.time();
    // With an overlay on, every link is shaded by its emission, or by how soon it wears out,
    // instead.
    let rates = pm.on.then(|| pm.rates(game)).flatten().map(|(r, _)| {
        let top = r.iter().copied().fold(0.0, f64::max);
        r.into_iter().map(|x| if top > 0.0 { x / top } else { 0.0 }).collect::<Vec<_>>()
    });
    let rates = rates.or_else(|| {
        wear.on.then(|| wear.years()).flatten().map(|(y, _)| y.into_iter().map(|y| wear::soonness(y, wear.design_years())).collect())
    });
    for l in 0..g.link_count() {
        let link = LinkId(l);
        let inside = lens.is_inside(link);
        let lanes = &g.link(link).lanes;
        // A meso link is shaded by how full it is; a micro one shows its own vehicles.
        let shade = if let Some(r) = &rates {
            pm25::colour(r[l])
        } else if inside {
            Color::srgb(0.32, 0.34, 0.37)
        } else {
            let room: f64 = lanes.iter().map(|&c| g.lane_length(c)).sum::<f64>() / SHADE_SPACING;
            let full = (lens.meso().link_vehicles(link) / room.max(1.0)).clamp(0.0, 1.0) as f32;
            Color::hsl(120.0 * (1.0 - full), 0.6, 0.25 + 0.2 * full)
        };
        for &c in lanes {
            let (a, b) = lane_ends(g, c, half, width);
            gizmos.line_2d(a, b, shade);
            if let Some(line) = micro.stop_line(c) {
                let colour = if line.is_green(t) {
                    Color::srgb(0.2, 0.85, 0.3)
                } else if line.is_amber(t) {
                    Color::srgb(0.95, 0.75, 0.1)
                } else {
                    Color::srgb(0.9, 0.15, 0.15)
                };
                let across = (b - a).normalize_or_zero().perp() * (width as f32 * 0.45);
                gizmos.line_2d(b - across, b + across, colour);
            }
        }
    }
    for v in micro.vehicles() {
        let (centre, u, len) = vehicle_place(g, v, half, width);
        // Heavy vehicles are drawn wider as well as longer; every vehicle is shaded against the
        // cars' desired speed under the limit its link is signed with.
        let wide = if v.heavy() { 0.85 } else { 0.6 };
        let v0 = micro.link_idm(g.lane(v.lane).link).v0;
        gizmos.rect_2d(Isometry2d::new(centre, Rot2::radians(u.y.atan2(u.x))), Vec2::new(len, width as f32 * wide), speed_colour(v.v, v0));
    }
    for (at, age) in miss_marks(game, half, width) {
        let fade = 1.0 - age / MISS_SHOWN as f32;
        gizmos.circle_2d(at, 3.0, Color::srgba(1.0, 0.2, 0.8, fade));
    }
    for (a, b, walk) in crossing_lines(game) {
        let colour = if walk { Color::srgb(0.95, 0.95, 0.95) } else { Color::srgb(0.7, 0.2, 0.15) };
        gizmos.line_2d(a, b, colour);
    }
    if let Some((walkers, _)) = game.walkers() {
        let crowd = walkers.crowd();
        for i in 0..crowd.len() {
            let p = crowd.position(i);
            let colour = if walkers.is_waiting(i) { Color::srgb(0.95, 0.6, 0.2) } else { Color::srgb(0.6, 0.8, 1.0) };
            gizmos.circle_2d(Vec2::new(p[0] as f32, p[1] as f32), 0.5, colour);
        }
    }
}

/// Where each vehicle that missed its turn in the last [`MISS_SHOWN`] game seconds went
/// instead, the start of the lane it went into, and how many seconds ago.
fn miss_marks(game: &Game, half: f64, width: f64) -> Vec<(Vec2, f32)> {
    let (lens, now) = (game.lens(), game.lens().time());
    let g = lens.micro().graph();
    lens.misses().filter(|m| now - m.t <= MISS_SHOWN).map(|m| (lane_ends(g, m.lane, half, width).0, (now - m.t) as f32)).collect()
}

/// Each of the walkers' crossings, end to end, and whether it shows WALK.
fn crossing_lines(game: &Game) -> Vec<(Vec2, Vec2, bool)> {
    let Some((walkers, _)) = game.walkers() else { return Vec::new() };
    let (way, shown) = (walkers.walkway(), game.walk_shown());
    let at = |i: usize| Vec2::new(way.node(i)[0] as f32, way.node(i)[1] as f32);
    (0..way.node_count())
        .flat_map(|i| way.ways(i).iter().filter(move |w| w.to > i).filter_map(move |w| w.crossing.map(|c| (i, w.to, c))))
        .map(|(a, b, c)| (at(a), at(b), shown[c]))
        .collect()
}

/// The controls whose lines the readout gives.
type Readouts<'w> = (
    Res<'w, cordon::CordonControl>,
    Res<'w, speed::SpeedControl>,
    Res<'w, streets::Streets>,
    Res<'w, health::Health>,
    Res<'w, trials::Trials>,
    Res<'w, Follow>,
    Res<'w, Save>,
);

fn hud(
    city: Res<City>,
    pm: Res<pm25::Pm25>,
    wear: Res<wear::Wear>,
    prices: Res<price::Prices>,
    budget: Res<budget::Budget>,
    (cordon, limit, streets, health, trials, followed, saved): Readouts,
    mut text: Query<&mut Text, With<Hud>>,
) {
    let Ok(mut text) = text.single_mut() else { return };
    let game = &city.game;
    let lens = game.lens();
    let s = game.time_of_day().rem_euclid(86_400.0);
    let (h, m, sec) = ((s / 3600.0) as u32, (s / 60.0 % 60.0) as u32, (s % 60.0) as u32);
    let speed = if city.paused {
        "paused".to_string()
    } else if game.speed() > LENS_MAX_SPEED {
        format!("x{} (all meso)", game.speed())
    } else {
        format!("x{}", game.speed())
    };
    let inside = (0..lens.micro().graph().link_count()).filter(|&l| lens.is_inside(LinkId(l))).count();
    let walkers = game.walkers().map_or(0, |(w, _)| w.crowd().len());
    let mut s = format!(
        "{h:02}:{m:02}:{sec:02}  {speed}\n\
         demand {:.0}% of the busiest hour\n\
         in the city {:.0}  entered {:.0}  gone out {:.0}\n\
         micro {} vehicles on {inside} links  meso {:.1}\n\
         walkers {walkers}",
        game.demand() * 100.0,
        lens.in_city(),
        lens.entered(),
        lens.exited(),
        lens.micro().vehicles().len(),
        lens.meso().vehicles(),
    );
    if city.dropped > 0.5 {
        s.push_str(&format!("\nbehind: dropping {:.1} game s a second", city.dropped));
    }
    if pm.on {
        s.push_str(&match pm.rates(game) {
            Some((r, dt)) => format!(
                "\nnon-exhaust PM2.5 over the last {:.0} min: up to {:.1} g/km·h on a link; {:.1} g in all",
                dt / 60.0,
                r.iter().copied().fold(0.0, f64::max),
                pm.total(game)
            ),
            None => format!("\nnon-exhaust PM2.5: sampling; {:.1} g in all", pm.total(game)),
        });
    }
    if wear.on {
        s.push_str(&match wear.years() {
            Some((y, dt)) => format!(
                "\npavement life if the last {:.0} min's loading held day and night: \
                 soonest {:.0} years on a link; each built for {:.0} years of its weekday's (red {:.0} or fewer, dark {:.0} or more)",
                dt / 60.0,
                y.iter().copied().fold(f64::INFINITY, f64::min),
                wear.design_years(),
                wear.design_years() / wear::SPAN,
                wear.design_years() * wear::SPAN
            ),
            None => "\npavement life: sampling".to_string(),
        });
    }
    if prices.rounds > 0 {
        s.push_str(&format!("\n{}", prices.last));
    }
    if prices.permit_at > 0 || prices.permit().is_some() {
        s.push_str(&format!("\n{}", prices.permit_text()));
    }
    if prices.levy_at > 0 {
        s.push_str(&format!("\n{}", prices.levy_text()));
    }
    if prices.on {
        s.push_str(&format!(
            "\nland rent in the quantitative city against the founded city's mean, shown only: dark {:.2} or less, reddest {:.0} or more; ringed white where new floor would pay",
            1.0 / price::SPAN,
            price::SPAN
        ));
    }
    if let Some(t) = cordon.text(game) {
        s.push_str(&t);
    }
    if let Some(t) = limit.text(game) {
        s.push_str(&t);
    }
    if let Some(t) = streets.text(game) {
        s.push_str(&t);
    }
    if let Some(t) = health.text(game) {
        s.push_str(&t);
    }
    if let Some(id) = followed.0 {
        s.push_str(&format!("\nfollowing vehicle {id}, its link kept in view (G lets go)"));
    }
    if let Some(t) = trials.text(game) {
        s.push_str(&t);
    }
    if let Some(t) = &saved.said {
        s.push_str(&format!("\n{t}"));
    }
    if budget.on {
        s.push_str(&budget.text(game));
    }
    s.push_str(
        "\n\nspace pause  [ ] speed  drag/arrows pan  scroll zoom  F fit  click inspect  E PM2.5  W wear  L land  B build  P permit  V levy  N noise health  M budget  C cordon  S speed limit  H home streets  R streets  T trial  Y flip  G follow  K save  O open saved",
    );
    text.0 = s;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_map_loads_again_as_the_city_it_was_saved_from() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load_map(&root, "larger-city.toml", None).expect("larger city");
        let mut prices = price::Prices::load(&root, &mut game).expect("prices");
        prices.develop(&mut game);
        let file = "target/viewer-test-saved-city.toml";
        save_map(&game, &root, file).expect("saved");
        let mut again = Game::load_map(&root, file, None).expect("loads again");
        let floor = |g: &Game| g.city().demand.blocks.iter().map(|b| (b.column, b.row, b.dwellings, b.floor_area)).collect::<Vec<_>>();
        assert_eq!(floor(&again), floor(&game));
        let mut priced = price::Prices::load(&root, &mut again).expect("prices again");
        assert_eq!(again.founding(), game.founding());
        prices.develop(&mut game);
        priced.develop(&mut again);
        assert_eq!(floor(&again), floor(&game), "a saved city grows on as it would have");
        let mut signed = Game::load(&root).expect("starter city");
        let mut limit = speed::SpeedControl::load(&root, &signed).expect("limits");
        limit.step(&mut signed);
        limit.toggle_homes(&mut signed);
        assert!((0..80).any(|l| signed.set_closed(&[LinkId(l)], true).is_ok()));
        let mut cordon = cordon::CordonControl::new(&signed);
        cordon.step(&mut signed);
        cordon.step(&mut signed);
        budget::Budget::load(&root, &mut signed).expect("budget");
        signed.frame(0.5);
        save_map(&signed, &root, file).expect("saved");
        let mut again = Game::load_map(&root, file, None).expect("loads again");
        budget::Budget::load(&root, &mut again).expect("budget");
        let booked = |g: &Game| g.ledger().map(|l| (l.years(), l.accounts().to_vec()));
        assert_eq!(booked(&again), booked(&signed));
        assert!(signed.ledger().unwrap().years() > 0.0);
        assert_eq!(again.city().closed, signed.city().closed);
        let again_limit = speed::SpeedControl::load(&root, &again).expect("limits");
        assert_eq!((again_limit.at, again_limit.homes), (limit.at, limit.homes));
        assert_eq!((limit.at, limit.homes), (1, true));
        assert_eq!((cordon::CordonControl::new(&again).at, cordon.at), (2, 2));
    }

    #[test]
    fn a_session_opened_on_a_saved_map_holds_the_city_as_it_was_saved() {
        let root = pack::repo_root().expect("repo root");
        let mut s = session(&root, "starter-city.toml").expect("starter city");
        s.prices.step_levy(&mut s.game);
        s.prices.develop(&mut s.game);
        s.cordon.step(&mut s.game);
        s.game.frame(0.5);
        let file = "target/viewer-test-session-city.toml";
        save_map(&s.game, &root, file).expect("saved");
        let again = session(&root, file).expect("opens again");
        let booked = |g: &Game| g.ledger().map(|l| (l.years(), l.accounts().to_vec()));
        assert_eq!(booked(&again.game), booked(&s.game));
        assert_eq!((again.game.founding(), again.game.levy()), (s.game.founding(), s.game.levy()));
        assert_eq!((again.prices.levy_at, again.cordon.at), (s.prices.levy_at, s.cordon.at));
        assert!(s.game.levy() > 0.0 && s.cordon.at > 0);
        assert!(session(&root, "target/no-such-saved-city.toml").is_err());
    }

    #[test]
    fn a_kerb_lane_runs_right_of_its_street_and_short_of_the_junctions() {
        let root = pack::repo_root().expect("repo root");
        let game = Game::load(&root).expect("starter city");
        let g = game.lens().micro().graph();
        let grid = &game.city().grid;
        let (half, width) = (grid.street_width() / 2.0, grid.lane_width);
        for l in 0..g.link_count() {
            let link = g.link(LinkId(l));
            let (a, b) = (g.junction(link.from).position, g.junction(link.to).position);
            let (a, b) = (Vec2::new(a[0] as f32, a[1] as f32), Vec2::new(b[0] as f32, b[1] as f32));
            let (s, e) = lane_ends(g, link.lanes[0], half, width);
            let u = (b - a).normalize();
            // Right of the line between the junctions, and inside the stretch between them.
            assert!(u.perp_dot(s - a) < 0.0 && u.perp_dot(e - a) < 0.0);
            assert!(u.dot(s - a) > 0.0 && u.dot(b - e) > 0.0);
        }
    }

    #[test]
    fn the_larger_city_loads_every_part_of_the_viewer_and_develops_and_charges() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load_map(&root, "larger-city.toml", None).expect("larger city");
        let mut prices = price::Prices::load(&root, &mut game).expect("prices founded on the larger city");
        let g = game.city();
        assert_eq!(prices.values.len(), (g.grid.columns - 1) * (g.grid.rows - 1));
        wear::Wear::load(&root, &game).expect("wear");
        budget::Budget::load(&root, &mut game).expect("budget");
        speed::SpeedControl::load(&root, &game).expect("limit");
        let homes = |g: &Game| g.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum::<f64>();
        let before = homes(&game);
        prices.develop(&mut game);
        assert!(prices.last.contains("; grew") && homes(&game) > before, "{}", prices.last);
        let mut cordon = cordon::CordonControl::new(&game);
        cordon.step(&mut game);
        assert!(cordon.charge() > 0.0 && cordon.refused.is_none() && cordon.text(&game).is_some(), "{:?}", cordon.refused);
    }

    #[test]
    fn each_crossing_is_drawn_once_and_shows_walk_as_the_game_says() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let crossings = game.walkers().expect("walkers").1.len();
        let lines = crossing_lines(&game);
        assert_eq!(lines.len(), crossings);
        assert_eq!(lines.iter().filter(|l| l.2).count(), game.walk_shown().iter().filter(|&&w| w).count());
        // Over a minute every crossing shows WALK at some frame and DON'T WALK at another.
        let (mut walk, mut dont) = (vec![false; crossings], vec![false; crossings]);
        for _ in 0..3600 {
            game.frame(1.0 / 60.0);
            for (c, l) in crossing_lines(&game).iter().enumerate() {
                walk[c] |= l.2;
                dont[c] |= !l.2;
            }
        }
        assert!(walk.iter().all(|&w| w) && dont.iter().all(|&d| d));
    }

    #[test]
    fn a_missed_turn_is_marked_at_the_lane_it_went_into_for_ten_game_seconds() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        game.set_speed(10.0);
        let grid = game.city().grid.clone();
        let (half, width) = (grid.street_width() / 2.0, grid.lane_width);
        // The first miss comes at 1,029 s with each city block's own work density, so the test runs
        // up to twenty minutes and stops once the first mark has aged out.
        let mut marked = 0;
        while game.lens().time() < 1200.0 {
            game.frame(1.0 / 60.0);
            let marks = miss_marks(&game, half, width);
            assert!(marks.iter().all(|&(_, age)| (0.0..=MISS_SHOWN as f32).contains(&age)));
            let recent = game.lens().misses().filter(|m| game.lens().time() - m.t <= MISS_SHOWN).count();
            assert_eq!(marks.len(), recent);
            marked = marked.max(marks.len());
            if marked > 0 && marks.is_empty() {
                break;
            }
        }
        assert!(marked > 0);
    }

    #[test]
    fn following_a_vehicle_keeps_it_centred_and_its_link_inside_the_lens() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        while game.lens().micro().vehicles().len() < 20 {
            game.frame(1.0 / 60.0);
        }
        let id = game.lens().micro().vehicles()[10].id;
        let size = Vec2::new(1280.0, 720.0);
        // Zoomed in to a few metres a window, the follow widens the view to take in the link.
        let mut scale = 0.02;
        for _ in 0..600 {
            let Some((c, s)) = follow(&game, id, size, scale) else { break };
            assert!(s >= scale);
            let half = size * s / 2.0;
            let view = View { min: [(c.x - half.x) as f64, (c.y - half.y) as f64], max: [(c.x + half.x) as f64, (c.y + half.y) as f64] };
            game.set_view(view);
            let micro = game.lens().micro();
            let link = micro.graph().lane(micro.vehicle(id).expect("on micro").lane).link;
            assert!(view.links(micro.graph())[link.0] && game.lens().is_inside(link));
            game.frame(1.0 / 60.0);
            scale = 0.02;
        }
        assert!(follow(&game, u64::MAX, size, 1.0).is_none());
    }
}
