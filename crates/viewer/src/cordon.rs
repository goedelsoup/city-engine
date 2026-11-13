//! The cordon control: `C` steps the charge on every vehicle driving into the office blocks
//! (ITE 710) from outside them through [`CHARGES`], in 1990 dollars, the money of the game's
//! work mode choice, by [`Game::set_cordon`]. The game splits its trips again at each step. The
//! blocks inside are outlined while a charge is set, and the readout gives the charge and the
//! vehicles crossing in this hour. The steps, the blocks and the outline are drawing choices.

use bevy::prelude::*;
use game::{Cordon, Game};

use crate::City;

/// The charges `C` steps through, 1990 dollars a vehicle.
pub const CHARGES: [f64; 5] = [0.0, 0.5, 1.0, 2.0, 4.0];

#[derive(Resource)]
pub struct CordonControl {
    /// The blocks inside, by column and row.
    pub blocks: Vec<(usize, usize)>,
    /// Where in [`CHARGES`] the charge is.
    pub at: usize,
    /// Why the last step was refused, if it was.
    pub refused: Option<String>,
}

impl CordonControl {
    /// The office blocks of `game`'s city, at the step of [`CHARGES`] they are charged at, as a
    /// saved map may have them, or uncharged.
    pub fn new(game: &Game) -> Self {
        let blocks: Vec<(usize, usize)> =
            game.city().demand.blocks.iter().filter(|b| b.land_use == "710").map(|b| (b.column, b.row)).collect();
        let charged = game.cordon().filter(|c| c.blocks == blocks).map_or(0.0, |c| c.charge);
        let at = CHARGES.iter().position(|&c| c == charged).unwrap_or(0);
        CordonControl { blocks, at, refused: None }
    }

    pub fn charge(&self) -> f64 {
        CHARGES[self.at]
    }

    /// Steps to the next charge, back to none after the last, and sets it on `game`.
    pub fn step(&mut self, game: &mut Game) {
        self.at = (self.at + 1) % CHARGES.len();
        self.refused = game.set_cordon(Cordon { blocks: self.blocks.clone(), charge: self.charge() }).err();
    }

    /// The readout's line, while a charge is set or a step was refused.
    pub fn text(&self, game: &Game) -> Option<String> {
        if let Some(e) = &self.refused {
            return Some(format!("\ncordon refused: {e}"));
        }
        (self.at > 0).then(|| {
            format!(
                "\ncordon on the office blocks: {:.1} 1990 dollars a vehicle; {:.0} vehicles an hour cross in now",
                self.charge(),
                game.crossing_in((game.time_of_day() / 3600.0) as usize % 24) * 3600.0
            )
        })
    }
}

pub struct CordonPlugin;

impl Plugin for CordonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (step, outline.after(crate::draw)));
    }
}

/// `C` steps the charge.
fn step(input: Res<ButtonInput<KeyCode>>, mut city: ResMut<City>, mut control: ResMut<CordonControl>) {
    if input.just_pressed(KeyCode::KeyC) {
        control.step(&mut city.game);
    }
}

/// The blocks inside, outlined in amber inside their sidewalks while a charge is set.
fn outline(city: Res<City>, control: Res<CordonControl>, mut gizmos: Gizmos) {
    if control.at == 0 {
        return;
    }
    let starter = city.game.city();
    let grid = &starter.grid;
    let amber = Color::srgb(1.0, 0.7, 0.1);
    if starter.free() {
        for &(c, r) in &control.blocks {
            for ground in starter.block_ground(c, r) {
                let points: Vec<Vec2> = ground.iter().map(|p| Vec2::new(p[0] as f32, p[1] as f32)).collect();
                gizmos.linestrip_2d(points.iter().copied().chain(points.first().copied()), amber);
            }
        }
        return;
    }
    let inset = (grid.street_width() / 2.0 + grid.sidewalk) as f32;
    let (block, edge) = (grid.block as f32, grid.edge as f32);
    for &(c, r) in &control.blocks {
        let centre = Vec2::new(edge + (c as f32 - 0.5) * block, edge + (r as f32 - 0.5) * block);
        gizmos.rect_2d(Isometry2d::from_translation(centre), Vec2::splat(block - inset), amber);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_step_charges_the_office_blocks_and_the_last_wraps_to_none() {
        let root = pack::repo_root().expect("repo root");
        let mut game = Game::load(&root).expect("starter city");
        let mut control = CordonControl::new(&game);
        assert!(!control.blocks.is_empty() && control.text(&game).is_none());
        for &charge in &CHARGES[1..] {
            control.step(&mut game);
            assert_eq!(control.refused, None);
            assert_eq!(game.cordon().map(|c| (c.charge, c.blocks.clone())), Some((charge, control.blocks.clone())));
        }
        assert!(control.text(&game).is_some_and(|t| t.contains("4.0 1990 dollars")));
        control.step(&mut game);
        assert_eq!((control.at, game.cordon().map(|c| c.charge)), (0, Some(0.0)));
    }
}
