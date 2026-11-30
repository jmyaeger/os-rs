use rand::{Rng, rngs::SmallRng};
use std::{
    cmp::{max, min},
    ops::RangeInclusive,
};

use crate::{
    combat::{attacks::standard::Hit, thralls::Thrall},
    constants,
    types::{
        equipment::CombatType,
        monster::Monster,
        player::Player,
        spells::{Spell, StandardSpell},
    },
    utils::math::Fraction,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MinHit {
    value: u32,
    accurate_only: bool,
}

impl MinHit {
    pub fn accurate_only(value: u32) -> Self {
        Self {
            value,
            accurate_only: true,
        }
    }

    pub fn include_inaccurate(value: u32) -> Self {
        Self {
            value,
            accurate_only: false,
        }
    }

    pub fn apply(min_hit: Option<Self>, hit: Hit, transformed: u32) -> Hit {
        if let Some(mh) = min_hit
            && (!mh.accurate_only || hit.success)
        {
            Hit::new(max(transformed, mh.value), hit.success)
        } else {
            Hit::new(transformed, hit.success)
        }
    }
}

/// Transforms applied by NPCs to incoming damage
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformFn {
    /// Scale the damage by a factor, with an optional minimum after scaling
    Scale {
        factor: Fraction,
        min_hit: Option<MinHit>,
    },
    /// Clamp the damage at lower and/or upper bounds
    Clamp { low: Option<u32>, high: Option<u32> },
    /// Add a flat amount of damage
    Add(u32),
    /// Subtract a flat amount of damage, with an optional minimum after scaling
    Subtract { amt: u32, min_hit: Option<MinHit> },
    /// Subtract a scaled amount of the original damage (e.g., subtract 1/3 of damage)
    SubtractScaled {
        factor: Fraction,
        min_hit: Option<MinHit>,
    },
    /// Reroll damage that is above a threshold to be in [low, high] (e.g., Zulrah)
    RerollAbove { above: u32, low: u32, high: u32 },
    /// Roll a number in [low, high] and take the lower of that and the original damage
    MinWithRoll {
        low: u32,
        high: u32,
        min_hit: Option<MinHit>,
    },
}

impl TransformFn {
    // Separate out the range over which the transform rolls, if applicable, for the purpose
    // of separating out the different outcomes for the DPS calc
    fn roll_range(self, hit: Hit) -> Option<RangeInclusive<u32>> {
        match self {
            Self::MinWithRoll { low, high, .. } if hit.damage > low => Some(low..=high),
            Self::RerollAbove { above, low, high } if hit.damage > above => Some(low..=high),
            _ => None,
        }
    }

    // Apply the transform function in the case of a specific damage roll, if applicable
    fn apply_with_roll(self, hit: Hit, roll: Option<u32>) -> Hit {
        match self {
            Self::MinWithRoll { min_hit, .. } => {
                let rolled = roll.map_or(hit.damage, |r| min(hit.damage, r));
                MinHit::apply(min_hit, hit, rolled)
            }
            Self::RerollAbove { .. } => roll.map_or(hit, |r| Hit::new(r, hit.success)),
            Self::Scale { factor, min_hit } => {
                MinHit::apply(min_hit, hit, factor.multiply_to_int(hit.damage))
            }
            Self::Add(amt) => Hit::new(hit.damage + amt, hit.success),
            Self::Clamp { low, high } => {
                let transformed = max(low.unwrap_or(0), hit.damage);
                if let Some(high) = high {
                    Hit::new(min(transformed, high), hit.success)
                } else {
                    Hit::new(transformed, hit.success)
                }
            }
            Self::Subtract { amt, min_hit } => {
                MinHit::apply(min_hit, hit, hit.damage.saturating_sub(amt))
            }
            Self::SubtractScaled { factor, min_hit } => MinHit::apply(
                min_hit,
                hit,
                hit.damage
                    .saturating_sub(factor.multiply_to_int(hit.damage)),
            ),
        }
    }

    /// Apply the damage transform in the context of a simulation, returning one Hit (non-deterministic)
    #[must_use]
    pub fn apply(self, hit: Hit, rng: &mut SmallRng) -> Hit {
        let roll = self.roll_range(hit).map(|r| rng.random_range(r));
        self.apply_with_roll(hit, roll)
    }

    /// Apply the damage transform in the context of the DPS calc, returning all of the possible outcomes
    /// and their associated probabilities.
    pub fn outcomes(self, hit: Hit) -> impl Iterator<Item = (f64, Hit)> {
        let range = self.roll_range(hit);
        let n = range.as_ref().map_or(1, |r| r.clone().count());
        let p = 1.0 / n as f64;
        let rolls: Vec<Option<u32>> = match range {
            Some(r) => r.map(Some).collect(),
            None => vec![None],
        };
        rolls
            .into_iter()
            .map(move |roll| (p, self.apply_with_roll(hit, roll)))
    }

    pub fn scale(numer: i32, denom: i32, min_hit: Option<MinHit>) -> Self {
        Self::Scale {
            factor: Fraction::new(numer, denom).expect("valid fraction"),
            min_hit,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum DamageSource<'a> {
    Attack(&'a Player),
    Burn,
    Poison,
    Recoil,
    Thrall(Thrall),
    Venom,
}

#[derive(Debug, Clone, Copy)]
pub struct DamageType<'a> {
    pub combat_type: CombatType,
    pub source: DamageSource<'a>,
}

impl<'a> DamageType<'a> {
    pub fn attack(player: &'a Player) -> Self {
        Self {
            combat_type: player.combat_type(),
            source: DamageSource::Attack(player),
        }
    }

    pub fn attack_with_type(player: &'a Player, combat_type: CombatType) -> Self {
        Self {
            combat_type,
            source: DamageSource::Attack(player),
        }
    }

    pub fn burn() -> Self {
        Self {
            combat_type: CombatType::Ranged,
            source: DamageSource::Burn,
        }
    }

    pub fn poison() -> Self {
        Self {
            combat_type: CombatType::None,
            source: DamageSource::Poison,
        }
    }

    pub fn recoil() -> Self {
        Self {
            combat_type: CombatType::None,
            source: DamageSource::Recoil,
        }
    }

    pub fn venom() -> Self {
        Self {
            combat_type: CombatType::None,
            source: DamageSource::Venom,
        }
    }

    pub fn thrall(thrall: Thrall) -> Self {
        let combat_type = match thrall {
            Thrall::LesserMagic | Thrall::SuperiorMagic | Thrall::GreaterMagic => CombatType::Magic,
            Thrall::LesserMelee | Thrall::SuperiorMelee | Thrall::GreaterMelee => CombatType::Crush,
            Thrall::LesserRanged | Thrall::SuperiorRanged | Thrall::GreaterRanged => {
                CombatType::Ranged
            }
        };
        Self {
            combat_type,
            source: DamageSource::Thrall(thrall),
        }
    }

    pub fn is_melee(&self) -> bool {
        self.combat_type.is_melee()
    }

    pub fn is_ranged(&self) -> bool {
        self.combat_type.is_ranged()
    }

    pub fn is_magic(&self) -> bool {
        self.combat_type.is_magic()
    }

    pub fn player(&self) -> Option<&'a Player> {
        match self.source {
            DamageSource::Attack(p) => Some(p),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NpcTransform {
    Zulrah,
    Seren,
    Kraken,
    VerzikP1,
    Tekton,
    GlowingCrystal,
    OlmHead,
    OlmMeleeHand,
    OlmMageHand,
    IceDemon,
    Slagilith,
    Zogre,
    Corp,
    VampyreT2,
    HueycoatlTail,
}

impl NpcTransform {
    pub fn for_monster(monster: &Monster) -> Option<Self> {
        if monster.vampyre_tier() == Some(2) {
            return Some(Self::VampyreT2);
        }

        let id = monster.id();
        match id {
            id if constants::ZULRAH_IDS.contains(&id) => Some(Self::Zulrah),
            id if constants::SEREN_IDS.contains(&id) => Some(Self::Seren),
            id if constants::KRAKEN_IDS.contains(&id) => Some(Self::Kraken),
            id if constants::VERZIK_P1_IDS.contains(&id) => Some(Self::VerzikP1),
            id if constants::TEKTON_IDS.contains(&id) => Some(Self::Tekton),
            constants::GLOWING_CRYSTAL_ID => Some(Self::GlowingCrystal),
            id if constants::OLM_HEAD_IDS.contains(&id) => Some(Self::OlmHead),
            id if constants::OLM_MELEE_HAND_IDS.contains(&id) => Some(Self::OlmMeleeHand),
            id if constants::OLM_MAGE_HAND_IDS.contains(&id) => Some(Self::OlmMageHand),
            id if constants::ICE_DEMON_IDS.contains(&id) => Some(Self::IceDemon),
            id if constants::SLAGILITH_IDS.contains(&id) => Some(Self::Slagilith),
            id if constants::ZOGRE_IDS.contains(&id) => Some(Self::Zogre),
            constants::CORP_ID => Some(Self::Corp),
            constants::HUEYCOATL_TAIL_ID => Some(Self::HueycoatlTail),
            _ => None,
        }
    }

    pub fn transform_fn(&self, dmg: DamageType) -> Option<TransformFn> {
        match self {
            Self::Zulrah => Some(TransformFn::RerollAbove {
                above: 50,
                low: 45,
                high: 50,
            }),
            Self::Seren => Some(TransformFn::MinWithRoll {
                low: 22,
                high: 24,
                min_hit: None,
            }),
            Self::Kraken => {
                dmg.is_ranged()
                    .then_some(TransformFn::scale(1, 7, Some(MinHit::accurate_only(1))))
            }
            // Note: Tekton's ranged immunity should be caught when checking for immunities
            Self::Tekton => {
                dmg.is_magic()
                    .then_some(TransformFn::scale(1, 5, Some(MinHit::accurate_only(1))))
            }
            Self::Corp => match dmg.source {
                DamageSource::Attack(player) if player.is_using_corpbane_weapon() => None,
                _ => Some(TransformFn::scale(1, 2, None)),
            },
            Self::Zogre => {
                if let DamageSource::Attack(player) = dmg.source {
                    if player.attrs.spell == Some(Spell::Standard(StandardSpell::CrumbleUndead)) {
                        Some(TransformFn::scale(1, 2, None))
                    } else if !player.is_using_brutal_arrows() {
                        Some(TransformFn::scale(1, 4, None))
                    } else {
                        None
                    }
                } else {
                    // TODO: confirm behavior with burn, poison, etc.
                    Some(TransformFn::scale(1, 4, None))
                }
            }
            Self::GlowingCrystal => dmg.is_magic().then_some(TransformFn::scale(1, 3, None)),
            Self::HueycoatlTail => {
                if let DamageSource::Attack(player) = dmg.source {
                    let using_crush = player.combat_type() == CombatType::Crush
                        && player.bonuses.attack.crush > player.bonuses.attack.stab
                        && player.bonuses.attack.crush > player.bonuses.attack.slash;
                    let buffed = using_crush || player.is_using_earth_spell();
                    let high = if buffed { 9 } else { 4 };
                    let min_hit = if buffed {
                        Some(MinHit::include_inaccurate(1))
                    } else {
                        None
                    };
                    Some(TransformFn::MinWithRoll {
                        low: 0,
                        high,
                        min_hit,
                    })
                } else {
                    // TODO: confirm behavior with burn, poison, etc.
                    Some(TransformFn::MinWithRoll {
                        low: 0,
                        high: 4,
                        min_hit: None,
                    })
                }
            }
            Self::IceDemon => {
                if !dmg
                    .player()
                    .is_some_and(|p| p.is_using_demonbane() || p.is_using_fire_spell())
                {
                    Some(TransformFn::scale(1, 3, None))
                } else {
                    None
                }
            }
            Self::OlmHead => {
                (dmg.is_magic() || dmg.is_melee()).then_some(TransformFn::scale(1, 3, None))
            }
            Self::OlmMageHand => {
                (dmg.is_ranged() || dmg.is_melee()).then_some(TransformFn::scale(1, 3, None))
            }
            Self::OlmMeleeHand => {
                (dmg.is_magic() || dmg.is_ranged()).then_some(TransformFn::scale(1, 3, None))
            }
            Self::Slagilith => (!dmg
                .player()
                .is_some_and(|p| p.gear.weapon.name.contains("pickaxe")))
            .then_some(TransformFn::scale(1, 3, None)),
            Self::VampyreT2 => {
                if let Some(player) = dmg.player() {
                    if player.is_using_vampyrebane(2) {
                        None
                    } else if player.is_wearing("Efaritay's aid", None) {
                        Some(TransformFn::scale(1, 2, None))
                    } else if player.is_wearing_silver_weapon() {
                        Some(TransformFn::Clamp {
                            low: None,
                            high: Some(10),
                        })
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            Self::VerzikP1 => {
                if dmg
                    .player()
                    .is_some_and(|p| p.is_wearing("Dawnbringer", None))
                {
                    None
                } else {
                    let high = if dmg.is_melee() { 10 } else { 3 };
                    Some(TransformFn::MinWithRoll {
                        low: 0,
                        high,
                        min_hit: None,
                    })
                }
            }
        }
    }
}
