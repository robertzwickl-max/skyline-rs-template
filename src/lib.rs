#![feature(concat_idents)]
#![feature(proc_macro_hygiene)]

use smash::{
    lua2cpp::*,
    phx::*,
    app::{sv_animcmd::*, lua_bind::*, *},
    lib::lua_const::*,
    hash40
};
use smash_script::*;
use smashline::*;

#[acmd_script(agent = "ness_pkfire", script = "game_pillar", category = ACMD_GAME, low_priority)]
unsafe fn ness_pkfire_game_pillar(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        // Hitbox 0 (lower flame): 10.0% damage, 366 autolink angle pulls inward, 0.0 SDI multiplier prevents DI/SDI escape
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 10.0, 366, 30, 0, 10, 6.5, 0.0, 3.1, 2.0, None, None, None, 0.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, 0, 0.0, 7, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_PSI);
        // Hitbox 1 (upper flame): 10.0% damage, 366 autolink angle pulls inward, 0.0 SDI multiplier prevents DI/SDI escape
        macros::ATTACK(agent, 1, 0, Hash40::new("top"), 10.0, 366, 30, 0, 10, 4.5, 0.0, 9.6, 2.0, None, None, None, 0.0, 0.0, *ATTACK_SETOFF_KIND_OFF, *COLLISION_LR_CHECK_POS, false, 0, 0.0, 7, true, true, false, false, false, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_NO_FLOOR, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_fire"), *ATTACK_SOUND_LEVEL_S, *COLLISION_SOUND_ATTR_FIRE, *ATTACK_REGION_PSI);
    }
}

#[skyline::main(name = "ness_pkfire_mod")]
pub fn main() {
    smashline::Agent::new("ness_pkfire")
        .acmd("game_pillar", ness_pkfire_game_pillar, Priority::Low)
        .install();
}
