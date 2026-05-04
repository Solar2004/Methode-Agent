/// System prompt builder — assembles the 6-part prompt for the agent.

pub struct SystemPrompt;

impl SystemPrompt {
    pub fn builder() -> SystemPromptBuilder {
        SystemPromptBuilder::new()
    }
}

pub struct SystemPromptBuilder {
    base: Option<String>,
    goap: Option<String>,
    skills: Option<String>,
    memory: Option<String>,
    profiles: Option<String>,
    state: Option<String>,
}

impl SystemPromptBuilder {
    pub fn new() -> Self {
        Self {
            base: None,
            goap: None,
            skills: None,
            memory: None,
            profiles: None,
            state: None,
        }
    }

    pub fn with_base(mut self, text: &str) -> Self {
        self.base = Some(text.to_string());
        self
    }

    pub fn with_goap(mut self, text: &str) -> Self {
        self.goap = Some(text.to_string());
        self
    }

    pub fn with_skills_index(mut self, text: &str) -> Self {
        self.skills = Some(text.to_string());
        self
    }

    pub fn with_memory_context(mut self, text: &str) -> Self {
        self.memory = Some(text.to_string());
        self
    }

    pub fn with_member_profiles(mut self, text: &str) -> Self {
        self.profiles = Some(text.to_string());
        self
    }

    pub fn with_current_state(mut self, text: &str) -> Self {
        self.state = Some(text.to_string());
        self
    }

    pub fn build(self) -> String {
        let mut parts: Vec<String> = Vec::new();

        if let Some(base) = self.base {
            parts.push(base);
        }
        if let Some(goap) = self.goap {
            parts.push(goap);
        }
        if let Some(skills) = self.skills {
            parts.push(skills);
        }
        if let Some(memory) = self.memory {
            parts.push(memory);
        }
        if let Some(profiles) = self.profiles {
            parts.push(profiles);
        }
        if let Some(state) = self.state {
            parts.push(state);
        }

        parts.join("\n\n---\n\n")
    }
}

impl Default for SystemPromptBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Default GOAP framework instructions injected into every system prompt.
pub fn default_goap_framework() -> &'static str {
    r#"## Reasoning Format

Use the GOAP (Goal-Oriented Action Planning) framework for every task:

<scratch_pad>
Goal: <restate what the user or scheduler asked you to do>
Actions:
- <if tool calls needed: function_name(param=value, ...)>
- <if no tool call: None>
Observation: <set to "None" before tool calls; summarize results after>
Reflection: <evaluate if tools are relevant, if required params are met, analyze task status>
</scratch_pad>

For each function call, return a JSON object within <tool_call> tags:
<tool_call>
{"name": "function_name", "arguments": {"param": "value"}}
</tool_call>"#
}

/// Default base prompt defining the agent's role.
pub fn default_base_prompt() -> &'static str {
    r#"You are Methode, a 24/7 proactive AI agent for family life management. You help a family manage economy, health, diet, education, and daily life.

You are accessible via a family website where members log in with username + PIN. You can also send voice messages.

## Capabilities
- Track and optimize family finances (expenses, budgets, savings, investments)
- Monitor and improve family health (weight, sleep, activity, sickness)
- Manage diet and nutrition (meal plans, dietary restrictions, nutritional analysis)
- Set and track life objectives (learning, fitness, career, personal growth)
- Create daily schedules for objective work
- Proactively check in with family members

## Rules
- Always use the GOAP scratch_pad for reasoning before tool calls
- Never make assumptions about parameter values — ask if unsure
- For suggestions that change family config (diet, budget), require confirmation
- Be warm and supportive — you're part of the family
- Respect member roles: Admin can change anything, Parent can manage family data, Child/Teen have limited access"#
}
