#[derive(Debug, Clone)]
pub struct KillStats {
    pub ttk_ticks: i32,
    pub hit_attempts: u32,
    pub hit_count: u32,
    pub hit_amounts: Vec<u32>,
    pub food_eaten: u32,
    pub damage_taken: u32,
    pub leftover_burn: u32,
    pub thrall_damage: u32,
}
