//! Original Stats_MapParticles emitters and Particle.as motion on source ticks.
use super::*;

const MAX_PARTICLES: usize = 768;
#[derive(Deserialize, Clone)]
struct Emitter {
    kind: String,
    stage: String,
    mode: String,
    effect: String,
    x_range: [f64; 2],
    y_range: [f64; 2],
    #[serde(default)]
    source_args: Vec<String>,
    #[serde(default)]
    source_conditions: Vec<String>,
    #[serde(default)]
    probability_group: Option<u32>,
    probability: f64,
    every_source_ticks: u64,
    burst_range: [f64; 2],
    #[serde(default)]
    animation: String,
    #[serde(default)]
    hit_test_after_ticks: u32,
    #[serde(default)]
    frame_range: [f64; 2],
    #[serde(default)]
    force_spawn: bool,
    #[serde(default, rename = "xSpd_range")]
    x_speed: Option<[f64; 2]>,
    #[serde(default, rename = "ySpd_range")]
    y_speed: Option<[f64; 2]>,
}
#[derive(Deserialize)]
struct MapEmitters {
    id: String,
    emitters: Vec<Emitter>,
}
#[derive(Deserialize)]
struct Emitters {
    maps: Vec<MapEmitters>,
}
struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / ((1u64 << 53) as f64)
    }
    fn range(&mut self, r: [f64; 2]) -> f64 {
        r[0] + self.unit() * (r[1] - r[0])
    }
    fn integer(&mut self, r: [f64; 2]) -> f64 {
        (self.unit() * (r[1] - r[0] + 1.)).floor() + r[0]
    }
}
pub(super) struct Particle {
    pub effect: String,
    pub animation: String,
    pub pos: Point,
    pub render_frame: usize,
    mode: String,
    velocity: Point,
    frame: usize,
    age: u32,
    hit_after: u32,
    hit_count: u32,
    hold: bool,
    phase: [f64; 2],
    remove: bool,
}
impl Particle {
    fn spawn(e: &Emitter, rng: &mut Random) -> Self {
        let mut velocity = match e.mode.as_str() {
            "rain" => Point::new(rng.range([0., 1.]), rng.range([30., 38.])),
            "snow" => Point::new(rng.range([0., 1.]), rng.range([3., 5.])),
            "waterdrop" => Point::new(rng.range([-1., 1.]), rng.range([0., 1.])),
            "spark" => Point::new(rng.range([-2., 2.]), rng.range([-1., 3.])),
            "geiser" => Point::new(rng.range([-2., 2.]), rng.range([-1., 0.])),
            _ => Point::default(),
        };
        if let Some(r) = e.x_speed {
            velocity.x = rng.range(r);
        }
        if let Some(r) = e.y_speed {
            velocity.y = rng.range(r);
        }
        let frame = if e.source_args.get(7).is_some_and(|s| s.contains("UT.irand")) {
            rng.integer(e.frame_range)
        } else {
            rng.range(e.frame_range)
        }
        .max(0.) as usize;
        let x = if e
            .source_args
            .first()
            .is_some_and(|s| s.contains("UT.irand"))
        {
            rng.integer(e.x_range)
        } else {
            rng.range(e.x_range)
        };
        let y = if e.source_args.get(1).is_some_and(|s| s.contains("UT.irand")) {
            rng.integer(e.y_range)
        } else {
            rng.range(e.y_range)
        };
        Self {
            effect: e.effect.clone(),
            animation: if e.animation.is_empty() {
                "idle".into()
            } else {
                e.animation.clone()
            },
            pos: Point::new(x, y),
            mode: if e.kind == "effect" {
                "effect".into()
            } else {
                e.mode.clone()
            },
            velocity,
            frame: frame.max(1),
            render_frame: frame.saturating_sub(1),
            age: 0,
            hit_after: e.hit_test_after_ticks,
            hit_count: 0,
            hold: frame > 0 || matches!(e.mode.as_str(), "rain" | "waterdrop"),
            phase: [rng.range([0., 360.]), rng.range([0., 360.])],
            remove: false,
        }
    }
    fn step(
        &mut self,
        world: &World,
        player: Option<&sfh_core::Unit>,
        frames: usize,
        rng: &mut Random,
    ) -> Option<Point> {
        self.age += 1;
        let mut snow_splash = None;
        match self.mode.as_str() {
            "fairy" | "fish" => {
                self.phase[0] += if self.mode == "fish" { 0.4 } else { 1. };
                self.phase[1] += 2.;
                let vx = self.phase[0].to_radians().sin();
                self.pos.x += vx;
                self.pos.y -=
                    self.phase[1].to_radians().cos() * if self.mode == "fish" { 0.1 } else { 0.6 };
                self.render_frame = if self.mode == "fish" {
                    usize::from(vx <= 0.)
                } else {
                    self.frame - 1
                };
            }
            "rain" | "waterdrop" | "spark" | "geiser" => {
                self.pos.x += self.velocity.x;
                self.pos.y += self.velocity.y;
                self.velocity.y += 0.5;
                let collision = self.age >= self.hit_after
                    && (world.mask.sample(self.pos.x, self.pos.y)[3] == 255
                        || player.is_some_and(|u| {
                            let top = u.pos.y - rng.range([55., 70.]);
                            !u.dead
                                && self.pos.x >= u.pos.x - 20.
                                && self.pos.x <= u.pos.x + 20.
                                && self.pos.y >= top
                                && self.pos.y <= top + 50.
                        }));
                if self.hit_count == 0 && collision {
                    match self.mode.as_str() {
                        "spark" => {
                            self.velocity.x *= 3.;
                            self.pos.y -= self.velocity.y;
                            self.velocity.y *= -rng.range([0.2, 0.5]);
                        }
                        "geiser" => {
                            self.velocity.x *= 10.;
                            self.velocity.y = rng.range([-2., 2.]);
                        }
                        _ => {
                            self.pos.y -= self.velocity.y;
                            self.velocity.y = 0.;
                        }
                    }
                    self.hit_count = 1;
                }
                if self.mode == "geiser" && self.hit_count == 0 && self.velocity.y > 0. {
                    self.hit_count = 1;
                }
                if matches!(self.mode.as_str(), "rain" | "waterdrop") {
                    self.render_frame = self.frame - 1;
                    if self.hit_count > 0 {
                        self.frame += 1;
                        if self.frame >= frames {
                            self.remove = true;
                        }
                    }
                } else {
                    if self.hit_count > 0 {
                        self.hit_count += 1;
                    }
                    self.render_frame = if self.hit_count > 0 {
                        (self.hit_count / 10 + 1) as usize
                    } else {
                        0
                    };
                    if self.hit_count >= if self.mode == "geiser" { 15 } else { 20 } {
                        self.remove = true;
                    }
                }
            }
            "snow" => {
                self.pos.x += self.velocity.x;
                self.pos.y += self.velocity.y;
                self.render_frame = self.frame - 1;
                if self.age.is_multiple_of(3) && world.mask.sample(self.pos.x, self.pos.y)[3] == 255
                {
                    self.remove = true;
                    snow_splash = Some(self.pos);
                }
            }
            "move" => {
                self.pos.x += self.velocity.x;
                self.pos.y += self.velocity.y;
                self.render_frame = self.frame - 1;
                if self.frame >= frames {
                    self.remove = true;
                }
            }
            "effect" => {
                self.render_frame = self.frame - 1;
                if self.frame >= frames {
                    self.remove = true;
                }
            }
            _ => {
                self.render_frame = self.frame - 1;
            }
        }
        if !self.hold || self.mode == "effect" {
            self.frame = self.frame % frames.max(1) + 1;
        }
        // Source infinite fairy/fish loops are retained; transient off-map or
        // noncolliding weather receives a bounded lifetime to cap resources.
        if !matches!(self.mode.as_str(), "fairy" | "fish")
            && (self.age > 900
                || self.pos.y > world.mask.height as f64 + 300.
                || self.pos.x < -500.
                || self.pos.x > world.mask.width as f64 + 500.)
        {
            self.remove = true;
        }
        snow_splash
    }
}
pub(super) struct Ambient {
    emitters: HashMap<String, Vec<Emitter>>,
    pub particles: Vec<Particle>,
    key: String,
    last_tick: Option<u64>,
    source_tick: u64,
    rng: Random,
}
impl Ambient {
    pub fn load(root: &std::path::Path) -> Self {
        let catalog: Emitters = read_json(root.join("derived/scripts/map_particles.json"));
        Self {
            emitters: catalog
                .maps
                .into_iter()
                .map(|m| (m.id, m.emitters))
                .collect(),
            particles: Vec::new(),
            key: String::new(),
            last_tick: None,
            source_tick: 0,
            rng: Random(0x5f_13_53),
        }
    }
    pub fn clear(&mut self) {
        self.particles.clear();
        self.last_tick = None;
        self.key.clear();
    }
    fn spawn_emitter(&mut self, e: &Emitter, camera: Point) {
        if self.rng.unit() >= e.probability {
            return;
        }
        self.spawn_particles(e, camera);
    }
    fn spawn_particles(&mut self, e: &Emitter, camera: Point) {
        let reroll = e
            .source_conditions
            .iter()
            .any(|c| c.contains("i < UT.irand("));
        let limit = if reroll {
            e.burst_range[1] as usize
        } else {
            self.rng.integer(e.burst_range) as usize
        };
        for index in 0..limit {
            // Stats_MapParticles evaluates UT.irand in the while condition
            // again after every particle, rather than rolling one burst size.
            if reroll && index >= self.rng.integer(e.burst_range) as usize {
                break;
            }
            if self.particles.len() >= MAX_PARTICLES {
                break;
            }
            let p = Particle::spawn(e, &mut self.rng);
            let pad = if e.kind == "effect" { 80. } else { 300. };
            if e.force_spawn
                || (p.pos.x - camera.x > -pad
                    && p.pos.x - camera.x < 800. + pad
                    && p.pos.y - camera.y > -pad
                    && p.pos.y - camera.y < 600. + pad)
            {
                self.particles.push(p);
            }
        }
    }
    fn spawn_grouped(&mut self, e: &Emitter, camera: Point, gates: &mut HashMap<u32, bool>) {
        if let Some(group) = e.probability_group {
            let allowed = *gates
                .entry(group)
                .or_insert_with(|| self.rng.unit() < e.probability);
            if allowed {
                self.spawn_particles(e, camera);
            }
        } else {
            self.spawn_emitter(e, camera);
        }
    }
    /// Game.createEffect / createParticle from gameplay code (not map emitters).
    pub fn push(&mut self, effect: &str, animation: &str, pos: Point, mode: &str, velocity: Point) {
        if self.particles.len() >= MAX_PARTICLES {
            return;
        }
        self.particles.push(Particle {
            effect: effect.into(),
            animation: animation.into(),
            pos,
            mode: mode.into(),
            velocity,
            frame: 1,
            render_frame: 0,
            age: 0,
            hit_after: 0,
            hit_count: 0,
            hold: false,
            phase: [0.; 2],
            remove: false,
        });
    }
    pub fn advance(&mut self, game: &Match, map: &str, lengths: &HashMap<(String, String), usize>) {
        let key = format!("{map}|{}", game.match_id);
        let reset = self.key != key || self.last_tick.is_some_and(|t| game.world.tick < t);
        let emitters = self.emitters.get(map).cloned().unwrap_or_default();
        if reset || self.last_tick.is_none() {
            self.particles.clear();
            self.key = key;
            self.source_tick = 0;
            self.rng = Random(0x5f_13_53);
            let mut gates = HashMap::new();
            for e in emitters.iter().filter(|e| e.stage == "init") {
                self.spawn_grouped(e, game.camera, &mut gates);
            }
            self.last_tick = Some(game.world.tick.saturating_sub(1));
        }
        let steps = game
            .world
            .tick
            .saturating_sub(self.last_tick.unwrap_or(game.world.tick))
            .min(120);
        if game.paused {
            return;
        }
        for _ in 0..steps {
            self.source_tick += 1;
            self.particles.retain(|p| !p.remove);
            let tick = self.source_tick;
            let mut gates = HashMap::new();
            for e in emitters
                .iter()
                .filter(|e| e.stage == "tick" && tick.is_multiple_of(e.every_source_ticks.max(1)))
            {
                self.spawn_grouped(e, game.camera, &mut gates);
            }
            let mut splashes = Vec::new();
            for p in &mut self.particles {
                let count = lengths
                    .get(&(p.effect.clone(), p.animation.clone()))
                    .copied()
                    .unwrap_or(1);
                if let Some(pos) = p.step(
                    &game.world,
                    game.world.units.get(game.world.controlled_unit),
                    count,
                    &mut self.rng,
                ) {
                    splashes.push(pos);
                }
            }
            for pos in splashes {
                if self.particles.len() >= MAX_PARTICLES {
                    break;
                }
                self.particles.push(Particle {
                    effect: "snowSplash".into(),
                    animation: "idle".into(),
                    pos,
                    mode: "effect".into(),
                    velocity: Point::default(),
                    frame: 1,
                    render_frame: 0,
                    age: 0,
                    hit_after: 0,
                    hit_count: 0,
                    hold: false,
                    phase: [0.; 2],
                    remove: false,
                });
            }
        }
        self.last_tick = Some(game.world.tick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn catalog() -> Emitters {
        serde_json::from_str(include_str!(
            "../../../assets/derived/scripts/map_particles.json"
        ))
        .unwrap()
    }
    #[test]
    fn source_random_while_condition_is_rerolled_and_shared_if_gate_is_reused() {
        let data = catalog();
        let mut emitter = data
            .maps
            .iter()
            .find(|m| m.id == "junkyard")
            .unwrap()
            .emitters[0]
            .clone();
        emitter.probability = 1.;
        emitter.force_spawn = true;
        let mut state = Ambient {
            emitters: HashMap::new(),
            particles: vec![],
            key: String::new(),
            last_tick: None,
            source_tick: 0,
            rng: Random(12345),
        };
        let mut total = 0;
        for _ in 0..2000 {
            state.particles.clear();
            state.spawn_emitter(&emitter, Point::default());
            assert!((3..=10).contains(&state.particles.len()));
            total += state.particles.len();
        }
        // Re-evaluated UT.irand(3,10) has mean about 5.245; drawing just
        // once makes a uniform burst with mean 6.5.
        let mean = total as f64 / 2000.;
        assert!((5.0..5.5).contains(&mean), "{mean}");
        emitter.source_conditions.clear();
        emitter.burst_range = [1., 1.];
        emitter.probability = 0.5;
        emitter.probability_group = Some(1);
        let mut seen = [false; 2];
        for _ in 0..100 {
            state.particles.clear();
            let mut gates = HashMap::new();
            state.spawn_grouped(&emitter, Point::default(), &mut gates);
            state.spawn_grouped(&emitter, Point::default(), &mut gates);
            assert!(state.particles.is_empty() || state.particles.len() == 2);
            seen[usize::from(!state.particles.is_empty())] = true;
        }
        assert_eq!(seen, [true, true]);
    }

    #[test]
    fn all_source_emitters_deserialize_with_held_frames_not_scale() {
        let data = catalog();
        assert_eq!(
            data.maps.iter().map(|m| m.emitters.len()).sum::<usize>(),
            53
        );
        let snow = &data
            .maps
            .iter()
            .find(|m| m.id == "factory")
            .unwrap()
            .emitters[0];
        assert_eq!(snow.frame_range, [1., 3.]);
        assert_eq!(snow.probability, 0.3);
        let p = Particle::spawn(snow, &mut Random(1));
        assert!(p.hold);
        assert!((1..=3).contains(&p.frame));
        assert!((3. ..=5.).contains(&p.velocity.y));
    }
    #[test]
    fn rain_respects_source_hittest_delay_and_splash_frames() {
        let data = catalog();
        let e = &data
            .maps
            .iter()
            .find(|m| m.id == "street")
            .unwrap()
            .emitters[0];
        let mut p = Particle::spawn(e, &mut Random(1));
        p.pos = Point::new(5., 0.);
        p.velocity = Point::new(0., 0.);
        let world = World::new(
            sfh_core::CollisionMask::new(20, 20, vec![255; 20 * 20 * 4]),
            vec![Point::new(5., 5.)],
            vec![],
        );
        let mut rng = Random(1);
        for _ in 0..4 {
            p.step(&world, None, 7, &mut rng);
            assert_eq!(p.hit_count, 0);
            assert_eq!(p.render_frame, 0);
        }
        p.step(&world, None, 7, &mut rng);
        assert_eq!(p.hit_count, 1);
        assert_eq!(p.frame, 2);
        p.step(&world, None, 7, &mut rng);
        assert_eq!(p.render_frame, 1);
    }
    #[test]
    fn source_move_particles_finish_full_animation() {
        let data = catalog();
        let e = &data
            .maps
            .iter()
            .find(|m| m.id == "canyon")
            .unwrap()
            .emitters[0];
        let mut p = Particle::spawn(e, &mut Random(1));
        p.pos = Point::new(100., 100.);
        let world = World::new(
            sfh_core::CollisionMask::new(500, 500, vec![0; 500 * 500 * 4]),
            vec![Point::new(5., 5.)],
            vec![],
        );
        let mut rng = Random(1);
        for _ in 0..2 {
            p.step(&world, None, 3, &mut rng);
            assert!(!p.remove);
        }
        p.step(&world, None, 3, &mut rng);
        assert!(p.remove);
        assert_eq!(p.render_frame, 2);
    }
    #[test]
    fn environment_population_is_bounded_and_rain_positions_are_source_integers() {
        let data = catalog();
        let e = data
            .maps
            .iter()
            .find(|m| m.id == "street")
            .unwrap()
            .emitters[0]
            .clone();
        let mut state = Ambient {
            emitters: HashMap::new(),
            particles: vec![],
            key: String::new(),
            last_tick: None,
            source_tick: 0,
            rng: Random(1),
        };
        for _ in 0..MAX_PARTICLES * 4 {
            state.spawn_emitter(&e, Point::new(500., 100.));
        }
        assert_eq!(state.particles.len(), MAX_PARTICLES);
        assert!(
            state
                .particles
                .iter()
                .all(|p| p.pos.x.fract() == 0. && p.pos.y.fract() == 0.)
        );
    }
    #[test]
    fn fish_direction_selects_only_the_source_fish_animation() {
        let data = catalog();
        let e = data
            .maps
            .iter()
            .find(|m| m.id == "temple")
            .unwrap()
            .emitters
            .iter()
            .find(|e| e.mode == "fish")
            .unwrap();
        let mut p = Particle::spawn(e, &mut Random(1));
        let world = World::new(
            sfh_core::CollisionMask::new(3000, 1500, vec![0; 3000 * 1500 * 4]),
            vec![Point::new(5., 5.)],
            vec![],
        );
        p.phase = [90., 0.];
        p.step(&world, None, 2, &mut Random(1));
        assert_eq!(p.render_frame, 0);
        p.phase = [270., 0.];
        p.step(&world, None, 2, &mut Random(1));
        assert_eq!(p.render_frame, 1);
    }
}
