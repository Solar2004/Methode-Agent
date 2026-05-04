use std::sync::Arc;

use methode_domain::member::MemberId;
use methode_llm::provider::{LlmProvider, ReasoningContext};
use methode_memory::store::MemoryStore;
use methode_skills::manager::SkillManager;
use methode_tools::registry::ToolRegistry;
use methode_tools::traits::ToolCall;

/// The main agent — orchestrates reasoning, tools, memory, and skills.
pub struct Agent {
    pub llm: LlmProvider,
    pub tools: Arc<ToolRegistry>,
    pub memory: Arc<MemoryStore>,
    pub skills: Arc<SkillManager>,
}

impl Agent {
    pub fn new(
        llm: LlmProvider,
        tools: Arc<ToolRegistry>,
        memory: Arc<MemoryStore>,
        skills: Arc<SkillManager>,
    ) -> Self {
        Self {
            llm,
            tools,
            memory,
            skills,
        }
    }

    /// Main reasoning loop: process input, call LLM, execute tools, continue.
    pub async fn process(&self, input: &str, context: ReasoningContext) -> AgentResponse {
        let decision = match self.llm.reason(input, &context).await {
            Ok(d) => d,
            Err(e) => {
                tracing::error!(error = %e, "LLM reasoning failed");
                return AgentResponse {
                    reply: "I'm having trouble thinking right now. Let me try again shortly.".into(),
                    success: false,
                };
            }
        };

        // If the LLM produced tool calls, execute them in sequence
        if let Some(tool_calls) = &decision.tool_calls {
            for raw_call in tool_calls {
                let tool_call: ToolCall = match serde_json::from_str(raw_call) {
                    Ok(c) => c,
                    Err(e) => {
                        tracing::warn!(raw = %raw_call, error = %e, "failed to parse tool call");
                        continue;
                    }
                };

                let result = self.tools.execute_tool_call(&tool_call).await;
                if result.is_error {
                    tracing::warn!(tool = %tool_call.name, "tool execution returned error");
                }
            }
        }

        AgentResponse {
            reply: decision.response_text,
            success: true,
        }
    }

    /// Proactive check-in: agent initiates a conversation with a family member.
    pub async fn proactive_check(
        &self,
        member_id: MemberId,
        task_type: &str,
    ) -> AgentResponse {
        let context = ReasoningContext {
            base_prompt: "You are checking in with a family member proactively.".into(),
            goap_framework: String::new(),
            skills_index: String::new(),
            memory_context: String::new(),
            member_profiles: String::new(),
            current_state: format!(
                "Task type: {}. Current time: {}",
                task_type,
                chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC")
            ),
        };

        let prompt = format!("Initiate a check-in with member {}. The reason is: {}. Be warm and personal.", member_id, task_type);
        self.process(&prompt, context).await
    }
}

#[derive(Debug, Clone)]
pub struct AgentResponse {
    pub reply: String,
    pub success: bool,
}
