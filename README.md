# SmartTools

Passive utility tool-swapping mod for Horizon: while mining it switches to the
fastest correct hotbar tool, and in combat it holds a safe sword for a while,
then switches back. Migrated from the legacy `.hnmod` format and ported to the
current native-mod API.

## Install it

`dist/smarttools-11cd443.hmod` is the ready mod: copy it into
`horizon-native-mods/` of the instance, then enable and build it from the
launcher's Mods page (native mods must be allowed in Settings first).

The package is exact-build only: it pins Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`
(Nightly 2026-12-06) and horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.
It changes the game's own code, so another Horizon build needs a rebuild
against that build.

## Change it

| File | What it is |
|---|---|
| `horizon-mod.toml` | The package: id, version, the pinned build, and which mixin or module goes where |
| `src/lib.rs` | The mod crate root (no hooks of its own; the entries are the mixins and modules) |
| `src/mixins/tick.rs` | The per-tick driver, injected at the head of the client tick |
| `src/modules/runtime.rs` | The selection logic (pure Rust, with tests) and its state |
| `src/modules/game_side.rs` | The game reads: hotbar, items, block facts |
| `compatibility.json` | The Horizon and horizon-mixins revisions it is made for |

Native mods run with the player's rights and are not sandboxed: only share
mods whose code you know.
