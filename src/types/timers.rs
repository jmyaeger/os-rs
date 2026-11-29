use crate::constants;

pub type Tick = u32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerMode {
    Once,
    Repeating,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timer {
    last: Option<Tick>,
    interval: u32,
    mode: TimerMode,
}

impl Timer {
    pub fn once(interval: u32) -> Self {
        Self {
            last: None,
            interval,
            mode: TimerMode::Once,
        }
    }

    pub fn repeating(interval: u32) -> Self {
        Self {
            last: None,
            interval,
            mode: TimerMode::Repeating,
        }
    }

    pub fn is_active(&self, now: Tick) -> bool {
        match (self.last, self.mode) {
            (None, _) => false,
            (Some(s), TimerMode::Once) => now < s + self.interval,
            (Some(_), TimerMode::Repeating) => true,
        }
    }

    pub fn start(&mut self, now: Tick) {
        self.last = Some(now);
    }

    pub fn restart(&mut self, now: Tick, interval: u32) {
        self.interval = interval;
        self.start(now);
    }

    pub fn start_if_inactive(&mut self, now: Tick) {
        if !self.is_active(now) {
            self.start(now);
        }
    }

    pub fn stop(&mut self) {
        self.last = None;
    }

    pub fn set_interval(&mut self, interval: u32) {
        self.interval = interval;
    }

    pub fn poll(&mut self, now: Tick) -> bool {
        let Some(last) = self.last else {
            return false;
        };
        if now < last + self.interval {
            return false;
        }
        self.last = match self.mode {
            TimerMode::Once => None,
            TimerMode::Repeating => Some(now),
        };
        true
    }

    pub fn ticks_remaining(&self, now: Tick) -> u32 {
        self.last
            .map_or(0, |s| (s + self.interval).saturating_sub(now))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlayerTimers {
    pub stat_regen: Timer,
    pub hp_regen: Timer,
    pub spec_regen: Timer,
    pub rondache_decay: Timer,
    pub rondache_cd: Timer,
    pub death_charge_cd: Timer,
    pub surge_potion_cd: Timer,
}

impl Default for PlayerTimers {
    fn default() -> Self {
        let mut regen = Timer::repeating(constants::DEFAULT_STAT_REGEN_TICKS);
        regen.start(0);
        Self {
            stat_regen: regen,
            hp_regen: regen,
            spec_regen: Timer::repeating(constants::SPEC_REGEN_TICKS),
            rondache_decay: Timer::repeating(constants::RONDACHE_DECAY_TICKS),
            rondache_cd: Timer::once(constants::RONDACHE_CD_SHORT),
            death_charge_cd: Timer::once(constants::DEATH_CHARGE_CD),
            surge_potion_cd: Timer::once(constants::SURGE_POTION_CD),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct NpcTimers {
    pub regen: Timer,
    pub freeze: Timer,
    pub freeze_immunity: Timer,
    pub poison: Timer,
}

impl Default for NpcTimers {
    fn default() -> Self {
        let mut regen = Timer::repeating(constants::DEFAULT_STAT_REGEN_TICKS);
        regen.start(0);
        Self {
            regen,
            // Needs to be manually set based on the freezing spell and NPC's freeze resistance
            freeze: Timer::once(0),
            freeze_immunity: Timer::once(5), // note: needs to be set to 2 for grasp spells
            poison: Timer::repeating(30),
        }
    }
}
