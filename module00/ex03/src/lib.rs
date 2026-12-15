//! module00/ex03 — hit_points

/// Every player starts with this many HP.
pub const MAX_HP: u32 = 100;

/// HP after taking `dmg`. Never below 0.
pub fn apply_damage(hp: u32, dmg: u32) -> u32 {
    if dmg >= hp {
        return 0;
    }
    return hp - dmg;
}

/// HP after healing `amount`. Never above `max`, never overflows.
pub fn heal(hp: u32, amount: u32, max: u32) -> u32 {
    // saturating_add soma hp + amount. 
    // Se a soma for grande demais para um u32, fica em u32::MAX.
    // min(max) escolhe o menor entre o resultado 
    // da soma e o limite de vida.
    hp.saturating_add(amount).min(max)
}

/// HP a player respawns with: half of `max`, rounded down.
pub fn respawn_hp(max: u32) -> u32 {
    return max / 2;
}

/// Turn-based fight. Returns Some((rounds, player_hp, enemy_hp)),
/// or None when both damages are 0.
pub fn fight(
    mut player_hp: u32,
    mut enemy_hp: u32,
    player_dmg: u32,
    enemy_dmg: u32,
) -> Option<(u32, u32, u32)> {
    if player_dmg == 0 && enemy_dmg == 0 {
        return None;
    }
    let mut rounds = 0;
    while player_hp > 0 && enemy_hp > 0 {
        rounds += 1;
        enemy_hp = apply_damage(enemy_hp, player_dmg);
        if enemy_hp == 0 {
            break;
        }
        player_hp = apply_damage(player_hp, enemy_dmg);
    }
    Some((rounds, player_hp, enemy_hp))
}
