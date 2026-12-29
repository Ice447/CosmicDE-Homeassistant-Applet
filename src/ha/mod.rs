pub mod client;
pub mod models;

pub use client::{HaClient, normalize_base_url};
pub use models::{
    EntityAction, EntityDomain, EntityState, filter_and_sort_entities, quick_action_for_entity,
};
