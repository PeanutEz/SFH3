//! Controller branches translated from AI.as: setDiffStats, waypoint routing
//! and EnterFrame.
use super::*;

#[derive(Clone, Debug, Default)]
pub(super) struct BotState {
    target_timer: u32,
    target_event: u32,
    pub(super) wait: u32,
    nowait: u32,
    pub(super) crouch: u32,
    nocrouch: u32,
    /// AI.curWp; AI.nextWp is Unit::nav.
    pub(super) current: Option<usize>,
    /// AI.path is a string: leading '@' signs count random waypoints to visit
    /// before the next flag run, otherwise it lists the waypoints to follow.
    pub(super) roam: u8,
    pub(super) route: Vec<usize>,
    pub(super) turret_target: Option<(usize, Vec2)>,
}

impl BotState {
    /// AI's constructor: path = "@@".
    pub(super) fn new() -> Self {
        Self {
            roam: 2,
            ..Self::default()
        }
    }
}

#[cfg(test)]
impl BotState {
    /// Keep the current target: the next scan is several ticks away.
    pub(super) fn skip_scan(&mut self) {
        self.target_event = 12;
        self.target_timer = 0;
    }
}

// UT.inBox normalizes negative dimensions and excludes the rectangle edges.
fn source_box(pos: Vec2, origin: Vec2, size: Vec2) -> bool {
    pos.x > origin.x.min(origin.x + size.x)
        && pos.x < origin.x.max(origin.x + size.x)
        && pos.y > origin.y.min(origin.y + size.y)
        && pos.y < origin.y.max(origin.y + size.y)
}

impl World {
    /// NodeSpawn.id is an explicit waypoint binding; spatial proximity is not
    /// a substitute when several floors share the same spawn column.
    pub fn set_spawn_waypoints(&mut self, bindings: Vec<(Vec2, String)>) {
        self.spawn_waypoints = bindings;
        let nodes: Vec<_> = self
            .units
            .iter()
            .map(|unit| self.spawn_waypoint(unit.pos))
            .collect();
        for (unit, node) in self.units.iter_mut().zip(nodes) {
            if node.is_some() {
                unit.nav = node;
                unit.nav_ticks = 0;
            }
        }
    }

    pub(super) fn spawn_waypoint(&self, pos: Vec2) -> Option<usize> {
        self.spawn_waypoints
            .iter()
            // Unit.respawn places x at node.x + rand(-5, 5).
            .find(|(spawn, _)| (spawn.x - pos.x).abs() <= 5. && spawn.y == pos.y)
            .and_then(|(_, id)| self.waypoints.iter().position(|node| &node.id == id))
    }

    fn bot_turret_target(&self, index: usize) -> Option<&Turret> {
        let (owner, pos) = self.units[index].ai.turret_target?;
        self.turrets.iter().find(|turret| {
            turret.owner == owner
                && turret.pos == pos
                && turret.health > 0.
                && turret.ticks > 0
                && !self.units[owner].dead
        })
    }
    fn connections(&self, node: usize) -> Vec<usize> {
        self.waypoints[node]
            .connections
            .iter()
            .filter_map(|id| self.waypoints.iter().position(|node| &node.id == id))
            .collect()
    }

    /// AI.pathFind: the `count` shortest simple paths, by pixel distance.
    /// The source lists every simple path and sorts them. Extending only the
    /// partial path with the lowest possible total finds the same ones.
    pub(super) fn bot_paths(&self, start: usize, end: usize, count: usize) -> Vec<Vec<usize>> {
        if start == end {
            // searchNode never returns to curWp, so the source finds nothing.
            return vec![];
        }
        let graph: Vec<_> = (0..self.waypoints.len())
            .map(|node| self.connections(node))
            .collect();
        let length = |a: usize, b: usize| self.waypoints[a].pos.distance(self.waypoints[b].pos);
        // Shortest remaining distance to `end`, ignoring visited nodes.
        let mut remaining = vec![f64::INFINITY; graph.len()];
        remaining[end] = 0.;
        let mut changed = true;
        while changed {
            changed = false;
            for (node, connections) in graph.iter().enumerate() {
                for &next in connections {
                    let distance = length(node, next) + remaining[next];
                    if distance < remaining[node] {
                        remaining[node] = distance;
                        changed = true;
                    }
                }
            }
        }
        let mut frontier = vec![(remaining[start], 0., vec![start])];
        let mut paths = vec![];
        while paths.len() < count {
            let Some(best) = (0..frontier.len())
                .filter(|&i| frontier[i].0.is_finite())
                .min_by(|&a, &b| frontier[a].0.total_cmp(&frontier[b].0))
            else {
                break;
            };
            let (_, distance, path) = frontier.swap_remove(best);
            let node = path[path.len() - 1];
            if node == end {
                paths.push(path);
                continue;
            }
            for &next in &graph[node] {
                if !path.contains(&next) {
                    let distance = distance + length(node, next);
                    let mut path = path.clone();
                    path.push(next);
                    frontier.push((distance + remaining[next], distance, path));
                }
            }
        }
        paths
    }

    /// AI.getNextWaypoint(_wp, true): spawns and the smoke streak.
    pub(super) fn enter_waypoint(&mut self, index: usize, node: Option<usize>) {
        let unit = &mut self.units[index];
        unit.nav_ticks = 0;
        unit.ai.current = unit.nav.or(unit.ai.current);
        unit.nav = node;
    }

    fn random_connection(&mut self, node: usize) -> Option<usize> {
        let connections = self.connections(node);
        if connections.is_empty() {
            return None;
        }
        Some(connections[self.bot_integer(0, connections.len() as u32 - 1) as usize])
    }

    /// AI.getNextWaypoint(): the bot stands within 30px of nextWp.
    pub(super) fn next_waypoint(&mut self, index: usize) {
        self.units[index].nav_ticks = 0;
        let Some(here) = self.units[index].nav else {
            return;
        };
        let height = (self.units[index].pos.y - self.waypoints[here].pos.y).abs();
        if !self.units[index].grounded && height > 30. {
            return;
        }
        self.units[index].ai.current = Some(here);
        let state = &self.units[index].ai;
        if self.config.mode == GameMode::CaptureTheFlag && state.roam == 0 && state.route.is_empty()
        {
            self.plan_flag_run(index, here);
        }
        if height > 50. {
            self.closest_waypoint(index);
        } else if height < 50. {
            let state = &mut self.units[index].ai;
            if state.route.is_empty() {
                state.roam = state.roam.saturating_sub(1);
                let next = self.random_connection(here);
                self.units[index].nav = next.or(Some(here));
            } else {
                let next = state.route.remove(0);
                if state.route.is_empty() {
                    state.roam = 1;
                }
                self.units[index].nav = Some(next);
            }
        }
    }

    /// AI.shrugUppityHose: carriers head home; the others go for an enemy
    /// flag nobody holds, 30% of the time.
    fn plan_flag_run(&mut self, index: usize, here: usize) {
        let team = self.units[index].team;
        let goal = if self.flags.iter().any(|f| f.carrier == Some(index)) {
            team
        } else {
            let run = self.random() < 0.3;
            let free = |f: &Flag| f.team != team && f.carrier.is_none();
            if !run || !self.flags.iter().any(free) {
                return;
            }
            1 - team.min(1)
        };
        let Some(end) = self.flag_waypoint(goal) else {
            return;
        };
        let mut paths = self.bot_paths(here, end, 6);
        if !paths.is_empty() {
            let pick = self.bot_integer(0, paths.len() as u32 - 1) as usize;
            self.units[index].ai.route = paths.swap_remove(pick).split_off(1);
        }
    }

    /// NodeCtfFlag.id names the waypoint the source routes to.
    pub(super) fn flag_waypoint(&self, team: usize) -> Option<usize> {
        if let Some(ids) = &self.flag_waypoints {
            let id = &ids[if self.ctf_flip { 1 - team } else { team }];
            return self.waypoints.iter().position(|node| &node.id == id);
        }
        let home = self.flags.iter().find(|f| f.team == team)?.home;
        self.nearest_waypoint(home)
    }

    /// AI.getClosestWp: the nearest column on this floor, otherwise a random
    /// connection of curWp.
    pub(super) fn closest_waypoint(&mut self, index: usize) {
        let unit = &mut self.units[index];
        unit.nav_ticks = 0;
        unit.ai.roam = 1;
        unit.ai.route.clear();
        let (pos, current) = (unit.pos, unit.ai.current);
        let same_floor = self
            .waypoints
            .iter()
            .enumerate()
            .filter(|(_, node)| (pos.y - node.pos.y).abs() < 100.)
            .min_by(|(_, a), (_, b)| (pos.x - a.pos.x).abs().total_cmp(&(pos.x - b.pos.x).abs()))
            .map(|(node, _)| node);
        self.units[index].nav = same_floor
            .or_else(|| current.and_then(|node| self.random_connection(node)))
            // The source always has a curWp here; bare test worlds may not.
            .or_else(|| self.nearest_waypoint(pos));
    }

    /// AI.EnterFrame counts the waypoint timer before its frozen check.
    pub(super) fn bot_waypoint_timer(&mut self, index: usize) {
        let unit = &mut self.units[index];
        if unit.grounded && unit.ai.wait == 0 && unit.ai.crouch == 0 {
            unit.nav_ticks += 1;
        }
        if self.units[index].nav_ticks >= 120 || self.units[index].nav.is_none() {
            self.closest_waypoint(index);
        }
    }

    /// Choose the waypoint and the direction keys. bot_posture drops the keys
    /// again while the bot waits.
    fn bot_navigate(&mut self, index: usize, input: &mut Input) {
        self.bot_waypoint_timer(index);
        let unit = &self.units[index];
        let offset = match unit.nav {
            Some(node) => self.waypoints[node].pos.x - unit.pos.x,
            // No waypoint graph at all: keep walking.
            None if unit.facing_left => -100.,
            None => 100.,
        };
        if offset.abs() < 30. {
            self.next_waypoint(index);
        } else {
            input.right = offset > 0.;
            input.left = offset < 0.;
        }
    }

    fn bot_integer(&mut self, min: u32, max: u32) -> u32 {
        min + (self.random() * (max - min + 1) as f64) as u32
    }

    /// AI.setDiffStats aimRange.
    pub(super) fn bot_aim_range(&self, index: usize) -> f64 {
        let unit = &self.units[index];
        let range = 400. + (unit.hero.stats().aim - 1.) / 8. * 250.;
        if unit.ai_long_view {
            range * 1.3
        } else {
            range
        }
    }

    fn update_bot_target(&mut self, index: usize) {
        if self.units[index].ai.turret_target.is_some() && self.bot_turret_target(index).is_none() {
            self.units[index].ai.turret_target = None;
        }
        if self.units[index].ai.target_event == 0 {
            self.units[index].ai.target_event = self.bot_integer(1, 12);
        }
        let state = &mut self.units[index].ai;
        state.target_timer += 1;
        if state.target_timer > 12 {
            state.target_timer = 0;
        }
        if state.target_timer != state.target_event {
            return;
        }
        let unit = &self.units[index];
        let gun = unit.gun_stats();
        let aim_range = self.bot_aim_range(index);
        // AI.as filters visibility before sorting, so a closer enemy behind a
        // wall cannot hide a farther enemy in plain sight from the controller.
        let target = self
            .units
            .iter()
            .enumerate()
            .filter(|(other, candidate)| {
                if candidate.dead
                    || candidate.spawn_ticks > 0
                    || !self.enemies(index, *other)
                    || self.is_stealthed(*other, index)
                {
                    return false;
                }
                let mut loudness = 100.;
                if candidate.hero.has("detect1") {
                    loudness *= 0.7;
                }
                if candidate.hero.has("detect0") {
                    loudness *= 1.5;
                }
                let detection = (aim_range - 100.
                    + loudness
                    + if candidate.status.tag > 0 { 150. } else { 0. }
                    + candidate.gun_stats().loudness)
                    .max(100.);
                let distance = unit.pos.distance(candidate.pos);
                if distance >= gun.range.min(detection) {
                    return false;
                }
                if unit.status.wallhack > 0 {
                    return true;
                }
                let direction = Vec2::new(
                    (candidate.pos.x - unit.pos.x) / distance.max(1.),
                    (candidate.pos.y - unit.pos.y) / distance.max(1.),
                );
                let mut d = 0.;
                while d < distance {
                    let point =
                        Vec2::new(unit.pos.x + direction.x * d, unit.pos.y + direction.y * d);
                    if self
                        .mask
                        .solid(point.x, point.y - if unit.crouching { 20. } else { 50. })
                    {
                        return false;
                    }
                    d += 20.;
                }
                true
            })
            .min_by(|(_, a), (_, b)| {
                unit.pos
                    .distance(a.pos)
                    .total_cmp(&unit.pos.distance(b.pos))
            })
            .map(|(other, _)| other);
        let turret_target = if target.is_none() {
            // AI.as deliberately keeps the last visible shootable killstreak,
            // rather than sorting this fallback by distance like unit targets.
            self.turrets
                .iter()
                .rfind(|turret| {
                    if turret.health <= 0.
                        || turret.ticks == 0
                        || !self.enemies(index, turret.owner)
                    {
                        return false;
                    }
                    let distance = unit.pos.distance(turret.pos);
                    if distance >= gun.range.min(aim_range) {
                        return false;
                    }
                    let mut d = 0.;
                    while d < distance {
                        let ratio = d / distance.max(1.);
                        let point = Vec2::new(
                            unit.pos.x + (turret.pos.x - unit.pos.x) * ratio,
                            unit.pos.y + (turret.pos.y - unit.pos.y) * ratio,
                        );
                        if self
                            .mask
                            .solid(point.x, point.y - if unit.crouching { 20. } else { 50. })
                        {
                            return false;
                        }
                        d += 20.;
                    }
                    true
                })
                .map(|turret| (turret.owner, turret.pos))
        } else {
            None
        };
        self.units[index].target = target;
        self.units[index].ai.turret_target = turret_target;
    }

    fn bot_posture(&mut self, index: usize, input: &mut Input) {
        let previous_wait = self.units[index].ai.wait;
        let unit = &self.units[index];
        let pos = unit.pos;
        let mobile = unit.hero.stats().mobility;
        let wait_mod = 0.8 + (mobile - 1.) / 8. * -0.6;
        let target = unit.target.is_some() || unit.ai.turret_target.is_some();
        let wait_chance = if target {
            0.07 + (mobile - 1.) / 8. * -0.05
        } else {
            0.04 + (mobile - 1.) / 8. * -0.039
        };
        let crouch_chance = if target {
            0.1 + (mobile - 1.) / 8. * -0.07
        } else {
            0.
        };
        if unit.hero.dont_stop || unit.surface_dont_stop {
            self.units[index].ai.wait = 0;
            self.units[index].ai.crouch = 0;
        }
        let unit = &self.units[index];
        let objective_wait = match self.config.mode {
            GameMode::Domination => self.holdpoints.iter().any(|point| {
                pos.x > point.pos.x - 120.
                    && pos.x < point.pos.x + 120.
                    && pos.y > point.pos.y - 150.
                    && pos.y < point.pos.y + 50.
                    // AI.as:353 compares a MovieClip with -50 (always false),
                    // so bots only pause inside points they do not own.
                    && point.owner != Some(unit.team)
            }),
            GameMode::CaptureTheFlag => self.flags.iter().any(|flag| {
                flag.team == unit.team
                    && flag.carrier.is_none()
                    && !self.flags.iter().any(|flag| flag.carrier == Some(index))
                    && pos.x > flag.home.x - 100.
                    && pos.x < flag.home.x + 100.
                    && pos.y > flag.home.y - 40.
                    && pos.y < flag.home.y + 60.
            }),
            _ => false,
        };
        if objective_wait && unit.ai.wait == 0 && unit.ai.nowait == 0 {
            let wait = self.bot_integer(1, 8) * 30;
            if self.random() < 0.5 {
                self.units[index].ai.wait = wait;
            } else {
                self.units[index].ai.crouch = wait;
            }
            self.units[index].ai.nowait = if self.config.mode == GameMode::CaptureTheFlag {
                self.units[index].ai.wait + self.bot_integer(1, 3) * 30
            } else {
                0
            };
        }
        let unit = &self.units[index];
        if unit.ai.wait == 0 && unit.ai.nowait == 0 && unit.grounded && self.random() < wait_chance
        {
            let wait = (self.bot_integer(1, 3) as f64 * wait_mod * 30.).max(0.) as u32;
            let nowait = wait + (self.bot_integer(2, 4) as f64 * wait_mod * 30.).max(0.) as u32;
            self.units[index].ai.nowait = nowait;
            self.units[index].ai.wait = if self.flags.iter().any(|flag| flag.carrier == Some(index))
            {
                (wait as f64 * 0.2) as u32
            } else {
                wait
            };
        }
        let unit = &self.units[index];
        if unit.ai.crouch == 0 && unit.ai.nocrouch == 0 && self.random() < crouch_chance {
            let crouch = (self.bot_integer(2, 4) as f64 * wait_mod * 30.).max(0.) as u32;
            self.units[index].ai.crouch = crouch;
            self.units[index].ai.nocrouch = crouch + self.bot_integer(0, 2) * 30;
        }
        let unit = &mut self.units[index];
        // Movement keys were computed from the previous wait value in AI.as.
        if previous_wait > 0 && !(unit.hero.dont_stop || unit.surface_dont_stop) {
            input.left = false;
            input.right = false;
        }
        unit.ai.wait = unit.ai.wait.saturating_sub(1);
        unit.ai.nowait = unit.ai.nowait.saturating_sub(1);
        if unit.hero.dont_stop || unit.surface_dont_stop {
            unit.ai.wait = 0;
            unit.ai.crouch = 0;
        }
        if (input.left && self.mask.solid(pos.x - 19., pos.y - 20.))
            || (input.right && self.mask.solid(pos.x + 19., pos.y - 20.))
        {
            unit.ai.crouch = 0;
        }
        input.crouch = unit.ai.crouch > 0;
        unit.ai.crouch = unit.ai.crouch.saturating_sub(1);
        unit.ai.nocrouch = unit.ai.nocrouch.saturating_sub(1);
    }

    fn bot_actions(&mut self, index: usize, input: &mut Input) {
        let mut box_index = 0;
        // A forced waypoint replaces nextWp while the loop is still running.
        while let Some((node, action)) = self.units[index].nav.and_then(|node| {
            let action = self.waypoints[node].actions.get(box_index)?;
            Some((node, action.clone()))
        }) {
            box_index += 1;
            let unit = &self.units[index];
            if !source_box(unit.pos, action.pos, action.size) {
                continue;
            }
            input.crouch = false;
            let forced = match action.action.as_str() {
                "j" => {
                    // Unit.as:753: capturing while inside a point another team owns.
                    let capturing = self.config.mode == GameMode::Domination
                        && self.holdpoints.iter().any(|point| {
                            point.owner != Some(unit.team)
                                && (unit.pos.x - point.pos.x).abs() < 120.
                                && (unit.pos.y - point.pos.y).abs() < 100.
                        });
                    if !capturing {
                        input.jump = unit.grounded;
                        self.units[index].ai.wait = 0;
                        self.units[index].ai.nowait = 30;
                    }
                    continue;
                }
                "c" => {
                    input.crouch = true;
                    continue;
                }
                id @ ("fc" | "fp" | "fd") => id[1..].to_owned(),
                "fx" if !matches!(self.waypoints[node].id.as_str(), "m" | "l") => {
                    if self.random() < 0.5 { "m" } else { "l" }.to_owned()
                }
                _ => continue,
            };
            if let Some(node) = self.waypoints.iter().position(|node| node.id == forced) {
                self.enter_waypoint(index, Some(node));
            }
        }
    }
    /// During the countdown and spawn protection the source still runs the
    /// controller; Movement.EnterFrame only clears its keys.
    pub(super) fn bot_intro_aim(&mut self, index: usize) -> Vec2 {
        self.bot_navigate(index, &mut Input::default());
        self.update_bot_target(index);
        let unit = &self.units[index];
        if let Some(target) = unit.target.map(|i| &self.units[i]) {
            Vec2::new(
                target.pos.x,
                target.pos.y - if target.crouching { 20. } else { 40. },
            )
        } else {
            Vec2::new(
                unit.pos.x + if unit.facing_left { -50. } else { 50. } + unit.vel.x * 10.,
                unit.pos.y - 40. + unit.vel.y * 8.,
            )
        }
    }

    pub(super) fn bot_input(&mut self, index: usize) -> Input {
        let unit = &self.units[index];
        let mut input = Input {
            aim: unit.aim,
            ..Input::default()
        };
        if unit.dead || unit.spawn_ticks > 0 || unit.status.frozen > 0 {
            return input;
        }
        let pos = unit.pos;
        self.bot_navigate(index, &mut input);
        self.bot_posture(index, &mut input);
        self.update_bot_target(index);
        let target = self.units[index].target;
        let target_foot = target
            .map(|target| self.units[target].pos)
            .or_else(|| self.bot_turret_target(index).map(|turret| turret.pos));
        let target_pos = target
            .map(|target| {
                let other = &self.units[target];
                // AI.as:547-548 follows the ragdoll until the next scan.
                if let Some(torso) = other.corpse.filter(|_| other.dead) {
                    return Vec2::new(torso.x, torso.y + 10.);
                }
                Vec2::new(
                    other.pos.x,
                    other.pos.y - if other.crouching { 20. } else { 40. },
                )
            })
            .or_else(|| {
                self.bot_turret_target(index)
                    .map(|turret| Vec2::new(turret.pos.x, turret.pos.y - 40.))
            });
        if let Some(target_pos) = target_pos {
            input.aim = target_pos;
            let gun = self.units[index].gun_stats();
            let aggression = self.units[index].hero.stats().aggression;
            let shot_chance = if gun.family == 9 {
                1.
            } else {
                (0.06 + gun.rps * 0.006) * (1. + (aggression - 1.) / 8. * 3.)
            };
            input.fire = self.random() < shot_chance;
        } else {
            let unit = &self.units[index];
            input.aim = Vec2::new(
                pos.x + if unit.facing_left { -50. } else { 50. } + unit.vel.x * 10.,
                pos.y - 40. + unit.vel.y * 8.,
            );
        }
        input.skill = self.units[index].streak_ready();
        let secondary = self.units[index].loadout[1];
        if secondary.is_melee() && self.units[index].cooldown == 0 {
            let range = secondary
                .stats(
                    self.units[index].hero.secondary_level,
                    self.units[index].hero.secondary_rarity,
                    self.units[index].hero.secondary_upgrades,
                )
                .range
                + 30.;
            let use_secondary = target_foot.is_some_and(|target| pos.distance(target) < range);
            input.switch_weapon = self.units[index].weapon_slot != usize::from(use_secondary);
        }
        if self.units[index].ammo == 0 {
            input.reload = true;
            // Guns.checkReload swaps an exhausted bot weapon before reload.
            if self.units[index].spare_ammo == 0
                && !self.units[index].gun_stats().infinite_spare
                && !self.units[index].loadout[self.units[index].weapon_slot].is_melee()
            {
                input.switch_weapon = true;
            }
        }
        self.bot_actions(index, &mut input);
        input
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arena() -> World {
        let mut world = World::new(
            CollisionMask::new(1200, 400, vec![0; 1200 * 400 * 4]),
            vec![Vec2::new(100., 299.), Vec2::new(400., 299.)],
            vec![],
        );
        world.configure(MatchConfig {
            team_size: 1,
            enemy_team_size: 1,
            ..Default::default()
        });
        for unit in &mut world.units {
            unit.spawn_ticks = 0;
            unit.grounded = true;
            unit.hero.dont_stop = true;
        }
        world.units[0].ai.target_event = 1;
        world
    }
    fn node(id: &str, x: f64, y: f64, connections: &[&str]) -> Waypoint {
        Waypoint {
            id: id.into(),
            pos: Vec2::new(x, y),
            connections: connections.iter().map(|id| (*id).into()).collect(),
            ..Default::default()
        }
    }
    #[test]
    fn visible_farther_enemy_is_acquired_instead_of_occluded_nearest_enemy() {
        let mut world = arena();
        world.units[0].pos = Vec2::new(500., 299.);
        world.units[1].pos = Vec2::new(700., 299.);
        let mut visible = Unit::new(Vec2::new(100., 299.), 1);
        visible.spawn_ticks = 0;
        world.units.push(visible);
        for y in 200..300 {
            let offset = (y * 1200 + 640) * 4;
            world.mask.pixels[offset..offset + 4].copy_from_slice(&[102, 102, 102, 255]);
        }
        world.update_bot_target(0);
        assert_eq!(world.units[0].target, Some(2));
        world.units[0].status.wallhack = 10;
        for _ in 0..13 {
            world.update_bot_target(0);
        }
        assert_eq!(world.units[0].target, Some(1));
    }
    #[test]
    fn target_search_repeats_after_thirteen_ticks_and_retains_focus_between_searches() {
        let mut world = arena();
        world.update_bot_target(0);
        assert_eq!(world.units[0].target, Some(1));
        world.units[1].spawn_ticks = 20;
        for _ in 0..12 {
            world.update_bot_target(0);
        }
        assert_eq!(world.units[0].target, Some(1));
        world.update_bot_target(0);
        assert_eq!(world.units[0].target, None);
    }
    #[test]
    fn tag_extends_detection_but_cannot_exceed_active_weapon_range() {
        let mut world = arena();
        world.units[1].pos.x = 650.;
        world.update_bot_target(0);
        assert_eq!(world.units[0].target, None);
        world.units[1].status.tag = 30;
        for _ in 0..13 {
            world.update_bot_target(0);
        }
        assert_eq!(world.units[0].target, Some(1));
        world.units[0].loadout[0] = WeaponId::Katana;
        for _ in 0..13 {
            world.update_bot_target(0);
        }
        assert_eq!(world.units[0].target, None);
    }
    #[test]
    fn bot_roams_connections_without_enemies_and_rejoins_its_own_floor() {
        let mut world = arena();
        world.units.truncate(1);
        world.waypoints = vec![
            node("a", 100., 299., &["b"]),
            node("b", 400., 299., &["a"]),
            node("overhead", 101., 100., &["b"]),
        ];
        // The first tick finds node "a" on this floor and arrives there.
        world.bot_input(0);
        assert_eq!(world.units[0].nav, Some(1));
        assert!(world.bot_input(0).right);
        assert_eq!(world.units[0].target, None);
    }
    #[test]
    fn family_nine_beam_fires_every_target_tick_and_melee_swaps_only_in_range() {
        let mut world = arena();
        world.units[0].loadout = [WeaponId::FlameThrower, WeaponId::Katana];
        world.units[1].pos.x = 150.;
        assert!(world.bot_input(0).fire);
        assert!(world.bot_input(0).switch_weapon);
        world.units[0].cooldown = 1;
        assert!(!world.bot_input(0).switch_weapon);
        world.units[0].cooldown = 0;
        world.units[0].weapon_slot = 1;
        world.units[1].pos.x = 700.;
        assert!(world.bot_input(0).switch_weapon);
    }
    #[test]
    fn jump_action_clears_crouch_and_redirect_action_forces_named_node() {
        let mut world = arena();
        world.waypoints = vec![node("a", 300., 299., &["c"]), node("c", 500., 299., &[])];
        world.units[0].nav = Some(0);
        let action = WaypointAction {
            pos: Vec2::new(0., 200.),
            size: Vec2::new(200., 150.),
            action: "j".into(),
        };
        world.waypoints[0].actions.push(action.clone());
        let mut input = Input {
            crouch: true,
            ..Default::default()
        };
        world.bot_actions(0, &mut input);
        assert!(input.jump && !input.crouch);
        world.waypoints[0].actions[0].action = "fc".into();
        world.bot_actions(0, &mut input);
        assert_eq!(world.units[0].nav, Some(1));
    }
    #[test]
    fn dont_stop_overrides_wait_movement_and_crouch_timers() {
        let mut world = arena();
        world.units[0].ai.wait = 20;
        world.units[0].ai.crouch = 20;
        let input = world.bot_input(0);
        assert!(input.right && !input.crouch);
        assert_eq!(world.units[0].ai.wait, 0);
        assert_eq!(world.units[0].ai.crouch, 0);
    }
    #[test]
    fn path_ranking_uses_pixel_distance_and_keeps_more_than_shortest_hop_route() {
        let mut world = arena();
        world.waypoints = vec![
            node("a", 100., 100., &["b", "c"]),
            node("b", 100., 1000., &["e"]),
            node("c", 200., 100., &["d"]),
            node("d", 300., 100., &["e"]),
            node("e", 400., 100., &[]),
        ];
        let paths = world.bot_paths(0, 4, 6);
        assert_eq!(paths, vec![vec![0, 2, 3, 4], vec![0, 1, 4]]);
    }
    #[test]
    fn source_action_boxes_exclude_edges_and_normalize_negative_dimensions() {
        assert!(!source_box(
            Vec2::new(100., 50.),
            Vec2::new(100., 0.),
            Vec2::new(100., 100.)
        ));
        assert!(!source_box(
            Vec2::new(150., 100.),
            Vec2::new(100., 0.),
            Vec2::new(100., 100.)
        ));
        assert!(source_box(
            Vec2::new(150., 50.),
            Vec2::new(200., 100.),
            Vec2::new(-100., -100.)
        ));
    }
    #[test]
    fn explicit_spawn_waypoint_binding_survives_reset_and_respawn() {
        let mut world = arena();
        world.waypoints = vec![
            node("nearby", 100., 299., &[]),
            node("source", 800., 100., &[]),
        ];
        world.set_spawn_waypoints(vec![
            (Vec2::new(100., 299.), "source".into()),
            (Vec2::new(400., 299.), "source".into()),
        ]);
        assert_eq!(world.units[0].nav, Some(1));
        world.reset();
        assert_eq!(world.units[0].nav, Some(1));
        world.respawn(0);
        assert_eq!(world.units[0].nav, Some(1));
    }
    #[test]
    fn no_unit_target_uses_last_visible_enemy_turret_and_survives_vector_compaction() {
        let mut world = arena();
        let mut third = world.units[1].clone();
        third.pos.x = 300.;
        world.units.push(third);
        for owner in [1, 2] {
            world.units[owner].hero.streak = Some("dualtur".into());
            world.units[owner].streak_charge = 99.;
            assert!(world.activate_skill(owner));
            world.units[owner].spawn_ticks = 10;
        }
        world.update_bot_target(0);
        assert_eq!(world.units[0].target, None);
        assert_eq!(
            world.bot_turret_target(0).map(|turret| turret.owner),
            Some(2)
        );
        world.turrets.remove(0);
        assert_eq!(
            world.bot_turret_target(0).map(|turret| turret.owner),
            Some(2)
        );
        let input = world.bot_input(0);
        assert_eq!(input.aim, Vec2::new(300., 259.));
        world.turrets.clear();
        world.update_bot_target(0);
        assert_eq!(world.units[0].ai.turret_target, None);
    }
    #[test]
    fn blocked_bot_jump_retries_without_human_keyboard_release() {
        let mut world = arena();
        world.units.truncate(1);
        for y in 300..400 {
            for x in 0..1200 {
                let offset = (y * 1200 + x) * 4;
                world.mask.pixels[offset..offset + 4].copy_from_slice(&[102, 102, 102, 255]);
            }
        }
        world.waypoints = vec![node("a", 100., 200., &[])];
        world.waypoints[0].actions.push(WaypointAction {
            pos: Vec2::new(0., 0.),
            size: Vec2::new(1200., 400.),
            action: "j".into(),
        });
        world.units[0].nav = Some(0);
        // This is the grounded state reached after a ceiling prevents the
        // first jump. Source doJump must retry even though DOWN/UP never changed.
        world.units[0].jump_latch = true;
        world.step_bots();
        assert!(world.units[0].vel.y < 0. && !world.units[0].grounded);
        assert!(
            !world.bot_controlled_tick,
            "bot mode must not leak into subsequent human ticks"
        );
    }
}
