//! methode-core — Agent reasoning loop, scheduler, and dream cycle.
//! This is the heart of the system. Wires together LLM, tools, memory, and skills.

pub mod agent;
pub mod scheduler;
pub mod dream;

pub use agent::Agent;
pub use scheduler::Scheduler;
pub use dream::Consolidator;
