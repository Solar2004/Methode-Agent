use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
pub struct VoiceSettings {
    pub voice_id: String,
    pub speed: f64,
    pub vol: f64,
    pub pitch: i32,
    pub emotion: Option<String>,
}

impl Default for VoiceSettings {
    fn default() -> Self {
        Self {
            voice_id: "female-shaonv".into(),
            speed: 1.0,
            vol: 1.0,
            pitch: 0,
            emotion: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AudioSettings {
    pub sample_rate: i32,
    pub bitrate: i32,
    pub format: String,
    pub channel: i32,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            sample_rate: 32000,
            bitrate: 128000,
            format: "mp3".into(),
            channel: 1,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
struct TtsRequest {
    model: String,
    text: String,
    stream: bool,
    voice_setting: VoiceSettings,
    audio_setting: AudioSettings,
}

#[derive(Debug, Clone, Deserialize)]
struct TtsResponse {
    data: TtsData,
    extra_info: Option<ExtraInfo>,
    trace_id: String,
    base_resp: BaseResp,
}

#[derive(Debug, Clone, Deserialize)]
struct TtsData {
    audio: String,
    status: i32,
}

#[derive(Debug, Clone, Deserialize)]
struct ExtraInfo {
    #[allow(dead_code)]
    audio_length: i64,
}

#[derive(Debug, Clone, Deserialize)]
struct BaseResp {
    status_code: i64,
    status_msg: String,
}

pub struct VoiceClient {
    client: reqwest::Client,
    api_key: String,
    base_url: String,
}

impl VoiceClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: reqwest::Client::new(),
            api_key,
            base_url: "https://api.minimaxi.com".into(),
        }
    }

    pub fn with_base_url(mut self, base_url: String) -> Self {
        self.base_url = base_url;
        self
    }

    pub async fn text_to_speech(
        &self,
        text: &str,
        voice_settings: Option<VoiceSettings>,
        audio_settings: Option<AudioSettings>,
    ) -> Result<Vec<u8>, VoiceError> {
        let req = TtsRequest {
            model: "speech-2.8-hd".into(),
            text: text.to_string(),
            stream: false,
            voice_setting: voice_settings.unwrap_or_default(),
            audio_setting: audio_settings.unwrap_or_default(),
        };

        let resp = self
            .client
            .post(format!("{}/v1/t2a_v2", self.base_url))
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&req)
            .send()
            .await
            .map_err(|e| VoiceError::HttpError(e.to_string()))?;

        if !resp.status().is_success() {
            return Err(VoiceError::ApiError(resp.status().as_u16(), resp.text().await.unwrap_or_default()));
        }

        let body: TtsResponse = resp.json().await.map_err(|e| VoiceError::ParseError(e.to_string()))?;

        if body.base_resp.status_code != 0 {
            return Err(VoiceError::ApiError(
                body.base_resp.status_code as u16,
                body.base_resp.status_msg,
            ));
        }

        hex::decode(&body.data.audio).map_err(|e| VoiceError::ParseError(e.to_string()))
    }
}

#[derive(Debug)]
pub enum VoiceError {
    HttpError(String),
    ApiError(u16, String),
    ParseError(String),
}

impl std::fmt::Display for VoiceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VoiceError::HttpError(msg) => write!(f, "HTTP error: {}", msg),
            VoiceError::ApiError(code, msg) => write!(f, "API error {}: {}", code, msg),
            VoiceError::ParseError(msg) => write!(f, "Parse error: {}", msg),
        }
    }
}

impl std::error::Error for VoiceError {}
