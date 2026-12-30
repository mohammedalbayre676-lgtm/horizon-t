//! Gem staff behavior shared by local and hosted attacks.
use glam::Vec2;
use terraria_core::prelude::{EntityId, ItemId, ProjectileId, WorldPos};
use terraria_entities::prelude::EntityManager;
use terraria_player::prelude::PlayerState;

pub(crate) const CAST_TICKS: u8 = 20;

pub(crate) struct GemStaff {
    mana_cost: i32,
    damage: f32,
    speed: f32,
    projectile: ProjectileId,
    penetrations: i32,
}

impl GemStaff {
    pub(crate) fn for_item(item: ItemId) -> Option<Self> {
        let (mana_cost, damage, speed, projectile, penetrations) = match item {
            ItemId::EMERALD_STAFF => (6, 19.0, 8.0, ProjectileId::EMERALD_BOLT, 1),
            ItemId::RUBY_STAFF => (7, 21.0, 8.5, ProjectileId::RUBY_BOLT, 1),
            ItemId::DIAMOND_STAFF => (8, 23.0, 9.5, ProjectileId::DIAMOND_BOLT, 2),
            _ => return None,
        };
        Some(Self {
            mana_cost,
            damage,
            speed,
            projectile,
            penetrations,
        })
    }

    pub(crate) fn cast(
        self,
        actor: &mut PlayerState,
        owner: EntityId,
        aim: Vec2,
        entities: &mut EntityManager,
    ) -> bool {
        if !actor.can_use_items() || !actor.consume_mana(self.mana_cost) {
            return false;
        }
        let damage = (self.damage * actor.magic_damage_multiplier()) as i32;
        entities.spawn_gem_bolt(
            owner,
            WorldPos(actor.center()),
            aim * self.speed,
            damage,
            3.5,
            self.projectile,
            self.penetrations,
        );
        true
    }
}

pub(crate) fn is_gem_bolt(kind: ProjectileId) -> bool {
    matches!(
        kind,
        ProjectileId::EMERALD_BOLT | ProjectileId::RUBY_BOLT | ProjectileId::DIAMOND_BOLT
    )
}
