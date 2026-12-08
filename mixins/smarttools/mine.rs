fn smarttools_left_click_block(
    game: &mut crate::game::Game<'_>,
    pos: [i32; 3],
    face: [i32; 3],
    state: horizon_world::registry::BlockStateId,
    cancel: &mut bool,
) {
    use crate::game::smarttools as m;

    let _ = (pos, face, state);

    if !game.native_on(m::ID) {
        return;
    }

    let uuid = game.native_acting_id();
    let tool_slot = {
        let mut states = m::PLAYER_STATES.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new())).lock().unwrap();
        let state = states.entry(String::new()).or_insert_with(m::PlayerState::new);

        if state.in_combat {
            *cancel = true;
            return;
        }

        let inv = game.native_inventory(uuid, crate::game::native_inventories::NativeInventoryKind::Player);
        let Ok(inv) = inv else { return };
        let slots = inv.slots;

        let current = state.selected_slot.clamp(0, 8) as usize;

        let best = m::find_best_tool(&slots);
        if let Some(best_slot) = best {
            if best_slot != current {
                state.previous_slot = current as i32;
                state.swapped_slot = best_slot as i32;
                state.is_swapped = true;
                state.is_mining = true;
                state.selected_slot = best_slot as i32;
                Some(best_slot as i32)
            } else {
                None
            }
        } else {
            None
        }
    };

    if let Some(slot) = tool_slot {
        m::equip_slot(game, uuid, slot);
    }
}
