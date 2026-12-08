fn smarttools_block_damage_abort(
    game: &mut crate::game::Game<'_>,
    player: u128,
    name: &str,
    pos: [i32; 3],
) {
    use crate::game::smarttools as m;

    let _ = (name, pos);

    if !game.native_on(m::ID) {
        return;
    }

    let player_key = player.to_string();

    let restore_slot = {
        let mut states = m::PLAYER_STATES.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new())).lock().unwrap();
        let state = states.entry(player_key.clone()).or_insert_with(m::PlayerState::new);

        if state.is_mining && state.is_swapped && state.previous_slot != -1 {
            let prev = state.previous_slot;
            state.is_mining = false;
            state.swapped_slot = -1;
            state.previous_slot = -1;
            state.is_swapped = false;
            Some(prev)
        } else {
            state.is_mining = false;
            state.swapped_slot = -1;
            state.previous_slot = -1;
            state.is_swapped = false;
            None
        }
    };

    if let Some(prev) = restore_slot {
        m::equip_slot(game, player, prev);
        let mut states = m::PLAYER_STATES.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new())).lock().unwrap();
        if let Some(state) = states.get_mut(&player_key) {
            state.selected_slot = prev.clamp(0, 8);
        }
    }
}
