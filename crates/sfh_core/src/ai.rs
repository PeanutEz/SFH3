//! Controller branches translated from AI.as: setDiffStats and EnterFrame.
//! Objective graph routing still uses the native port's local-approach recovery.
use super::*;

#[derive(Clone, Debug, Default)]
pub(super) struct BotState {
    target_timer: u32,
    target_event: u32,
    wait: u32,
    nowait: u32,
    crouch: u32,
    nocrouch: u32,
    path: Vec<usize>,
    path_end: Option<usize>,
    pub(super) turret_target: Option<(usize, Vec2)>,
    /// AI.shrugUppityHose: a CTF path to the enemy flag picked at a waypoint.
    pub(super) flag_run: bool,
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
    /// AI.pathFind / NodeWaypointPath rank paths by geometric distance, rather
    /// than edge count. Enumerating in increasing cost yields the same first
    /// six simple paths without allocating every path in the whole arena.
    fn bot_paths(&self, start: usize, end: usize, count: usize) -> Vec<Vec<usize>> {
        if start == end {
            return vec![vec![start]];
        }
        if self.route_step(start, end) == start {
            return vec![];
        }
        let mut frontier = vec![(0.0_f64, vec![start])];
        let mut paths = vec![];
        while !frontier.is_empty() && paths.len() < count {
            let next = frontier
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| a.0.total_cmp(&b.0))
                .map(|(index, _)| index)
                .unwrap();
            let (distance, path) = frontier.remove(next);
            let node = *path.last().unwrap();
            if node == end {
                paths.push(path);
                continue;
            }
            for connection in &self.waypoints[node].connections {
                let Some(next) = self
                    .waypoints
                    .iter()
                    .position(|node| &node.id == connection)
                else {
                    continue;
                };
                if path.contains(&next) {
                    continue;
                }
                let mut extended = path.clone();
                extended.push(next);
                frontier.push((
                    distance + self.waypoints[node].pos.distance(self.waypoints[next].pos),
                    extended,
                ));
            }
        }
        paths
    }

    fn bot_route_step(&mut self, index: usize, start: usize, end: usize) -> usize {
        if start == end {
            return end;
        }
        let state = &mut self.units[index].ai;
        if state.path_end == Some(end) && state.path.first() == Some(&start) {
            state.path.remove(0);
            if let Some(&next) = state.path.first() {
                return next;
            }
        }
        let paths = self.bot_paths(start, end, 6);
        if paths.is_empty() {
            return start;
        }
        let selected = self.bot_integer(0, paths.len() as u32 - 1) as usize;
        let path = paths[selected][1..].to_vec();
        let next = path[0];
        self.units[index].ai.path = path;
        self.units[index].ai.path_end = Some(end);
        next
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

    fn bot_closest_waypoint(&mut self, pos: Vec2, current: Option<usize>) -> Option<usize> {
        let closest = self
            .waypoints
            .iter()
            .enumerate()
            .filter(|(_, node)| (pos.y - node.pos.y).abs() < 100.)
            .min_by(|(_, a), (_, b)| (pos.x - a.pos.x).abs().total_cmp(&(pos.x - b.pos.x).abs()))
            .map(|(node, _)| node);
        if closest.is_some() {
            return closest;
        }
        // AI.getClosestWp falls back to a random connection when the actor
        // has no node on its floor; retaining nextWp here traps fallen bots.
        if let Some(current) = current {
            let connections: Vec<_> = self.waypoints[current]
                .connections
                .iter()
                .filter_map(|id| self.waypoints.iter().position(|node| &node.id == id))
                .collect();
            if !connections.is_empty() {
                return Some(
                    connections[self.bot_integer(0, connections.len() as u32 - 1) as usize],
                );
            }
        }
        self.nearest_waypoint(pos)
    }

    fn bot_roam_destination(&mut self, index: usize) -> Vec2 {
        let pos = self.units[index].pos;
        let current = self.units[index].nav.filter(|&n| n < self.waypoints.len());
        let mut next = current;
        if current.is_none() || self.units[index].nav_ticks >= 120 {
            // AI.getClosestWp: nearest horizontal node within a 100px Y band.
            next = self.bot_closest_waypoint(pos, current);
            self.units[index].nav_ticks = 0;
        }
        if let Some(node) = next {
            if (pos.x - self.waypoints[node].pos.x).abs() < 30.
                && (self.units[index].grounded || (pos.y - self.waypoints[node].pos.y).abs() <= 30.)
            {
                // AI.getNextWaypoint: with no path, a CTF bot rolls 30% to
                // path to the enemy flag if nobody carries it.
                if self.config.mode == GameMode::CaptureTheFlag && !self.units[index].ai.flag_run {
                    let team = self.units[index].team;
                    let free = self
                        .flags
                        .iter()
                        .any(|f| f.team != team && f.carrier.is_none());
                    if free && self.random() < 0.3 {
                        self.units[index].ai.flag_run = true;
                    }
                }
                if (pos.y - self.waypoints[node].pos.y).abs() > 50. {
                    next = self.bot_closest_waypoint(pos, next);
                } else {
                    let connections: Vec<_> = self.waypoints[node]
                        .connections
                        .iter()
                        .filter_map(|id| {
                            self.waypoints
                                .iter()
                                .position(|candidate| &candidate.id == id)
                        })
                        .collect();
                    if !connections.is_empty() {
                        next = Some(
                            connections[self.bot_integer(0, connections.len() as u32 - 1) as usize],
                        );
                    }
                }
                self.units[index].nav_ticks = 0;
            }
        }
        self.units[index].nav = next;
        let state = &self.units[index].ai;
        if self.units[index].grounded && state.wait == 0 && state.crouch == 0 {
            self.units[index].nav_ticks += 1;
        }
        next.map(|node| self.waypoints[node].pos)
            .unwrap_or(Vec2::new(
                pos.x
                    + if self.units[index].facing_left {
                        -100.
                    } else {
                        100.
                    },
                pos.y,
            ))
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
        let Some(node) = self.units[index].nav else {
            return;
        };
        let pos = self.units[index].pos;
        for action in self.waypoints[node].actions.clone() {
            if !source_box(pos, action.pos, action.size) {
                continue;
            }
            input.crouch = false;
            match action.action.as_str() {
                "j" => {
                    let unit = &self.units[index];
                    // Unit.as:753: capturing while inside a point another team owns.
                    let capturing = self.config.mode == GameMode::Domination
                        && self.holdpoints.iter().any(|point| {
                            point.owner != Some(unit.team)
                                && (unit.pos.x - point.pos.x).abs() < 120.
                                && (unit.pos.y - point.pos.y).abs() < 100.
                        });
                    if !capturing {
                        self.units[index].ai.wait = 0;
                        self.units[index].ai.nowait = 30;
                        input.jump = self.units[index].grounded;
                    }
                }
                "c" => input.crouch = true,
                "fc" | "fp" | "fd" => {
                    self.units[index].nav = self
                        .waypoints
                        .iter()
                        .position(|node| node.id == action.action[1..]);
                    self.units[index].nav_ticks = 0;
                }
                "fx" if self.waypoints[node].id != "m" && self.waypoints[node].id != "l" => {
                    let id = if self.random() < 0.5 { "m" } else { "l" };
                    self.units[index].nav = self.waypoints.iter().position(|node| node.id == id);
                    self.units[index].nav_ticks = 0;
                }
                _ => {}
            }
        }
    }
    pub(super) fn bot_intro_aim(&mut self, index: usize) -> Vec2 {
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
        if unit.ai.flag_run {
            // The flag path ends at the enemy flag node (or once it is carried).
            let team = unit.team;
            let carrying = self.flags.iter().any(|f| f.carrier == Some(index));
            let arrived = self.flags.iter().any(|f| {
                f.team != team && (pos.x - f.home.x).abs() < 30. && (pos.y - f.home.y).abs() < 50.
            });
            if carrying || arrived {
                self.units[index].ai.flag_run = false;
            }
        }
        let objective = self.objective_destination(index);
        let roam = if objective.is_none() {
            self.bot_roam_destination(index)
        } else {
            pos
        };
        let goal = objective.unwrap_or(roam);
        let mut destination = goal;
        let mut final_approach = false;
        if let (Some(start), Some(end)) = (
            objective.and_then(|_| self.nearest_waypoint(pos)),
            objective.and_then(|_| self.approach_waypoint(destination)),
        ) {
            let current = self.units[index]
                .nav
                .filter(|&i| i < self.waypoints.len())
                .unwrap_or(start);
            // AI.as advances a waypoint on horizontal proximity, regardless
            // of height. Using a circular radius can strand actors below a
            // platform forever after they have passed its action box.
            let missed_destination =
                current == end && (pos.y - self.waypoints[end].pos.y).abs() > 95.;
            let blocked_final = current == end
                && (pos.x - self.waypoints[end].pos.x).abs() < 30.
                && !self.line_clear(
                    self.units[index].shoulder(),
                    Vec2::new(goal.x, goal.y - 40.),
                );
            let waypoint = if blocked_final {
                let connections = &self.waypoints[current].connections;
                let available = connections
                    .iter()
                    .filter_map(|id| self.waypoints.iter().position(|n| &n.id == id))
                    .collect::<Vec<_>>();
                if available.is_empty() {
                    current
                } else {
                    available[(self.random() * available.len() as f64) as usize % available.len()]
                }
            } else if missed_destination || self.units[index].nav_ticks > 120 {
                self.bot_route_step(index, start, end)
            } else if (pos.x - self.waypoints[current].pos.x).abs() < 30.
                && (self.units[index].grounded
                    || (pos.y - self.waypoints[current].pos.y).abs() <= 30.)
            {
                self.bot_route_step(index, current, end)
            } else {
                current
            };
            self.units[index].nav = Some(waypoint);
            if self.units[index].grounded && !self.units[index].crouching {
                self.units[index].nav_ticks += 1;
            }
            if waypoint != current {
                self.units[index].nav_ticks = 0
            }
            destination = self.waypoints[waypoint].pos;
            final_approach = waypoint == end;
            // Graph nodes guide travel between platforms, but objective
            // triggers are not necessarily centered on their closest node.
            // Complete the final visible approach instead of camping at that
            // node outside the flag/holdpoint interaction rectangle.
            if waypoint == end
                && goal.y > pos.y - 100.
                && self.line_clear(
                    self.units[index].shoulder(),
                    Vec2::new(goal.x, goal.y - 40.),
                )
            {
                destination = goal;
            }
        }
        if (destination.x - pos.x).abs() > 25. {
            input.left = destination.x < pos.x;
            input.right = !input.left;
        }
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
        let direction = if input.left { -1. } else { 1. };
        if objective.is_some()
            && self.units[index].grounded
            && !input.crouch
            && ((destination.y < pos.y - 45.)
                || (self.mask.solid(pos.x + direction * 30., pos.y - 20.)
                    && !self.mask.solid(pos.x + direction * 30., pos.y - 85.)))
        {
            input.jump = true
        }
        // For an upward final approach across a platform gap, jumping at the
        // far side of a wide action box can exhaust the arc before reaching
        // the destination ledge. Walk to the takeoff edge first. Limit this to
        // one-jump rises; intermediate graph actions keep their source timing.
        let rise = pos.y - goal.y;
        if final_approach
            && rise > 45.
            && rise < 110.
            && (goal.x - pos.x).abs() > 150.
            && self.mask.solid(pos.x + direction * 40., pos.y + 8.)
            && !self.mask.solid(pos.x + direction * 30., pos.y - 20.)
        {
            input.jump = false;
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
        // Source bot action boxes call doJump whenever not jumping. Human
        // inputs are edge-triggered; release the synthetic key in the air so
        // landing inside a jump box can trigger the next source-style jump.
        if !self.units[index].grounded {
            input.jump = false;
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
        let input = world.bot_input(0);
        assert!(input.right);
        assert_eq!(world.units[0].nav, Some(1));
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
