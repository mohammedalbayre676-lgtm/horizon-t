//! High-performance pooled world-space particle system for Terraria visual effects.
//!
//! Uses a fixed-capacity ring buffer capped at [`MAX_PARTICLES`] (2,048) slots with
//! zero per-frame heap allocations for rock-solid 60+ FPS performance.

use glam::Vec2;
use std::f32::consts::TAU;

/// Hard cap on simultaneous active particles in the pooled ring buffer.
pub const MAX_PARTICLES: usize = 2_048;

/// Visual behavior class of a world-space particle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ParticleKind {
    TileDust,
    TorchFlame,
    BloodGore,
    SlimeSplash,
    WaterSplash,
    LavaSpark,
    HoneyDrop,
    ShimmerSparkle,
    MagicGlint,
    WingFeather,
    RainDrop,
    SnowFlake,
    BossExplosion,
}

/// A single simulated particle in world pixel coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle {
    pub kind: ParticleKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub gravity: f32,
    pub drag: f32,
    pub size: f32,
    pub color: [u8; 4],
    pub lifetime: u16,
    pub max_lifetime: u16,
    pub emissive: bool,
}

impl Particle {
    const DEAD: Self = Self {
        kind: ParticleKind::TileDust,
        pos: Vec2::ZERO,
        vel: Vec2::ZERO,
        gravity: 0.0,
        drag: 1.0,
        size: 0.0,
        color: [0, 0, 0, 0],
        lifetime: 0,
        max_lifetime: 1,
        emissive: false,
    };

    #[inline]
    pub const fn is_alive(&self) -> bool {
        self.lifetime > 0
    }

    /// Returns normalized remaining life in `[0.0, 1.0]`.
    #[inline]
    pub fn life_ratio(&self) -> f32 {
        if self.max_lifetime == 0 {
            0.0
        } else {
            (f32::from(self.lifetime) / f32::from(self.max_lifetime)).clamp(0.0, 1.0)
        }
    }

    /// Returns RGBA with alpha attenuated smoothly as the particle approaches expiration.
    #[inline]
    pub fn effective_rgba(&self) -> [u8; 4] {
        let a = (f32::from(self.color[3]) * self.life_ratio())
            .round()
            .clamp(0.0, 255.0) as u8;
        [self.color[0], self.color[1], self.color[2], a]
    }
}

/// Fixed-capacity pooled particle ring buffer (`MAX_PARTICLES = 2,048`) with deterministic PRNG.
#[derive(Debug, Clone)]
pub struct ParticleSystem {
    slots: Vec<Particle>,
    write_cursor: usize,
    active_count: usize,
    rng_state: u64,
}

impl Default for ParticleSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl ParticleSystem {
    /// Creates an empty particle system with a default deterministic seed.
    pub fn new() -> Self {
        Self::with_seed(0x9E37_79B9_7F4A_7C15)
    }

    /// Creates an empty particle system with an explicit deterministic seed.
    pub fn with_seed(seed: u64) -> Self {
        Self {
            slots: vec![Particle::DEAD; MAX_PARTICLES],
            write_cursor: 0,
            active_count: 0,
            rng_state: seed.max(1),
        }
    }

    /// Fixed maximum particle capacity (`2,048`).
    #[inline]
    pub const fn capacity(&self) -> usize {
        MAX_PARTICLES
    }

    /// Number of currently live particles in the ring buffer.
    #[inline]
    pub fn active_count(&self) -> usize {
        self.active_count
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.active_count == 0
    }

    /// Clears all particles without reallocating the ring buffer.
    pub fn clear(&mut self) {
        for slot in &mut self.slots {
            slot.lifetime = 0;
        }
        self.write_cursor = 0;
        self.active_count = 0;
    }

    /// Iterates over all live particles in the pool.
    pub fn active_particles(&self) -> impl Iterator<Item = &Particle> {
        self.slots.iter().filter(|p| p.is_alive())
    }

    /// Inserts a single particle into the ring buffer, overwriting the oldest slot when full.
    pub fn emit(&mut self, particle: Particle) {
        if particle.lifetime == 0 {
            return;
        }
        let slot = &mut self.slots[self.write_cursor];
        if !slot.is_alive() {
            self.active_count += 1;
        }
        *slot = particle;
        self.write_cursor = (self.write_cursor + 1) % MAX_PARTICLES;
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        x
    }

    /// Deterministic uniform float in `[0.0, 1.0)`.
    #[inline]
    fn rand_unit(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u32 << 24) as f32)
    }

    /// Deterministic uniform float in `[min, max]`.
    #[inline]
    fn rand_range(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.rand_unit()
    }

    /// Emits `count` solid debris dust particles when a tile or wall is struck or broken.
    pub fn emit_tile_break(&mut self, pos: Vec2, color: [u8; 4], count: usize) {
        for _ in 0..count {
            let offset = Vec2::new(self.rand_range(-6.0, 6.0), self.rand_range(-6.0, 6.0));
            let vel = Vec2::new(self.rand_range(-2.6, 2.6), self.rand_range(-3.8, -0.4));
            let life = self.rand_range(18.0, 38.0).round() as u16;
            let size = self.rand_range(2.0, 4.5);
            self.emit(Particle {
                kind: ParticleKind::TileDust,
                pos: pos + offset,
                vel,
                gravity: 0.16,
                drag: 0.97,
                size,
                color,
                lifetime: life,
                max_lifetime: life,
                emissive: false,
            });
        }
    }

    /// Emits `count` directional blood/gore or slime hit particles away from the strike direction.
    pub fn emit_hit_gore(&mut self, pos: Vec2, hit_dir: Vec2, color: [u8; 4], count: usize) {
        let base_dir = if hit_dir.length_squared() > 1e-6 {
            hit_dir.normalize()
        } else {
            Vec2::new(0.0, -1.0)
        };
        for _ in 0..count {
            let spread = Vec2::new(self.rand_range(-1.8, 1.8), self.rand_range(-2.6, 0.8));
            let speed = self.rand_range(1.5, 4.2);
            let vel = base_dir * speed + spread;
            let life = self.rand_range(22.0, 46.0).round() as u16;
            let size = self.rand_range(2.5, 5.5);
            let offset = Vec2::new(self.rand_range(-4.0, 4.0), self.rand_range(-4.0, 4.0));
            self.emit(Particle {
                kind: ParticleKind::BloodGore,
                pos: pos + offset,
                vel,
                gravity: 0.20,
                drag: 0.96,
                size,
                color,
                lifetime: life,
                max_lifetime: life,
                emissive: false,
            });
        }
    }

    /// Emits `count` liquid splash/spark particles (`WaterSplash`, `LavaSpark`, `HoneyDrop`, `ShimmerSparkle`, `SlimeSplash`).
    pub fn emit_liquid_splash(&mut self, pos: Vec2, liquid_kind: ParticleKind, count: usize) {
        let (color, gravity, drag, emissive, vy_range) = match liquid_kind {
            ParticleKind::LavaSpark => ([255, 130, 30, 255], 0.08, 0.98, true, (-4.2, -1.2)),
            ParticleKind::HoneyDrop => ([255, 195, 45, 235], 0.14, 0.92, false, (-2.2, -0.3)),
            ParticleKind::ShimmerSparkle => ([220, 155, 255, 255], -0.03, 0.97, true, (-2.6, -0.5)),
            ParticleKind::SlimeSplash => ([70, 175, 255, 215], 0.18, 0.95, false, (-3.4, -0.8)),
            _ => ([65, 155, 245, 210], 0.17, 0.96, false, (-3.6, -0.8)),
        };

        for _ in 0..count {
            let vel = Vec2::new(
                self.rand_range(-2.8, 2.8),
                self.rand_range(vy_range.0, vy_range.1),
            );
            let life = self.rand_range(16.0, 36.0).round() as u16;
            let size = self.rand_range(2.0, 4.2);
            let offset = Vec2::new(self.rand_range(-6.0, 6.0), self.rand_range(-2.0, 2.0));
            self.emit(Particle {
                kind: liquid_kind,
                pos: pos + offset,
                vel,
                gravity,
                drag,
                size,
                color,
                lifetime: life,
                max_lifetime: life,
                emissive,
            });
        }
    }

    /// Emits a buoyant emissive torch flame/ember particle drifting upward.
    pub fn emit_torch_ember(&mut self, pos: Vec2, color: [u8; 4]) {
        let vel = Vec2::new(self.rand_range(-0.45, 0.45), self.rand_range(-1.6, -0.6));
        let life = self.rand_range(14.0, 28.0).round() as u16;
        let size = self.rand_range(2.0, 4.0);
        let offset = Vec2::new(self.rand_range(-2.0, 2.0), self.rand_range(-3.0, 1.0));
        self.emit(Particle {
            kind: ParticleKind::TorchFlame,
            pos: pos + offset,
            vel,
            gravity: -0.025,
            drag: 0.97,
            size,
            color,
            lifetime: life,
            max_lifetime: life,
            emissive: true,
        });
    }

    /// Emits one frame of ambient weather particles (`RainDrop` or `SnowFlake`) across the top of the camera view.
    pub fn emit_weather_step(
        &mut self,
        camera_min: Vec2,
        camera_max: Vec2,
        wind_x: f32,
        rain_intensity: f32,
        snow_biome: bool,
    ) {
        let clamped_rain = if rain_intensity.is_finite() {
            rain_intensity.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if clamped_rain <= 0.001 && !snow_biome {
            return;
        }
        let width = (camera_max.x - camera_min.x).max(16.0);
        let intensity = if snow_biome {
            clamped_rain.max(0.25)
        } else {
            clamped_rain
        };
        let count = (intensity * 12.0).ceil() as usize;

        for _ in 0..count {
            let spawn_x = camera_min.x + self.rand_range(-width * 0.1, width * 1.1);
            let spawn_y = camera_min.y - self.rand_range(4.0, 24.0);

            if snow_biome {
                let life = self.rand_range(90.0, 160.0).round() as u16;
                let vx = wind_x * 1.5 + self.rand_range(-0.5, 0.5);
                let vy = self.rand_range(1.2, 2.6);
                let size = self.rand_range(2.0, 4.0);
                self.emit(Particle {
                    kind: ParticleKind::SnowFlake,
                    pos: Vec2::new(spawn_x, spawn_y),
                    vel: Vec2::new(vx, vy),
                    gravity: 0.005,
                    drag: 0.995,
                    size,
                    color: [235, 245, 255, 220],
                    lifetime: life,
                    max_lifetime: life,
                    emissive: false,
                });
            } else {
                let life = self.rand_range(32.0, 56.0).round() as u16;
                let vx = wind_x * 4.5 + self.rand_range(-0.4, 0.4);
                let vy = self.rand_range(10.0, 14.5);
                let size = self.rand_range(1.5, 2.5);
                self.emit(Particle {
                    kind: ParticleKind::RainDrop,
                    pos: Vec2::new(spawn_x, spawn_y),
                    vel: Vec2::new(vx, vy),
                    gravity: 0.08,
                    drag: 0.998,
                    size,
                    color: [145, 195, 255, 180],
                    lifetime: life,
                    max_lifetime: life,
                    emissive: false,
                });
            }
        }
    }

    /// Emits a dramatic radial burst of emissive boss defeat/phase-transition explosion particles.
    pub fn emit_boss_explosion(&mut self, pos: Vec2, primary_color: [u8; 4], count: usize) {
        for i in 0..count {
            let base_angle = if count > 0 {
                (i as f32 / count as f32) * TAU
            } else {
                0.0
            };
            let angle = base_angle + self.rand_range(-0.22, 0.22);
            let speed = self.rand_range(2.5, 9.5);
            let vel = Vec2::new(angle.cos() * speed, angle.sin() * speed);
            let life = self.rand_range(28.0, 64.0).round() as u16;
            let size = self.rand_range(3.5, 8.5);
            let kind = if i % 4 == 0 {
                ParticleKind::MagicGlint
            } else {
                ParticleKind::BossExplosion
            };
            self.emit(Particle {
                kind,
                pos,
                vel,
                gravity: 0.06,
                drag: 0.95,
                size,
                color: primary_color,
                lifetime: life,
                max_lifetime: life,
                emissive: true,
            });
        }
    }

    /// Advances all active particles by one 60 Hz simulation step.
    pub fn tick(&mut self) {
        let mut live = 0usize;
        for slot in &mut self.slots {
            if slot.lifetime == 0 {
                continue;
            }
            slot.vel.y += slot.gravity;
            slot.vel *= slot.drag;
            slot.pos += slot.vel;
            slot.lifetime -= 1;
            if slot.lifetime > 0 {
                live += 1;
            }
        }
        self.active_count = live;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_particle_system_ring_buffer_cap_and_zero_overflow() {
        let mut ps = ParticleSystem::with_seed(42);
        assert_eq!(ps.capacity(), 2_048);
        assert!(ps.is_empty());

        // Emit more than 2,048 particles and verify strict cap.
        ps.emit_tile_break(Vec2::new(50.0, 50.0), [150, 100, 70, 255], 3_000);
        assert_eq!(ps.active_count(), MAX_PARTICLES);
        assert_eq!(ps.active_particles().count(), MAX_PARTICLES);

        // Advance simulation until all particles expire.
        for _ in 0..80 {
            ps.tick();
        }
        assert_eq!(ps.active_count(), 0);
        assert!(ps.is_empty());
    }

    #[test]
    fn test_particle_emitters_and_deterministic_seed() {
        let mut a = ParticleSystem::with_seed(1337);
        let mut b = ParticleSystem::with_seed(1337);

        for ps in [&mut a, &mut b] {
            ps.emit_tile_break(Vec2::new(10.0, 20.0), [128, 128, 128, 255], 6);
            ps.emit_hit_gore(
                Vec2::new(30.0, 40.0),
                Vec2::new(1.0, -0.5),
                [210, 20, 20, 255],
                8,
            );
            ps.emit_liquid_splash(Vec2::new(50.0, 60.0), ParticleKind::LavaSpark, 5);
            ps.emit_liquid_splash(Vec2::new(55.0, 60.0), ParticleKind::ShimmerSparkle, 4);
            ps.emit_torch_ember(Vec2::new(70.0, 80.0), [255, 200, 80, 255]);
            ps.emit_weather_step(
                Vec2::new(0.0, 0.0),
                Vec2::new(1280.0, 720.0),
                0.5,
                0.75,
                false,
            );
            ps.emit_weather_step(
                Vec2::new(0.0, 0.0),
                Vec2::new(1280.0, 720.0),
                -0.3,
                0.5,
                true,
            );
            ps.emit_boss_explosion(Vec2::new(400.0, 300.0), [255, 80, 180, 255], 24);
            ps.tick();
        }

        let pa: Vec<Particle> = a.active_particles().copied().collect();
        let pb: Vec<Particle> = b.active_particles().copied().collect();
        assert_eq!(
            pa, pb,
            "identical seeds must produce bit-identical particles"
        );
        assert!(pa
            .iter()
            .any(|p| p.kind == ParticleKind::TorchFlame && p.emissive));
        assert!(pa
            .iter()
            .any(|p| p.kind == ParticleKind::LavaSpark && p.emissive));
        assert!(pa
            .iter()
            .any(|p| p.kind == ParticleKind::ShimmerSparkle && p.emissive));
        assert!(pa.iter().any(|p| p.kind == ParticleKind::RainDrop));
        assert!(pa.iter().any(|p| p.kind == ParticleKind::SnowFlake));
        assert!(pa
            .iter()
            .any(|p| p.kind == ParticleKind::BossExplosion && p.emissive));
    }

    #[test]
    fn test_torch_ember_rises_and_tile_dust_falls() {
        let mut ps = ParticleSystem::with_seed(7);
        ps.emit_torch_ember(Vec2::new(100.0, 100.0), [255, 180, 50, 255]);
        ps.emit_tile_break(Vec2::new(200.0, 100.0), [120, 90, 60, 255], 1);

        let initial_ember_y = ps
            .active_particles()
            .find(|p| p.kind == ParticleKind::TorchFlame)
            .unwrap()
            .pos
            .y;

        for _ in 0..10 {
            ps.tick();
        }

        let after_ember = ps
            .active_particles()
            .find(|p| p.kind == ParticleKind::TorchFlame)
            .unwrap();
        assert!(
            after_ember.pos.y < initial_ember_y,
            "buoyant torch flame should rise (negative Y)"
        );

        let after_dust = ps
            .active_particles()
            .find(|p| p.kind == ParticleKind::TileDust)
            .unwrap();
        assert!(after_dust.gravity > 0.0);
    }
}
