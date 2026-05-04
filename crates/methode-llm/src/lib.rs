//! LLM provider abstraction wrapping Rig.

pub mod backends;
pub mod provider;
pub mod prompt;

pub use provider::LlmProvider;
pub use prompt::SystemPrompt;
