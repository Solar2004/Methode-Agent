use async_trait::async_trait;
use methode_tools::{Tool, ToolResult};
use serde_json::{json, Value};
use std::sync::Arc;

use crate::client::VoiceClient;

pub struct VoiceSpeakTool {
    client: Arc<VoiceClient>,
}

impl VoiceSpeakTool {
    pub fn new(client: Arc<VoiceClient>) -> Self {
        Self { client }
    }
}

#[async_trait]
impl Tool for VoiceSpeakTool {
    fn name(&self) -> &str {
        "voice_speak"
    }

    fn description(&self) -> &str {
        "Send a voice message to a family member via text-to-speech. Use for proactive check-ins, reminders, and delivering information audibly."
    }

    fn input_schema(&self) -> Value {
        json!({
            "type": "object",
            "required": ["member_id", "text"],
            "properties": {
                "member_id": {
                    "type": "string",
                    "description": "Target family member ID"
                },
                "text": {
                    "type": "string",
                    "description": "Text to speak"
                },
                "emotion": {
                    "type": "string",
                    "enum": ["neutral", "cheerful", "encouraging", "serious", "warm"],
                    "default": "neutral"
                }
            }
        })
    }

    async fn execute(&self, params: Value) -> ToolResult {
        let text = params.get("text").and_then(|v| v.as_str()).unwrap_or("");
        if text.is_empty() {
            return ToolResult::error("text is required");
        }

        match self.client.text_to_speech(text, None, None).await {
            Ok(audio) => {
                let b64 = base64_encode(&audio);
                ToolResult::success(format!(
                    "Voice message generated ({} bytes). Audio base64: {}",
                    audio.len(),
                    b64
                ))
            }
            Err(e) => ToolResult::error(format!("Voice synthesis failed: {e}")),
        }
    }
}

fn base64_encode(input: &[u8]) -> String {
    use base64::Engine;
    base64::engine::GeneralPurpose::new(
        &base64::alphabet::STANDARD,
        base64::engine::GeneralPurposeConfig::new(),
    )
    .encode(input)
}
