//! Arena.setShake/EnterFrame amplitudes and 0.2-per-source-frame decay.
use super::*;
#[derive(Resource, Default)]
pub struct CameraMotion {
    amplitude: Point,
    was_landing: bool,
    last_tick: u64,
    rng: u64,
}
impl CameraMotion {
    fn raise(&mut self, x: f64, y: f64) {
        self.amplitude.x = self.amplitude.x.max(x);
        self.amplitude.y = self.amplitude.y.max(y);
    }
    fn sample(&mut self) -> Point {
        let mut random = || {
            self.rng = self
                .rng
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((self.rng >> 11) as f64 / (1u64 << 53) as f64) * 2. - 1.
        };
        let offset = Point::new(random() * self.amplitude.x, random() * self.amplitude.y);
        self.amplitude.x = (self.amplitude.x - 0.2).max(0.);
        self.amplitude.y = (self.amplitude.y - 0.2).max(0.);
        offset
    }
}
pub fn update(mut motion: ResMut<CameraMotion>, mut game: ResMut<Match>, save: Res<SaveGame>) {
    if game.screen != Screen::Game || game.paused {
        return;
    }
    if game.world.tick <= motion.last_tick {
        *motion = CameraMotion::default();
    }
    motion.last_tick = game.world.tick;
    let player = &game.world.units[game.world.controlled_unit];
    let landing = player.animation == "landhard";
    if !save.0.profile.settings.screen_shake {
        motion.amplitude = Point::default();
        motion.was_landing = landing;
        return;
    }
    if landing && !motion.was_landing {
        motion.raise(4., 8.);
    }
    motion.was_landing = landing;
    for event in &game.world.events {
        match event {
            Event::Shot { unit, .. } if *unit == game.world.controlled_unit => motion.raise(2., 2.),
            Event::Juggernaut { .. } => motion.raise(10., 10.),
            Event::Skill { id, .. }
                if matches!(
                    id.as_str(),
                    "akimbo" | "betsy" | "shuriken" | "aimbot" | "wallhack" | "mirror" | "element"
                ) =>
            {
                motion.raise(5., 5.)
            }
            _ => {}
        }
    }
    let offset = motion.sample();
    game.camera.x -= offset.x;
    game.camera.y -= offset.y;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_shake_takes_largest_amplitude_then_decays_without_negative_tail() {
        let mut motion = CameraMotion::default();
        motion.raise(4., 8.);
        motion.raise(2., 2.);
        assert_eq!(motion.amplitude, Point::new(4., 8.));
        for _ in 0..41 {
            let before = motion.amplitude;
            let offset = motion.sample();
            assert!(offset.x.abs() <= before.x && offset.y.abs() <= before.y);
        }
        assert_eq!(motion.amplitude, Point::default());
        assert_eq!(motion.sample(), Point::default());
    }
}
