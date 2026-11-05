//! The land price overlay: `L` shades each of the city's blocks by the rent its land earns in
//! Ahlfeldt, Redding, Sturm and Wolf's quantitative city, against the mean over the blocks, from
//! [`game::block_values`] at the times between the blocks [`game::BlockTimes`] gives, the
//! busiest hour's drive as every trip drives. The prices are only shown: nothing in the game
//! reads them but a round of development. The closure gives
//! ratios in any unit of floor, land or workers, so the overlay and the inspect panel show each
//! price against the city's mean. The scale and the colours are drawing choices. The blocks lie
//! between the streets, so this overlay and those that shade links show together.
//!
//! The residual land value pro forma ([`game::ProFormaDefaults`]) says what a unit of new floor
//! would leave for each block's land at those prices, as a share of what building it costs. The
//! inspect panel shows it, and the overlay rings each block where new floor of either kind would
//! pay. `B` runs a round of development ([`game::DevelopmentDefaults::develop`]): each ringed
//! block's floor of the kind that pays grows, the game's trips are worked out again for the grown
//! city, and the blocks are priced again.

use bevy::prelude::*;
use game::{BlockValue, DevelopmentDefaults, FleetDefaults, Game, MacroDefaults, MicroDefaults};
use sim_core::network::LinkId;
use sim_core::proforma::ProForma;

use crate::City;

/// The colours run over this factor either side of the city's mean: land at the mean over it or
/// less is dark, and at the mean times it or more the reddest.
pub const SPAN: f64 = 3.0;
/// Metres between the outlines that shade a block.
const HATCH: f32 = 2.0;

#[derive(Resource)]
pub struct Prices {
    /// Each block's values, by row and then column from the south-west.
    pub values: Vec<BlockValue>,
    /// Each block's kerbs, as [`game::StarterCity::kerbs`] gives them, in the order of `values`.
    pub kerbs: Vec<[LinkId; 4]>,
    pub pro_forma: ProForma,
    pub on: bool,
    development: DevelopmentDefaults,
    /// What [`Game::set_demand`] reads to work the trips out again.
    macro_: MacroDefaults,
    fleet: FleetDefaults,
    /// Rounds of development run, and what the last one grew.
    pub rounds: usize,
    pub last: String,
}

impl Prices {
    /// The model's prices on `game`'s blocks, with its parameters, the times between the blocks,
    /// the pro forma and what a round of development reads, under `root`.
    pub fn load(root: &std::path::Path, game: &Game) -> Result<Self, String> {
        let development = DevelopmentDefaults::load(root)?;
        let values = development.values(game.city())?;
        let kerbs = values.iter().map(|b| game.city().kerbs(b.column, b.row)).collect();
        let (macro_, fleet) = (MacroDefaults::load(root)?, FleetDefaults::load(root, &MicroDefaults::load(root)?)?);
        Ok(Prices {
            values,
            kerbs,
            pro_forma: development.pro_forma,
            on: false,
            development,
            macro_,
            fleet,
            rounds: 0,
            last: String::new(),
        })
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
        let grown = self.development.develop(game.city()).and_then(|(demand, grown)| {
            game.set_demand(demand, &self.macro_, Some(&self.fleet))?;
            self.values = self.development.values(game.city())?;
            Ok(grown)
        });
        self.last = match grown {
            Ok(g) if g.is_empty() => format!("development round {round}: new floor pays nowhere; nothing grew"),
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
                format!("development round {round} grew {}", blocks.join(", "))
            }
            Err(e) => format!("development round {round} failed: {e}"),
        };
    }

    /// Whether new floor of either kind on `b` would leave something for its land.
    pub fn pays(&self, b: &BlockValue) -> bool {
        let (homes, work) = b.residuals(&self.pro_forma);
        homes.into_iter().chain(work).any(|r| r > 0.0)
    }
}

/// Where land at `rent` times the mean falls on the colours' scale: 0 at the mean over [`SPAN`]
/// or less, 1 at it times [`SPAN`] or more, and between them by the logarithm, the mean at ½.
pub fn dearness(rent: f64) -> f64 {
    (0.5 + rent.log10() / (2.0 * SPAN.log10())).clamp(0.0, 1.0)
}

/// A block's values as the inspect panel shows them, with what new floor would leave for its
/// land under `p`.
pub fn describe(b: &BlockValue, p: &ProForma) -> String {
    let opt = |x: Option<f64>| x.map_or("none".to_string(), |x| format!("{x:.2}"));
    let residual = |x: Option<f64>| x.map_or("none".to_string(), |x| format!("{:+.0}%", 100.0 * x));
    let (homes, work) = b.residuals(p);
    format!(
        "block ({}, {}), against the city's mean: land rent {:.2}, floor price {}, commercial {}\n\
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
        app.add_systems(Update, (toggle, develop, shade.after(crate::draw)));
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

/// Each block shaded by nested outlines inside its sidewalks, and ringed in white where new
/// floor would pay.
fn shade(city: Res<City>, prices: Res<Prices>, mut gizmos: Gizmos) {
    if !prices.on {
        return;
    }
    let grid = &city.game.city().grid;
    let inset = (grid.street_width() / 2.0 + grid.sidewalk) as f32;
    let (block, edge) = (grid.block as f32, grid.edge as f32);
    for b in &prices.values {
        let centre = Vec2::new(edge + (b.column as f32 - 0.5) * block, edge + (b.row as f32 - 0.5) * block);
        let colour = crate::pm25::colour(dearness(b.land_rent));
        let mut side = block - 2.0 * inset;
        if prices.pays(b) {
            gizmos.rect_2d(Isometry2d::from_translation(centre), Vec2::splat(side + HATCH), Color::WHITE);
        }
        while side > 0.0 {
            gizmos.rect_2d(Isometry2d::from_translation(centre), Vec2::splat(side), colour);
            side -= 2.0 * HATCH;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_block_has_a_price_and_its_four_kerbs_find_it() {
        let root = pack::repo_root().expect("repo root");
        let game = Game::load(&root).expect("starter city");
        let prices = Prices::load(&root, &game).expect("arsw defaults");
        let g = game.city();
        assert_eq!(prices.values.len(), (g.grid.columns - 1) * (g.grid.rows - 1));
        for (b, k) in prices.values.iter().zip(&prices.kerbs) {
            assert!(k.iter().all(|&l| prices.block_beside(l).is_some_and(|x| (x.column, x.row) == (b.column, b.row))));
        }
        let dearest = prices.values.iter().max_by(|a, b| a.land_rent.total_cmp(&b.land_rent)).expect("blocks");
        assert!(dearness(dearest.land_rent) > 0.5);
        assert_eq!((dearness(1.0 / SPAN), dearness(1.0), dearness(SPAN * SPAN)), (0.0, 0.5, 1.0));
        assert!(prices.values.iter().any(|b| prices.pays(b)) && !prices.values.iter().all(|b| prices.pays(b)));
        assert!(describe(dearest, &prices.pro_forma).contains("for living none"));
    }

    #[test]
    fn rounds_of_development_grow_the_paying_blocks_until_none_pays() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut prices = Prices::load(&root, &game).expect("defaults");
        let homes = |g: &Game| g.city().demand.blocks.iter().filter_map(|b| b.dwellings).sum::<f64>();
        let before = homes(&game);
        prices.develop(&mut game);
        assert!(prices.last.contains("grew") && homes(&game) > before, "{}", prices.last);
        for _ in 0..20 {
            if !prices.values.iter().any(|b| prices.pays(b)) {
                break;
            }
            prices.develop(&mut game);
        }
        prices.develop(&mut game);
        assert!(prices.last.contains("nothing grew"), "{}", prices.last);
    }
}
