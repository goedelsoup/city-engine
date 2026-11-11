//! The land price overlay: `L` shades each of the city's blocks by the rent its land earns in
//! Ahlfeldt, Redding, Sturm and Wolf's quantitative city, against the mean over the blocks, from
//! [`game::block_values`] at the times between the blocks [`game::BlockTimes`] gives, the
//! busiest hour's drive as every trip drives. The prices are only shown: nothing in the game
//! reads them but a round of development. The closure gives
//! ratios in any unit of floor, land or workers, so the overlay and the inspect panel show each
//! price against the city's mean as founded, rising with the workers development has grown it. The scale and the colours are drawing choices. The blocks lie
//! between the streets, so this overlay and those that shade links show together.
//!
//! The residual land value pro forma ([`game::ProFormaDefaults`]) says what a unit of new floor
//! would leave for each block's land at those prices, as a share of what building it costs. The
//! inspect panel shows it, and the overlay rings each block where new floor of either kind would
//! pay. `B` runs a round of development ([`game::DevelopmentDefaults::develop`]): the city's
//! workers grow by the regional growth, each block's floor of the kind that pays with them grows, the game's trips are worked out again for the grown
//! city, and the blocks are priced again.
//!
//! `P` steps the permit each round of development grows under ([`game::Permit`]), standing in
//! for land-use regulation, whose limits no corpus gives: the level's own, none in the starter
//! city, then the most any block holds as the city loads, and then the least any block holds,
//! under which no block may grow. The steps are control choices. The game holds the permit
//! stepped to, so a saved map holds it; opened again, the steps are those of the city as it
//! loads, at the one saved, and if it is none of them it is a fourth step, the one saved.
//!
//! `V` steps the levy the city charges on building homes through [`LEVIES`], shares of
//! construction cost, a control choice: new floor for living pays it as it pays the fees, so the
//! rings and the inspect panel show the residual with it, and each round of development
//! ([`Game::develop`]) enters what it takes on the dwellings added in the city's ledger, in
//! dollars of the year of the value [`game::LevyDefaults`] reads.

use bevy::prelude::*;
use game::{BlockValue, DevelopmentDefaults, FleetDefaults, Game, LevyDefaults, MacroDefaults, MicroDefaults, Part, Permit, StarterCity};
use sim_core::network::LinkId;

use crate::City;

/// The colours run over this factor either side of the founded city's mean: land at the mean over it or
/// less is dark, and at the mean times it or more the reddest.
pub const SPAN: f64 = 3.0;
/// Metres between the outlines that shade a block.
const HATCH: f32 = 2.0;
/// The levies `V` steps through, shares of what building a home costs.
pub const LEVIES: [f64; 4] = [0.0, 0.05, 0.1, 0.2];

#[derive(Resource)]
pub struct Prices {
    /// Each block's values, by row and then column from the south-west.
    pub values: Vec<BlockValue>,
    /// Each block's kerbs, as [`game::StarterCity::kerbs`] gives them, in the order of `values`.
    pub kerbs: Vec<Vec<LinkId>>,
    pub on: bool,
    development: DevelopmentDefaults,
    levy: LevyDefaults,
    /// What [`Game::set_demand`] reads to work the trips out again.
    macro_: MacroDefaults,
    fleet: FleetDefaults,
    /// Rounds of development run, and what the last one grew.
    pub rounds: usize,
    pub last: String,
    /// The permits `P` steps through, the level's own first, and where among them it is.
    pub permits: Vec<Option<Permit>>,
    pub permit_at: usize,
    /// Where in [`LEVIES`] the levy is.
    pub levy_at: usize,
}

impl Prices {
    /// The model's prices on `game`'s blocks, its development founded as `game`'s city was, as
    /// the game holds it or else as its city stands, and held so by the game, with its
    /// parameters, the times between the blocks, the pro forma and what a round of development
    /// reads, under `root`.
    pub fn load(root: &std::path::Path, game: &mut Game) -> Result<Self, String> {
        let development = DevelopmentDefaults { levy: game.levy(), ..DevelopmentDefaults::load(root)?.founded_for(game)? };
        game.set_founding(development.founded);
        let levy_at = LEVIES.iter().position(|&l| l == game.levy()).unwrap_or(0);
        let mut permits = permits(game.city()).to_vec();
        let permit_at = permits.iter().position(|&p| p == game.permit()).unwrap_or_else(|| {
            permits.push(game.permit());
            permits.len() - 1
        });
        let values = development.values(game.city())?;
        let kerbs = values.iter().map(|b| game.city().kerbs(b.column, b.row)).collect();
        let (macro_, fleet) = (MacroDefaults::load(root)?, FleetDefaults::load(root, &MicroDefaults::load(root)?)?);
        Ok(Prices {
            values,
            kerbs,
            on: false,
            development,
            levy: LevyDefaults::load(root)?,
            macro_,
            fleet,
            rounds: 0,
            last: String::new(),
            permits,
            permit_at,
            levy_at,
        })
    }

    /// The readout's words for the workers `game`'s city holds against those it was founded with.
    fn workers(&self, game: &Game) -> String {
        format!("the city's workers {:.2} times its founding", game.city().demand.workers)
    }

    /// The permit a round of development grows under.
    pub fn permit(&self) -> Option<Permit> {
        self.permits[self.permit_at]
    }

    /// Steps to the next permit, back to the level's own after the last, and has `game` hold it.
    pub fn step_permit(&mut self, game: &mut Game) {
        self.permit_at = (self.permit_at + 1) % self.permits.len();
        game.set_permit(self.permit()).expect("each step lets a block hold what some block holds");
    }

    /// The readout's line for the permit.
    pub fn permit_text(&self) -> String {
        let step = ["the level's", "the most any block holds", "the least any block holds", "the one saved"][self.permit_at];
        match self.permit() {
            None => format!("permit ({step}): none"),
            Some(p) => {
                let most = |x: Option<f64>, unit: &str| x.map_or("any".to_string(), |x| format!("{x:.0} {unit}"));
                format!("permit ({step}): {} and {} for work a block", most(p.dwellings, "dwellings"), most(p.floor_area, "m²"))
            }
        }
    }

    /// Steps to the next levy, back to none after the last, and has `game` hold it.
    pub fn step_levy(&mut self, game: &mut Game) {
        self.levy_at = (self.levy_at + 1) % LEVIES.len();
        self.development.levy = LEVIES[self.levy_at];
        game.set_levy(self.development.levy).expect("each of LEVIES is a share");
    }

    /// The readout's line for the levy.
    pub fn levy_text(&self) -> String {
        format!(
            "levy on building homes: {:.0}% of the cost, {:.1} thousand {} dollars a dwelling",
            100.0 * self.development.levy,
            self.development.levy_a_dwelling(&self.levy) / 1e3,
            self.levy.year
        )
    }

    /// What new floor for living and for work would leave for `b`'s land, the levy paid.
    pub fn residuals(&self, b: &BlockValue) -> (Option<f64>, Option<f64>) {
        self.development.residuals(b)
    }

    /// The block link `l` runs past, with it on its right.
    pub fn block_beside(&self, l: LinkId) -> Option<&BlockValue> {
        self.kerbs.iter().position(|k| k.contains(&l)).map(|i| &self.values[i])
    }

    /// Runs a round of development on `game`'s city, works its trips out again and prices its
    /// blocks again, and says in `last` what grew.
    pub fn develop(&mut self, game: &mut Game) {
        self.rounds += 1;
        let round = self.rounds;
        let grown = game.develop(&self.development, &self.levy, self.permit(), &self.macro_, Some(&self.fleet)).and_then(|grown| {
            self.values = self.development.values(game.city())?;
            Ok(grown)
        });
        self.last = match grown {
            Ok(g) if g.is_empty() => format!("development round {round}: {}; new floor pays nowhere; nothing grew", self.workers(game)),
            Ok(g) => {
                let blocks: Vec<String> = g
                    .iter()
                    .map(|g| {
                        let kind = match (g.living, g.work) {
                            (true, true) => "homes and work",
                            (true, false) => "homes",
                            _ => "work",
                        };
                        format!("({}, {}) {kind}", g.column, g.row)
                    })
                    .collect();
                format!("development round {round}: {}; grew {}", self.workers(game), blocks.join(", "))
            }
            Err(e) => format!("development round {round} failed: {e}"),
        };
    }

    /// Whether new floor of either kind on `b` would leave something for its land.
    pub fn pays(&self, b: &BlockValue) -> bool {
        let (homes, work) = self.residuals(b);
        homes.into_iter().chain(work).any(|r| r > 0.0)
    }
}

/// The permits `P` steps through on `city`: its own, then the most dwellings and floor for work
/// any block holds, then the least any block with each holds.
fn permits(city: &StarterCity) -> [Option<Permit>; 3] {
    let mut held: Vec<((usize, usize), [f64; 2])> = Vec::new();
    for b in &city.demand.blocks {
        let floor = [b.dwellings.unwrap_or(0.0), b.floor_area.unwrap_or(0.0) + b.leasable_area.unwrap_or(0.0)];
        match held.iter_mut().find(|h| h.0 == (b.column, b.row)) {
            Some(h) => (h.1[0], h.1[1]) = (h.1[0] + floor[0], h.1[1] + floor[1]),
            None => held.push(((b.column, b.row), floor)),
        }
    }
    let over = |kind: usize, pick: fn(f64, f64) -> f64| held.iter().map(|h| h.1[kind]).filter(|&x| x > 0.0).reduce(pick);
    [
        city.demand.permit,
        Some(Permit { dwellings: over(0, f64::max), floor_area: over(1, f64::max) }),
        Some(Permit { dwellings: over(0, f64::min), floor_area: over(1, f64::min) }),
    ]
}

/// Where land at `rent` times the mean falls on the colours' scale: 0 at the mean over [`SPAN`]
/// or less, 1 at it times [`SPAN`] or more, and between them by the logarithm, the mean at ½.
pub fn dearness(rent: f64) -> f64 {
    (0.5 + rent.log10() / (2.0 * SPAN.log10())).clamp(0.0, 1.0)
}

/// A block's values as the inspect panel shows them, with what new floor for living and for
/// work would leave for its land, `residuals`.
pub fn describe(b: &BlockValue, residuals: (Option<f64>, Option<f64>)) -> String {
    let opt = |x: Option<f64>| x.map_or("none".to_string(), |x| format!("{x:.2}"));
    let residual = |x: Option<f64>| x.map_or("none".to_string(), |x| format!("{:+.0}%", 100.0 * x));
    let (homes, work) = residuals;
    format!(
        "block ({}, {}), against the founded city's mean: land rent {:.2}, floor price {}, commercial {}\n\
         {:.1}% of the city's workers live here, {:.1}% work here\n\
         new floor leaves for land, of its building cost: for living {}, for work {}",
        b.column,
        b.row,
        b.land_rent,
        opt(b.floor_price),
        opt(b.commercial_price),
        100.0 * b.residents,
        100.0 * b.workers,
        residual(homes),
        residual(work)
    )
}

pub struct PricePlugin;

impl Plugin for PricePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (toggle, develop, permit, levy, shade.after(crate::draw)));
    }
}

/// `L` toggles the overlay.
fn toggle(input: Res<ButtonInput<KeyCode>>, mut prices: ResMut<Prices>) {
    if input.just_pressed(KeyCode::KeyL) {
        prices.on = !prices.on;
    }
}

/// `B` runs a round of development on the game's city.
fn develop(input: Res<ButtonInput<KeyCode>>, mut city: ResMut<City>, mut prices: ResMut<Prices>) {
    if input.just_pressed(KeyCode::KeyB) {
        prices.develop(&mut city.game);
    }
}

/// `P` steps the permit.
fn permit(input: Res<ButtonInput<KeyCode>>, mut prices: ResMut<Prices>, mut city: ResMut<City>) {
    if input.just_pressed(KeyCode::KeyP) {
        prices.step_permit(&mut city.game);
    }
}

/// `V` steps the levy.
fn levy(input: Res<ButtonInput<KeyCode>>, mut prices: ResMut<Prices>, mut city: ResMut<City>) {
    if input.just_pressed(KeyCode::KeyV) {
        prices.step_levy(&mut city.game);
    }
}

/// Each block shaded by nested outlines inside its sidewalks, each part apart where streets
/// are built across it, and ringed in white where new floor would pay.
fn shade(city: Res<City>, prices: Res<Prices>, mut gizmos: Gizmos) {
    if !prices.on {
        return;
    }
    let grid = &city.game.city().grid;
    let inset = (grid.street_width() / 2.0 + grid.sidewalk) as f32;
    let (block, edge) = (grid.block as f32, grid.edge as f32);
    for b in &prices.values {
        let corner = Vec2::new(edge + (b.column - 1) as f32 * block, edge + (b.row - 1) as f32 * block);
        let colour = crate::pm25::colour(dearness(b.land_rent));
        let parts: Vec<(Vec2, Vec2)> = city
            .game
            .city()
            .cut(b.column, b.row)
            .unwrap_or(vec![Part::Whole])
            .into_iter()
            .map(|p| {
                let [w, s, e, n] = p.span().map(|x| x as f32 * block);
                (corner + Vec2::new(w + e, s + n) / 2.0, Vec2::new(e - w, n - s))
            })
            .collect();
        for (centre, size) in parts {
            let mut side = size - Vec2::splat(2.0 * inset);
            if prices.pays(b) {
                gizmos.rect_2d(Isometry2d::from_translation(centre), side + HATCH, Color::WHITE);
            }
            while side.min_element() > 0.0 {
                gizmos.rect_2d(Isometry2d::from_translation(centre), side, colour);
                side -= 2.0 * HATCH;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_block_has_a_price_and_its_four_kerbs_find_it() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let prices = Prices::load(&root, &mut game).expect("arsw defaults");
        let g = game.city();
        assert_eq!(prices.values.len(), (g.grid.columns - 1) * (g.grid.rows - 1));
        for (b, k) in prices.values.iter().zip(&prices.kerbs) {
            assert!(k.iter().all(|&l| prices.block_beside(l).is_some_and(|x| (x.column, x.row) == (b.column, b.row))));
        }
        let dearest = prices.values.iter().max_by(|a, b| a.land_rent.total_cmp(&b.land_rent)).expect("blocks");
        assert!(dearness(dearest.land_rent) > 0.5);
        assert_eq!((dearness(1.0 / SPAN), dearness(1.0), dearness(SPAN * SPAN)), (0.0, 0.5, 1.0));
        assert!(prices.values.iter().any(|b| prices.pays(b)) && !prices.values.iter().all(|b| prices.pays(b)));
        assert!(describe(dearest, prices.residuals(dearest)).contains("for living none"));
    }

    #[test]
    fn the_levy_steps_through_its_shares_and_lowers_what_homes_leave_for_land() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut prices = Prices::load(&root, &mut game).expect("defaults");
        let free: Vec<_> = prices.values.iter().map(|b| prices.residuals(b)).collect();
        prices.step_levy(&mut game);
        assert_eq!(prices.levy_text(), "levy on building homes: 5% of the cost, 11.4 thousand 2024 dollars a dwelling");
        let mut again = Game::load_text(&root, &game.map().expect("saved"), None).expect("loads again");
        let reloaded = Prices::load(&root, &mut again).expect("defaults again");
        assert_eq!((reloaded.levy_at, reloaded.levy_text()), (prices.levy_at, prices.levy_text()));
        for (b, f) in prices.values.iter().zip(&free) {
            let (homes, work) = prices.residuals(b);
            assert_eq!(work, f.1);
            assert!(homes.zip(f.0).is_none_or(|(h, f)| h < f));
        }
        for _ in 1..LEVIES.len() {
            prices.step_levy(&mut game);
        }
        assert_eq!((prices.levy_at, prices.residuals(&prices.values[0])), (0, free[0]));
    }

    #[test]
    fn rounds_of_development_grow_the_city_s_workers_and_the_blocks_that_pay_with_them() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut prices = Prices::load(&root, &mut game).expect("defaults");
        let homes = |g: &Game| g.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum::<f64>();
        let before = homes(&game);
        prices.develop(&mut game);
        assert!(prices.last.contains("; grew") && homes(&game) > before, "{}", prices.last);
        assert!(prices.last.contains("1.02 times"), "{}", prices.last);
        // A round where new floor pays nowhere still grows the workers, and a later one builds.
        let mut quiet = None;
        for round in 2..40 {
            prices.develop(&mut game);
            if quiet.is_none() && prices.last.contains("nothing grew") {
                quiet = Some(round);
            } else if quiet.is_some() && prices.last.contains("; grew") {
                break;
            }
        }
        assert!(quiet.is_some() && prices.last.contains("; grew"), "{}", prices.last);
        assert!(game.city().demand.workers > 1.02, "{}", game.city().demand.workers);
    }

    #[test]
    fn the_permit_steps_from_the_level_s_through_the_most_and_least_held_and_the_least_stops_growth() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut prices = Prices::load(&root, &mut game).expect("defaults");
        assert!(prices.permit().is_none() && prices.permit_text().contains("none"));
        prices.step_permit(&mut game);
        let most = prices.permit().expect("most");
        assert_eq!((most.dwellings, most.floor_area), (Some(240.0), Some(22500.0)));
        prices.step_permit(&mut game);
        assert!(prices.permit_text().contains("the least any block holds"), "{}", prices.permit_text());
        let homes = |g: &Game| g.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum::<f64>();
        let before = homes(&game);
        prices.develop(&mut game);
        assert!(prices.last.contains("nothing grew") && homes(&game) == before, "{}", prices.last);
        prices.step_permit(&mut game);
        assert_eq!((prices.permit_at, game.permit()), (0, None));
        // Saved at the most any block holds, it opens again there; saved at a permit none of the
        // steps is, as one may be once the city has grown, that is a fourth step, the one saved.
        prices.step_permit(&mut game);
        assert_eq!(game.permit(), Some(most));
        let file = "target/viewer-test-permit-city.toml";
        let reopen = |g: &Game| {
            std::fs::write(root.join(file), g.map().expect("map")).expect("saved");
            let mut again = Game::load_map(&root, file, None).expect("loads again");
            let opened = Prices::load(&root, &mut again).expect("prices again");
            (again, opened)
        };
        let (_, opened) = reopen(&game);
        assert_eq!((opened.permit_at, opened.permits.len(), opened.permit()), (1, 3, Some(most)));
        let other = Permit { dwellings: Some(100.0), floor_area: None };
        game.set_permit(Some(other)).expect("a permit");
        let (mut again, mut opened) = reopen(&game);
        assert_eq!((opened.permit_at, opened.permits.len(), opened.permit()), (3, 4, Some(other)));
        assert!(opened.permit_text().contains("the one saved"), "{}", opened.permit_text());
        opened.step_permit(&mut again);
        assert_eq!((opened.permit_at, again.permit()), (0, None));
    }
}
