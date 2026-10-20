//! The street network as a lane graph (docs/decisions.md §3): junctions are nodes, links are
//! directed edges between them, and each link holds lanes. Positions along a lane are
//! continuous metres from its upstream end.
//!
//! A junction is crossed by a connector from an incoming lane to an outgoing one. Connectors
//! have no length yet: a vehicle whose front passes the end of one lane is at the start of the
//! next. Junction geometry, and conflicts between connectors, come later.

/// Index of a junction in its graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct JunctionId(pub usize);

/// Index of a link in its graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LinkId(pub usize);

/// Index of a lane in its graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LaneId(pub usize);

#[derive(Debug, Clone, PartialEq)]
pub struct Junction {
    /// Plan position, m. Only for drawing; nothing here measures distance with it.
    pub position: [f64; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    pub from: JunctionId,
    pub to: JunctionId,
    /// Length along the centreline, m; every lane of the link has it.
    pub length: f64,
    /// Lanes from the kerb outwards.
    pub lanes: Vec<LaneId>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lane {
    pub link: LinkId,
    /// Position across the link, 0 at the kerb.
    pub index: usize,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LaneGraph {
    junctions: Vec<Junction>,
    links: Vec<Link>,
    lanes: Vec<Lane>,
    /// Lanes each lane connects to across its downstream junction.
    successors: Vec<Vec<LaneId>>,
}

impl LaneGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_junction(&mut self, position: [f64; 2]) -> JunctionId {
        self.junctions.push(Junction { position });
        JunctionId(self.junctions.len() - 1)
    }

    /// A link of `lanes` lanes from `from` to `to`. Panics on an unknown junction, a length
    /// that is not positive, or no lanes.
    pub fn add_link(&mut self, from: JunctionId, to: JunctionId, length: f64, lanes: usize) -> LinkId {
        assert!(from.0 < self.junctions.len() && to.0 < self.junctions.len(), "unknown junction");
        assert!(length > 0.0, "a link needs a positive length");
        assert!(lanes > 0, "a link needs a lane");
        let link = LinkId(self.links.len());
        let ids = (0..lanes)
            .map(|index| {
                self.lanes.push(Lane { link, index });
                self.successors.push(Vec::new());
                LaneId(self.lanes.len() - 1)
            })
            .collect();
        self.links.push(Link { from, to, length, lanes: ids });
        link
    }

    /// A connector from `from` across its link's downstream junction to `to`. Panics unless
    /// `to` leaves the junction `from` arrives at.
    pub fn connect(&mut self, from: LaneId, to: LaneId) {
        let (a, b) = (self.link_of(from), self.link_of(to));
        assert_eq!(a.to, b.from, "a connector joins lanes that meet at one junction");
        if !self.successors[from.0].contains(&to) {
            self.successors[from.0].push(to);
        }
    }

    pub fn junction(&self, id: JunctionId) -> &Junction {
        &self.junctions[id.0]
    }

    pub fn link(&self, id: LinkId) -> &Link {
        &self.links[id.0]
    }

    pub fn lane(&self, id: LaneId) -> &Lane {
        &self.lanes[id.0]
    }

    pub fn link_of(&self, lane: LaneId) -> &Link {
        &self.links[self.lanes[lane.0].link.0]
    }

    pub fn lane_length(&self, lane: LaneId) -> f64 {
        self.link_of(lane).length
    }

    pub fn successors(&self, lane: LaneId) -> &[LaneId] {
        &self.successors[lane.0]
    }

    pub fn lane_count(&self) -> usize {
        self.lanes.len()
    }

    pub fn junction_count(&self) -> usize {
        self.junctions.len()
    }

    pub fn link_count(&self) -> usize {
        self.links.len()
    }

    /// Whether each lane in `path` connects to the next.
    pub fn is_path(&self, path: &[LaneId]) -> bool {
        path.iter().all(|l| l.0 < self.lanes.len()) && path.windows(2).all(|w| self.successors(w[0]).contains(&w[1]))
    }

    /// Whether some lane of `from`'s link connects to `to`: a vehicle on `from` reaches `to`
    /// if it changes lane on the way.
    pub fn leads_to(&self, from: LaneId, to: LaneId) -> bool {
        self.link_of(from).lanes.iter().any(|&l| self.successors(l).contains(&to))
    }

    /// Whether each lane in `path` leads to the next, by [`LaneGraph::leads_to`].
    pub fn is_route(&self, path: &[LaneId]) -> bool {
        path.iter().all(|l| l.0 < self.lanes.len()) && path.windows(2).all(|w| self.leads_to(w[0], w[1]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_holds_its_lanes_and_connectors_meet_at_a_junction() {
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([100.0, 0.0]), g.add_junction([200.0, 0.0]));
        let ab = g.add_link(a, b, 100.0, 2);
        let bc = g.add_link(b, c, 100.0, 1);
        let (in0, in1, out) = (g.link(ab).lanes[0], g.link(ab).lanes[1], g.link(bc).lanes[0]);
        g.connect(in0, out);
        g.connect(in1, out);
        assert_eq!(g.lane(in1).index, 1);
        assert_eq!(g.successors(in0), &[out]);
        assert!(g.is_path(&[in1, out]));
        assert!(!g.is_path(&[out, in0]));
        assert_eq!(g.lane_length(out), 100.0);
    }

    #[test]
    fn a_route_may_ask_for_a_lane_change_a_path_may_not() {
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([100.0, 0.0]), g.add_junction([200.0, 0.0]));
        let ab = g.add_link(a, b, 100.0, 2);
        let bc = g.add_link(b, c, 100.0, 1);
        let (in0, in1, out) = (g.link(ab).lanes[0], g.link(ab).lanes[1], g.link(bc).lanes[0]);
        g.connect(in1, out);
        assert!(g.leads_to(in0, out) && g.is_route(&[in0, out]));
        assert!(!g.is_path(&[in0, out]));
        assert!(!g.is_route(&[out, in0]));
    }

    #[test]
    #[should_panic(expected = "one junction")]
    fn a_connector_between_lanes_that_do_not_meet_is_refused() {
        let mut g = LaneGraph::new();
        let (a, b, c) = (g.add_junction([0.0, 0.0]), g.add_junction([1.0, 0.0]), g.add_junction([2.0, 0.0]));
        let ab = g.add_link(a, b, 1.0, 1);
        let ca = g.add_link(c, a, 1.0, 1);
        g.connect(g.link(ab).lanes[0], g.link(ca).lanes[0]);
    }
}
