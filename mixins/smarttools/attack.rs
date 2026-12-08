fn smarttools_attack_entity(
    game: &mut crate::game::Game<'_>,
    target: i32,
) {
    use crate::game::smarttools as m;

    let _ = target;

    if !game.native_on(m::ID) {
        return;
    }

    let uuid = game.native_acting_id();
    let mut states = m::PLAYER_STATES.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new())).lock().unwrap();
    let state = states.entry(String::new()).or_insert_with(m::PlayerState::new);

    state.in_combat = true;

    let inv = game.native_inventory(uuid, crate::game::native_inventories::NativeInventoryKind::Player);
    let Ok(inv) = inv else { return };
    let slots = inv.slots;

    let current = state.selected_slot.clamp(0, 8) as usize;

    if let Some(stack) = slots.get(current).and_then(|s| s.as_ref()) {
        if m::is_sword(&*stack.item)
            && m::is_safe_to_use_damage(m::stack_damage(stack), m::stack_max_damage(stack))
        {
            return;
        }
    }

    let best = m::find_best_sword(&slots);
    if let Some(best_slot) = best {
        if best_slot != current {
            state.previous_slot = current as i32;
            state.swapped_slot = best_slot as i32;
            state.is_swapped = true;
            state.selected_slot = best_slot as i32;
            m::equip_slot(game, uuid, best_slot as i32);
        }
    }
}
