//! The land price overlay: `L` shades each of the city's blocks by the rent its land earns in
//! Ahlfeldt, Redding, Sturm and Wolf's quantitative city, against the mean over the blocks, from
//! [`game::block_values`] with workers walking at the mean of the desired speeds the game's
//! walkers draw. The prices are only shown: nothing in the game reads them. The closure gives
//! ratios in any unit of floor, land or workers, so the overlay and the inspect panel show each
//! price against the city's mean. The scale and the colours are drawing choices. The blocks lie
//! between the streets, so this overlay and those that shade links show together.

use bevy::prelude::*;
use game::{ArswDefaults, BlockValue, Game, PedestrianDefaults};
use sim_core::network::LinkId;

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
    pub on: bool,
}

impl Prices {
    /// The model's prices on `game`'s blocks, its parameters and the walkers' speeds read under
    /// `root`.
    pub fn load(root: &std::path::Path, game: &Game) -> Result<Self, String> {
        let m = ArswDefaults::load(root)?.0;
        let walk = PedestrianDefaults::load(root)?.desired_speed.mean;
        let values = game::block_values(game.city(), &m, walk)?;
        let kerbs = values.iter().map(|b| game.city().kerbs(b.column, b.row)).collect();
        Ok(Prices { values, kerbs, on: false })
    }

    /// The block link `l` runs past, with it on its right.
    pub fn block_beside(&self, l: LinkId) -> Option<&BlockValue> {
        self.kerbs.iter().position(|k| k.contains(&l)).map(|i| &self.values[i])
    }
}

/// Where land at `rent` times the mean falls on the colours' scale: 0 at the mean over [`SPAN`]
/// or less, 1 at it times [`SPAN`] or more, and between them by the logarithm, the mean at ½.
pub fn dearness(rent: f64) -> f64 {
    (0.5 + rent.log10() / (2.0 * SPAN.log10())).clamp(0.0, 1.0)
}

/// A block's values as the inspect panel shows them.
pub fn describe(b: &BlockValue) -> String {
    let opt = |x: Option<f64>| x.map_or("none".to_string(), |x| format!("{x:.2}"));
    format!(
        "block ({}, {}), against the city's mean: land rent {:.2}, floor price {}, commercial {}\n\
         {:.1}% of the city's workers live here, {:.1}% work here",
        b.column,
        b.row,
        b.land_rent,
        opt(b.floor_price),
        opt(b.commercial_price),
        100.0 * b.residents,
        100.0 * b.workers
    )
}

pub struct PricePlugin;

impl Plugin for PricePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (toggle, shade.after(crate::draw)));
    }
}

/// `L` toggles the overlay.
fn toggle(input: Res<ButtonInput<KeyCode>>, mut prices: ResMut<Prices>) {
    if input.just_pressed(KeyCode::KeyL) {
        prices.on = !prices.on;
    }
}

/// Each block shaded by nested outlines inside its sidewalks.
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
    }
}
