//! The head lag a probe's meso holds a queue back by: the game's default, or by HEADLAG=standing
//! micro's queue released from where its head stands at a red line, s0 short of it, against one
//! at the line, and by HEADLAG=rising that lag never falling. A probe's switch, not a default.

use game::{MesoDefaults, MicroDefaults};
use sim_core::meso::HeadLag;

/// Sets `meso_d`'s head lag as HEADLAG asks, and names it.
pub fn apply(micro_d: &MicroDefaults, meso_d: &mut MesoDefaults) -> Result<&'static str, String> {
    let Ok(which) = std::env::var("HEADLAG") else { return Ok("the game's") };
    let free_a = micro_d.free_start.map(|f| f.0).ok_or("micro has no free start")?;
    let standing = HeadLag::from_standing_idm(&micro_d.idm.1, free_a);
    let (lag, name) = match which.as_str() {
        "standing" => (standing, "standing s0 back"),
        "rising" => (standing.rising(), "standing s0 back, never falling"),
        _ => return Err(format!("HEADLAG is standing or rising, not {which}")),
    };
    meso_d.head_lag = Some((name.into(), lag));
    Ok(name)
}
