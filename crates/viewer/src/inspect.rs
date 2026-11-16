//! Clicking a vehicle, a junction or a link to read what the game holds about it: a panel of its
//! state, a link's pavement among it, and its route, approaches or lanes drawn over the city.
//! Like the rest of the viewer it reads the game and models nothing.

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use sim_core::micro::{MicroSim, Route, Vehicle};
use sim_core::network::{JunctionId, LaneGraph, LaneId, LinkId};
use sim_core::pavement::Treatment;

use crate::wear::{Wear, HORIZON};
use crate::{lane_ends, vehicle_place, City};

/// Pixels the mouse may move between press and release for the press to count as a click,
/// not a drag.
const CLICK_SLOP: f32 = 5.0;
/// Pixels from a vehicle or a junction a click may land and still pick it.
const PICK_PIXELS: f32 = 12.0;
/// Below this speed a vehicle counts as standing, m/s.
const STANDING: f64 = 0.1;

#[derive(Resource, Default, Clone, Copy, PartialEq)]
pub enum Selected {
    #[default]
    None,
    Vehicle(u64),
    Junction(JunctionId),
    Link(LinkId),
}

/// How far the mouse has moved since the left button went down, px.
#[derive(Resource, Default)]
struct Drag(f32);

#[derive(Component)]
struct Panel;

pub struct InspectPlugin;

impl Plugin for InspectPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Selected>()
            .init_resource::<Drag>()
            .add_systems(Startup, setup)
            .add_systems(Update, (pick.run_if(not(crate::streets::building)), (panel, highlight).after(crate::step)));
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Text::new(""),
        TextFont { font_size: 14.0, ..default() },
        TextColor(Color::srgb(0.92, 0.92, 0.92)),
        BackgroundColor(Color::srgba(0.05, 0.06, 0.07, 0.8)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            right: Val::Px(12.0),
            padding: UiRect::all(Val::Px(8.0)),
            max_width: Val::Px(420.0),
            ..default()
        },
        Visibility::Hidden,
        Panel,
    ));
}

/// A click picks the nearest vehicle on micro under the cursor, else the nearest junction, else
/// the link with the nearest lane, else nothing; Escape lets go. Not while building streets.
#[allow(clippy::too_many_arguments)]
fn pick(
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    motion: Res<AccumulatedMouseMotion>,
    mut drag: ResMut<Drag>,
    mut selected: ResMut<Selected>,
    city: Res<City>,
    window: Query<&Window, With<PrimaryWindow>>,
    cam: Query<(&Camera, &GlobalTransform, &Projection)>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        *selected = Selected::None;
    }
    if mouse.just_pressed(MouseButton::Left) {
        drag.0 = 0.0;
    } else if mouse.pressed(MouseButton::Left) {
        drag.0 += motion.delta.length();
    }
    if !mouse.just_released(MouseButton::Left) || drag.0 > CLICK_SLOP {
        return;
    }
    let (Ok(w), Ok((camera, at, projection))) = (window.single(), cam.single()) else { return };
    let Some(cursor) = w.cursor_position() else { return };
    let Ok(p) = camera.viewport_to_world_2d(at, cursor) else { return };
    let scale = match projection {
        Projection::Orthographic(o) => o.scale,
        _ => 1.0,
    };
    let reach = PICK_PIXELS * scale;
    let game = &city.game;
    let micro = game.lens().micro();
    let g = micro.graph();
    let grid = &game.city().grid;
    let (half, width) = (grid.street_width() / 2.0, grid.lane_width);
    let near_vehicle = micro
        .vehicles()
        .iter()
        .map(|v| (v.id, vehicle_centre(g, v, half, width).distance(p)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .filter(|&(_, d)| d <= reach.max(width as f32));
    let near_junction = (0..g.junction_count())
        .map(|j| (JunctionId(j), plan(g.junction(JunctionId(j)).position).distance(p)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .filter(|&(_, d)| d <= reach.max(half as f32));
    let near_link = || {
        (0..g.link_count())
            .flat_map(|l| g.link(LinkId(l)).lanes.iter().map(move |&c| (LinkId(l), c)))
            .map(|(l, c)| {
                let (a, b) = lane_ends(g, c, half, width);
                (l, segment_distance(p, a, b))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .filter(|&(_, d)| d <= reach.max(width as f32))
    };
    *selected = match (near_vehicle, near_junction) {
        (Some((id, _)), _) => Selected::Vehicle(id),
        (None, Some((j, _))) => Selected::Junction(j),
        (None, None) => near_link().map_or(Selected::None, |(l, _)| Selected::Link(l)),
    };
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

fn vehicle_centre(g: &LaneGraph, v: &Vehicle, half: f64, width: f64) -> Vec2 {
    vehicle_place(g, v, half, width).0
}

/// The way a link runs, as a compass point.
fn heading(g: &LaneGraph, l: LinkId) -> &'static str {
    let link = g.link(l);
    let d = plan(g.junction(link.to).position) - plan(g.junction(link.from).position);
    if d.x.abs() >= d.y.abs() {
        if d.x > 0.0 {
            "east"
        } else {
            "west"
        }
    } else if d.y > 0.0 {
        "north"
    } else {
        "south"
    }
}

/// How a vehicle turns from `from` onto `to`.
fn turn(g: &LaneGraph, from: LinkId, to: LinkId) -> &'static str {
    let dir = |l: LinkId| {
        let link = g.link(l);
        plan(g.junction(link.to).position) - plan(g.junction(link.from).position)
    };
    let (d, e) = (dir(from), dir(to));
    let cross = d.perp_dot(e);
    if cross.abs() < 1e-6 * d.dot(e).abs() && d.dot(e) > 0.0 {
        "straight on"
    } else if cross > 0.0 {
        "left"
    } else {
        "right"
    }
}

/// The turns a lane leads to, as its successors' links lie from its own.
fn turns(g: &LaneGraph, lane: LaneId) -> String {
    let from = g.lane(lane).link;
    let mut t: Vec<&str> = g.successors(lane).iter().map(|&c| turn(g, from, g.lane(c).link)).collect();
    t.sort_by_key(|x| ["left", "straight on", "right"].iter().position(|y| y == x));
    t.dedup();
    if t.is_empty() {
        "out of the city".into()
    } else {
        t.join(", ")
    }
}

/// The line's state at `t`, and for a red or amber how long until green.
fn signal(micro: &MicroSim, lane: LaneId, t: f64) -> String {
    match micro.stop_line(lane) {
        None => "no signal".into(),
        Some(l) if l.is_green(t) => "green".into(),
        Some(l) if l.is_amber(t) => format!("amber, green in {:.0} s", l.until_green(t)),
        Some(l) => format!("red, green in {:.0} s", l.until_green(t)),
    }
}

fn describe_vehicle(city: &City, id: u64) -> Option<String> {
    let micro = city.game.lens().micro();
    let v = micro.vehicle(id)?;
    let g = micro.graph();
    let t = micro.time();
    let lane = g.lane(v.lane);
    let n = g.link(lane.link).lanes.len();
    let mut s = format!(
        "{} {id}, {:.0} m long\n\
         {:.1} m/s ({:.0} km/h), desired {:.1} m/s\n\
         link {} heading {}, lane {} of {n} from the kerb ({})\n\
         {:.0} m along {:.0} m; its line {}",
        if v.heavy() { "heavy vehicle" } else { "vehicle" },
        v.driver().length,
        v.v,
        v.v * 3.6,
        v.driver().v0,
        lane.link.0,
        heading(g, lane.link),
        lane.index + 1,
        turns(g, v.lane),
        v.s,
        g.lane_length(v.lane),
        signal(micro, v.lane, t),
    );
    // The vehicle ahead in its lane.
    if let Some(a) = micro.vehicles().iter().filter(|o| o.lane == v.lane && o.s > v.s).min_by(|a, b| a.s.total_cmp(&b.s)) {
        s.push_str(&format!("\nahead: vehicle {} at a gap of {:.1} m, {:.1} m/s", a.id, a.s - a.driver().length - v.s, a.v));
    }
    match v.route() {
        Route::Path(p) => {
            let links: Vec<LinkId> = p[v.leg()..].iter().map(|&c| g.lane(c).link).collect();
            match p.get(v.leg() + 1) {
                Some(&next) => {
                    let to = g.lane(next).link;
                    let on = g.successors(v.lane).iter().any(|&c| g.lane(c).link == to);
                    s.push_str(&format!(
                        "\nnext: {} onto link {}; {}\n{} links to go",
                        turn(g, lane.link, to),
                        to.0,
                        if on { "on course" } else { "off course, must change lane" },
                        links.len() - 1
                    ));
                }
                None => s.push_str("\nlast link of its route"),
            }
        }
        Route::Follow => s.push_str("\nfollows its lane, no path"),
    }
    if let Some(l) = v.stopping_for() {
        s.push_str(&format!(
            "\nhas decided to stop at {} red line",
            if l == v.lane { "its lane's".into() } else { format!("lane {}'s", l.0) }
        ));
    }
    for &(h, o) in micro.letting_in() {
        if h == id {
            s.push_str(&format!("\nholding back to let in vehicle {o}"));
        } else if o == id {
            s.push_str(&format!("\nbeing let in by vehicle {h}"));
        }
    }
    for &(f, o) in micro.falling_in() {
        if f == id {
            s.push_str(&format!("\nfalling in behind vehicle {o}"));
        }
    }
    let leg = v.leg_at(t);
    s.push_str(&format!("\non micro {:.0} s, {:.0} m driven", leg.seconds, leg.metres));
    Some(s)
}

fn describe_junction(city: &City, j: JunctionId) -> String {
    let lens = city.game.lens();
    let micro = lens.micro();
    let g = micro.graph();
    let t = micro.time();
    let at = g.junction(j).position;
    let mut s = format!("junction {} at ({:.0}, {:.0})", j.0, at[0], at[1]);
    for l in (0..g.link_count()).map(LinkId).filter(|&l| g.link(l).to == j) {
        let link = g.link(l);
        if lens.is_inside(l) {
            s.push_str(&format!("\nfrom the {}, link {} (micro)", opposite(heading(g, l)), l.0));
            for &c in &link.lanes {
                let on: Vec<&Vehicle> = micro.vehicles().iter().filter(|v| v.lane == c).collect();
                let standing = on.iter().filter(|v| v.v < STANDING).count();
                let queue = on.iter().filter(|v| v.v < STANDING).map(|v| v.s - v.driver().length).fold(f64::INFINITY, f64::min);
                let queue = if queue.is_finite() { format!(", queue {:.0} m", g.lane_length(c) - queue) } else { String::new() };
                s.push_str(&format!(
                    "\n  lane {} ({}): {}; {} on it, {standing} standing{queue}",
                    g.lane(c).index + 1,
                    turns(g, c),
                    signal(micro, c, t),
                    on.len()
                ));
            }
        } else {
            s.push_str(&format!(
                "\nfrom the {}, link {} (meso): {:.1} vehicles; lane 1 {}",
                opposite(heading(g, l)),
                l.0,
                lens.meso().link_vehicles(l),
                signal(micro, link.lanes[0], t)
            ));
        }
    }
    s
}

fn describe_link(city: &City, wear: &Wear, l: LinkId) -> String {
    let lens = city.game.lens();
    let g = lens.micro().graph();
    let link = g.link(l);
    let pavement = &wear.pavements[l.0];
    let carried = city.game.link_esals(&wear.pavement)[l.0];
    let design = &wear.pavement.design.1;
    let mut s = format!(
        "link {} heading {}, {:.0} m, {} lanes ({})\n\
         pavement: SN {:.2}, built for {:.0} ESALs a weekday over {:.0} yr\n\
         carried so far: {:.2} ESALs, serviceability {:.3} from {} (worn out at {})",
        l.0,
        heading(g, l),
        link.length,
        link.lanes.len(),
        if lens.is_inside(l) { "micro" } else { "meso" },
        pavement.structure.sn,
        wear.a_day[l.0],
        design.years,
        carried,
        pavement.serviceability(carried),
        pavement.initial,
        pavement.terminal,
    );
    let ((class, rule), period) = (wear.pavement.rule(wear.arterials[l.0]), wear.pavement.improvement.2);
    s.push_str(&format!(
        "\n{}, checked every {period} yr: resurface below {}, reconstruct below {}",
        class.replace('_', " "),
        rule.deficiency,
        rule.reconstruction
    ));
    let years = |t: Treatment| {
        let y: Vec<String> = wear.plans[l.0].iter().filter(|&&(_, d)| d == t).map(|(y, _)| format!("{y:.0}")).collect();
        if y.is_empty() {
            "never".to_string()
        } else {
            format!("in year {}", y.join(", "))
        }
    };
    s.push_str(&format!(
        "\nover {HORIZON:.0} yr: resurfaced {}; reconstructed {}",
        years(Treatment::Resurface),
        years(Treatment::Reconstruct)
    ));
    if let Some(m) = wear.main_under(l) {
        let once = m.rate.age_at(1.0 / m.km).map(|age| age - m.age).filter(|&y| y >= 0.0);
        s.push_str(&format!(
            "\nwater main: {:.2} km, a {:.4}/yr, {:.3} breaks a year now, {}; {:.1} expected over {HORIZON:.0} yr",
            m.km,
            m.rate.a,
            m.rate_in(0.0),
            once.map_or("never one a year".to_string(), |y| format!("one a year at year {y:.0}")),
            m.breaks(0.0, HORIZON)
        ));
    }
    if let Some(t) = wear.transformer_serving(l) {
        let (day, rate) = match t.shape {
            Some(_) => ("at its peak hour", "F_EQA"),
            None => ("steady", "F_AA"),
        };
        s.push_str(&format!(
            "\ntransformer: {} of rating {day}, R {:.2}, hottest spot {:.1} °C, aging {rate} {:.3}x normal, one normal life in {:.0} yr; {:.0}% used over {HORIZON:.0} yr",
            t.load,
            t.r,
            t.hot_spot(),
            t.aging_factor(),
            t.life_years(),
            100.0 * t.life_used(HORIZON)
        ));
    }
    s
}

fn opposite(h: &str) -> &'static str {
    match h {
        "east" => "west",
        "west" => "east",
        "north" => "south",
        _ => "north",
    }
}

fn panel(
    city: Res<City>,
    wear: Res<Wear>,
    prices: Res<crate::price::Prices>,
    selected: Res<Selected>,
    mut q: Query<(&mut Text, &mut Visibility), With<Panel>>,
) {
    let Ok((mut text, mut vis)) = q.single_mut() else { return };
    let body = match *selected {
        Selected::None => None,
        Selected::Vehicle(id) => Some(describe_vehicle(&city, id).unwrap_or_else(|| format!("vehicle {id}\nno longer on micro"))),
        Selected::Junction(j) => Some(describe_junction(&city, j)),
        Selected::Link(l) => {
            let block = prices.block_beside(l).map(|b| format!("\n{}", crate::price::describe(b, prices.residuals(b)))).unwrap_or_default();
            Some(describe_link(&city, &wear, l) + &block)
        }
    };
    match body {
        Some(b) => {
            text.0 = format!("{b}\n\nEsc to let go");
            *vis = Visibility::Inherited;
        }
        None => *vis = Visibility::Hidden,
    }
}

/// The selected vehicle ringed, its route ahead and whom it lets in or falls in behind; or the
/// selected junction boxed; or the selected link's lanes traced.
fn highlight(city: Res<City>, selected: Res<Selected>, mut gizmos: Gizmos) {
    let game = &city.game;
    let micro = game.lens().micro();
    let g = micro.graph();
    let grid = &game.city().grid;
    let (half, width) = (grid.street_width() / 2.0, grid.lane_width);
    let ring = Color::srgb(0.3, 0.9, 1.0);
    match *selected {
        Selected::None => {}
        Selected::Vehicle(id) => {
            let Some(v) = micro.vehicle(id) else { return };
            let (c, _, len) = vehicle_place(g, v, half, width);
            gizmos.circle_2d(c, len.max(width as f32), ring);
            if let Route::Path(p) = v.route() {
                for &l in &p[v.leg()..] {
                    let (a, b) = lane_ends(g, l, half, width);
                    gizmos.line_2d(a, b, ring.with_alpha(0.6));
                }
                for w in p[v.leg()..].windows(2) {
                    let (_, b) = lane_ends(g, w[0], half, width);
                    let (a, _) = lane_ends(g, w[1], half, width);
                    gizmos.line_2d(b, a, ring.with_alpha(0.35));
                }
            }
            let pairs = micro.letting_in().iter().map(|&p| (p, Color::srgb(1.0, 0.5, 0.9)));
            let pairs = pairs.chain(micro.falling_in().iter().map(|&p| (p, Color::srgb(1.0, 0.9, 0.3))));
            for ((a, b), colour) in pairs {
                if a == id || b == id {
                    if let (Some(x), Some(y)) = (micro.vehicle(a), micro.vehicle(b)) {
                        gizmos.line_2d(vehicle_centre(g, x, half, width), vehicle_centre(g, y, half, width), colour);
                    }
                }
            }
        }
        Selected::Junction(j) => {
            let at = plan(g.junction(j).position);
            gizmos.rect_2d(at, Vec2::splat(2.0 * half as f32), ring);
        }
        Selected::Link(l) => {
            for &c in &g.link(l).lanes {
                let (a, b) = lane_ends(g, c, half, width);
                gizmos.line_2d(a, b, ring);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use game::Game;

    fn running(seconds: f64) -> City {
        let mut game = Game::load(&pack::repo_root().expect("repo root")).expect("starter city");
        game.set_speed(1.0);
        for _ in 0..(seconds / 0.05) as usize {
            game.frame(0.05);
        }
        City { speed: 1.0, paused: false, dropped: 0.0, game }
    }

    #[test]
    fn a_vehicle_on_micro_is_described_and_one_gone_is_not() {
        let city = running(60.0);
        let v = &city.game.lens().micro().vehicles()[0];
        let text = describe_vehicle(&city, v.id).expect("on micro");
        let kind = if v.heavy() { "heavy vehicle" } else { "vehicle" };
        assert!(text.starts_with(&format!("{kind} {}, {:.0} m long\n", v.id, v.driver().length)), "{text}");
        assert!(text.contains("m/s") && text.contains("from the kerb"), "{text}");
        assert!(describe_vehicle(&city, u64::MAX).is_none());
    }

    #[test]
    fn a_link_shows_its_pavement_when_the_rule_resurfaces_it_its_water_main_and_its_transformer() {
        let city = running(10.0);
        let wear = Wear::load(&pack::repo_root().expect("repo root"), &city.game).expect("pavement defaults");
        let text = describe_link(&city, &wear, LinkId(0));
        assert!(text.starts_with("link 0 heading "), "{text}");
        assert!(text.contains("pavement: SN ") && text.contains("ESALs a weekday"), "{text}");
        assert!(text.contains("resurfaced in year ") && text.contains("reconstructed never"), "{text}");
        assert!(text.contains("water main: ") && text.contains(" breaks a year now"), "{text}");
        assert!(text.contains("transformer: ") && text.contains(" °C, aging "), "{text}");
        let (a, b) = (Vec2::ZERO, Vec2::new(10.0, 0.0));
        assert_eq!((segment_distance(Vec2::new(5.0, 3.0), a, b), segment_distance(Vec2::new(-4.0, 3.0), a, b)), (3.0, 5.0));
    }

    #[test]
    fn a_junction_inside_the_grid_lists_its_four_approaches() {
        let city = running(10.0);
        let g = city.game.lens().micro().graph();
        let j = (0..g.junction_count())
            .map(JunctionId)
            .find(|&j| (0..g.link_count()).filter(|&l| g.link(LinkId(l)).to == j).count() == 4)
            .expect("an interior junction");
        let text = describe_junction(&city, j);
        assert_eq!(text.matches("\nfrom the ").count(), 4, "{text}");
        for side in ["north", "south", "east", "west"] {
            assert!(text.contains(&format!("from the {side}")), "{text}");
        }
    }
}
