//! Migrated from the legacy .hnmod format by horizon-legacy-mod.
//! The code runs from the mixins and modules horizon-mod.toml declares.
use mod_api::{self, Hooks};

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {}
