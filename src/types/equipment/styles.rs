//! Types related to a weapon's combat options.
use serde::{Deserialize, Serialize};
use strum_macros::{Display, EnumIter};

// Combat types, e.g., stab, slash, crush, magic, etc.
#[derive(Debug, PartialEq, Eq, Hash, Default, Copy, Clone, EnumIter, Deserialize, Display)]
pub enum CombatType {
    None,
    Stab,
    Slash,
    #[default]
    Crush, // Default because unarmed (punch) uses crush
    #[strum(to_string = "Light Ranged")]
    Light,
    #[strum(to_string = "Standard Ranged")]
    Standard,
    #[strum(to_string = "Heavy Ranged")]
    Heavy,
    Magic,
    Ranged,
}

impl CombatType {
    pub fn is_melee(&self) -> bool {
        matches!(self, Self::Stab | Self::Slash | Self::Crush)
    }

    pub fn is_ranged(&self) -> bool {
        matches!(
            self,
            Self::Light | Self::Standard | Self::Heavy | Self::Ranged
        )
    }

    pub fn is_magic(&self) -> bool {
        *self == Self::Magic
    }
}

// Combat stance (determines stance bonus)
#[derive(Debug, PartialEq, Eq, Hash, Default, Copy, Clone, Deserialize, Display)]
pub enum CombatStance {
    None,
    #[default]
    Accurate, // Default because punch uses accurate stance
    Aggressive,
    Defensive,
    Controlled,
    Rapid,
    Longrange,
    #[strum(to_string = "Short Fuse")]
    ShortFuse,
    #[strum(to_string = "Medium Fuse")]
    MediumFuse,
    #[strum(to_string = "Long Fuse")]
    LongFuse,
    #[strum(to_string = "Defensive Autocast")]
    DefensiveAutocast,
    Autocast,
    #[strum(to_string = "Manual Cast")]
    ManualCast,
}

// Name of the combat style as seen in the weapon interface
#[derive(Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize, Clone, Copy, Display)]
pub enum CombatStyle {
    Chop,
    Slash,
    Smash,
    Block,
    Hack,
    Lunge,
    Swipe,
    Pound,
    Pummel,
    Spike,
    Impale,
    Stab,
    Jab,
    Fend,
    Bash,
    Reap,
    #[default]
    Punch,
    Kick,
    Flick,
    Lash,
    Deflect,
    Accurate,
    Rapid,
    Longrange,
    #[strum(to_string = "Short Fuse")]
    ShortFuse,
    #[strum(to_string = "Medium Fuse")]
    MediumFuse,
    #[strum(to_string = "Long Fuse")]
    LongFuse,
    #[strum(to_string = "Defensive Spell")]
    DefensiveSpell,
    #[strum(to_string = "Manual Cast")]
    ManualCast,
    Spell,
    Scorch,
    Flare,
    Blaze,
    Melee,
    Ranged,
    Magic,
    Poke,
    #[strum(to_string = "Aim and Fire")]
    AimAndFire,
    Explosive,
    Flamer,
    #[strum(to_string = "Thrust (Accurate)")]
    ThrustAccurate,
    #[strum(to_string = "Thrust (Aggressive)")]
    ThrustAggressive,
}

// Contains the type and stance, to be associated with a CombatStyle
#[derive(Debug, PartialEq, Eq, Hash, Default, Deserialize, Clone)]
pub struct CombatOption {
    pub combat_type: CombatType,
    pub stance: CombatStance,
}

impl CombatOption {
    pub fn new(combat_type: CombatType, stance: CombatStance) -> Self {
        CombatOption {
            combat_type,
            stance,
        }
    }
}
