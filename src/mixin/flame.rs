// No flames on a mob that isn't drawn (a flame of no width draws nothing).
fn tw_flame(width: f32, game: &Game<'_>, at: glam::DVec3, alpha: f64) -> f32 {
    let hidden = game.mobs.iter().any(|m| {
        mod_tweakeroo_port::events::hides_mob(&m.kind.id, m.death_time)
            && m.render_pose(alpha as f32).feet == at
    });
    if hidden { 0.0 } else { width }
}
