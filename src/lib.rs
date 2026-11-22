//! ShulkerBoxTooltip for Horizon: shows a preview of a container's contents
//! when hovering the container item in an inventory.
//!
//! Ported 1:1 where possible from MisterPeModder/ShulkerBoxTooltip (MIT,
//! Yanis Guaye) @68e7f8e. The full logic core is here: the configuration
//! model with upstream defaults, the color registry with the dyed
//! shulker-box/bundle keys, the compact-preview merge algorithm
//! (ItemStackMergingStrategy + CompactPreviewOrder), the preview providers
//! (generic container, shulker box, bundle, ender chest via the client cache)
//! and the ender chest cache. The tooltip rendering, the preview keybinds and
//! the ender-chest sync packets are host seams, documented in the README.
//!
//! This root carries the mod API wiring on the pinned SDK (Horizon
//! f00125f61f, mixins e59da909, mod api 0.2): the launcher-facing entry.
//! It registers nothing and hooks nothing yet: the tooltip render hook, the
//! preview keybinds and the ender-chest sync packets have no surfaces in the
//! client mod API, so no preview shows in game. The logic runs its tests;
//! the seams stay recorded in the README and get wired the day those
//! surfaces land.

pub mod color;
pub mod config;
pub mod ender_cache;
pub mod item;
pub mod provider;
pub mod tests;

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl mod_api::Hooks for Mod {}
