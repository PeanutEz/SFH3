//! Presentation of rewards follows PostGame.as: 30 frames per hero, then
//! 60 frames for funds. The save is already committed; these values are visual.
use super::*;

#[derive(Clone, Copy, Debug)]
struct Counter {
    from: f64,
    target: f64,
    elapsed: f32,
    duration: f32,
    delay: f32,
}
impl Counter {
    fn settled(value: f64) -> Self {
        Self {
            from: value,
            target: value,
            elapsed: 1.,
            duration: 0.,
            delay: 0.,
        }
    }
    fn value(self) -> f64 {
        if self.duration <= 0. {
            return self.target;
        }
        let t = ((self.elapsed - self.delay) / self.duration).clamp(0., 1.) as f64;
        self.from + (self.target - self.from) * t
    }
    fn set(&mut self, target: f64, duration: f32, delay: f32) {
        if self.target == target {
            return;
        }
        *self = Self {
            from: self.value(),
            target,
            elapsed: 0.,
            duration,
            delay,
        };
    }
    fn running(self) -> bool {
        self.from != self.target
            && self.elapsed >= self.delay
            && self.elapsed < self.delay + self.duration
    }
    fn advance(&mut self, dt: f32) {
        self.elapsed = (self.elapsed + dt.max(0.)).min(self.delay + self.duration + 1.);
    }
}

fn total_xp(hero: &profile::HeroRecord) -> f64 {
    (1..hero.level).map(profile::next_level_exp).sum::<u64>() as f64 + hero.xp.max(0.)
}
fn split_xp(mut total: f64) -> (u32, f32) {
    let mut level = 1;
    while level < profile::MAX_LEVEL && total > profile::next_level_exp(level) as f64 {
        total -= profile::next_level_exp(level) as f64;
        level += 1;
    }
    let fraction = if level == profile::MAX_LEVEL {
        1.
    } else {
        (total / profile::next_level_exp(level) as f64).clamp(0., 1.) as f32
    };
    (level, fraction)
}

#[derive(Default)]
pub(super) struct Presentation {
    heroes: HashMap<u64, Counter>,
    funds: Option<Counter>,
    summary: bool,
    summary_elapsed: f32,
    funds_delay: f32,
    summary_duration: f32,
}
impl Presentation {
    fn sync(
        &mut self,
        profile: &profile::Profile,
        order: &[u64],
        summary: bool,
        held: bool,
        dt: f32,
    ) {
        self.funds
            .get_or_insert_with(|| Counter::settled(profile.credits as f64));
        for hero in &profile.heroes {
            self.heroes
                .entry(hero.id)
                .or_insert_with(|| Counter::settled(total_xp(hero)));
        }
        self.heroes.retain(|id, _| profile.hero(*id).is_some());
        // Preserve the pre-match snapshot through gameplay and the scoreboard.
        if held {
            return;
        }
        if self.summary && !summary {
            // Continue may skip the presentation without replaying it in menus.
            self.funds = Some(Counter::settled(profile.credits as f64));
            for hero in &profile.heroes {
                self.heroes
                    .insert(hero.id, Counter::settled(total_xp(hero)));
            }
        } else if summary && !self.summary {
            let mut delay = 0.;
            for id in order {
                if let Some(hero) = profile.hero(*id) {
                    let counter = self.heroes.get_mut(id).unwrap();
                    let target = total_xp(hero);
                    if counter.target != target {
                        counter.set(target, 1., delay);
                        delay += 1.;
                    } else {
                        // An EXP state with zero earned EXP still takes one
                        // PostGame.EnterFrame before setNextExpChar is called.
                        delay += 1. / 30.;
                    }
                }
            }
            let funds = self.funds.as_mut().unwrap();
            self.summary_duration = delay
                + if funds.target == profile.credits as f64 {
                    1. / 30.
                } else {
                    2.
                };
            funds.set(profile.credits as f64, 2., delay);
            self.funds_delay = delay;
            self.summary_elapsed = 0.;
        } else if !summary {
            self.funds
                .as_mut()
                .unwrap()
                .set(profile.credits as f64, 0.6, 0.);
            for hero in &profile.heroes {
                self.heroes
                    .get_mut(&hero.id)
                    .unwrap()
                    .set(total_xp(hero), 1., 0.);
            }
        }
        self.summary = summary;
        if summary {
            self.summary_elapsed += dt.max(0.);
        }
        self.funds.as_mut().unwrap().advance(dt);
        for counter in self.heroes.values_mut() {
            counter.advance(dt);
        }
    }
    /// PostGame state "done": every EXP and funds counter has settled.
    pub(super) fn done(&self) -> bool {
        (!self.summary || self.summary_elapsed >= self.summary_duration)
            && self
                .funds
                .iter()
                .chain(self.heroes.values())
                .all(|c| c.from == c.target || c.elapsed >= c.delay + c.duration)
    }
    pub(super) fn day(&self, before: u64, current: u64) -> u64 {
        if self.summary && self.summary_elapsed <= self.funds_delay {
            before
        } else {
            current
        }
    }
    pub(super) fn hero(&self, hero: &profile::HeroRecord) -> (u32, f32) {
        let value = self
            .heroes
            .get(&hero.id)
            .map_or_else(|| total_xp(hero), |c| c.value());
        if value == total_xp(hero) {
            let ratio = if hero.level >= profile::MAX_LEVEL {
                1.
            } else {
                (hero.xp / hero.next_exp() as f64).clamp(0., 1.) as f32
            };
            (hero.level, ratio)
        } else {
            split_xp(value)
        }
    }
    pub(super) fn funds_text(&self, remaining: bool) -> String {
        let Some(counter) = self.funds else {
            return "$0".into();
        };
        let shown = counter.value().ceil().max(0.) as u64;
        let left = (counter.target - counter.value()).ceil().max(0.) as u64;
        if remaining && (left > 0 || (self.summary && !self.done())) {
            format!("${shown}    ${left}")
        } else {
            format!("${shown}")
        }
    }
}

#[derive(Component)]
pub(crate) enum AnimatedValue {
    Day {
        before: u64,
    },
    Xp {
        hero: u64,
        rect: [f32; 4],
    },
    /// Hero page XP bar in the shared theme accent.
    XpAccent {
        hero: u64,
        rect: [f32; 4],
    },
    Level(u64),
    /// "LV n" text inside a themed chip.
    LevelChip(u64),
    Funds {
        remaining: bool,
    },
    MenuFunds,
    StoreKeeper,
}

pub(super) fn bar(
    ui: &OriginalUi,
    commands: &mut Commands,
    hero: &profile::HeroRecord,
    rect: [f32; 4],
    z: f32,
) {
    let width = rect[2] * ui.progress.hero(hero).1;
    commands.spawn((
        Sprite::from_color(color(1., 0.8, 0.), Vec2::new(width, rect[3])),
        xy(rect[0] + width * 0.5, rect[1] + rect[3] * 0.5, z),
        AnimatedValue::Xp {
            hero: hero.id,
            rect,
        },
        OriginalUiArt,
    ));
}
/// Thin themed XP bar (track plus animated teal fill) for the Heroes page.
pub(super) fn accent_bar(
    ui: &OriginalUi,
    commands: &mut Commands,
    hero: &profile::HeroRecord,
    rect: [f32; 4],
    z: f32,
) {
    ui_theme::rect_sprite(commands, rect, ui_theme::palette::TRACK, z);
    let width = rect[2] * ui.progress.hero(hero).1;
    commands.spawn((
        Sprite::from_color(ui_theme::palette::ACCENT, Vec2::new(width, rect[3])),
        xy(rect[0] + width * 0.5, rect[1] + rect[3] * 0.5, z + 0.01),
        AnimatedValue::XpAccent {
            hero: hero.id,
            rect,
        },
        OriginalUiArt,
    ));
}
/// Plain "LV n" text (box_left.txt_level has no plate) whose number
/// follows the reward presentation.
pub(super) fn level_chip(
    ui: &OriginalUi,
    commands: &mut Commands,
    hero: &profile::HeroRecord,
    rect: [f32; 4],
    z: f32,
) {
    let entity = ui_theme::label(
        commands,
        &ui.font,
        format!("LV {}", ui.progress.hero(hero).0),
        rect,
        ui_theme::size::BODY,
        ui_theme::palette::ACCENT,
        ui_theme::Align::Right,
        z + 0.02,
    );
    commands
        .entity(entity)
        .insert(AnimatedValue::LevelChip(hero.id));
}
pub(super) fn level(
    ui: &OriginalUi,
    commands: &mut Commands,
    hero: &profile::HeroRecord,
    rect: [f32; 4],
    size: f32,
    tint: Color,
    align: i8,
) {
    let entity = ui.typed_text(
        commands,
        format!("Lv {}", ui.progress.hero(hero).0),
        rect,
        &ui.font_book,
        size,
        tint,
        align,
        112.,
    );
    commands
        .entity(entity)
        .insert(AnimatedValue::Level(hero.id));
}
pub(super) fn funds(
    ui: &OriginalUi,
    commands: &mut Commands,
    rect: [f32; 4],
    remaining: bool,
    black: bool,
    size: f32,
    align: i8,
) {
    let font = if black {
        &ui.font_black
    } else {
        &ui.font_light
    };
    let entity = ui.typed_text(
        commands,
        ui.progress.funds_text(remaining),
        rect,
        font,
        size,
        color(1., 0.8, 0.),
        align,
        112.,
    );
    commands
        .entity(entity)
        .insert(AnimatedValue::Funds { remaining });
}
pub(super) fn readable_funds(value: &str) -> String {
    let digits = value.strip_prefix('$').unwrap_or(value);
    let mut result = String::from("$");
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            result.push(',');
        }
        result.push(ch);
    }
    result
}
pub(super) fn store_keeper(ui: &OriginalUi, commands: &mut Commands) {
    let id = format!("store_keeper_{}", ui.animation_tick % 19 + 1);
    if let (Some(image), Some(screen)) = (ui.images.get(&id), ui.screens.get(&id)) {
        commands.spawn((
            Sprite {
                image: image.clone(),
                custom_size: Some(Vec2::new(screen.width, screen.height)),
                ..default()
            },
            xy(
                -screen.pivot[0] + screen.width * 0.5,
                -screen.pivot[1] + screen.height * 0.5,
                101.,
            ),
            AnimatedValue::StoreKeeper,
            OriginalUiArt,
        ));
    }
}

#[derive(Component)]
pub struct LevelUpArt;

pub fn animate(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut ui: ResMut<OriginalUi>,
    save: Res<SaveGame>,
    game: Res<Match>,
    time: Res<Time>,
    mut values: Query<
        (
            &AnimatedValue,
            Option<&mut Sprite>,
            Option<&mut Transform>,
            Option<&mut Text2d>,
            Option<&mut TextColor>,
        ),
        Without<inventory_ui::ItemVisual>,
    >,
    mut items: Query<(&inventory_ui::ItemVisual, &mut Transform), Without<AnimatedValue>>,
    flashes: Query<Entity, With<LevelUpArt>>,
) {
    let summary = game.screen == Screen::Results && ui.results_summary;
    let held = game.screen == Screen::Game || (game.screen == Screen::Results && !summary);
    let levels: Vec<_> = save
        .0
        .profile
        .heroes
        .iter()
        .map(|hero| (hero.id, ui.progress.hero(hero).0))
        .collect();
    ui.progress.sync(
        &save.0.profile,
        &game.hero_ids,
        summary,
        held,
        time.delta_secs(),
    );
    for (id, before) in levels {
        if held
            || !save
                .0
                .profile
                .hero(id)
                .is_some_and(|hero| ui.progress.hero(hero).0 > before)
        {
            continue;
        }
        // PostGame.EnterFrame level-up: S_Win1, levelup clip, the levelling
        // hero becomes the showcased character and its squad row pops.
        if !game.muted && save.0.profile.settings.sound {
            music::play_source_sound(&mut commands, &assets, "S_Win1");
        }
        if summary {
            if ui.results_showcase != Some(id) {
                ui.showcase_x = 800.;
            }
            ui.levelup_clip = Some((ui.animation_tick, 0.));
            ui.results_showcase = Some(id);
            ui.levelup_flash.retain(|(hero, _)| *hero != id);
            ui.levelup_flash.push((id, 1.));
            ui.dirty = true;
        }
    }
    for entity in &flashes {
        commands.entity(entity).despawn();
    }
    if let Some((success, elapsed)) = ui.upgrade_clip {
        let (first, last) = if success { (2, 42) } else { (44, 87) };
        let frame = first + (elapsed * 30.) as usize;
        if frame < last && game.screen == Screen::Menu && ui.page == "workshop" {
            if let Some(image) = ui.images.get(&format!("upgrade_{frame}")).cloned() {
                commands.spawn((
                    Sprite {
                        image,
                        custom_size: Some(Vec2::new(800., 600.)),
                        ..default()
                    },
                    xy(400., 300., 127.),
                    LevelUpArt,
                ));
            }
            ui.upgrade_clip = Some((success, elapsed + time.delta_secs()));
        } else {
            // frame42/frame87: upgradebox visible again, clip stops on frame 1.
            ui.upgrade_clip = None;
            ui.dirty = true;
        }
    }
    if summary {
        let done = ui.progress.done();
        if done != ui.results_done {
            // Continue only appears once PostGame reaches state "done".
            ui.results_done = done;
            ui.dirty = true;
        }
        let dt = time.delta_secs();
        for (hero, left) in &mut ui.levelup_flash {
            *left -= dt;
            let Some(row) = game.hero_ids.iter().position(|id| id == hero) else {
                continue;
            };
            if *left <= 0. {
                continue;
            }
            // squad row scale 1.2 easing back by 10% per frame.
            let pop = 1. + 0.2 * left.powf(3.);
            let y = 158.2 + row as f32 * 58.45;
            let (w, h) = (218. * pop, 46. * pop);
            commands.spawn((
                Sprite::from_color(color(1., 0.8, 0.).with_alpha(0.35 * *left), Vec2::new(w, h)),
                xy(73.9 + 109., y + 21., 107.5),
                LevelUpArt,
            ));
        }
        if let Some((start, elapsed)) = ui.levelup_clip {
            let frame = (elapsed * 30.) as usize + 1;
            if let Some(image) = ui.images.get(&format!("levelup_{frame}")).cloned() {
                commands.spawn((
                    Sprite {
                        image,
                        custom_size: Some(Vec2::new(800., 600.)),
                        ..default()
                    },
                    xy(400., 300., 114.),
                    LevelUpArt,
                ));
            }
            ui.levelup_clip = (frame < 30).then_some((start, elapsed + dt));
        }
        if ui.showcase_x > 600.5 {
            ui.showcase_x += (600. - ui.showcase_x) * (0.3 * dt * 30.).min(1.);
            ui.dirty = true;
        } else {
            ui.showcase_x = 600.;
        }
        ui.levelup_flash.retain(|(_, left)| *left > -0.1);
    } else {
        ui.results_showcase = None;
        ui.levelup_clip = None;
        ui.showcase_x = 600.;
        ui.levelup_flash.clear();
        ui.results_done = false;
    }
    let page = ui.page.clone();
    ui.inventory_motion.tick(&page, time.elapsed_secs_f64());
    if game.screen == Screen::Menu && inventory_ui::has_item_motion(&page) {
        inventory_ui::animate(&mut ui, &mut items);
    }
    for (value, sprite, transform, text, tint) in &mut values {
        match *value {
            AnimatedValue::Day { before } => {
                if let Some(mut text) = text {
                    text.0 = ui.progress.day(before, save.0.profile.day).to_string();
                }
            }
            AnimatedValue::Xp { hero, rect } => {
                let (Some(counter), Some(record)) =
                    (ui.progress.heroes.get(&hero), save.0.profile.hero(hero))
                else {
                    continue;
                };
                let width = rect[2] * ui.progress.hero(record).1;
                if let Some(mut sprite) = sprite {
                    sprite.custom_size = Some(Vec2::new(width, rect[3]));
                    sprite.color = if counter.running() {
                        color(1., 0.9, 0.3)
                    } else {
                        color(1., 0.8, 0.)
                    };
                }
                if let Some(mut transform) = transform {
                    transform.translation.x = rect[0] + width * 0.5 - 400.;
                }
            }
            AnimatedValue::XpAccent { hero, rect } => {
                let (Some(counter), Some(record)) =
                    (ui.progress.heroes.get(&hero), save.0.profile.hero(hero))
                else {
                    continue;
                };
                let width = rect[2] * ui.progress.hero(record).1;
                if let Some(mut sprite) = sprite {
                    sprite.custom_size = Some(Vec2::new(width, rect[3]));
                    sprite.color = if counter.running() {
                        Color::srgb(0.6, 1., 0.95)
                    } else {
                        ui_theme::palette::ACCENT
                    };
                }
                if let Some(mut transform) = transform {
                    transform.translation.x = rect[0] + width * 0.5 - 400.;
                }
            }
            AnimatedValue::LevelChip(hero) => {
                if let (Some(record), Some(mut text)) = (save.0.profile.hero(hero), text) {
                    text.0 = format!("LV {}", ui.progress.hero(record).0);
                }
            }
            AnimatedValue::Level(hero) => {
                if let (Some(record), Some(mut text)) = (save.0.profile.hero(hero), text) {
                    text.0 = format!("Lv {}", ui.progress.hero(record).0);
                }
            }
            AnimatedValue::Funds { remaining } => {
                if let Some(mut text) = text {
                    text.0 = ui.progress.funds_text(remaining);
                }
                if let (Some(counter), Some(mut tint)) = (ui.progress.funds, tint) {
                    tint.0 = if counter.running() && counter.target < counter.from {
                        color(1., 0.5, 0.25)
                    } else if counter.running() {
                        color(1., 0.94, 0.45)
                    } else {
                        color(1., 0.8, 0.)
                    };
                }
            }
            AnimatedValue::MenuFunds => {
                if let Some(mut text) = text {
                    text.0 = readable_funds(&ui.progress.funds_text(false));
                }
            }
            AnimatedValue::StoreKeeper => {
                let id = format!(
                    "store_keeper_{}",
                    (time.elapsed_secs_f64() * 30.) as u32 % 19 + 1
                );
                if let (Some(image), Some(mut sprite)) = (ui.images.get(&id), sprite) {
                    sprite.image = image.clone();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn readable_currency_groups_digits_without_changing_value() {
        for (value, shown) in [
            ("$0", "$0"),
            ("$999", "$999"),
            ("$1716", "$1,716"),
            ("$123456789", "$123,456,789"),
            ("$18446744073709551615", "$18,446,744,073,709,551,615"),
        ] {
            assert_eq!(readable_funds(value), shown);
            assert_eq!(shown.replace(',', ""), value);
        }
    }
    #[test]
    fn reward_animation_waits_for_summary_and_awards_heroes_before_funds() {
        let mut profile = profile::Profile::default();
        let mut second = profile.heroes[0].clone();
        second.id += 100;
        profile.heroes.push(second);
        let ids: Vec<_> = profile.heroes.iter().take(2).map(|h| h.id).collect();
        assert_eq!(ids.len(), 2);
        let mut shown = Presentation::default();
        shown.sync(&profile, &ids, false, false, 0.);
        let funds_before = profile.credits;
        profile.heroes[0].xp += 20.;
        profile.heroes[1].xp += 10.;
        profile.credits += 100;
        shown.sync(&profile, &ids, false, true, 10.);
        assert_eq!(shown.funds.unwrap().value(), funds_before as f64);
        shown.sync(&profile, &ids, true, false, 0.5);
        assert_eq!(
            shown.heroes[&ids[0]].value(),
            total_xp(&profile.heroes[0]) - 10.
        );
        assert_eq!(
            shown.heroes[&ids[1]].value(),
            total_xp(&profile.heroes[1]) - 10.
        );
        shown.sync(&profile, &ids, true, false, 2.5);
        assert_eq!(shown.funds.unwrap().value(), funds_before as f64 + 50.);
        shown.sync(&profile, &ids, true, false, 1.);
        assert_eq!(shown.funds.unwrap().value(), profile.credits as f64);
    }
    #[test]
    fn xp_crosses_level_boundary_and_caps_at_maximum() {
        let boundary = profile::next_level_exp(1) as f64;
        assert!(split_xp(boundary - 1.).1 > 0.9);
        assert_eq!(split_xp(boundary), (1, 1.));
        assert_eq!(split_xp(boundary + 1.).0, 2);
        assert_eq!(split_xp(-5.), (1, 0.));
        assert_eq!(split_xp(1e12), (profile::MAX_LEVEL, 1.));
    }
    #[test]
    fn postgame_keeps_old_day_through_exp_and_waits_one_frame_for_zero_rewards() {
        let profile = profile::Profile::default();
        let mut shown = Presentation::default();
        shown.sync(&profile, &profile.squad, false, false, 0.);
        shown.sync(&profile, &profile.squad, true, false, 0.);
        assert!(!shown.done());
        assert_eq!(shown.day(28, 29), 28);
        assert!(shown.funds_text(true).ends_with("    $0"));
        shown.sync(&profile, &profile.squad, true, false, 1. / 30. + 0.001);
        assert_eq!(shown.day(28, 29), 29);
        assert!(!shown.done());
        shown.sync(&profile, &profile.squad, true, false, 1. / 30.);
        assert!(shown.done());
        assert!(!shown.funds_text(true).contains("    "));
    }
    #[test]
    fn skipping_summary_settles_visuals_without_changing_saved_rewards() {
        let mut profile = profile::Profile::default();
        let ids = profile.squad.clone();
        let mut shown = Presentation::default();
        shown.sync(&profile, &ids, false, false, 0.);
        profile.credits += 100;
        shown.sync(&profile, &ids, true, false, 0.2);
        assert_ne!(shown.funds.unwrap().value(), profile.credits as f64);
        shown.sync(&profile, &ids, false, false, 0.);
        assert_eq!(shown.funds.unwrap().value(), profile.credits as f64);
    }
}
