//! Host-owned guest combat and snapshots.
use super::multiplayer_build::GuestBuilder;
use super::multiplayer_persistence::{GUEST_MAX_HP, KNOCKOUT_TICKS};
use crate::magic::{is_gem_bolt, GemStaff, CAST_TICKS};
use glam::Vec2;
use terraria_combat::prelude::{calculate_knockback, CombatSolver, GameDifficulty};
use terraria_core::prelude::{Direction, EntityId, ItemId, NpcId, ProjectileId, WorldPos, AABB};
use terraria_entities::npc::Npc;
use terraria_entities::prelude::{EntityManager, Projectile};
use terraria_entities::queen_bee::NPC_QUEEN_BEE;
use terraria_items::loot::mix_seed;
use terraria_net::packet::{NpcView, ProjectileView, MAX_ENCOUNTER_NPCS, MAX_VISIBLE_PROJECTILES};
use terraria_net::NetPacket;
use terraria_player::buffs::Debuff;
use terraria_player::damage::IncomingHit;
use terraria_player::prelude::PlayerState;

pub(crate) const STARTER_SWORD: ItemId = ItemId(3507);
pub(crate) const WOODEN_BOW: ItemId = ItemId(39);
pub(crate) const WOODEN_ARROW: ItemId = ItemId(40);
pub(crate) const SWING_TICKS: u8 = 18;
const GUEST_OWNER_START: u32 = u32::MAX - 255;
const VISIBLE_RADIUS: f32 = 1800.0;

pub(crate) fn is_hostile_projectile(projectile: &Projectile) -> bool {
    (1..GUEST_OWNER_START).contains(&projectile.owner_id.0)
}

pub(crate) struct HostileProjectileHit {
    pub damage: i32,
    pub kind: ProjectileId,
    pub id: u32,
}

pub(crate) fn take_hostile_projectile_hit(
    projectiles: &mut [Projectile],
    body: AABB,
) -> Option<HostileProjectileHit> {
    let hit = projectiles.iter_mut().find(|p| {
        p.active
            && p.damage > 0
            && p.damage_is_active()
            && is_hostile_projectile(p)
            && p.body.aabb().intersects(&body)
    })?;
    hit.penetrations -= 1;
    hit.active = hit.penetrations > 0;
    Some(HostileProjectileHit {
        damage: hit.damage,
        kind: hit.proj_type,
        id: hit.id.0,
    })
}

pub(crate) fn hostile_effect_roll(tick: u64, source: u32) -> u64 {
    mix_seed(tick.rotate_left(32) ^ u64::from(source))
}

pub(crate) fn contact_enemy(npcs: &[Npc], body: AABB) -> Option<&Npc> {
    npcs.iter().find(|npc| {
        npc.active
            && npc.hp > 0
            && !npc.friendly
            && npc.damage > 0
            && body.intersects(&npc.body.aabb())
    })
}

pub(crate) fn apply_contact_hit(
    actor: &mut PlayerState,
    npc: &Npc,
    mode: u8,
    tick: u64,
) -> IncomingHit {
    let roll = hostile_effect_roll(tick, npc.id.0);
    let hit = actor.receive_armored_hit(npc.damage, mode, roll);
    if hit.damage > 0 && npc.npc_type == NPC_QUEEN_BEE {
        actor.apply_queen_bee_contact_effect(mode, roll);
    }
    hit
}

pub(crate) fn apply_projectile_hit(
    actor: &mut PlayerState,
    projectile: HostileProjectileHit,
    mode: u8,
    tick: u64,
) -> IncomingHit {
    let roll = hostile_effect_roll(tick, projectile.id);
    let hit = actor.receive_armored_hit(projectile.damage, mode, roll);
    if hit.damage > 0 {
        actor.apply_hostile_projectile_effects(projectile.kind, mode, roll);
    }
    hit
}

pub(crate) fn apply_lava_hit(actor: &mut PlayerState, mode: u8, tick: u64) -> IncomingHit {
    actor.receive_hit_with_difficulty(50, mode, mix_seed(tick))
}

pub(crate) fn aim_from_cursor(cursor: Vec2, center: Vec2) -> Vec2 {
    let delta = cursor - center;
    if delta.length_squared() > 0.0001 {
        delta.try_normalize().unwrap_or(Vec2::X)
    } else {
        Vec2::X
    }
}

pub(crate) fn aim_direction(aim: Vec2) -> Direction {
    if aim.x < 0.0 {
        Direction::Left
    } else {
        Direction::Right
    }
}

pub(crate) fn fire_wooden_arrow(
    entities: &mut EntityManager,
    owner: EntityId,
    center: Vec2,
    aim: Vec2,
) {
    entities.spawn_arrow(owner, WorldPos(center), aim * 8.5, 8, 3.0);
}

#[derive(Default)]
pub(crate) struct GuestCombat {
    attack_cooldown: u8,
    respawn_ticks: u16,
    projectiles_visible: bool,
}

pub(crate) struct GuestCombatFrame {
    pub world_mode: u8,
    pub tick: u64,
    pub spawn: WorldPos,
    pub in_lava: bool,
}

impl GuestCombat {
    pub(crate) fn with_respawn_ticks(respawn_ticks: u16) -> Self {
        Self {
            respawn_ticks,
            ..Default::default()
        }
    }

    pub(crate) fn respawn_ticks(&self) -> u16 {
        self.respawn_ticks
    }
    pub(crate) fn swing(&mut self, actor: &PlayerState, direction: Direction, npcs: &mut [Npc]) {
        if !actor.can_use_items() || self.attack_cooldown > 0 {
            return;
        }
        self.attack_cooldown = SWING_TICKS;
        let side = if direction == Direction::Left {
            -28.0
        } else {
            14.0
        };
        let melee = AABB::from_pos_size(
            actor.body.position.0 + Vec2::new(side, -4.0),
            Vec2::new(32.0, 48.0),
        );
        for npc in npcs {
            if npc.active
                && npc.hp > 0
                && !npc.friendly
                && npc.invulnerable_ticks == 0
                && melee.intersects(&npc.body.aabb())
            {
                let damage =
                    CombatSolver::calculate_damage(8, npc.defense, GameDifficulty::Classic, false);
                let knockback = calculate_knockback(4.0, npc.knockback_resist, direction);
                npc.take_damage(damage, knockback);
            }
        }
    }

    pub(crate) fn shoot(
        &mut self,
        player_id: u8,
        actor: &PlayerState,
        builder: &mut GuestBuilder,
        aim: Vec2,
        entities: &mut EntityManager,
    ) -> bool {
        if !actor.can_use_items()
            || self.attack_cooldown > 0
            || !(0.99..=1.01).contains(&aim.length_squared())
            || !builder.consume_arrow()
        {
            return false;
        }
        self.attack_cooldown = SWING_TICKS;
        let owner = EntityId(GUEST_OWNER_START + u32::from(player_id));
        fire_wooden_arrow(entities, owner, actor.center(), aim.normalize());
        true
    }

    pub(crate) fn projectile_frame(
        &mut self,
        projectiles: &[Projectile],
        center: Vec2,
    ) -> Option<NetPacket> {
        let projectiles = projectile_snapshots(projectiles, center);
        let visible = !projectiles.is_empty();
        let had_projectiles = std::mem::replace(&mut self.projectiles_visible, visible);
        (visible || had_projectiles).then_some(NetPacket::ProjectileFrame { projectiles })
    }

    pub(crate) fn cast(
        &mut self,
        id: u8,
        actor: &mut PlayerState,
        builder: &GuestBuilder,
        item: ItemId,
        aim: Vec2,
        entities: &mut EntityManager,
    ) -> bool {
        let Some(staff) = GemStaff::for_item(item) else {
            return false;
        };
        if self.attack_cooldown > 0
            || !builder.owns(item)
            || !(0.99..=1.01).contains(&aim.length_squared())
        {
            return false;
        }
        let owner = EntityId(GUEST_OWNER_START + u32::from(id));
        if !staff.cast(actor, owner, aim.normalize(), entities) {
            return false;
        }
        self.attack_cooldown = CAST_TICKS;
        true
    }

    pub(crate) fn advance(
        &mut self,
        actor: &mut PlayerState,
        npcs: &[Npc],
        projectiles: &mut [Projectile],
        frame: GuestCombatFrame,
    ) {
        self.attack_cooldown = self.attack_cooldown.saturating_sub(1);
        if actor.hp <= 0 {
            self.respawn_ticks = self.respawn_ticks.saturating_sub(1);
            if self.respawn_ticks > 0 {
                return;
            }
            actor.body.position = frame.spawn;
            actor.body.velocity = Vec2::ZERO;
            actor.hp = i32::from(GUEST_MAX_HP);
            actor.mana = actor.effective_max_mana();
            actor.mana_regen_delay = 0.0;
            actor.mana_regen_count = 0;
            actor.remove_debuff(Debuff::Poisoned);
            actor.remove_debuff(Debuff::Frozen);
            actor.immune_time_ticks = 120;
            return;
        }
        actor.tick_hit_timers();
        actor.tick_debuffs();
        if actor.hp == 0 {
            self.respawn_ticks = KNOCKOUT_TICKS;
            return;
        }
        if actor.immune_time_ticks > 0 {
            return;
        }
        let body = actor.body.aabb();
        let mode = if frame.world_mode <= 2 {
            frame.world_mode
        } else {
            0
        };
        if let Some(npc) = contact_enemy(npcs, body) {
            apply_contact_hit(actor, npc, mode, frame.tick);
        } else if let Some(projectile) = take_hostile_projectile_hit(projectiles, body) {
            apply_projectile_hit(actor, projectile, mode, frame.tick);
        } else if frame.in_lava {
            apply_lava_hit(actor, mode, frame.tick);
        }
        if actor.hp == 0 {
            self.respawn_ticks = KNOCKOUT_TICKS;
        }
    }
}

pub(crate) fn snapshots(npcs: &[Npc], center: Vec2) -> Vec<NpcView> {
    npcs.iter()
        .filter(|npc| {
            npc.active
                && npc.hp > 0
                && npc.body.position.0.distance_squared(center) <= VISIBLE_RADIUS * VISIBLE_RADIUS
        })
        .take(MAX_ENCOUNTER_NPCS)
        .map(|npc| NpcView {
            id: npc.id.0,
            npc_type: npc.npc_type.0,
            name: npc.name.chars().take(40).collect(),
            pos: npc.body.position.0,
            size: npc.body.size,
            direction: npc.direction,
            hp: npc.hp,
            max_hp: npc.max_hp.max(npc.hp),
            animation_frame: npc.animation_frame.min(u32::from(u16::MAX)) as u16,
            rotation: npc.rotation,
            flags: (u8::from(npc.friendly) * NpcView::FRIENDLY)
                | (u8::from(npc.boss) * NpcView::BOSS)
                | (u8::from(npc.invulnerable_ticks > 0) * NpcView::HIT_FLASH),
        })
        .collect()
}

fn projectile_snapshots(projectiles: &[Projectile], center: Vec2) -> Vec<ProjectileView> {
    projectiles
        .iter()
        .filter(|p| {
            p.active
                && (is_hostile_projectile(p)
                    || p.proj_type == ProjectileId::WOODEN_ARROW
                    || is_gem_bolt(p.proj_type))
                && p.body.size.min_element() > 0.0
                && p.body.size.max_element() <= 4096.0
                && p.body.position.0.distance_squared(center) <= VISIBLE_RADIUS * VISIBLE_RADIUS
        })
        .filter_map(|p| {
            let kind = u16::try_from(p.proj_type.0).ok().filter(|&kind| kind > 0)?;
            Some(ProjectileView {
                id: p.id.0,
                kind,
                pos: p.body.position.0,
                vel: p.body.velocity,
                size: p.body.size,
                rotation: p.rotation,
                lifetime_ticks: p.lifetime_ticks,
            })
        })
        .take(MAX_VISIBLE_PROJECTILES)
        .collect()
}

pub(crate) fn receive_projectile(view: ProjectileView) -> Projectile {
    let mut projectile = Projectile::new(
        EntityId(view.id),
        ProjectileId(i32::from(view.kind)),
        WorldPos(view.pos),
        view.vel,
        0,
    );
    projectile.body.size = view.size;
    if is_gem_bolt(projectile.proj_type) {
        projectile.body.gravity = 0.0;
    }
    projectile.rotation = view.rotation;
    projectile.lifetime_ticks = view.lifetime_ticks;
    projectile
}

pub(crate) fn receive(view: NpcView) -> Npc {
    let mut npc = Npc::new(
        EntityId(view.id),
        NpcId(view.npc_type),
        WorldPos(view.pos),
        view.size,
    );
    npc.name = view.name;
    npc.direction = view.direction;
    npc.hp = view.hp;
    npc.max_hp = view.max_hp;
    npc.animation_frame = u32::from(view.animation_frame);
    npc.rotation = view.rotation;
    npc.friendly = view.flags & NpcView::FRIENDLY != 0;
    npc.boss = view.flags & NpcView::BOSS != 0;
    npc.invulnerable_ticks = u32::from(view.flags & NpcView::HIT_FLASH != 0);
    npc
}
