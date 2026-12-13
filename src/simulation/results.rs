#[derive(Debug, Clone)]
pub struct KillResult {
    pub ttk_ticks: i32,
    pub hit_attempts: u32,
    pub hit_count: u32,
    pub hit_amounts: Vec<u32>,
    pub food_eaten: u32,
    pub damage_taken: u32,
    pub leftover_burn: u32,
    pub thrall_damage: u32,
}

#[derive(Debug, Clone)]
pub struct TripResult {
    pub kills: u32,
    pub total_ticks: u32,
    pub died: bool,
    pub food_eaten: u32,
}

#[derive(Debug, Clone, Default)]
pub struct SimResults {
    pub ttks_ticks: Vec<i32>,
    pub hit_attempt_counts: Vec<u32>,
    pub hit_counts: Vec<u32>,
    pub hit_amounts: Vec<u32>,
    pub player_deaths: usize,
    pub food_eaten: Vec<u32>,
    pub damage_taken: Vec<u32>,
    pub leftover_burn: Vec<u32>,
    pub thrall_damage: Vec<u32>,
    pub trips: Vec<TripResult>,
}

impl SimResults {
    pub fn push(&mut self, result: &KillResult) {
        self.hit_attempt_counts.push(result.hit_attempts);
        self.hit_counts.push(result.hit_count);
        self.hit_amounts.extend(&result.hit_amounts);
        self.ttks_ticks.push(result.ttk_ticks);
        self.food_eaten.push(result.food_eaten);
        self.damage_taken.push(result.damage_taken);
        self.leftover_burn.push(result.leftover_burn);
        self.thrall_damage.push(result.thrall_damage);
    }
}
