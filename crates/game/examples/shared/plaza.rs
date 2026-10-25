//! A probe's crowd of walkers between four walls, shared by the examples that time walkers.
//! The layouts, the goals and the start are a probe's, not level content.

use game::{PedestrianDefaults, MICRO_STEP};
use sim_core::rng::SplitMix64;
use sim_core::social_force::Crowd;

const CORRIDOR_WIDTH: f64 = 4.0;
/// A walker within this of its goal has arrived.
const ARRIVED: f64 = 0.5;

/// `plaza`, a square whose side gives `density` walkers a square metre, each walking to a goal
/// drawn anywhere in it and drawing another on arriving; or `corridor`, 4 m wide and as long as
/// `density` needs, each walker going to a point at one end and turning back for the other.
/// Walkers start at rest, at least 0.5 m apart, with desired speeds drawn from the pack's
/// distribution.
pub struct Plaza {
    pub crowd: Crowd,
    pub set: String,
    pub w: f64,
    pub h: f64,
    corridor: bool,
    rng: SplitMix64,
}

impl Plaza {
    pub fn new(d: &PedestrianDefaults, layout: &str, walkers: usize, density: f64) -> Result<Plaza, String> {
        let (set, p) = d.social_force.clone();
        let mut crowd = Crowd::new(p, MICRO_STEP);
        let area = walkers as f64 / density;
        let (w, h) = match layout {
            "plaza" => (area.sqrt(), area.sqrt()),
            "corridor" => (area / CORRIDOR_WIDTH, CORRIDOR_WIDTH),
            other => return Err(format!("layout {other}: plaza or corridor")),
        };
        for (a, b) in [([0.0, 0.0], [w, 0.0]), ([w, 0.0], [w, h]), ([w, h], [0.0, h]), ([0.0, h], [0.0, 0.0])] {
            crowd.add_wall(a, b);
        }
        let mut plaza = Plaza { crowd, set, w, h, corridor: layout == "corridor", rng: SplitMix64::new(1) };
        // Rejection on a coarse grid of 0.5 m cells, one walker a cell at most.
        let (gx, gy) = ((w / 0.5) as usize + 1, (h / 0.5) as usize + 1);
        let mut taken = vec![false; gx * gy];
        let mut tries = 0;
        while plaza.crowd.len() < walkers {
            tries += 1;
            if tries > 100 * walkers {
                return Err(format!("could not place {walkers} walkers 0.5 m apart at {density} a square metre"));
            }
            let x = plaza.inside();
            let c = (x[1] / 0.5) as usize * gx + (x[0] / 0.5) as usize;
            if taken[c] {
                continue;
            }
            taken[c] = true;
            let g = plaza.goal(x);
            let speed = d.desired_speed.draw(&mut plaza.rng);
            plaza.crowd.add_walker(x, speed, g);
        }
        Ok(plaza)
    }

    fn inside(&mut self) -> [f64; 2] {
        [self.rng.uniform(0.3, self.w - 0.3), self.rng.uniform(0.3, self.h - 0.3)]
    }

    fn goal(&mut self, x: [f64; 2]) -> [f64; 2] {
        if self.corridor {
            [if x[0] < self.w / 2.0 { self.w - 1.0 } else { 1.0 }, self.rng.uniform(0.3, self.h - 0.3)]
        } else {
            self.inside()
        }
    }

    /// Gives each walker that has reached its goal another.
    pub fn arrive(&mut self) {
        for i in 0..self.crowd.len() {
            let (x, g) = (self.crowd.position(i), self.crowd.goal(i));
            if (x[0] - g[0]).hypot(x[1] - g[1]) < ARRIVED {
                let next = self.goal(x);
                self.crowd.set_goal(i, next);
            }
        }
    }

    /// How many walkers are outside the walls.
    pub fn outside(&self) -> usize {
        (0..self.crowd.len()).map(|i| self.crowd.position(i)).filter(|x| x[0] < 0.0 || x[0] > self.w || x[1] < 0.0 || x[1] > self.h).count()
    }
}
