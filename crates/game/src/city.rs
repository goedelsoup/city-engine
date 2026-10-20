//! The starter city: a grid of two-way streets with a fixed-time signal at every junction,
//! built from `starter-city.toml`. Its values are level content, not model values.

use serde::Deserialize;
use sim_core::micro::{MicroSim, Route, Source, StopLine};
use sim_core::network::{JunctionId, LaneGraph, LinkId};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StarterCity {
    pub grid: Grid,
    pub signals: Signals,
    pub demand: Demand,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grid {
    pub columns: usize,
    pub rows: usize,
    pub block: f64,
    pub edge: f64,
    pub lanes: usize,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Signals {
    pub cycle: f64,
    pub east_west_green: f64,
    pub amber: f64,
    pub all_red: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Demand {
    pub headway: f64,
}

/// One direction of one street, from the city's edge to the opposite edge.
struct Street {
    links: Vec<LinkId>,
    east_west: bool,
}

impl StarterCity {
    pub fn parse(text: &str) -> Result<Self, String> {
        let city: StarterCity = toml::from_str(text).map_err(|e| e.to_string())?;
        let s = &city.signals;
        if s.amber < 0.0 || s.all_red < 0.0 {
            return Err("signals: amber and all-red are at least 0".into());
        }
        if s.east_west_green <= 0.0 || 2.0 * (s.amber + s.all_red) + s.east_west_green >= s.cycle {
            return Err(format!("signals: a {} s cycle leaves no north–south green", s.cycle));
        }
        let g = &city.grid;
        if g.columns == 0 || g.rows == 0 || g.lanes == 0 || g.block <= 0.0 || g.edge <= 0.0 {
            return Err("grid: every count and length must be positive".into());
        }
        if city.demand.headway <= 0.0 {
            return Err("demand: headway must be positive".into());
        }
        Ok(city)
    }

    /// Lays the city out on a lane graph and puts it in `build`'s simulation: each lane runs
    /// straight on through every junction, each lane into a junction has its direction's
    /// signal, and each lane leaving the city's edge is fed at the demand headway. Inside a
    /// junction, every east–west lane's path crosses every north–south lane's, and each
    /// crossing is a conflict point; opposing lanes pass side by side.
    pub fn build(&self, build: impl FnOnce(LaneGraph) -> MicroSim) -> MicroSim {
        let Grid { columns, rows, block, edge, lanes } = self.grid;
        let mut g = LaneGraph::new();
        let width = 2.0 * edge + (columns - 1) as f64 * block;
        let height = 2.0 * edge + (rows - 1) as f64 * block;
        let inner: Vec<Vec<JunctionId>> =
            (0..rows).map(|r| (0..columns).map(|c| g.add_junction([edge + c as f64 * block, edge + r as f64 * block])).collect()).collect();
        let mut chains: Vec<(Vec<JunctionId>, bool)> = Vec::new();
        for (r, row) in inner.iter().enumerate() {
            let y = edge + r as f64 * block;
            let mut chain = vec![g.add_junction([0.0, y])];
            chain.extend(row);
            chain.push(g.add_junction([width, y]));
            chains.push((chain, true));
        }
        for c in 0..columns {
            let x = edge + c as f64 * block;
            let mut chain = vec![g.add_junction([x, 0.0])];
            chain.extend(inner.iter().map(|row| row[c]));
            chain.push(g.add_junction([x, height]));
            chains.push((chain, false));
        }
        let mut streets = Vec::new();
        for (chain, east_west) in chains {
            for nodes in [chain.clone(), chain.into_iter().rev().collect::<Vec<_>>()] {
                let links: Vec<LinkId> = nodes
                    .windows(2)
                    .map(|w| {
                        let (a, b) = (g.junction(w[0]).position, g.junction(w[1]).position);
                        g.add_link(w[0], w[1], (b[0] - a[0]).abs() + (b[1] - a[1]).abs(), lanes)
                    })
                    .collect();
                for w in links.windows(2) {
                    let (into, out) = (g.link(w[0]).lanes.clone(), g.link(w[1]).lanes.clone());
                    for (i, o) in into.into_iter().zip(out) {
                        g.connect(i, o);
                    }
                }
                streets.push(Street { links, east_west });
            }
        }

        let Signals { cycle, east_west_green, amber, all_red } = self.signals;
        let change = amber + all_red;
        let mut lines = Vec::new();
        let mut sources = Vec::new();
        // The lanes into each junction, east–west and north–south.
        let mut into = vec![(Vec::new(), Vec::new()); g.junction_count()];
        for street in &streets {
            let (green_start, green_end) =
                if street.east_west { (0.0, east_west_green) } else { (east_west_green + change, cycle - change) };
            // Every link but the last ends at a junction inside the grid.
            for &link in &street.links[..street.links.len() - 1] {
                let (ew, ns) = &mut into[g.link(link).to.0];
                for &lane in &g.link(link).lanes {
                    lines.push(StopLine { lane, cycle, offset: 0.0, green_start, green_end, amber });
                    if street.east_west {
                        ew.push(lane)
                    } else {
                        ns.push(lane)
                    }
                }
            }
            for &lane in &g.link(street.links[0]).lanes {
                sources.push(Source { lane, headway: self.demand.headway, start: 0.0, route: Route::Follow });
            }
        }
        let mut sim = build(g);
        for line in lines {
            sim.add_stop_line(line);
        }
        for source in sources {
            sim.add_source(source);
        }
        for (ew, ns) in into {
            for &a in &ew {
                for &b in &ns {
                    sim.add_conflict(a, b);
                }
            }
        }
        sim
    }
}
