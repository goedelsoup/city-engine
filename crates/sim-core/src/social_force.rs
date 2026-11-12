//! Helbing and Molnár's social force model, as the micro tier's pedestrian kernel: each walker's
//! preferred velocity w relaxes toward its desired velocity and is pushed by repulsive
//! potentials from other walkers (elliptical) and from borders. A walker's push is weighted 1
//! inside the angle of sight 2φ and c outside it; a border's takes no weight. The realised
//! velocity is w capped at v^max. There is no mass term and no attraction, and the
//! formulation's fluctuations are left out, so a run is fixed by its starting state.
//!
//! Walls are held: a step never carries a walker across one. The formulation's borders only
//! repel, and a crowd can push a walker through that repulsion, so this is an engine rule.
//!
//! Forward Euler at a fixed step: w += F·dt, then v = w capped, then x += v·dt. Forces are
//! summed for every walker from the positions and velocities at the start of the step, so one
//! walker's sum never sees another's update, and a step reads the same on any number of threads.

use crate::rng::SplitMix64;

/// The model's parameters, SI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SocialForce {
    /// Relaxation time τ, s.
    pub tau: f64,
    /// Pedestrian repulsion strength V⁰, m²/s².
    pub v0_repulsion: f64,
    /// Pedestrian repulsion range σ, m.
    pub sigma: f64,
    /// Border repulsion strength U⁰, m²/s².
    pub u0: f64,
    /// Border repulsion range R, m.
    pub r: f64,
    /// Angle of sight 2φ, radians.
    pub sight_angle: f64,
    /// Weight of a push from outside the angle of sight, c.
    pub c: f64,
    /// v^max / v⁰.
    pub vmax_ratio: f64,
    /// The time Δt over which another walker's step stretches its repulsive ellipse, s:
    /// 2b = √((‖r‖ + ‖r − v_β Δt e_β‖)² − (v_β Δt)²). Zero makes the potential circular.
    pub ellipse_step: f64,
}

/// Desired speeds, drawn once a walker from a normal distribution, m/s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DesiredSpeed {
    pub mean: f64,
    pub sd: f64,
}

impl DesiredSpeed {
    /// One draw. A draw at or below zero is drawn again: a walker that wants to stand still, or
    /// walk backwards, is not one the distribution's sources describe.
    pub fn draw(&self, rng: &mut SplitMix64) -> f64 {
        loop {
            let v = self.mean + self.sd * rng.normal();
            if v > 0.0 {
                return v;
            }
        }
    }
}

/// A potential is followed out to where it has fallen to this share of its value at contact,
/// and dropped beyond: a numerical truncation, not part of the model. Past it a walker's push is
/// under a thousandth of V⁰/σ, about 0.007 m/s² on the 1995 set.
const NEGLECTED: f64 = 1e-3;

/// How far short of a wall a step that would cross it stops, m.
const HELD_OFF: f64 = 1e-3;

/// At this many walkers a step sums forces on every core.
const PARALLEL_WALKERS: usize = 512;

/// The side of a cell of the wall grid, m.
const WALL_CELL: f64 = 4.0;

/// How far past a border's reach a cell of the wall grid takes walls in, m. A step that moves a
/// walker no further than this along either axis is held against its cell's walls alone.
const WALL_SLACK: f64 = 1.0;

type V2 = [f64; 2];

fn sub(a: V2, b: V2) -> V2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn dot(a: V2, b: V2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

fn cross(a: V2, b: V2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn norm(a: V2) -> f64 {
    dot(a, a).sqrt()
}

/// A border, as a segment walkers are kept off.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wall {
    pub a: V2,
    pub b: V2,
}

impl Wall {
    fn nearest(&self, x: V2) -> V2 {
        let ab = sub(self.b, self.a);
        let len2 = dot(ab, ab);
        let t = if len2 > 0.0 { (dot(sub(x, self.a), ab) / len2).clamp(0.0, 1.0) } else { 0.0 };
        [self.a[0] + t * ab[0], self.a[1] + t * ab[1]]
    }
}

/// Walkers on a plane among walls, each heading for a goal.
pub struct Crowd {
    p: SocialForce,
    dt: f64,
    walls: Vec<Wall>,
    pos: Vec<V2>,
    /// Preferred velocity w.
    w: Vec<V2>,
    /// Realised velocity v, w capped at v^max.
    v: Vec<V2>,
    desired: Vec<f64>,
    goal: Vec<V2>,
    threads: usize,
    held: u64,
    /// The walls by cell, built at the first step after a wall is added; `None` scans them all.
    wall_grid: Option<Box<WallGrid>>,
    /// Whether a step may use the wall grid; off only to test it against scanning every wall.
    culled: bool,
    // Per-step scratch: desired directions, forces, and the cell grid (walkers sorted by cell,
    // `cells[k]` the cell of walker `in_cell[k]`, so the walkers in a run of cells are a run).
    e: Vec<V2>,
    force: Vec<V2>,
    cells: Vec<usize>,
    in_cell: Vec<usize>,
}

/// The cell grid of one step.
#[derive(Clone, Copy)]
struct Grid {
    origin: V2,
    cell: f64,
    nx: usize,
    ny: usize,
    /// How many cells out from a walker's own a push can come from.
    reach: usize,
}

impl Grid {
    fn of(&self, x: V2) -> (usize, usize) {
        let cx = ((x[0] - self.origin[0]) / self.cell) as usize;
        let cy = ((x[1] - self.origin[1]) / self.cell) as usize;
        (cx.min(self.nx - 1), cy.min(self.ny - 1))
    }
}

/// The walls each cell of a fixed grid could be pushed or crossed by: every wall whose bounding
/// box comes within a border's reach and `WALL_SLACK` of the cell, in the walls' own order. It
/// only skips walls a full scan would skip, and keeps the rest in order, so a force summed or a
/// step held over a cell's walls is the full scan's to the bit.
struct WallGrid {
    origin: V2,
    nx: usize,
    ny: usize,
    /// Cell k's walls are `walls[starts[k]..starts[k + 1]]`, by index into the crowd's walls.
    starts: Vec<usize>,
    walls: Vec<usize>,
}

impl WallGrid {
    fn new(walls: &[Wall], reach: f64) -> Self {
        let margin = reach + WALL_SLACK;
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for w in walls {
            for k in 0..2 {
                lo[k] = lo[k].min(w.a[k].min(w.b[k]));
                hi[k] = hi[k].max(w.a[k].max(w.b[k]));
            }
        }
        let origin = [lo[0] - margin, lo[1] - margin];
        let nx = ((hi[0] + margin - origin[0]) / WALL_CELL) as usize + 1;
        let ny = ((hi[1] + margin - origin[1]) / WALL_CELL) as usize + 1;
        // The cells a wall's box, widened by the margin, overlaps, as x and y ranges.
        let span = |w: &Wall| {
            let cell = |x: f64, k: usize, n: usize| (((x - origin[k]) / WALL_CELL).max(0.0) as usize).min(n - 1);
            let (x0, x1) = (w.a[0].min(w.b[0]) - margin, w.a[0].max(w.b[0]) + margin);
            let (y0, y1) = (w.a[1].min(w.b[1]) - margin, w.a[1].max(w.b[1]) + margin);
            (cell(x0, 0, nx)..=cell(x1, 0, nx), cell(y0, 1, ny)..=cell(y1, 1, ny))
        };
        let mut count = vec![0usize; nx * ny + 1];
        for w in walls {
            let (xs, ys) = span(w);
            for y in ys {
                for x in xs.clone() {
                    count[y * nx + x + 1] += 1;
                }
            }
        }
        for k in 1..count.len() {
            count[k] += count[k - 1];
        }
        let starts = count.clone();
        let mut out = vec![0usize; *starts.last().unwrap_or(&0)];
        for (i, w) in walls.iter().enumerate() {
            let (xs, ys) = span(w);
            for y in ys {
                for x in xs.clone() {
                    out[count[y * nx + x]] = i;
                    count[y * nx + x] += 1;
                }
            }
        }
        WallGrid { origin, nx, ny, starts, walls: out }
    }

    /// The walls of the cell `x` is in, or `None` when `x` is off the grid.
    fn near(&self, x: V2) -> Option<&[usize]> {
        let cx = (x[0] - self.origin[0]) / WALL_CELL;
        let cy = (x[1] - self.origin[1]) / WALL_CELL;
        if !(cx >= 0.0 && cy >= 0.0) {
            return None;
        }
        let (cx, cy) = (cx as usize, cy as usize);
        if cx >= self.nx || cy >= self.ny {
            return None;
        }
        let k = cy * self.nx + cx;
        Some(&self.walls[self.starts[k]..self.starts[k + 1]])
    }
}

/// Whether a step from `from` to `to` crosses `wall`, as `Crowd::hold` decides it.
fn crosses(wall: &Wall, from: V2, to: V2) -> bool {
    let ab = sub(wall.b, wall.a);
    let (s0, s1) = (cross(ab, sub(from, wall.a)), cross(ab, sub(to, wall.a)));
    if s0 == 0.0 || s0 * s1 > 0.0 {
        return false;
    }
    let t = s0 / (s0 - s1);
    let at = [from[0] + t * (to[0] - from[0]), from[1] + t * (to[1] - from[1])];
    let u = dot(sub(at, wall.a), ab) / dot(ab, ab);
    (0.0..=1.0).contains(&u)
}

impl Crowd {
    pub fn new(p: SocialForce, dt: f64) -> Self {
        Crowd {
            p,
            dt,
            walls: Vec::new(),
            pos: Vec::new(),
            w: Vec::new(),
            v: Vec::new(),
            desired: Vec::new(),
            goal: Vec::new(),
            threads: std::thread::available_parallelism().map_or(1, |n| n.get()),
            held: 0,
            wall_grid: None,
            culled: true,
            e: Vec::new(),
            force: Vec::new(),
            cells: Vec::new(),
            in_cell: Vec::new(),
        }
    }

    /// How many threads a step of `PARALLEL_WALKERS` or more uses; at least 1.
    pub fn set_threads(&mut self, n: usize) {
        self.threads = n.max(1);
    }

    pub fn add_wall(&mut self, a: V2, b: V2) {
        self.walls.push(Wall { a, b });
        self.wall_grid = None;
    }

    /// A walker at rest at `pos` with a desired speed, m/s, heading for `goal`. Returns its index.
    pub fn add_walker(&mut self, pos: V2, desired_speed: f64, goal: V2) -> usize {
        self.pos.push(pos);
        self.w.push([0.0; 2]);
        self.v.push([0.0; 2]);
        self.desired.push(desired_speed);
        self.goal.push(goal);
        self.pos.len() - 1
    }

    /// Takes walker `i` out of the crowd. The last walker takes its index, as
    /// `Vec::swap_remove` moves it.
    pub fn remove(&mut self, i: usize) {
        self.pos.swap_remove(i);
        self.w.swap_remove(i);
        self.v.swap_remove(i);
        self.desired.swap_remove(i);
        self.goal.swap_remove(i);
    }

    pub fn len(&self) -> usize {
        self.pos.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pos.is_empty()
    }

    pub fn position(&self, i: usize) -> V2 {
        self.pos[i]
    }

    pub fn velocity(&self, i: usize) -> V2 {
        self.v[i]
    }

    pub fn goal(&self, i: usize) -> V2 {
        self.goal[i]
    }

    pub fn set_goal(&mut self, i: usize, goal: V2) {
        self.goal[i] = goal;
    }

    /// How many times a step has stopped a walker at a wall.
    pub fn held(&self) -> u64 {
        self.held
    }

    /// The step, s.
    pub fn dt(&self) -> f64 {
        self.dt
    }

    pub fn params(&self) -> &SocialForce {
        &self.p
    }

    /// Advances every walker one step.
    pub fn step(&mut self) {
        let n = self.len();
        if n == 0 {
            return;
        }
        self.e.clear();
        self.e.extend((0..n).map(|i| {
            let d = sub(self.goal[i], self.pos[i]);
            let l = norm(d);
            if l > 1e-9 {
                [d[0] / l, d[1] / l]
            } else {
                [0.0; 2]
            }
        }));
        let grid = self.grid();
        if self.culled && self.wall_grid.is_none() && !self.walls.is_empty() {
            self.wall_grid = Some(Box::new(WallGrid::new(&self.walls, self.p.r * (1.0 / NEGLECTED).ln())));
        }
        self.force.clear();
        self.force.resize(n, [0.0; 2]);
        let threads = if n < PARALLEL_WALKERS { 1 } else { self.threads };
        let chunk = n.div_ceil(threads);
        let view = View {
            p: &self.p,
            walls: &self.walls,
            pos: &self.pos,
            v: &self.v,
            e: &self.e,
            desired: &self.desired,
            cells: &self.cells,
            in_cell: &self.in_cell,
            grid,
            wall_grid: self.wall_grid.as_deref().filter(|_| self.culled),
        };
        if threads == 1 {
            for (i, f) in self.force.iter_mut().enumerate() {
                *f = view.force(i);
            }
        } else {
            std::thread::scope(|scope| {
                for (k, part) in self.force.chunks_mut(chunk).enumerate() {
                    let view = &view;
                    scope.spawn(move || {
                        for (j, f) in part.iter_mut().enumerate() {
                            *f = view.force(k * chunk + j);
                        }
                    });
                }
            });
        }
        let dt = self.dt;
        for i in 0..n {
            let w = &mut self.w[i];
            w[0] += self.force[i][0] * dt;
            w[1] += self.force[i][1] * dt;
            let vmax = self.p.vmax_ratio * self.desired[i];
            let s = norm(*w);
            self.v[i] = if s > vmax { [w[0] * vmax / s, w[1] * vmax / s] } else { *w };
            let from = self.pos[i];
            let to = [from[0] + self.v[i][0] * dt, from[1] + self.v[i][1] * dt];
            self.pos[i] = if self.clear(from, to) { to } else { self.hold(i, from, to) };
        }
    }

    /// Whether a step from `from` to `to` crosses no wall, known from the wall grid alone: false
    /// when it may cross one, or when the grid cannot say, and `hold` then scans every wall.
    fn clear(&self, from: V2, to: V2) -> bool {
        let Some(g) = self.wall_grid.as_deref().filter(|_| self.culled) else { return false };
        if (to[0] - from[0]).abs() > WALL_SLACK || (to[1] - from[1]).abs() > WALL_SLACK {
            return false;
        }
        g.near(from).is_some_and(|near| near.iter().all(|&k| !crosses(&self.walls[k], from, to)))
    }

    /// Where a walker moving from `from` toward `to` ends up with the walls held: a step that
    /// would cross a wall stops `HELD_OFF` short of it on the side it came from, and the parts of
    /// w and v into the wall are dropped. The formulation's borders only repel, so this is an
    /// engine rule, not the model's. A step that ends at a corner may be stopped by each wall
    /// in turn.
    fn hold(&mut self, i: usize, from: V2, mut to: V2) -> V2 {
        for _ in 0..=self.walls.len() {
            let mut stopped = false;
            for wall in &self.walls {
                let ab = sub(wall.b, wall.a);
                let (s0, s1) = (cross(ab, sub(from, wall.a)), cross(ab, sub(to, wall.a)));
                if s0 == 0.0 || s0 * s1 > 0.0 {
                    continue;
                }
                let t = s0 / (s0 - s1);
                let at = [from[0] + t * (to[0] - from[0]), from[1] + t * (to[1] - from[1])];
                let u = dot(sub(at, wall.a), ab) / dot(ab, ab);
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                let l = norm(ab) * s0.signum();
                let n = [-ab[1] / l, ab[0] / l];
                to = [at[0] + HELD_OFF * n[0], at[1] + HELD_OFF * n[1]];
                for x in [&mut self.w[i], &mut self.v[i]] {
                    let into = dot(*x, n);
                    if into < 0.0 {
                        x[0] -= into * n[0];
                        x[1] -= into * n[1];
                    }
                }
                stopped = true;
                self.held += 1;
            }
            if !stopped {
                break;
            }
        }
        to
    }

    /// Sorts walkers into cells as wide as the pedestrian potential's reach, and says how many
    /// cells out a push can come from this step: a walker's ellipse runs ahead of it by its
    /// step, ‖v‖·Δt.
    fn grid(&mut self) -> Grid {
        let cell = self.p.sigma * (1.0 / NEGLECTED).ln();
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        let mut fastest = 0.0f64;
        for (x, v) in self.pos.iter().zip(&self.v) {
            for k in 0..2 {
                lo[k] = lo[k].min(x[k]);
                hi[k] = hi[k].max(x[k]);
            }
            fastest = fastest.max(norm(*v));
        }
        let nx = ((hi[0] - lo[0]) / cell) as usize + 1;
        let ny = ((hi[1] - lo[1]) / cell) as usize + 1;
        let reach = ((cell + fastest * self.p.ellipse_step) / cell).ceil() as usize;
        let grid = Grid { origin: lo, cell, nx, ny, reach };
        // Sorted rather than counted into every cell, so a step costs the walkers, not the area.
        let at: Vec<usize> = self.pos.iter().map(|&x| grid.of(x)).map(|(cx, cy)| cy * nx + cx).collect();
        self.in_cell.clear();
        self.in_cell.extend(0..at.len());
        self.in_cell.sort_by_key(|&i| at[i]);
        self.cells.clear();
        self.cells.extend(self.in_cell.iter().map(|&i| at[i]));
        grid
    }
}

/// What a force sum reads, shared by every thread of a step.
struct View<'a> {
    p: &'a SocialForce,
    walls: &'a [Wall],
    pos: &'a [V2],
    v: &'a [V2],
    e: &'a [V2],
    desired: &'a [f64],
    cells: &'a [usize],
    in_cell: &'a [usize],
    grid: Grid,
    wall_grid: Option<&'a WallGrid>,
}

impl View<'_> {
    /// The weight of a push `f` on a walker facing `e`: 1 when its source, along −f, lies
    /// within the angle of sight, c otherwise.
    fn weight(&self, e: V2, f: V2) -> f64 {
        if -dot(e, f) >= norm(f) * (self.p.sight_angle / 2.0).cos() {
            1.0
        } else {
            self.p.c
        }
    }

    /// The force on walker `i`, m/s².
    fn force(&self, i: usize) -> V2 {
        let p = self.p;
        let (x, e) = (self.pos[i], self.e[i]);
        let mut f = [(self.desired[i] * e[0] - self.v[i][0]) / p.tau, (self.desired[i] * e[1] - self.v[i][1]) / p.tau];
        let reach = p.sigma * (1.0 / NEGLECTED).ln();
        let g = &self.grid;
        let (cx, cy) = g.of(x);
        for y in cy.saturating_sub(g.reach)..=(cy + g.reach).min(g.ny - 1) {
            let (c0, c1) = (y * g.nx + cx.saturating_sub(g.reach), y * g.nx + (cx + g.reach).min(g.nx - 1));
            let run = self.cells.partition_point(|&c| c < c0)..self.cells.partition_point(|&c| c <= c1);
            for &j in &self.in_cell[run] {
                if j == i {
                    continue;
                }
                let r = sub(x, self.pos[j]);
                let rl = norm(r);
                let step = norm(self.v[j]) * p.ellipse_step;
                // b ≥ √(‖r‖(‖r‖ − step)), so past step + reach the push is below the cut.
                if rl >= step + reach || rl < 1e-9 {
                    continue;
                }
                let y = [self.e[j][0] * step, self.e[j][1] * step];
                let ry = sub(r, y);
                let ryl = norm(ry);
                let s = rl + ryl;
                let b = 0.5 * (s * s - step * step).max(0.0).sqrt();
                if b >= reach || b < 1e-9 || ryl < 1e-9 {
                    continue;
                }
                // −∇V(b) = (V⁰/σ) e^{−b/σ} ∇b, ∇b = s/(4b) (r/‖r‖ + (r − y)/‖r − y‖).
                let k = p.v0_repulsion / p.sigma * (-b / p.sigma).exp() * s / (4.0 * b);
                let push = [k * (r[0] / rl + ry[0] / ryl), k * (r[1] / rl + ry[1] / ryl)];
                let wgt = self.weight(e, push);
                f[0] += wgt * push[0];
                f[1] += wgt * push[1];
            }
        }
        let wall_reach = p.r * (1.0 / NEGLECTED).ln();
        let near = self.wall_grid.and_then(|g| g.near(x));
        let count = near.map_or(self.walls.len(), <[usize]>::len);
        for n in 0..count {
            let wall = &self.walls[near.map_or(n, |near| near[n])];
            let d = sub(x, wall.nearest(x));
            let dl = norm(d);
            if dl >= wall_reach || dl < 1e-9 {
                continue;
            }
            // A border's push takes no weight for the angle of sight.
            let k = p.u0 / p.r * (-dl / p.r).exp() / dl;
            f[0] += k * d[0];
            f[1] += k * d[1];
        }
        f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 1995 simulation set, with an ellipse step of 2 s.
    const P: SocialForce = SocialForce {
        tau: 0.5,
        v0_repulsion: 2.1,
        sigma: 0.3,
        u0: 10.0,
        r: 0.2,
        sight_angle: 200.0 * std::f64::consts::PI / 180.0,
        c: 0.5,
        vmax_ratio: 1.3,
        ellipse_step: 2.0,
    };

    #[test]
    fn a_lone_walker_relaxes_to_its_desired_speed() {
        let mut c = Crowd::new(P, 0.05);
        c.add_walker([0.0, 0.0], 1.34, [1000.0, 0.0]);
        for _ in 0..100 {
            c.step();
        }
        let v = c.velocity(0);
        assert!((v[0] - 1.34).abs() < 1e-3 && v[1].abs() < 1e-12, "{v:?}");
    }

    #[test]
    fn two_walkers_head_on_pass_without_meeting() {
        let mut c = Crowd::new(P, 0.05);
        c.add_walker([0.0, 0.05], 1.3, [20.0, 0.05]);
        c.add_walker([20.0, -0.05], 1.3, [0.0, -0.05]);
        let mut closest = f64::INFINITY;
        for _ in 0..400 {
            c.step();
            closest = closest.min(norm(sub(c.position(0), c.position(1))));
        }
        assert!(closest > 0.3, "closest {closest}");
        assert!(c.position(0)[0] > 15.0 && c.position(1)[0] < 5.0);
    }

    #[test]
    fn a_wall_keeps_a_walker_off_it() {
        let mut c = Crowd::new(P, 0.05);
        c.add_wall([-10.0, 0.0], [30.0, 0.0]);
        // Aimed along the wall from 0.3 m out, with a goal on its far side.
        c.add_walker([0.0, 0.3], 1.34, [20.0, -1.0]);
        for _ in 0..300 {
            c.step();
            assert!(c.position(0)[1] > 0.0, "{:?}", c.position(0));
        }
    }

    #[test]
    fn a_crowd_pressed_against_a_wall_never_crosses_it() {
        // Walkers packed against a wall, all heading for goals behind it, with the ellipse
        // stretched far enough that their pushes on each other are large.
        let mut c = Crowd::new(SocialForce { ellipse_step: 2.0, ..P }, 0.05);
        // Too long to walk round in the run.
        c.add_wall([-100.0, 0.0], [100.0, 0.0]);
        let mut rng = SplitMix64::new(5);
        for k in 0..200 {
            let x = [-5.0 + (k % 20) as f64 * 0.5, 0.2 + (k / 20) as f64 * 0.5];
            c.add_walker(x, 1.34, [rng.uniform(-5.0, 5.0), -3.0]);
        }
        for _ in 0..600 {
            c.step();
            for i in 0..c.len() {
                let x = c.position(i);
                assert!(x[1] > 0.0, "{i} at {x:?}");
            }
        }
    }

    #[test]
    fn a_removed_walker_s_index_goes_to_the_last() {
        let mut c = Crowd::new(P, 0.05);
        for x in 0..3 {
            c.add_walker([x as f64 * 5.0, 0.0], 1.0 + x as f64, [x as f64 * 5.0, 50.0]);
        }
        c.step();
        let last = (c.position(2), c.velocity(2), c.goal(2));
        c.remove(0);
        assert_eq!(c.len(), 2);
        assert_eq!((c.position(0), c.velocity(0), c.goal(0)), last);
        c.step();
    }

    #[test]
    fn speed_never_passes_vmax() {
        let mut c = Crowd::new(P, 0.05);
        let mut rng = SplitMix64::new(7);
        for k in 0..60 {
            let x = [rng.uniform(0.0, 5.0), rng.uniform(0.0, 5.0)];
            c.add_walker(x, 1.0 + 0.01 * k as f64, [2.5, 2.5]);
        }
        for _ in 0..200 {
            c.step();
            for i in 0..c.len() {
                assert!(norm(c.velocity(i)) <= P.vmax_ratio * c.desired[i] + 1e-12);
            }
        }
    }

    #[test]
    fn a_step_reads_the_same_on_any_number_of_threads() {
        let run = |threads| {
            let mut c = Crowd::new(P, 0.05);
            c.set_threads(threads);
            let mut rng = SplitMix64::new(11);
            let speeds = DesiredSpeed { mean: 1.34, sd: 0.26 };
            for _ in 0..2000 {
                let x = [rng.uniform(0.0, 40.0), rng.uniform(0.0, 40.0)];
                let g = [rng.uniform(0.0, 40.0), rng.uniform(0.0, 40.0)];
                c.add_walker(x, speeds.draw(&mut rng), g);
            }
            for _ in 0..20 {
                c.step();
            }
            (0..c.len()).map(|i| c.position(i)).collect::<Vec<_>>()
        };
        assert_eq!(run(1), run(5));
    }

    #[test]
    fn the_wall_grid_steps_a_crowd_as_scanning_every_wall_does() {
        let run = |culled| {
            let mut c = Crowd::new(P, 0.05);
            c.culled = culled;
            let mut rng = SplitMix64::new(17);
            // Walls of every slant and length, and short ones in a cluster to make corners.
            for _ in 0..60 {
                let a = [rng.uniform(-5.0, 45.0), rng.uniform(-5.0, 45.0)];
                c.add_wall(a, [a[0] + rng.uniform(-12.0, 12.0), a[1] + rng.uniform(-12.0, 12.0)]);
            }
            for _ in 0..30 {
                let a = [rng.uniform(18.0, 22.0), rng.uniform(18.0, 22.0)];
                c.add_wall(a, [a[0] + rng.uniform(-1.0, 1.0), a[1] + rng.uniform(-1.0, 1.0)]);
            }
            c.add_wall([0.0, 20.0], [40.0, 20.0]);
            let speeds = DesiredSpeed { mean: 1.34, sd: 0.26 };
            for _ in 0..400 {
                let x = [rng.uniform(0.0, 40.0), rng.uniform(0.0, 40.0)];
                let g = [rng.uniform(-20.0, 60.0), rng.uniform(-20.0, 60.0)];
                c.add_walker(x, speeds.draw(&mut rng), g);
            }
            for _ in 0..300 {
                c.step();
            }
            let bits = |v: V2| [v[0].to_bits(), v[1].to_bits()];
            ((0..c.len()).map(|i| (bits(c.position(i)), bits(c.velocity(i)), bits(c.w[i]))).collect::<Vec<_>>(), c.held())
        };
        let (culled, scanned) = (run(true), run(false));
        assert!(scanned.1 > 0, "no step was held");
        assert_eq!(culled, scanned);
    }

    #[test]
    fn desired_speeds_are_drawn_positive_about_their_mean() {
        let mut rng = SplitMix64::new(3);
        let d = DesiredSpeed { mean: 1.34, sd: 0.26 };
        let draws: Vec<f64> = (0..20_000).map(|_| d.draw(&mut rng)).collect();
        let mean = draws.iter().sum::<f64>() / draws.len() as f64;
        let sd = (draws.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / draws.len() as f64).sqrt();
        assert!(draws.iter().all(|&v| v > 0.0));
        assert!((mean - 1.34).abs() < 0.01 && (sd - 0.26).abs() < 0.01, "{mean} {sd}");
    }
}
