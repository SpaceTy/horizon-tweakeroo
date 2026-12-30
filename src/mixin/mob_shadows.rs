// The shadows of the mobs `render_living_pre` leaves out.
fn tw_mob_shadows(
    view: &horizon_client::gfx::JoinedFrusta,
    camera: glam::DVec3,
    caster: &horizon_client::shadows::Caster,
    original: impl FnOnce(&horizon_client::gfx::JoinedFrusta, glam::DVec3, &horizon_client::shadows::Caster) -> bool,
) -> bool {
    let hidden = mod_tweakeroo_port::stash::with("shadow_hidden", |hidden: &Vec<[f64; 3]>| {
        hidden.iter().any(|p| {
            *p == [caster.position.x, caster.position.y, caster.position.z]
        })
    })
    .unwrap_or(false);
    !hidden && original(view, camera, caster)
}
