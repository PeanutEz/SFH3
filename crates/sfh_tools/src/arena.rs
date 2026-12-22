//! Map manifests and masks loaded once and shared by every headless command.
use serde_json::Value;
use sfh_core::{
    CollisionMask, Pickup, PickupKind, Vec2, Waypoint, WaypointAction, WeaponId, WeaponTiming,
    World,
};
use std::{error::Error, path::Path};

pub struct Arena {
    pub id: String,
    pub manifest: Value,
    pub entry: Value,
    pub mask: CollisionMask,
    /// Arena.spawns: the team-0 nodes; spawnsT1/T2 are CTF-only.
    pub spawns: Vec<Vec2>,
    team_spawns: [Vec<Vec2>; 2],
    spawn_waypoints: Vec<(Vec2, String)>,
    waypoints: Vec<Waypoint>,
    flags: [Vec2; 2],
    flag_waypoints: [String; 2],
    holdpoints: Vec<Vec2>,
    pub pickups: Vec<Pickup>,
}

pub fn read_json(path: &Path) -> Result<Value, Box<dyn Error>> {
    let data = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(serde_json::from_slice(&data)?)
}

fn point(node: &Value) -> Result<Vec2, Box<dyn Error>> {
    Ok(Vec2::new(
        node["x"].as_f64().ok_or("missing x")?,
        node["y"].as_f64().ok_or("missing y")?,
    ))
}

fn list<'a>(map: &'a Value, key: &str) -> Result<&'a Vec<Value>, Box<dyn Error>> {
    Ok(map[key].as_array().ok_or(format!("missing {key}"))?)
}

fn text(node: &Value, key: &str) -> Result<String, Box<dyn Error>> {
    Ok(node[key]
        .as_str()
        .ok_or(format!("missing {key}"))?
        .to_owned())
}

impl Arena {
    fn load(root: &Path, entry: &Value) -> Result<Self, Box<dyn Error>> {
        let map = read_json(&root.join(text(entry, "manifest")?))?;
        let actions = list(&map, "actions")?;
        let mut waypoints = Vec::new();
        for node in list(&map, "waypoints")? {
            let id = text(node, "id")?;
            let assigned = actions
                .iter()
                .filter(|a| {
                    a["connectors"]
                        .as_array()
                        .is_some_and(|cs| cs.iter().any(|c| c.as_str() == Some(&id)))
                })
                .map(|a| {
                    Ok(WaypointAction {
                        pos: point(a)?,
                        size: Vec2::new(
                            a["width"].as_f64().unwrap_or(0.),
                            a["height"].as_f64().unwrap_or(0.),
                        ),
                        action: a["action"].as_str().unwrap_or_default().to_owned(),
                    })
                })
                .collect::<Result<_, Box<dyn Error>>>()?;
            waypoints.push(Waypoint {
                pos: point(node)?,
                connections: list(node, "connectors")?
                    .iter()
                    .map(|c| c.as_str().unwrap_or_default().to_owned())
                    .collect(),
                actions: assigned,
                id,
            });
        }
        let nodes = list(&map, "spawns")?;
        let team = |team: u64| {
            nodes
                .iter()
                .filter(|n| n["team"].as_u64().unwrap_or(0) == team)
                .map(point)
                .collect::<Result<Vec<_>, _>>()
        };
        let mut spawns = team(0)?;
        if spawns.is_empty() {
            spawns = nodes.iter().map(point).collect::<Result<_, _>>()?;
        }
        let mut flags = [Vec2::default(); 2];
        let mut flag_waypoints = [String::new(), String::new()];
        for node in list(&map, "ctf_flags")? {
            if let Some(team @ 1..=2) = node["team"].as_u64() {
                flags[team as usize - 1] = point(node)?;
                flag_waypoints[team as usize - 1] = text(node, "id")?;
            }
        }
        let mut pickups = Vec::new();
        for node in list(&map, "pickups")? {
            let kind = PickupKind::from_id(&text(node, "kind")?).ok_or("unknown source pickup")?;
            let seconds = node["respawn_seconds"]
                .as_u64()
                .ok_or("missing pickup respawn")?;
            pickups.push(Pickup::new(point(node)?, kind, seconds as u32 * 30));
        }
        let image = image::open(root.join(text(&map, "mask")?))?.into_rgba8();
        Ok(Self {
            id: text(&map, "id")?,
            entry: entry.clone(),
            mask: CollisionMask::new(image.width(), image.height(), image.into_raw()),
            spawns,
            team_spawns: [team(1)?, team(2)?],
            spawn_waypoints: nodes
                .iter()
                .map(|n| Ok((point(n)?, text(n, "id")?)))
                .collect::<Result<_, Box<dyn Error>>>()?,
            waypoints,
            flags,
            flag_waypoints,
            holdpoints: list(&map, "holdpoints")?
                .iter()
                .map(point)
                .collect::<Result<_, _>>()?,
            pickups,
            manifest: map,
        })
    }

    pub fn world(&self) -> World {
        let mut world = World::new(
            self.mask.clone(),
            self.spawns.clone(),
            self.waypoints.clone(),
        );
        world.set_spawn_waypoints(self.spawn_waypoints.clone());
        world.set_flag_waypoints(self.flag_waypoints.clone());
        world.set_objectives(self.flags, self.holdpoints.clone());
        world.set_team_spawns(self.team_spawns.clone());
        world.set_pickups(self.pickups.clone());
        world
    }
}

/// Every catalog map, or only `filter`.
pub fn load(root: &Path, filter: Option<&str>) -> Result<Vec<Arena>, Box<dyn Error>> {
    let catalog = read_json(&root.join("derived/scripts/maps.json"))?;
    let arenas = list(&catalog, "maps")?
        .iter()
        .filter(|entry| filter.is_none_or(|id| entry["id"].as_str() == Some(id)))
        .map(|entry| Arena::load(root, entry))
        .collect::<Result<Vec<_>, _>>()?;
    if arenas.is_empty() {
        return Err("unknown map id".into());
    }
    Ok(arenas)
}

pub fn weapon_timings(root: &Path) -> Result<Vec<WeaponTiming>, Box<dyn Error>> {
    let weapons = read_json(&root.join("derived/scripts/weapons.json"))?;
    list(&weapons, "weapons")?
        .iter()
        .map(|gun| {
            let frames = |name: &str| {
                gun["animations"][name]["frames"]
                    .as_array()
                    .map_or(0, |frames| frames.len() as u32)
            };
            Ok(WeaponTiming {
                weapon: WeaponId::from_name(&text(gun, "source_id")?)
                    .ok_or("unknown source gun id")?,
                fire_ticks: frames("fire"),
                reload_ticks: frames("reload"),
            })
        })
        .collect()
}
