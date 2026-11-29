use crate::simulation::entity::EntityIndex;

#[derive(Debug, Clone, PartialEq)]
pub enum QueuedAction {
    Damage(u32),
    Burn(u32),
    Heal(u32),
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueueEntry {
    pub delay: u32,
    pub source: EntityIndex,
    pub action: QueuedAction,
}
