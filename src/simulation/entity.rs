use crate::{combat::thralls::Thrall, types::monster::Monster};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct PlayerIndex(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct NpcIndex(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntityIndex {
    Player(PlayerIndex),
    Npc(NpcIndex),
}

#[derive(Debug, Clone, Copy)]
pub struct ThrallNpc {
    pub variant: Thrall,
    pub owner: PlayerIndex,
    pub hit_delay: u32,
    pub next_attack_tick: u32,
}

#[derive(Debug, Clone)]
pub enum Npc {
    Monster(Monster),
    Thrall(ThrallNpc),
}
