//! How long laying the starter city again holds up a frame, on the machine it runs on: the ring
//! round the grid (`StarterCity::buildable`) built by `Game::build` laid on the frame, and laid
//! off it (`Game::set_laying_off_frame`), with the milliseconds the call takes, the worst frame
//! until the laying is taken on and the frames that takes; and its works opening, laid
//! `LAY_LEAD` game seconds ahead off the frame, with the worst frame across the opening. Frames
//! are a sixtieth of a second apart, at the lens's top speed. It then prints the most the
//! vehicles a day on a link differ between the ring opened so and the ring laid open on the
//! frame (`Game::laying`). A probe; output is evidence about the engine, never about cities.
//!
//!     cargo run --release -p game --example laying-probe

use std::time::{Duration, Instant};

use game::{Game, StreetBuildingDefaults, LAY_LEAD, LENS_MAX_SPEED};

/// One frame a sixtieth of a second after the last, and how long it took, ms.
fn frame(game: &mut Game) -> f64 {
    std::thread::sleep(Duration::from_secs_f64(1.0 / 60.0));
    let t = Instant::now();
    game.frame(1.0 / 60.0);
    t.elapsed().as_secs_f64() * 1e3
}

fn main() -> Result<(), String> {
    let root = pack::repo_root()?;
    let b = StreetBuildingDefaults { construction: LAY_LEAD + 60.0, ..StreetBuildingDefaults::load(&root)? };
    for off in [false, true] {
        let mut game = Game::load(&root)?;
        game.set_speed(LENS_MAX_SPEED);
        game.set_laying_off_frame(off);
        let ring = game.city().buildable();
        let t = Instant::now();
        game.build(&ring, &b)?;
        let call = t.elapsed().as_secs_f64() * 1e3;
        let (mut worst, mut frames) = (0.0f64, 0);
        while game.is_laying() {
            worst = worst.max(frame(&mut game));
            frames += 1;
        }
        let worst_text = if frames > 0 { format!("{worst:.0} ms") } else { "none".into() };
        println!(
            "build laid {}: the call {call:.0} ms; worst frame till taken on {worst_text}, over {frames} frames",
            if off { "off the frame" } else { "on the frame" }
        );
        let (start, mut worst) = (game.lens().time(), (0.0f64, 0.0));
        while !game.works().is_empty() {
            let ms = frame(&mut game);
            if ms > worst.0 {
                worst = (ms, game.lens().time());
            }
        }
        println!(
            "  works opening {:.0} game s on: worst frame across it {:.0} ms, at {:.0} game s",
            b.construction,
            worst.0,
            worst.1 - start
        );
        if off {
            let laid = Game::load(&root)?.laying(&ring)?.join()?;
            let (a, z) = (game.vehicles_a_day(), laid.vehicles_a_day());
            let most = a.iter().zip(&z).map(|(x, y)| (x.0 + x.1 - y.0 - y.1).abs()).fold(0.0, f64::max);
            println!("  {} links; vehicles a day differ from the ring laid open at once by at most {most:.3}", a.len());
        }
    }
    Ok(())
}
