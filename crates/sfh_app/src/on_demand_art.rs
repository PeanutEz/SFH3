//! Large animation groups that are loaded for one screen and dropped after it.
//!
//! Keeping every group loaded took about 1.3 GB of extra GPU memory. Small menu
//! plates stay loaded, so switching pages never shows an empty screen.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Group {
    /// Seven animated title heroes, up to 4048x5680 each.
    Title,
    /// End-of-match animation and the level-up burst after it.
    MatchEnd,
    /// Slot machine frames after the idle one, first shown mid-spin.
    SlotMachine,
    /// Workshop upgrade success and failure clips.
    Upgrade,
}
impl Group {
    const ALL: [Group; 4] = [
        Group::Title,
        Group::MatchEnd,
        Group::SlotMachine,
        Group::Upgrade,
    ];
    fn of(id: &str) -> Option<Self> {
        let numbered = |prefix| {
            id.strip_prefix(prefix)
                .is_some_and(|rest: &str| rest.starts_with(|c: char| c.is_ascii_digit()))
        };
        if numbered("title_actor_") {
            Some(Group::Title)
        } else if numbered("match_end_") || numbered("levelup_") {
            Some(Group::MatchEnd)
        } else if numbered("slot_machine_") {
            Some(Group::SlotMachine)
        } else if numbered("upgrade_") {
            Some(Group::Upgrade)
        } else {
            None
        }
    }
    fn wanted(self, screen: Screen, page: &str) -> bool {
        let menu = screen == Screen::Menu;
        match self {
            Group::Title => menu,
            Group::MatchEnd => !menu,
            Group::SlotMachine => menu && page == "store",
            Group::Upgrade => menu && page.starts_with("workshop"),
        }
    }
}

#[derive(Default)]
pub struct OnDemandArt {
    entries: Vec<(Group, String, String)>,
    loaded: Vec<Group>,
}
impl OnDemandArt {
    /// Loads small art now and records large art for [`stream`].
    pub fn add(
        &mut self,
        images: &mut HashMap<String, Handle<Image>>,
        assets: &AssetServer,
        id: &str,
        path: &str,
    ) {
        match Group::of(id) {
            Some(group) => self.entries.push((group, id.into(), path.into())),
            None => {
                images.insert(id.into(), display_texture(assets, path));
            }
        }
    }
    fn update(
        &mut self,
        images: &mut HashMap<String, Handle<Image>>,
        assets: &AssetServer,
        screen: Screen,
        page: &str,
    ) -> bool {
        let mut changed = false;
        for group in Group::ALL {
            let wanted = group.wanted(screen, page);
            if wanted == self.loaded.contains(&group) {
                continue;
            }
            changed = true;
            let entries = self.entries.iter().filter(|(g, ..)| *g == group);
            if wanted {
                images.extend(
                    entries.map(|(_, id, path)| (id.clone(), display_texture(assets, path))),
                );
                self.loaded.push(group);
            } else {
                for (_, id, _) in entries {
                    images.remove(id);
                }
                self.loaded.retain(|g| *g != group);
            }
        }
        changed
    }
}
impl OriginalUi {
    /// Loads the groups `screen` and `page` need and drops the others.
    pub fn stream_art(&mut self, assets: &AssetServer, screen: Screen, page: &str) {
        if self
            .on_demand
            .update(&mut self.images, assets, screen, page)
        {
            self.dirty = true;
        }
    }
}

pub fn stream(mut ui: ResMut<OriginalUi>, game: Res<Match>, assets: Res<AssetServer>) {
    let page = ui.page.clone();
    ui.stream_art(&assets, game.screen, &page);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_cover_only_numbered_animation_frames() {
        assert_eq!(Group::of("title_actor_1"), Some(Group::Title));
        assert_eq!(Group::of("match_end_101_under"), Some(Group::MatchEnd));
        assert_eq!(Group::of("levelup_30"), Some(Group::MatchEnd));
        assert_eq!(Group::of("slot_machine_2"), Some(Group::SlotMachine));
        assert_eq!(Group::of("upgrade_42"), Some(Group::Upgrade));
        // The idle machine and ordinary plates are always available.
        for id in [
            "slot_machine",
            "slot_reel_1",
            "title",
            "upgrade",
            "postgame",
        ] {
            assert_eq!(Group::of(id), None, "{id}");
        }
    }

    #[test]
    fn art_is_held_only_for_the_screen_that_needs_it() {
        let (mut app, path) = crate::input_tests::fixture(Screen::Menu);
        let assets = app.world().resource::<AssetServer>().clone();
        let mut ui = app.world_mut().resource_mut::<OriginalUi>();
        let mut holds = |screen, page: &str| {
            ui.stream_art(&assets, screen, page);
            [
                "title_actor_1",
                "match_end_101_under",
                "slot_machine_2",
                "upgrade_2",
            ]
            .map(|id| ui.images.contains_key(id))
        };
        assert_eq!(holds(Screen::Menu, "title"), [true, false, false, false]);
        assert_eq!(holds(Screen::Menu, "store"), [true, false, true, false]);
        assert_eq!(holds(Screen::Menu, "workshop"), [true, false, false, true]);
        assert_eq!(holds(Screen::Game, "deploy"), [false, true, false, false]);
        assert_eq!(
            holds(Screen::Results, "deploy"),
            [false, true, false, false]
        );
        assert_eq!(holds(Screen::Menu, "missions"), [true, false, false, false]);
        drop(app);
        crate::input_tests::cleanup(&path);
    }
}
