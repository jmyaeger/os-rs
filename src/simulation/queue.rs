use crate::simulation::entity::EntityIndex;

#[derive(Debug, Clone, PartialEq)]
pub enum QueuedAction {
    Damage(u32),
    Burn(u32),
    Heal {
        amount: u32,
        overheal: bool,
    },
    InflictBurn {
        target: EntityIndex,
        duration: u32,
        first_hit_delay: u32,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct QueueEntry {
    pub delay: u32,
    pub source: EntityIndex,
    pub action: QueuedAction,
}

/// Mechanism for adding a queue entry to a different entity while processing one
/// entity's queue.
#[derive(Debug, Clone, PartialEq)]
pub struct OutgoingAction {
    pub target: EntityIndex,
    pub entry: QueueEntry,
}
