use crate::types::{food::Foods, potions::Potion};

#[derive(Debug, Clone)]
pub struct SimPlan {
    pub trips: usize,
    pub trip_cfg: TripConfig,
    pub include_failure_stats: bool,
}

#[derive(Debug, Clone)]
pub struct TripConfig {
    pub end_condition: TripEnd,
    pub between_kills: Interlude,
    pub between_trips: Interlude,
}

#[derive(Debug, Clone)]
pub struct Interlude {
    pub actions: Vec<RestoreAction>,
    pub ticks: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestoreAction {
    HousePool,
    FeroxPool,
    ElidinisStatuette,
    EatToFull { food: Foods, avoid_overeating: bool },
    EatFood { food: Foods, n: u8 },
    Drink { potion: Potion, n: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TripEnd {
    Kills(u32),
    FoodBelow(u32),
    HpBelow(u32),
    PrayerDosesBelow(u32),
}
