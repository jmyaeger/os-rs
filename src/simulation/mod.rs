use rand::{Rng, rngs::SmallRng};

use crate::{
    combat::{attacks::AttackCtx, transforms::DamageType},
    constants::THRALL_ATTACK_SPEED,
    error::SimulationError,
    simulation::{
        entity::{EntityIndex, Npc, NpcIndex, PlayerIndex},
        input::PlayerInput,
        plan::SimPlan,
        queue::{QueueEntry, QueuedAction},
        results::{KillResult, SimResults},
        world::World,
    },
    utils::logging::FightRecorder,
};

pub mod entity;
pub mod fights;
pub mod input;
pub mod plan;
pub mod queue;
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

    /// Thralls should be handled separately since their script will remain the same across simulations
    fn thrall_script(&self, thrall_idx: NpcIndex, world: &mut World, ctx: &mut TickCtx) {
        let Npc::Thrall(thrall) = world.npc(thrall_idx) else {
            return;
        };
        let (owner, hit_delay) = (thrall.owner, thrall.hit_delay);
        let Some(target_idx) = world.player(owner).state.target else {
            return;
        };

        let thrall_type = thrall.variant;
        let mut hit = thrall.attack(ctx.rng);
        if let Npc::Monster(monster) = world.npc_mut(target_idx) {
            hit = monster.transform_hit(hit, DamageType::thrall(thrall_type), ctx.rng);
            monster.queue.push(QueueEntry {
                delay: hit_delay,
                source: EntityIndex::Npc(thrall_idx),
                action: QueuedAction::Damage(hit.damage),
            });
        }

        if let Npc::Thrall(t) = world.npc_mut(thrall_idx) {
            t.next_attack_tick += THRALL_ATTACK_SPEED as u32;
        }
    }

    /// Perform the player's attack/interaction script. For most fights, this will probably just
    /// use the default implementation where the player performs an attack, but individual fights
    /// can override it if needed.
    fn player_script(
        &self,
        idx: PlayerIndex,
        world: &mut World,
        _state: &mut Self::State,
        ctx: &mut TickCtx,
    ) {
        let now = world.tick;

        let Some(monster_idx) = world.player(idx).state.target else {
            return;
        };

        let (player, npc) = world.player_and_npc_mut(idx, monster_idx);
        let Npc::Monster(monster) = npc else {
            return;
        };

        let mut attack_ctx = AttackCtx::new(now, idx, ctx.rng);

        let use_spec = std::mem::take(&mut player.state.spec_enabled);
        let attack = match player.spec {
            Some(spec) if use_spec => {
                if let Some(cost) = player.gear.weapon.spec_cost
                    && player.stats.spec.has_enough(cost)
                {
                    spec
                } else {
                    player.attack
                }
            }
            _ => player.attack,
        };

        let hit = attack(player, monster, &mut attack_ctx);

        if player.is_wearing("Amulet of blood fury", None) && ctx.rng.random_range(0..5) == 0 {
            let heal_amount = hit.damage * 3 / 10;
            player.heal(heal_amount, None);
        }

        player.state.first_attack = false;
        player.state.last_attack_hit = hit.success;

        monster.queue.push(QueueEntry {
            delay: 0,
            source: EntityIndex::Player(idx),
            action: QueuedAction::Damage(hit.damage),
        });

        player.state.next_attack_tick = now + player.gear.weapon.speed.as_delay();
    }

    /// Process fight-specific NPC timers
    fn npc_timers(&self, _n: NpcIndex, _w: &mut World, _s: &mut Self::State, _c: &mut TickCtx) {}

    /// Process fight-specific player timers
    fn player_timers(
        &self,
        _p: PlayerIndex,
        _w: &mut World,
        _s: &mut Self::State,
        _c: &mut TickCtx,
    ) {
    }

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
    pub result: &'a mut KillResult,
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

#[derive(Debug, Clone)]
pub struct Simulation<F: Fight> {
    plan: SimPlan,
    fight: F,
    template: World,
    world: World,
}

impl<F: Fight> Simulation<F> {
    pub fn new(plan: SimPlan, fight: F) -> Result<Self, SimulationError> {
        let template = fight.build_world()?;
        let world = template.clone();
        Ok(Self {
            plan,
            fight,
            template,
            world,
        })
    }

    pub fn run(&mut self) -> Result<SimResults, SimulationError> {
        todo!()
    }
}
