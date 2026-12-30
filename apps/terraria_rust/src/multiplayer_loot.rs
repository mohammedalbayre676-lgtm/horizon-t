//! Host-owned pickup and guest rendering of dropped items.
use super::multiplayer_build::GuestBuilder;
use glam::Vec2;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use terraria_core::prelude::{EntityId, WorldPos};
use terraria_entities::dropped_item::DroppedItem;
use terraria_entities::manager::PickupEffect;
use terraria_items::prelude::ItemRegistry;
use terraria_net::packet::{DropView, MAX_ENCOUNTER_DROPS};
use terraria_player::prelude::PlayerState;

#[derive(Default)]
pub(crate) struct GuestPickups {
    pub inventory: BTreeSet<u8>,
    pub restorative_collected: bool,
    pub mana_restored: BTreeSet<u8>,
}

pub(crate) fn collect(
    drops: &mut Vec<DroppedItem>,
    host_center: Vec2,
    guests: &mut BTreeMap<u8, PlayerState>,
    builders: &mut HashMap<u8, GuestBuilder>,
    registry: &ItemRegistry,
) -> GuestPickups {
    let mut changed = GuestPickups::default();
    if guests.is_empty() {
        return changed;
    }
    for drop in drops
        .iter_mut()
        .filter(|drop| drop.active && drop.pickup_delay_ticks == 0)
    {
        let effect = PickupEffect::from_item(drop.item);
        let center = drop.body.center();
        let Some((&guest, delta)) = guests
            .iter()
            .filter(|(_, guest)| guest.hp > 0)
            .map(|(id, guest)| (id, guest.center() - center))
            .filter(|(_, delta)| delta.length_squared() < 48.0 * 48.0)
            .min_by(|(_, a), (_, b)| a.length_squared().total_cmp(&b.length_squared()))
        else {
            continue;
        };
        let distance = delta.length();
        if effect.is_some() && center.distance_squared(host_center) <= delta.length_squared() {
            continue;
        }
        if distance > 1.0 {
            drop.body.velocity =
                (drop.body.velocity + delta / distance * 0.8).clamp_length_max(8.0);
        }
        if distance >= 22.0 {
            continue;
        }
        if let Some(effect) = effect {
            if let Some(player) = guests.get_mut(&guest) {
                match effect {
                    PickupEffect::Health(amount) => {
                        player.restore_health(amount);
                    }
                    PickupEffect::Mana(amount) => {
                        if player.restore_mana(amount) > 0 {
                            changed.mana_restored.insert(guest);
                        }
                    }
                }
                drop.active = false;
                changed.restorative_collected = true;
            }
            continue;
        }
        if let Some(builder) = builders.get_mut(&guest) {
            let max_stack = registry.get(drop.item.id).map_or(9999, |def| def.max_stack);
            let leftover = builder.add_item(drop.item, max_stack);
            if leftover != Some(drop.item) {
                changed.inventory.insert(guest);
                match leftover {
                    Some(item) => drop.item = item,
                    None => drop.active = false,
                }
            }
        }
    }
    drops.retain(|drop| drop.active);
    changed
}

pub(crate) fn snapshots(drops: &[DroppedItem], center: Vec2) -> Vec<DropView> {
    const RADIUS: f32 = 1800.0;
    drops
        .iter()
        .filter(|drop| {
            drop.active
                && !drop.item.is_empty()
                && drop.body.position.0.distance_squared(center) <= RADIUS * RADIUS
        })
        .take(MAX_ENCOUNTER_DROPS)
        .map(|drop| DropView {
            id: drop.id.0,
            pos: drop.body.position.0,
            item: drop.item,
        })
        .collect()
}

pub(crate) fn receive(view: DropView) -> DroppedItem {
    DroppedItem::new(EntityId(view.id), view.item, WorldPos(view.pos))
}
