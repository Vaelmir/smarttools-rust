use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub const ID: &str = "smarttools";

pub const DURABILITY_SAFETY_BUFFER: i32 = 5;

pub static PLAYER_STATES: OnceLock<Mutex<HashMap<String, PlayerState>>> = OnceLock::new();

#[derive(Default)]
pub struct PlayerState {
    pub previous_slot: i32,
    pub swapped_slot: i32,
    pub selected_slot: i32,
    pub is_swapped: bool,
    pub in_combat: bool,
    pub is_mining: bool,
}

impl PlayerState {
    pub fn new() -> Self {
        PlayerState {
            previous_slot: -1,
            swapped_slot: -1,
            selected_slot: 0,
            is_swapped: false,
            in_combat: false,
            is_mining: false,
        }
    }
}

pub fn is_sword(item_id: &str) -> bool {
    item_id.ends_with("_sword")
}

pub fn sword_tier_score(item_id: &str) -> i32 {
    let material = item_id.trim_end_matches("_sword");
    match material {
        "minecraft:netherite" => 2031,
        "minecraft:diamond" => 1561,
        "minecraft:iron" => 251,
        "minecraft:stone" => 132,
        "minecraft:golden" => 33,
        "minecraft:wooden" => 60,
        _ => 0,
    }
}

pub fn is_safe_to_use_damage(damage: i32, max_damage: i32) -> bool {
    if max_damage == 0 {
        return true;
    }
    (max_damage - damage) > DURABILITY_SAFETY_BUFFER
}

pub fn tool_speed_score(item_id: &str) -> f32 {
    if let Some(m) = item_id.strip_suffix("pickaxe") {
        return match m {
            "minecraft:netherite_" => 9.0,
            "minecraft:diamond_" => 7.0,
            "minecraft:iron_" => 5.0,
            "minecraft:stone_" => 3.0,
            "minecraft:golden_" => 2.0,
            "minecraft:wooden_" => 1.0,
            _ => 0.0,
        };
    }
    if let Some(m) = item_id.strip_suffix("axe") {
        return match m {
            "minecraft:netherite_" => 7.0,
            "minecraft:diamond_" => 6.0,
            "minecraft:iron_" => 4.0,
            "minecraft:stone_" => 2.0,
            "minecraft:golden_" => 1.5,
            "minecraft:wooden_" => 1.0,
            _ => 0.0,
        };
    }
    if let Some(m) = item_id.strip_suffix("shovel") {
        return match m {
            "minecraft:netherite_" => 6.0,
            "minecraft:diamond_" => 5.0,
            "minecraft:iron_" => 4.0,
            "minecraft:stone_" => 2.0,
            "minecraft:golden_" => 1.5,
            "minecraft:wooden_" => 1.0,
            _ => 0.0,
        };
    }
    match item_id {
        "minecraft:pickaxe" => 4.0,
        "minecraft:axe" => 3.0,
        "minecraft:shovel" => 2.0,
        "minecraft:hoe" => 1.0,
        _ => 0.0,
    }
}

pub fn stack_damage(stack: &crate::game::ItemStack) -> i32 {
    stack.damage as i32
}

pub fn stack_max_damage(_stack: &crate::game::ItemStack) -> i32 {
    0
}

pub fn find_best_sword(slots: &[Option<crate::game::ItemStack>]) -> Option<usize> {
    let mut best_slot: Option<usize> = None;
    let mut highest_tier: i32 = -1;

    for (i, slot) in slots.iter().enumerate().take(9) {
        let Some(stack) = slot else { continue };
        if !is_sword(&*stack.item) {
            continue;
        }
        let damage = stack_damage(stack);
        let max_damage = stack_max_damage(stack);
        if !is_safe_to_use_damage(damage, max_damage) {
            continue;
        }
        let tier = sword_tier_score(&*stack.item);
        if tier > highest_tier {
            highest_tier = tier;
            best_slot = Some(i);
        }
    }

    best_slot
}

pub fn find_best_tool(slots: &[Option<crate::game::ItemStack>]) -> Option<usize> {
    let mut best_slot: Option<usize> = None;
    let mut highest_speed: f32 = 0.0;

    for (i, slot) in slots.iter().enumerate().take(9) {
        let Some(stack) = slot else { continue };
        let damage = stack_damage(stack);
        let max_damage = stack_max_damage(stack);
        if !is_safe_to_use_damage(damage, max_damage) {
            continue;
        }
        let speed = tool_speed_score(&*stack.item);
        if speed > highest_speed {
            highest_speed = speed;
            best_slot = Some(i);
        }
    }

    best_slot
}

pub(super) fn equip_slot(
    game: &mut crate::game::Game<'_>,
    uuid: u128,
    slot: i32,
) {
    let inv = game.native_inventory(uuid, crate::game::native_inventories::NativeInventoryKind::Player);
    let Ok(inv) = inv else { return };
    let mut slots = inv.slots;
    if slot < 0 || slot as usize >= slots.len() {
        return;
    }
    while slots.len() < 41 {
        slots.push(None);
    }
    slots.truncate(41);
    let _ = game.native_set_inventory(uuid, crate::game::native_inventories::NativeInventoryKind::Player, slots, Some(slot as usize));
}
