//! `Player` methods for manipulating `Player` stats and effects during combat.
use std::cmp::min;

use super::Player;
use crate::combat::attacks::effects::CombatEffect;
use crate::constants;
use crate::simulation::entity::NpcIndex;
use crate::types::prayers::Prayer;
use crate::types::timers::Timer;
use crate::utils::math::Fraction;

#[derive(Debug, Clone, PartialEq)]
pub struct RondacheState {
    charges: u32,
    cd: Timer,
    decay_timer: Timer,
}

impl Default for RondacheState {
    fn default() -> Self {
        Self {
            charges: 0,
            cd: Timer::new(None),
            decay_timer: Timer::new(Some(constants::RONDACHE_DECAY_TICKS)),
        }
    }
}

impl RondacheState {
    pub fn charge(&mut self, damage: u32) {
        if !self.cd.is_active() {
            let charges_to_add = min(damage, 2);
            self.charges = min(20, self.charges + charges_to_add);
            self.cd.set_duration(constants::RONDACHE_CD_SHORT);
            self.cd.activate();
            if !self.decay_timer.is_active() {
                self.decay_timer.activate();
            }
        }
    }

    pub fn get_charges(&self) -> u32 {
        self.charges
    }

    pub fn advance_tick(&mut self) {
        self.cd.increment();
        self.decay_timer.increment();

        if !self.decay_timer.is_active() {
            self.charges = self.charges.saturating_sub(1);
            if self.charges > 0 {
                self.decay_timer.activate();
            }
        }
    }

    pub fn is_capped(&self) -> bool {
        self.charges == 20
    }

    pub fn off_cooldown(&self) -> bool {
        !self.cd.is_active()
    }

    pub fn can_spec(&self) -> bool {
        self.charges >= constants::RONDACHE_MIN_SPEC_CHARGES
    }

    pub fn spec(&mut self) -> u32 {
        let factor = Fraction::new(100 + self.charges as i32, 100).expect("valid fraction");
        let damage = factor.multiply_to_int(self.charges);
        self.charges = 0;
        // TODO: wiki says 8 second cooldown after spec, but is it 13 or 14 ticks?
        self.cd.set_duration(constants::RONDACHE_CD_LONG);
        self.cd.activate();
        self.decay_timer.reset();

        damage
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlayerState {
    pub first_attack: bool,
    pub last_attack_hit: bool,
    pub current_hp: Option<u32>,
    pub rondache: RondacheState,
    pub zoryas_speedups: u32,
    pub spec_enabled: bool,
    pub target: Option<NpcIndex>,
    pub next_attack_tick: u32,
    pub next_eat_tick: u32,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            first_attack: true,
            last_attack_hit: true,
            current_hp: None,
            rondache: RondacheState::default(),
            zoryas_speedups: 0,
            spec_enabled: false,
            target: None,
            next_attack_tick: 0,
            next_eat_tick: 0,
        }
    }
}

impl Player {
    pub fn heal(&mut self, amount: u32, overheal_hp: Option<u32>) {
        // Heals the player by the specified amount (with optional maximum overheal)
        self.stats.hitpoints.restore(amount, overheal_hp);
    }

    pub fn regen_all_stats(&mut self) {
        if self.stats.hitpoints.current < self.stats.hitpoints.max() {
            let wearing_hp_cape =
                self.is_wearing_any(vec![("Hitpoints cape", None), ("Hitpoints cape(t)", None)]);
            let wearing_regen_bracelet = self.is_wearing("Regen bracelet", None);
            let using_rapid_heal = self.prayers.contains_prayer(Prayer::RapidHeal);
            let heal_amount = if using_rapid_heal {
                if wearing_regen_bracelet { 2 } else { 1 }
            } else if wearing_hp_cape && wearing_regen_bracelet {
                4
            } else if wearing_hp_cape || wearing_regen_bracelet {
                2
            } else {
                1
            };
            self.stats.hitpoints.restore(heal_amount, None);
        }

        if self.stats.attack.current < self.stats.attack.max() {
            self.stats.attack.restore(1, None);
        }

        if self.stats.strength.current < self.stats.strength.max() {
            self.stats.strength.restore(1, None);
        }

        if self.stats.defence.current < self.stats.defence.max() {
            self.stats.defence.restore(1, None);
        }

        if self.stats.ranged.current < self.stats.ranged.max() {
            self.stats.ranged.restore(1, None);
        }

        if self.stats.magic.current < self.stats.magic.max() {
            self.stats.magic.restore(1, None);
        }
    }

    pub fn take_damage(&mut self, amount: u32) {
        // Takes damage, capping at 0 HP
        self.stats.hitpoints.drain(amount);
    }

    pub fn clear_inactive_effects(&mut self) {
        self.active_effects.retain(|event| match event {
            CombatEffect::Poison { tick_counter, .. }
            | CombatEffect::Venom { tick_counter, .. }
            | CombatEffect::Burn { tick_counter, .. }
            | CombatEffect::DelayedHeal { tick_counter, .. }
            | CombatEffect::DamageOverTime { tick_counter, .. } => tick_counter.is_some(),
            CombatEffect::DelayedAttack { tick_delay, .. }
            | CombatEffect::DelayedBurn {
                tick_delay,
                burn_ticks: _,
            } => tick_delay.is_some(),
        });
    }

    pub fn restore_prayer(&mut self, amount: u32, max_level: Option<u32>) {
        let cap = max_level.unwrap_or(self.stats.prayer.max());
        self.stats
            .prayer
            .restore(amount, Some(cap - self.stats.prayer.max()));
    }
}
