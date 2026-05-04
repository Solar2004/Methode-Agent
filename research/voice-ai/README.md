# Voice AI Research — Minimax Speech API

## Overview
Minimax provides TTS (text-to-speech) and ASR (speech-to-text) APIs. For Methode, we need:
- **TTS**: Agent speaks to family members (voice conversations)
- **ASR**: Family members speak to agent (voice input)

## TTS API (Text-to-Audio)

### Endpoint
`POST https://api.minimaxi.com/v1/t2a_v2`

### Auth
`Authorization: Bearer <api_key>` (HTTP Bearer)

### Request Parameters
| Parameter | Type | Description |
|-----------|------|-------------|
| `model` | string | `speech-2.8-hd`, `speech-2.8-turbo`, `speech-2.6-hd`, etc. |
| `text` | string | Text to synthesize (max 10000 chars) |
| `stream` | bool | SSE streaming (recommended for long text) |
| `voice_setting` | object | voice_id, speed (0.5-2), vol (0-10), pitch (-12-12), emotion |
| `audio_setting` | object | sample_rate, bitrate, format (mp3/pcm/flac/wav), channel |
| `pronunciation_dict` | object | Custom pronunciation overrides |
| `language_boost` | string | Language optimization (auto, Chinese, English, etc.) |

### Voice Options
- **Chinese voices**: moss_audio_ce44fc67-..., Chinese_(Mandarin)_Lyrical_Voice, etc.
- **English voices**: English_Graceful_Lady, English_Insightful_Speaker, English_radiant_girl, etc.
- **Japanese voices**: Japanese_Whisper_Belle, etc.
- **Custom**: Voice cloning via voice management API

### Emotion Support
happy, sad, angry, fearful, disgusted, surprised, calm, fluent, whisper

### Streaming
- SSE (text/event-stream) for real-time audio
- Each chunk: hex-encoded audio + status (1=processing, 2=done)
- Final chunk includes extra_info (audio_length, size, etc.)

### Rust Integration
```rust
use reqwest;

#[derive(Serialize)]
struct TtsRequest {
    model: String,
    text: String,
    stream: bool,
    voice_setting: VoiceSetting,
    audio_setting: AudioSetting,
}

async fn synthesize(text: &str) -> Vec<u8> {
    let client = reqwest::Client::new();
    let resp = client
        .post("https://api.minimaxi.com/v1/t2a_v2")
        .bearer_auth("MINIMAX_API_KEY")
        .json(&TtsRequest { /* ... */ })
        .send()
        .await?;
    // Parse response, decode hex audio
}
```

## ASR (Speech-to-Text)
Minimax also provides ASR — needed for family members speaking to the agent.
Endpoint: `POST https://api.minimaxi.com/v1/asr` (verify exact endpoint)

## Recommendations for Methode
1. Use `speech-2.8-hd` for highest quality voice conversations
2. Streaming mode for real-time response
3. Per-member voice preferences stored in member profile
4. Emotion parameter based on agent's detected tone
5. Rust: simple reqwest calls, no SDK needed
6. Audio playback: web audio API in frontend, or native audio library

## References
- API: https://platform.minimaxi.com/docs/api-reference/speech-t2a-http
- System voices: https://platform.minimaxi.com/voice-library
- Dashboard: https://platform.minimaxi.com/user-center/basic-information/interface-key
