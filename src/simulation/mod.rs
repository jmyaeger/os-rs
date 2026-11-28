use rand::rngs::SmallRng;

use crate::{
    error::SimulationError,
    simulation::{
        entity::{NpcIndex, PlayerIndex},
        input::PlayerInput,
        results::KillStats,
        world::World,
    },
    utils::logging::FightRecorder,
};

pub mod entity;
pub mod fights;
pub mod input;
pub mod results;
pub mod world;

/// The Fight trait describes all of the state and behavior specific to one specific
/// encounter. It needs to be implemented for each simulation being written here.
pub trait Fight {
    /// State relevant to that specific fight.
    type State;

    /// Initialize the `World` with all of the relevant NPCs, and also perform any pre-sim
    /// validations (like checking if a player has non-Gauntlet equipment or potion boosts
    /// during the Corrupted Gauntlet sims, or if the monster is immune to the player).
    fn build_world(&self) -> Result<World, SimulationError>;

    /// Simulate the client input of the player. This includes eating/drinking potions, switching gear,
    /// clicking the spec bar/orb, clicking to move, targeting a new NPC, etc.
    fn player_input(
        &self,
        p: PlayerIndex,
        world: &World,
        state: &mut Self::State,
        buffer: &mut Vec<(PlayerIndex, PlayerInput)>,
    ) -> Vec<PlayerInput>;

    /// Perform all of the actions in an NPC's "turn" specific to that NPC (i.e., not generic things like
    /// processing timers and queues).
    /// The default implementation is an empty function, which will be used for single-way simulations.
    fn npc_script(&self, _n: NpcIndex, _w: &mut World, _s: &mut Self::State, _c: &mut TickCtx) {}

    /// Whether the fight has been successfully completed. Defaults to checking that all monsters in the world have died.
    fn is_complete(&self, world: &World, _s: &Self::State) -> bool {
        world.all_monsters_dead()
    }

    /// The condition that must be satisfied for the fight to be considered a failure. Defaults to one player dying.
    fn failure_condition(&self) -> FailureCondition {
        FailureCondition::SomePlayersDead(1)
    }

    /// Whether the player(s) have failed to complete the fight.
    fn is_failure(&self, world: &World, _s: &Self::State) -> bool {
        self.failure_condition().is_satisfied(world)
    }
}

#[derive(Debug)]
pub struct TickCtx<'a> {
    pub rng: &'a mut SmallRng,
    pub log: FightRecorder<'a>,
    pub stats: &'a mut KillStats,
}

#[derive(Debug)]
pub enum FightOutcome {
    Success,
    Failure,
    Error(SimulationError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FailureCondition {
    AllPlayersDead,
    SomePlayersDead(usize),
}

impl FailureCondition {
    pub fn is_satisfied(&self, world: &World) -> bool {
        match self {
            Self::AllPlayersDead => world.all_players_dead(),
            Self::SomePlayersDead(n) => world.n_players_dead(*n),
        }
    }
}
