//! Two walkers meeting in the open, under traffic-design's time-to-collision power law
//! (`game::TtcDefaults`) and under the game's social force model (`game::PedestrianDefaults`):
//! head on at several lateral offsets, crossing at right angles, and a faster walker overtaking
//! a slower one. Each walker sets off 12 m short of the meeting point, toward a goal 12 m beyond
//! it, and for each encounter the probe prints how far apart the two were when either first
//! turned off its preferred velocity, by more than 0.05 m/s once it had reached it; how near
//! their centres came; the widest either stepped off its line; and the most either arrived late
//! against walking the same way alone, out of two minutes. As probes beside the defaults, the
//! law runs again with no cap on a pair's push, and with discs of the 0.3 m radius at the middle
//! of the 2000-body-force set's diameters in place of the data analysis's 0.1 m. Nothing in the
//! loop walks under the law.
//! A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example ttc-encounter-probe

use game::{PedestrianDefaults, TtcDefaults, MICRO_STEP};
use sim_core::social_force::{Crowd, SocialForce};
use sim_core::ttc::{Ttc, TtcCrowd};

type V2 = [f64; 2];

enum Kernel {
    Sf(Crowd),
    Ttc(TtcCrowd),
}

impl Kernel {
    fn add(&mut self, pos: V2, speed: f64, goal: V2) {
        match self {
            Kernel::Sf(c) => _ = c.add_walker(pos, speed, goal),
            Kernel::Ttc(c) => _ = c.add_walker(pos, speed, goal),
        }
    }
    fn step(&mut self) {
        match self {
            Kernel::Sf(c) => c.step(),
            Kernel::Ttc(c) => c.step(),
        }
    }
    fn pos(&self, i: usize) -> V2 {
        match self {
            Kernel::Sf(c) => c.position(i),
            Kernel::Ttc(c) => c.position(i),
        }
    }
    fn vel(&self, i: usize) -> V2 {
        match self {
            Kernel::Sf(c) => c.velocity(i),
            Kernel::Ttc(c) => c.velocity(i),
        }
    }
}

/// A walker: start, goal and preferred speed.
type Walker = (V2, V2, f64);

/// A kernel's name and how to make an empty crowd under it.
type Maker = (&'static str, Box<dyn Fn() -> Kernel>);

struct Outcome {
    onset: Option<f64>,
    nearest: f64,
    aside: f64,
    late: f64,
}

fn dist(a: V2, b: V2) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// Seconds until each walker comes within 0.15 m of its goal, and the encounter's measures.
fn run(make: &dyn Fn() -> Kernel, ws: &[Walker]) -> (Vec<f64>, Outcome) {
    let mut k = make();
    for &(s, g, v) in ws {
        k.add(s, v, g);
    }
    let n = ws.len();
    let mut arrived = vec![f64::NAN; n];
    let mut settled = vec![false; n];
    let mut o = Outcome { onset: None, nearest: f64::INFINITY, aside: 0.0, late: 0.0 };
    for step in 1..=2400 {
        k.step();
        let t = step as f64 * MICRO_STEP;
        for (i, &(s, g, v)) in ws.iter().enumerate() {
            let (p, u) = (k.pos(i), k.vel(i));
            let l = dist(g, s);
            let e = [(g[0] - s[0]) / l, (g[1] - s[1]) / l];
            let off = dist(u, [v * e[0], v * e[1]]);
            if !settled[i] {
                settled[i] = off < 0.01;
            } else if o.onset.is_none() && off > 0.05 && n > 1 && arrived[i].is_nan() {
                o.onset = Some(dist(k.pos(0), k.pos(1)));
            }
            o.aside = o.aside.max(((p[0] - s[0]) * e[1] - (p[1] - s[1]) * e[0]).abs());
            if arrived[i].is_nan() && dist(p, g) < 0.15 {
                arrived[i] = t;
            }
        }
        if n > 1 {
            o.nearest = o.nearest.min(dist(k.pos(0), k.pos(1)));
        }
        if arrived.iter().all(|a| !a.is_nan()) {
            break;
        }
    }
    (arrived, o)
}

fn main() {
    let root = pack::repo_root().expect("repo root");
    let d = TtcDefaults::load(&root).expect("ttc defaults");
    let (sf_set, sf): (String, SocialForce) = PedestrianDefaults::load(&root).expect("pedestrian defaults").social_force;
    let v = d.speed.mean;
    let t = d.ttc;
    println!(
        "TTC ({}): k {} m², τ0 {} s, R {} m, ξ {} s ({}), push capped at {:.1} m/s²; social force ({sf_set}): τ {} s, V⁰ {} m²/s², σ {} m",
        d.sets[0], t.k, t.tau0, t.radius, t.relaxation, d.sets[1], t.cap, sf.tau, sf.v0_repulsion, sf.sigma
    );
    println!("both walk at the law's mean preferred speed, {v} m/s, unless named; step {MICRO_STEP} s");
    let kernels: [Maker; 4] = [
        ("TTC", Box::new(move || Kernel::Ttc(TtcCrowd::new(t, MICRO_STEP)))),
        ("TTC uncapped", Box::new(move || Kernel::Ttc(TtcCrowd::new(Ttc { cap: f64::INFINITY, ..t }, MICRO_STEP)))),
        // The middle of the 2000-body-force set's diameters, 0.5 to 0.7 m.
        ("TTC, R 0.3 m", Box::new(move || Kernel::Ttc(TtcCrowd::new(Ttc { radius: 0.3, ..t }, MICRO_STEP)))),
        ("social force", Box::new(move || Kernel::Sf(Crowd::new(sf, MICRO_STEP)))),
    ];
    let head_on = |y: f64| vec![([-12.0, 0.0], [12.0, 0.0], v), ([12.0, y], [-12.0, y], v)];
    let encounters: Vec<(String, Vec<Walker>)> = vec![
        ("head on, in line".into(), head_on(0.0)),
        ("head on, 0.1 m apart".into(), head_on(0.1)),
        ("head on, 0.3 m apart".into(), head_on(0.3)),
        ("head on, 0.6 m apart".into(), head_on(0.6)),
        ("at right angles, together".into(), vec![([-12.0, 0.0], [12.0, 0.0], v), ([0.0, -12.0], [0.0, 12.0], v)]),
        ("at right angles, 0.5 m behind".into(), vec![([-12.0, 0.0], [12.0, 0.0], v), ([0.0, -12.5], [0.0, 12.0], v)]),
        ("overtaking, 1.0 by 1.6 m/s, 0.1 m apart".into(), vec![([-6.0, 0.0], [18.0, 0.0], 1.0), ([-12.0, 0.1], [12.0, 0.1], 1.6)]),
    ];
    for (name, make) in &kernels {
        println!("{name}: turns off at m apart | nearest m | widest aside m | most late s");
        for (label, ws) in &encounters {
            let (alone, _): (Vec<f64>, Vec<Outcome>) = ws.iter().map(|w| run(make.as_ref(), &[*w])).map(|(a, o)| (a[0], o)).unzip();
            let (arr, mut o) = run(make.as_ref(), ws);
            // NaN, as a walker that never arrives gives, is kept rather than passed over.
            o.late = arr.iter().zip(&alone).map(|(a, b)| a - b).fold(f64::NEG_INFINITY, |m, x| {
                if x.is_nan() || m.is_nan() {
                    f64::NAN
                } else {
                    m.max(x)
                }
            });
            let onset = o.onset.map_or("never".to_owned(), |x| format!("{x:.2}"));
            let late = if o.late.is_nan() { "never arrived".to_owned() } else { format!("{:.2}", o.late) };
            println!("  {label:40} {onset:>6} | {:6.2} | {:6.2} | {late}", o.nearest, o.aside);
        }
    }
}
