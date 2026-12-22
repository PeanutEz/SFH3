//! SlotMachine.as economics and 30 Hz presentation boundaries. A paid result and
//! its RNG are committed together; finishing and collecting are separate atomic
//! transactions, including across process restarts and concurrent save writers.
use super::*;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SlotSymbol {
    Poop,
    Money,
    Armor,
    Attach,
    Gun,
    Star,
    Sky,
    Sfh,
    Feast,
}
impl SlotSymbol {
    pub const ALL: [Self; 9] = [
        Self::Poop,
        Self::Money,
        Self::Armor,
        Self::Attach,
        Self::Gun,
        Self::Star,
        Self::Sky,
        Self::Sfh,
        Self::Feast,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Poop => "Gross!",
            Self::Money => "Money!",
            Self::Armor => "Armor Mod!",
            Self::Attach => "Weapon Mod!",
            Self::Gun => "Weapon!",
            Self::Star => "Refined!",
            Self::Sky => "Flawless!",
            Self::Sfh => "Perfect!",
            Self::Feast => "Feast!",
        }
    }
    pub fn source_label(self) -> &'static str {
        match self {
            Self::Poop => "poop",
            Self::Money => "money",
            Self::Armor => "armor",
            Self::Attach => "attach",
            Self::Gun => "gun",
            Self::Star => "star",
            Self::Sky => "sky",
            Self::Sfh => "sfh",
            Self::Feast => "feast",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SlotJunk {
    pub perk_id: String,
    pub name: String,
    pub description: String,
    pub sell_price: u64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum SlotPrize {
    Weapon(WeaponItem),
    Attachment(AttachmentItem),
    Junk(SlotJunk),
}
impl SlotPrize {
    pub fn name(&self) -> String {
        match self {
            Self::Weapon(item) => format!(
                "{} {} / LVL {}",
                item.rarity_name(),
                item.weapon_id,
                item.level
            ),
            Self::Attachment(item) => item
                .definition()
                .map_or_else(|| item.perk_id.clone(), |d| d.name.clone()),
            Self::Junk(item) => item.name.clone(),
        }
    }
    pub fn sell_price(&self) -> u64 {
        match self {
            Self::Weapon(item) => item.sell_price(),
            Self::Attachment(item) => item.sell_price(),
            Self::Junk(item) => item.sell_price,
        }
    }
    fn sell_achievement_amount(&self) -> u64 {
        // GetItem.bt_sellYes rounds the credited funds up, but the perk
        // achievement increment is cast to uint without Math.ceil.
        match self {
            Self::Weapon(item) => item.sell_price(),
            Self::Attachment(item) => item.price() / 2,
            Self::Junk(item) => source_perks()
                .into_iter()
                .find(|perk| perk[0] == "9" && unquote(&perk[1]) == item.perk_id)
                .and_then(|perk| perk[5].parse::<f64>().ok())
                .map_or(item.sell_price, |level| source_perk_price(level) / 2),
        }
    }
    pub fn can_take(&self) -> bool {
        !matches!(self, Self::Junk(_))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SlotSpin {
    pub id: u64,
    pub cost: u64,
    /// None is the deliberately nonmatching result, not a failed draw.
    pub outcome: Option<SlotSymbol>,
    pub reels: [SlotSymbol; 3],
    prize: Option<SlotPrize>,
}
impl SlotSpin {
    pub fn end_tick(&self) -> u32 {
        match self.outcome {
            None => 70,
            Some(SlotSymbol::Sfh | SlotSymbol::Feast) => 150,
            _ => 100,
        }
    }
    #[cfg(test)]
    pub fn stopped_reels(&self, tick: u32) -> usize {
        [30, 35, 40]
            .into_iter()
            .filter(|stop| tick >= *stop)
            .count()
    }
    pub fn result_text(&self, tick: u32) -> String {
        if tick < 40 {
            return "Spinning...".into();
        }
        match self.outcome {
            None => "Try again!".into(),
            Some(SlotSymbol::Money) => format!("+${}", self.cost * 2),
            Some(value) => value.label().into(),
        }
    }
    /// Source SH calls crossed since the previous rendered frame. A dropped
    /// render frame must not swallow a reel click or outcome cue.
    pub fn sound_cues_between(&self, previous: Option<u32>, tick: u32) -> Vec<&'static str> {
        let crossed = |frame| tick >= frame && previous.is_none_or(|last| last < frame);
        let mut cues = Vec::new();
        if crossed(0) {
            cues.push("S_SlotSpin");
        }
        for frame in [30, 35, 40] {
            if crossed(frame) {
                cues.push("S_SlotClick");
            }
        }
        if crossed(40) {
            cues.push(match self.outcome {
                None => "S_Error",
                Some(SlotSymbol::Poop) => "S_Fart",
                Some(SlotSymbol::Money) => "S_Buy",
                Some(SlotSymbol::Sfh) => "S_Win3",
                _ => "S_Win1",
            });
        }
        cues
    }
}

/// Original int(UT.getCurvedRange(highest,30,70,1000) * .8).
pub fn slot_spin_price(highest_level: u32) -> u64 {
    let level = highest_level.clamp(1, MAX_LEVEL) as f64 - 1.;
    ((70. + 930. / (29. * 29.) * level * level) * 0.8) as u64
}

fn source_perk_price(level_cost: f64) -> u64 {
    (70. + 930. / 29. * (level_cost - 1.)) as u64
}

// The source's perkAr contains *all* type0..2 perks, including entries with no
// armor display-name. Keep these out of the ordinary armorAr-based shop pool.
pub(super) fn slot_equipment_definition(id: &str) -> Option<&'static AttachmentDefinition> {
    static EQUIPMENT: OnceLock<Vec<AttachmentDefinition>> = OnceLock::new();
    EQUIPMENT
        .get_or_init(|| {
            source_perks()
                .into_iter()
                .filter_map(|a| {
                    if !matches!(a.first()?.as_str(), "0" | "1" | "2") {
                        return None;
                    }
                    let armor_name = unquote(&a[3]);
                    Some(AttachmentDefinition {
                        id: unquote(&a[1]),
                        name: if armor_name.is_empty() {
                            unquote(&a[2])
                        } else {
                            armor_name
                        },
                        description: unquote(&a[7]),
                        armor: true,
                        kind: a[0].parse().ok()?,
                        value: a[4].parse().ok()?,
                        level_cost: a[5].parse().ok()?,
                    })
                })
                .collect()
        })
        .iter()
        .find(|d| d.id == id)
}
fn source_perks() -> Vec<Vec<String>> {
    include_str!("../../../SFH3_datas/scripts/Stats_Perks.as")
        .lines()
        .filter_map(|line| line.trim().strip_prefix("addItem(")?.strip_suffix(");"))
        .map(|line| {
            let mut fields = Vec::new();
            let mut field = String::new();
            let mut quoted = false;
            let mut escaped = false;
            for c in line.chars() {
                if c == '"' && !escaped {
                    quoted = !quoted;
                }
                if c == ',' && !quoted {
                    fields.push(std::mem::take(&mut field));
                } else {
                    field.push(c);
                }
                escaped = c == '\\' && !escaped;
            }
            fields.push(field);
            fields
        })
        .collect()
}
fn unquote(value: &str) -> String {
    value.trim().trim_matches('"').replace("\\'", "'")
}
fn choose<T>(rng: &mut u64, pool: &[T]) -> usize {
    (metagame::random(rng) * pool.len() as f64) as usize
}
fn source_outcome(first: usize, item: usize) -> Option<SlotSymbol> {
    use SlotSymbol::*;
    match first {
        0..=34 => None,
        35..=54 => Some(match item {
            0..=2 => Sfh,
            3..=7 => Sky,
            8..=15 => Star,
            16..=28 => Gun,
            29..=33 => Attach,
            _ => Armor,
        }),
        55..=58 => Some(Money),
        59..=71 => Some(Poop),
        _ => Some(Feast),
    }
}
impl ProfileStore {
    pub fn start_slot_spin(&mut self) -> io::Result<SlotSpin> {
        if self.profile.slot_spin.is_some() || self.profile.slot_prize.is_some() {
            return Err(invalid(
                "Finish the current spin and collect or sell its prize first",
            ));
        }
        let cost = slot_spin_price(self.profile.highest_level());
        if self.profile.credits < cost {
            return Err(invalid("Can not afford!"));
        }
        let mut candidate = self.profile.clone();
        let roll = (metagame::random(&mut candidate.rng_state) * 75.) as usize;
        let item_roll = if (35..55).contains(&roll) {
            (metagame::random(&mut candidate.rng_state) * 39.) as usize
        } else {
            0
        };
        let outcome = source_outcome(roll, item_roll);
        let reels = if let Some(symbol) = outcome {
            [symbol; 3]
        } else {
            let mut reels = std::array::from_fn(|_| {
                SlotSymbol::ALL[choose(&mut candidate.rng_state, &SlotSymbol::ALL)]
            });
            while reels[0] == reels[1] && reels[1] == reels[2] {
                reels[2] = SlotSymbol::ALL[choose(&mut candidate.rng_state, &SlotSymbol::ALL)];
            }
            reels
        };
        let prize = candidate.make_slot_prize(outcome)?;
        candidate.credits -= cost;
        candidate.add_achievement_counter("buy", cost);
        candidate.next_slot_spin = candidate
            .next_slot_spin
            .checked_add(1)
            .ok_or_else(|| invalid("Slot spin sequence exhausted"))?;
        let spin = SlotSpin {
            id: candidate.next_slot_spin,
            cost,
            outcome,
            reels,
            prize,
        };
        candidate.slot_spin = Some(spin.clone());
        self.commit(candidate)?;
        Ok(spin)
    }
    /// Returns false before the source payout frame or after this spin settled.
    /// No frame-by-frame disk writes: a restart replays the same paid spin.
    pub fn finish_slot_spin(&mut self, id: u64, elapsed_ticks: u32) -> io::Result<bool> {
        let Some(spin) = self.profile.slot_spin.as_ref() else {
            return Ok(false);
        };
        if spin.id != id || elapsed_ticks < spin.end_tick() {
            return Ok(false);
        }
        let mut candidate = self.profile.clone();
        let spin = candidate.slot_spin.take().unwrap();
        match spin.outcome {
            Some(SlotSymbol::Money) => {
                candidate.credits = candidate.credits.saturating_add(spin.cost * 2)
            }
            Some(SlotSymbol::Feast) => {
                for hero in &mut candidate.heroes {
                    hero.status = hero.status.saturating_add(50).min(400);
                }
            }
            _ => {}
        }
        candidate.slot_prize = spin.prize;
        self.commit(candidate)?;
        Ok(true)
    }
    pub fn claim_slot_prize(&mut self, sell: bool) -> io::Result<String> {
        let prize = self
            .profile
            .slot_prize
            .as_ref()
            .ok_or_else(|| invalid("No slot prize to collect"))?;
        let name = prize.name();
        if !sell {
            self.profile.check_slot_capacity(prize)?;
        }
        let mut candidate = self.profile.clone();
        let prize = candidate.slot_prize.take().unwrap();
        if sell {
            let price = prize.sell_price();
            candidate.credits = candidate.credits.saturating_add(price);
            candidate.add_achievement_counter("sell", prize.sell_achievement_amount());
        } else {
            match prize {
                SlotPrize::Weapon(item) => candidate.inventory.push(item),
                SlotPrize::Attachment(item) => candidate.attachments.push(item),
                SlotPrize::Junk(_) => unreachable!(),
            }
        }
        self.commit(candidate)?;
        Ok(name)
    }
}
impl Profile {
    pub fn can_take_slot_prize(&self) -> bool {
        self.slot_prize
            .as_ref()
            .is_some_and(|prize| self.check_slot_capacity(prize).is_ok())
    }
    fn make_slot_prize(&mut self, outcome: Option<SlotSymbol>) -> io::Result<Option<SlotPrize>> {
        use SlotSymbol::*;
        if outcome.is_none() {
            return Ok(None);
        }
        // Source consumes this draw at payout even for money, feast and poop.
        let item_level = (self.highest_level() as i32 - 3
            + (metagame::random(&mut self.rng_state) * 4.) as i32)
            .clamp(1, MAX_LEVEL as i32) as u32;
        let prize = match outcome {
            Some(Gun | Star | Sky | Sfh) => {
                let pool: Vec<_> = self
                    .built_blueprints
                    .iter()
                    .filter(|id| weapon_definition(id).is_some())
                    .cloned()
                    .collect();
                if pool.is_empty() {
                    return Err(invalid("No built weapon blueprints available"));
                }
                let id = pool[choose(&mut self.rng_state, &pool)].clone();
                let rarity = match outcome {
                    Some(Star) => 1,
                    Some(Sky) => 2,
                    Some(Sfh) => 3,
                    _ => 0,
                };
                SlotPrize::Weapon(self.next_weapon(&id, item_level, rarity, true))
            }
            Some(Armor | Attach | Poop) => {
                let pool: Vec<_> = source_perks()
                    .into_iter()
                    .filter(|a| match outcome {
                        Some(Armor) => matches!(a[0].as_str(), "0" | "1" | "2"),
                        Some(Attach) => a[0] == "5",
                        _ => a[0] == "9",
                    })
                    .collect();
                if pool.is_empty() {
                    return Err(invalid("Source slot reward pool is empty"));
                }
                let a = &pool[choose(&mut self.rng_state, &pool)];
                if outcome == Some(Poop) {
                    let level_cost: f64 = a[5]
                        .parse()
                        .map_err(|_| invalid("Invalid source junk price"))?;
                    SlotPrize::Junk(SlotJunk {
                        perk_id: unquote(&a[1]),
                        name: unquote(&a[2]),
                        description: unquote(&a[7]),
                        sell_price: source_perk_price(level_cost).div_ceil(2),
                    })
                } else {
                    SlotPrize::Attachment(self.next_attachment(&unquote(&a[1])))
                }
            }
            _ => return Ok(None),
        };
        Ok(Some(prize))
    }
    fn check_slot_capacity(&self, prize: &SlotPrize) -> io::Result<()> {
        let count = match prize {
            SlotPrize::Weapon(item) => {
                let kind = weapon_definition(&item.weapon_id)
                    .ok_or_else(|| invalid("Slot weapon no longer exists"))?
                    .weapon_type;
                self.inventory
                    .iter()
                    .filter(|w| {
                        weapon_definition(&w.weapon_id).is_some_and(|d| d.weapon_type == kind)
                            && !self.heroes.iter().any(|h| {
                                h.primary_item == Some(w.id) || h.secondary_item == Some(w.id)
                            })
                    })
                    .count()
            }
            SlotPrize::Attachment(item) => self
                .attachments
                .iter()
                .filter(|a| {
                    a.is_armor() == item.is_armor()
                        && !self
                            .heroes
                            .iter()
                            .any(|h| h.weapon_mod == Some(a.id) || h.armor_mod == Some(a.id))
                })
                .count(),
            SlotPrize::Junk(_) => return Err(invalid("This slot prize can only be sold")),
        };
        if count >= 24 {
            return Err(invalid(
                "Inventory category is full (24 items); sell the prize or make room",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct TestSave(PathBuf);
    impl TestSave {
        fn new(name: &str) -> Self {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../target")
                .join(format!("sfh-slot-{name}-{}-{stamp}", std::process::id()));
            fs::create_dir_all(&directory).unwrap();
            Self(directory)
        }
        fn file(&self) -> PathBuf {
            self.0.join("profile.json")
        }
        fn store(&self, outcome: Option<SlotSymbol>) -> ProfileStore {
            let mut store = ProfileStore::load_at(self.file());
            store.profile.credits = 100_000;
            store.profile.heroes[0].level = 20;
            store.profile.rng_state = seed_for(outcome);
            store
        }
    }
    impl Drop for TestSave {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn seed_for(outcome: Option<SlotSymbol>) -> u64 {
        (1_u64..100_000)
            .map(|value| value.wrapping_mul(0x9e3779b97f4a7c15))
            .find(|seed| {
                let mut rng = *seed;
                let first = (metagame::random(&mut rng) * 75.) as usize;
                let item = if (35..55).contains(&first) {
                    (metagame::random(&mut rng) * 39.) as usize
                } else {
                    0
                };
                source_outcome(first, item) == outcome
            })
            .expect("Each source outcome must be reachable")
    }
    #[test]
    fn original_two_stage_weights_and_curved_price_are_exact() {
        use SlotSymbol::*;
        let mut primary = BTreeMap::new();
        for first in 0..75 {
            *primary
                .entry(format!("{:?}", source_outcome(first, 0)))
                .or_insert(0) += 1;
        }
        assert_eq!(primary["None"], 35);
        assert_eq!(primary["Some(Sfh)"], 20);
        assert_eq!(primary["Some(Money)"], 4);
        assert_eq!(primary["Some(Poop)"], 13);
        assert_eq!(primary["Some(Feast)"], 3);
        for (outcome, weight) in [
            (Sfh, 3),
            (Sky, 5),
            (Star, 8),
            (Gun, 13),
            (Attach, 5),
            (Armor, 5),
        ] {
            assert_eq!(
                (0..39)
                    .filter(|item| source_outcome(35, *item) == Some(outcome))
                    .count(),
                weight
            );
        }
        assert_eq!(slot_spin_price(1), 56);
        assert_eq!(slot_spin_price(15), 229);
        assert_eq!(slot_spin_price(30), 800);
    }
    #[test]
    fn reels_stop_at_original_frames_and_losses_never_match() {
        let directory = TestSave::new("reels");
        let mut store = directory.store(None);
        let spin = store.start_slot_spin().unwrap();
        assert_eq!(spin.end_tick(), 70);
        assert!(!(spin.reels[0] == spin.reels[1] && spin.reels[1] == spin.reels[2]));
        for (frame, count) in [(29, 0), (30, 1), (34, 1), (35, 2), (39, 2), (40, 3)] {
            assert_eq!(spin.stopped_reels(frame), count);
        }
        let paid = store.profile.credits;
        assert!(!store.finish_slot_spin(spin.id, 69).unwrap());
        assert!(store.finish_slot_spin(spin.id, 70).unwrap());
        assert_eq!(store.profile.credits, paid);
        assert!(store.profile.slot_prize.is_none());
    }
    #[test]
    fn source_audio_cues_are_not_lost_when_presentation_skips_a_frame() {
        let directory = TestSave::new("audio");
        let mut store = directory.store(Some(SlotSymbol::Sfh));
        let spin = store.start_slot_spin().unwrap();
        assert_eq!(spin.sound_cues_between(None, 0), ["S_SlotSpin"]);
        assert_eq!(
            spin.sound_cues_between(Some(29), 40),
            ["S_SlotClick", "S_SlotClick", "S_SlotClick", "S_Win3"]
        );
        assert!(spin.sound_cues_between(Some(40), 149).is_empty());
    }
    #[test]
    fn payment_result_and_money_payout_survive_restart_and_settle_once() {
        let directory = TestSave::new("money");
        let mut store = directory.store(Some(SlotSymbol::Money));
        let initial = store.profile.credits;
        let spin = store.start_slot_spin().unwrap();
        assert_eq!(store.profile.credits, initial - spin.cost);
        assert_eq!(store.profile.achievement_progress("buy"), spin.cost);
        assert!(store.start_slot_spin().is_err());
        let mut restarted = ProfileStore::load_at(directory.file());
        assert_eq!(restarted.profile.slot_spin, Some(spin.clone()));
        assert!(!restarted.finish_slot_spin(spin.id, 99).unwrap());
        assert!(restarted.finish_slot_spin(spin.id, 100).unwrap());
        assert!(!restarted.finish_slot_spin(spin.id, 1000).unwrap());
        assert_eq!(restarted.profile.credits, initial + spin.cost);
        assert!(store.finish_slot_spin(spin.id, 100).is_err());
        let saved = ProfileStore::load_at(directory.file());
        assert_eq!(saved.profile.credits, initial + spin.cost);
        assert!(saved.profile.slot_spin.is_none());
    }
    #[test]
    fn every_source_item_prize_retains_level_rarity_and_claims_only_once() {
        use SlotSymbol::*;
        for outcome in [Armor, Attach, Gun, Star, Sky, Sfh, Poop] {
            let directory = TestSave::new(outcome.source_label());
            let mut store = directory.store(Some(outcome));
            let spin = store.start_slot_spin().unwrap();
            assert_eq!(spin.reels, [outcome; 3]);
            assert_eq!(spin.end_tick(), if outcome == Sfh { 150 } else { 100 });
            assert!(store.finish_slot_spin(spin.id, spin.end_tick()).unwrap());
            let prize = store.profile.slot_prize.clone().unwrap();
            assert!(store.start_slot_spin().is_err());
            match &prize {
                SlotPrize::Weapon(item) => {
                    assert!((17..=20).contains(&item.level));
                    assert_eq!(
                        item.rarity,
                        match outcome {
                            Star => 1,
                            Sky => 2,
                            Sfh => 3,
                            _ => 0,
                        }
                    );
                    assert!(store.profile.built_blueprints.contains(&item.weapon_id));
                }
                SlotPrize::Attachment(item) => assert_eq!(item.is_armor(), outcome == Armor),
                SlotPrize::Junk(item) => {
                    assert!(["poop", "et", "superman"].contains(&item.perk_id.as_str()));
                    assert!(store.claim_slot_prize(false).is_err());
                }
            }
            let mut restarted = ProfileStore::load_at(directory.file());
            assert_eq!(restarted.profile.slot_prize, Some(prize.clone()));
            let credits = restarted.profile.credits;
            restarted.claim_slot_prize(outcome == Poop).unwrap();
            assert!(restarted.claim_slot_prize(false).is_err());
            match prize {
                SlotPrize::Weapon(item) => assert_eq!(restarted.profile.item(item.id), Some(&item)),
                SlotPrize::Attachment(item) => {
                    assert_eq!(restarted.profile.attachment(item.id), Some(&item))
                }
                SlotPrize::Junk(item) => {
                    assert_eq!(restarted.profile.credits, credits + item.sell_price)
                }
            }
        }
    }
    #[test]
    fn selling_odd_priced_junk_credits_ceil_but_counts_floor_toward_achievement() {
        let directory = TestSave::new("junk-sell-rounding");
        let mut store = directory.store(Some(SlotSymbol::Poop));
        // Stats_Perks Doodie lvlCost=.1 produces int price 41. GetItem
        // credits ceil(20.5), while checkAchVariable takes uint(20.5).
        store.profile.slot_prize = Some(SlotPrize::Junk(SlotJunk {
            perk_id: "poop".into(),
            name: "Doodie".into(),
            description: String::new(),
            sell_price: 21,
        }));
        let credits = store.profile.credits;
        store.claim_slot_prize(true).unwrap();
        assert_eq!(store.profile.credits, credits + 21);
        assert_eq!(store.profile.achievement_counters.get("sell"), Some(&20));
    }
    #[test]
    fn feast_heals_all_heroes_by_fifty_with_four_hundred_cap_only_at_frame150() {
        let directory = TestSave::new("feast");
        let mut store = directory.store(Some(SlotSymbol::Feast));
        let mut second = store.profile.heroes[0].clone();
        second.id = 2;
        second.status = 390;
        store.profile.heroes[0].status = 200;
        store.profile.heroes.push(second);
        let spin = store.start_slot_spin().unwrap();
        assert!(!store.finish_slot_spin(spin.id, 149).unwrap());
        assert_eq!(store.profile.heroes[0].status, 200);
        assert!(store.finish_slot_spin(spin.id, 150).unwrap());
        assert_eq!(store.profile.heroes[0].status, 250);
        assert_eq!(store.profile.heroes[1].status, 400);
        assert!(!store.finish_slot_spin(spin.id, 300).unwrap());
    }
    #[test]
    fn source_equipment_pool_includes_unnamed_armor_and_junk_prices_truncate_before_sale() {
        assert!(
            attachment_definition("theif")
                .is_some_and(|item| item.armor && item.name == "Scavenger")
        );
        assert!(!attachment_catalog().iter().any(|item| item.id == "theif"));
        assert_eq!(
            source_perks()
                .iter()
                .filter(|a| matches!(a[0].as_str(), "0" | "1" | "2"))
                .count(),
            30
        );
        // Stats_Perks.cost is int, so truncation precedes GetItem's ceil(cost*.5).
        let prices: Vec<_> = source_perks()
            .into_iter()
            .filter(|a| a[0] == "9")
            .map(|a| {
                let level: f64 = a[5].parse().unwrap();
                ((70. + 930. / 29. * (level - 1.)) as u64).div_ceil(2)
            })
            .collect();
        assert_eq!(prices, [21, 27, 51]);
    }
    #[test]
    fn failed_slot_transactions_roll_back_payment_rng_prize_and_healing() {
        let directory = TestSave::new("failed");
        let mut store = directory.store(Some(SlotSymbol::Sfh));
        store.save().unwrap();
        store.read_only = true;
        let before = serde_json::to_value(&store.profile).unwrap();
        assert!(store.start_slot_spin().is_err());
        assert_eq!(serde_json::to_value(&store.profile).unwrap(), before);
        store.read_only = false;
        let spin = store.start_slot_spin().unwrap();
        store.read_only = true;
        let paid = serde_json::to_value(&store.profile).unwrap();
        assert!(store.finish_slot_spin(spin.id, 150).is_err());
        assert_eq!(serde_json::to_value(&store.profile).unwrap(), paid);
        store.read_only = false;
        store.finish_slot_spin(spin.id, 150).unwrap();
        store.read_only = true;
        let awarded = serde_json::to_value(&store.profile).unwrap();
        assert!(store.claim_slot_prize(false).is_err());
        assert_eq!(serde_json::to_value(&store.profile).unwrap(), awarded);
    }
}
