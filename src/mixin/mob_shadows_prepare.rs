// The shadows of the mobs `render_living_pre` leaves out.
fn tw_mob_shadows_prepare(game: &Game<'_>, alpha: f64) {
    let hidden: Vec<[f64; 3]> = horizon_client::shadows::mob_casters(
        game.mobs.iter().filter(|m| {
            mod_tweakeroo_port::events::hides_mob(&m.kind.id, m.death_time)
                || mod_tweakeroo_port::selective::hides_entity([
                    m.position.x,
                    m.position.y,
                    m.position.z,
                ])
        }),
        alpha,
    )
    .map(|caster| [caster.position.x, caster.position.y, caster.position.z])
    .collect();
    mod_tweakeroo_port::stash::put("shadow_hidden", hidden);
}
