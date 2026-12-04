pub mod e2ee;
pub mod protocol;
pub mod state;

use crate::protocol::{ClientMessage, ModerationAction, ServerMessage};
use crate::state::{ActiveDialog, CameraFacing, NativeVideoEffectChange, RoomSnapshot};
use std::sync::Mutex;
use thiserror::Error;
use url::Url;

uniffi::setup_scaffolding!();

#[derive(Debug, Error, uniffi::Error)]
pub enum NovaCoreError {
    #[error("invalid meeting url: {detail}")]
    InvalidUrl { detail: String },
    #[error("invalid payload: {detail}")]
    InvalidPayload { detail: String },
    #[error("encryption error: {detail}")]
    Crypto { detail: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum NovaDialog {
    VisitorJoinMeeting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum NovaCameraFacing {
    Front,
    Back,
}

impl From<NovaCameraFacing> for CameraFacing {
    fn from(f: NovaCameraFacing) -> Self {
        match f {
            NovaCameraFacing::Front => Self::Front,
            NovaCameraFacing::Back => Self::Back,
        }
    }
}

impl From<CameraFacing> for NovaCameraFacing {
    fn from(f: CameraFacing) -> Self {
        match f {
            CameraFacing::Front => Self::Front,
            CameraFacing::Back => Self::Back,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum NovaNativeVideoEffectChange {
    NoChange,
    Apply { name: String },
    Clear,
}

impl From<NativeVideoEffectChange> for NovaNativeVideoEffectChange {
    fn from(c: NativeVideoEffectChange) -> Self {
        match c {
            NativeVideoEffectChange::NoChange => Self::NoChange,
            NativeVideoEffectChange::Apply { name } => Self::Apply { name },
            NativeVideoEffectChange::Clear => Self::Clear,
        }
    }
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct NovaParsedMeetingUrl {
    pub ws_url: String,
    pub http_origin: String,
    pub room: String,
    pub token: Option<String>,
    pub visitor: bool,
    pub native_video_effect: Option<String>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct NovaParticipant {
    pub id: String,
    pub display_name: String,
    pub is_moderator: bool,
    pub audio_muted: bool,
    pub video_muted: bool,
    pub screen_sharing: bool,
    pub hand_raised: bool,
    pub audio_level: f32,
    pub breakout_id: Option<String>,
    pub speaking_ms: u64,
    pub is_visitor: bool,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct NovaLobbyEntry {
    pub peer_id: String,
    pub display_name: String,
    pub requested_at: i64,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct NovaVisitorPromotionRequest {
    pub id: String,
    pub display_name: String,
    pub requested_at: i64,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct NovaChatMessage {
    pub id: String,
    pub sender_id: String,
    pub sender_name: String,
    pub recipient_id: Option<String>,
    pub body: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct NovaPollOption {
    pub text: String,
    pub vote_count: u32,
    pub voted_by_self: bool,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct NovaPoll {
    pub id: String,
    pub creator_name: String,
    pub question: String,
    pub options: Vec<NovaPollOption>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct NovaBreakoutRoom {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct NovaRoomSecurity {
    pub locked: bool,
    pub lobby_enabled: bool,
    pub e2ee_enabled: bool,
    pub has_password: bool,
    pub subject: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct NovaTrackOwner {
    pub mid: String,
    pub owner_peer_id: String,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct NovaRoomSnapshot {
    pub self_id: Option<String>,
    pub room: String,
    pub is_moderator: bool,
    pub is_visitor: bool,
    pub active_dialog: Option<NovaDialog>,
    pub in_pip_mode: bool,
    pub show_visitor_join_dialog: bool,
    pub native_video_effect: Option<String>,
    pub active_native_video_effect: Option<String>,
    pub virtual_background_disabled: bool,
    pub camera_facing: NovaCameraFacing,
    pub in_lobby: bool,
    pub lobby_message: Option<String>,
    pub rejected_reason: Option<String>,
    pub last_error: Option<String>,
    pub active_speaker_id: Option<String>,
    pub participants: Vec<NovaParticipant>,
    pub lobby: Vec<NovaLobbyEntry>,
    pub visitor_promotion_requests: Vec<NovaVisitorPromotionRequest>,
    pub messages: Vec<NovaChatMessage>,
    pub polls: Vec<NovaPoll>,
    pub breakouts: Vec<NovaBreakoutRoom>,
    pub security: NovaRoomSecurity,
    pub sdp_answer: Option<String>,
    pub pending_renegotiate_sdp: Option<String>,
    pub track_owners: Vec<NovaTrackOwner>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct NovaNativeVideoEffectUpdate {
    pub change: NovaNativeVideoEffectChange,
    pub snapshot: NovaRoomSnapshot,
}

impl From<&RoomSnapshot> for NovaRoomSnapshot {
    fn from(s: &RoomSnapshot) -> Self {
        let self_id = s.self_id.as_deref();
        Self {
            self_id: s.self_id.clone(),
            room: s.room.clone(),
            is_moderator: s.is_moderator,
            is_visitor: s.is_visitor,
            active_dialog: s.active_dialog.map(|d| match d {
                ActiveDialog::VisitorJoinMeeting => NovaDialog::VisitorJoinMeeting,
            }),
            in_pip_mode: s.in_pip_mode,
            show_visitor_join_dialog: s.should_show_visitor_join_dialog(),
            native_video_effect: s.native_video_effect.clone(),
            active_native_video_effect: s.active_native_video_effect.clone(),
            virtual_background_disabled: s.virtual_background_disabled,
            camera_facing: s.camera_facing.into(),
            in_lobby: s.in_lobby,
            lobby_message: s.lobby_message.clone(),
            rejected_reason: s.rejected_reason.clone(),
            last_error: s.last_error.clone(),
            active_speaker_id: s.active_speaker_id.clone(),
            participants: s
                .participants
                .iter()
                .map(|p| NovaParticipant {
                    id: p.id.clone(),
                    display_name: p.display_name.clone(),
                    is_moderator: p.is_moderator,
                    audio_muted: p.audio_muted,
                    video_muted: p.video_muted,
                    screen_sharing: p.screen_sharing,
                    hand_raised: p.hand_raised,
                    audio_level: p.audio_level,
                    breakout_id: p.breakout_id.clone(),
                    speaking_ms: p.speaking_ms,
                    is_visitor: p.is_visitor,
                })
                .collect(),
            lobby: s
                .lobby
                .iter()
                .map(|l| NovaLobbyEntry {
                    peer_id: l.peer_id.clone(),
                    display_name: l.display_name.clone(),
                    requested_at: l.requested_at,
                })
                .collect(),
            visitor_promotion_requests: s
                .visitor_promotion_requests
                .iter()
                .map(|r| NovaVisitorPromotionRequest {
                    id: r.id.clone(),
                    display_name: r.display_name.clone(),
                    requested_at: r.requested_at,
                })
                .collect(),
            messages: s
                .messages
                .iter()
                .map(|m| NovaChatMessage {
                    id: m.id.clone(),
                    sender_id: m.sender_id.clone(),
                    sender_name: m.sender_name.clone(),
                    recipient_id: m.recipient_id.clone(),
                    body: m.body.clone(),
                    created_at: m.created_at,
                })
                .collect(),
            polls: s
                .polls
                .iter()
                .map(|poll| NovaPoll {
                    id: poll.id.clone(),
                    creator_name: poll.creator_name.clone(),
                    question: poll.question.clone(),
                    options: poll
                        .options
                        .iter()
                        .map(|o| NovaPollOption {
                            text: o.text.clone(),
                            vote_count: u32::try_from(o.voters.len()).unwrap_or(u32::MAX),
                            voted_by_self: self_id.is_some_and(|sid| o.voters.iter().any(|v| v == sid)),
                        })
                        .collect(),
                })
                .collect(),
            breakouts: s
                .breakouts
                .iter()
                .map(|b| NovaBreakoutRoom {
                    id: b.id.clone(),
                    name: b.name.clone(),
                })
                .collect(),
            security: NovaRoomSecurity {
                locked: s.security.locked,
                lobby_enabled: s.security.lobby_enabled,
                e2ee_enabled: s.security.e2ee_enabled,
                has_password: s.security.has_password,
                subject: s.security.subject.clone(),
            },
            sdp_answer: s.sdp_answer.clone(),
            pending_renegotiate_sdp: s.pending_renegotiate_sdp.clone(),
            track_owners: s
                .track_owners
                .iter()
                .map(|(mid, owner_peer_id)| NovaTrackOwner {
                    mid: mid.clone(),
                    owner_peer_id: owner_peer_id.clone(),
                })
                .collect(),
        }
    }
}

/// Validates a room slug (`[a-zA-Z0-9_-]{1,128}`).
#[uniffi::export]
pub fn validate_room_slug(room: String) -> bool {
    !room.is_empty()
        && room.len() <= 128
        && room
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Checks whether `raw` is a safe `http://` or `https://` URL with a host and no userinfo (`user:pass@`).
pub fn is_safe_http_url(raw: &str) -> bool {
    let Ok(parsed) = Url::parse(raw.trim()) else {
        return false;
    };
    matches!(parsed.scheme(), "http" | "https")
        && parsed.host_str().is_some()
        && parsed.username().is_empty()
        && parsed.password().is_none()
}

/// Strips leading `http://`/`https://` and safely percent-decodes UTF-8 sequences without failing on malformed escapes.
#[uniffi::export]
pub fn safe_decode_uri(raw: String) -> String {
    let trimmed = raw.trim();
    let lower = trimmed.get(..8).unwrap_or(trimmed).to_ascii_lowercase();
    let cleaned = if lower.starts_with("https://") {
        &trimmed[8..]
    } else if lower.starts_with("http://") {
        &trimmed[7..]
    } else {
        trimmed
    };
    decode_percent_utf8(cleaned)
}

fn decode_percent_utf8(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return input.to_string();
            }
            let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) else {
                return input.to_string();
            };
            out.push((hi << 4) | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| input.to_string())
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Parses a meeting URL (e.g., `https://meet.example.com/room/standup?jwt=...` or `http://127.0.0.1:3000/standup`).
#[uniffi::export]
pub fn parse_nova_meeting_url(raw_url: String) -> Result<NovaParsedMeetingUrl, NovaCoreError> {
    let trimmed = raw_url.trim();
    let normalized = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let parsed = Url::parse(&normalized).map_err(|e| NovaCoreError::InvalidUrl { detail: e.to_string() })?;
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(NovaCoreError::InvalidUrl {
            detail: "meeting URL must not include userinfo".into(),
        });
    }
    let host = parsed.host_str().ok_or_else(|| NovaCoreError::InvalidUrl {
        detail: "missing host".into(),
    })?;

    let segments: Vec<&str> = parsed
        .path_segments()
        .map(|s| s.filter(|seg| !seg.is_empty()).collect())
        .unwrap_or_default();
    let room = match segments.as_slice() {
        ["room", name] | ["embed", name] | [name] => (*name).to_string(),
        _ => {
            return Err(NovaCoreError::InvalidUrl {
                detail: "expected /{room} or /room/{room}".into(),
            });
        }
    };
    if !validate_room_slug(room.clone()) {
        return Err(NovaCoreError::InvalidUrl {
            detail: "room name must match [a-zA-Z0-9_-]{1,128}".into(),
        });
    }

    let ws_scheme = match parsed.scheme() {
        "https" | "wss" => "wss",
        "http" | "ws" => "ws",
        other => {
            return Err(NovaCoreError::InvalidUrl {
                detail: format!("unsupported scheme: {other}"),
            });
        }
    };
    let http_scheme = if ws_scheme == "wss" { "https" } else { "http" };
    let port_suffix = parsed.port().map(|p| format!(":{p}")).unwrap_or_default();
    let http_origin = format!("{http_scheme}://{host}{port_suffix}");
    let ws_url = format!("{ws_scheme}://{host}{port_suffix}/ws/{room}");
    let token = parsed
        .query_pairs()
        .find(|(k, _)| k == "jwt" || k == "token")
        .map(|(_, v)| v.into_owned());
    let visitor = parsed
        .query_pairs()
        .find(|(k, _)| k == "visitor")
        .is_some_and(|(_, v)| v.eq_ignore_ascii_case("true") || v == "1");
    let native_video_effect = parsed
        .query_pairs()
        .find(|(k, _)| k == "nativeVideoEffect")
        .map(|(_, v)| v.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| parse_fragment_native_video_effect(parsed.fragment()));

    Ok(NovaParsedMeetingUrl {
        ws_url,
        http_origin,
        room,
        token,
        visitor,
        native_video_effect,
    })
}

fn parse_fragment_native_video_effect(fragment: Option<&str>) -> Option<String> {
    let frag = fragment?;
    for pair in frag.split('&') {
        let Some((key, val)) = pair.split_once('=') else {
            continue;
        };
        if key.trim() == "config.nativeVideoEffect" {
            let decoded = decode_percent_utf8(val.trim());
            let unquoted = decoded.trim().trim_matches(|c| c == '"' || c == '\'').trim();
            if !unquoted.is_empty() {
                return Some(unquoted.to_string());
            }
            return None;
        }
    }
    None
}

/// Thread-safe client signaling & deterministic room state handle shared with Swift and Kotlin apps.
#[derive(Debug, uniffi::Object)]
pub struct NovaClientCore {
    state: Mutex<RoomSnapshot>,
}

fn serialize_client_msg(msg: &ClientMessage) -> Result<String, NovaCoreError> {
    serde_json::to_string(msg).map_err(|e| NovaCoreError::InvalidPayload { detail: e.to_string() })
}

#[uniffi::export]
impl NovaClientCore {
    #[uniffi::constructor]
    pub fn new(room: String) -> Self {
        Self {
            state: Mutex::new(RoomSnapshot::new(room)),
        }
    }

    pub fn parse_meeting_url(&self, raw_url: String) -> Result<NovaParsedMeetingUrl, NovaCoreError> {
        parse_nova_meeting_url(raw_url)
    }

    pub fn build_join_payload(
        &self,
        display_name: String,
        password: Option<String>,
        token: Option<String>,
        audio_muted: bool,
        video_muted: bool,
        visitor: bool,
    ) -> Result<String, NovaCoreError> {
        if display_name.trim().is_empty() {
            return Err(NovaCoreError::InvalidPayload {
                detail: "display_name must not be empty".into(),
            });
        }
        serialize_client_msg(&ClientMessage::Join {
            display_name: display_name.trim().to_string(),
            password,
            token,
            audio_muted,
            video_muted,
            email: None,
            avatar_url: None,
            visitor,
        })
    }

    pub fn build_rtc_offer_payload(&self, sdp: String) -> Result<String, NovaCoreError> {
        serialize_client_msg(&ClientMessage::RtcOffer { sdp })
    }

    pub fn build_rtc_renegotiate_answer_payload(&self, sdp: String) -> Result<String, NovaCoreError> {
        serialize_client_msg(&ClientMessage::RtcRenegotiateAnswer { sdp })
    }

    pub fn build_media_state_payload(
        &self,
        audio_muted: bool,
        video_muted: bool,
        screen_sharing: bool,
        audio_level: f32,
    ) -> Result<String, NovaCoreError> {
        serialize_client_msg(&ClientMessage::MediaState {
            audio_muted,
            video_muted,
            screen_sharing,
            audio_level,
        })
    }

    pub fn build_chat_payload(&self, body: String, recipient_id: Option<String>) -> Result<String, NovaCoreError> {
        if body.trim().is_empty() {
            return Err(NovaCoreError::InvalidPayload {
                detail: "chat message must not be empty".into(),
            });
        }
        serialize_client_msg(&ClientMessage::ChatSend {
            body: body.trim().to_string(),
            recipient_id,
            reply_to_id: None,
        })
    }

    pub fn build_mute_everyone_payload(&self, include_video: bool) -> Result<String, NovaCoreError> {
        serialize_client_msg(&ClientMessage::MuteEveryone { include_video })
    }

    pub fn build_end_conference_payload(&self) -> Result<String, NovaCoreError> {
        serialize_client_msg(&ClientMessage::EndConference)
    }

    pub fn build_subtitle_payload(&self, text: String, is_final: bool) -> Result<String, NovaCoreError> {
        if text.trim().is_empty() {
            return Err(NovaCoreError::InvalidPayload {
                detail: "subtitle text must not be empty".into(),
            });
        }
        serialize_client_msg(&ClientMessage::Subtitle {
            text: text.trim().to_string(),
            is_final,
        })
    }

    pub fn build_shared_video_payload(
        &self,
        url: Option<String>,
        playing: bool,
        time_secs: f64,
    ) -> Result<String, NovaCoreError> {
        serialize_client_msg(&ClientMessage::SharedVideo {
            url,
            playing,
            time_secs,
        })
    }

    pub fn build_poll_create_payload(&self, question: String, options: Vec<String>) -> Result<String, NovaCoreError> {
        let clean_opts: Vec<String> = options
            .into_iter()
            .map(|o| o.trim().to_string())
            .filter(|o| !o.is_empty())
            .collect();
        if question.trim().is_empty() || clean_opts.len() < 2 {
            return Err(NovaCoreError::InvalidPayload {
                detail: "poll needs a question and at least 2 options".into(),
            });
        }
        serialize_client_msg(&ClientMessage::PollCreate {
            question: question.trim().to_string(),
            options: clean_opts,
        })
    }

    pub fn build_poll_vote_payload(&self, poll_id: String, option_index: u32) -> Result<String, NovaCoreError> {
        serialize_client_msg(&ClientMessage::PollVote { poll_id, option_index })
    }

    pub fn build_raise_hand_payload(&self, raised: bool) -> Result<String, NovaCoreError> {
        serialize_client_msg(&ClientMessage::RaiseHand { raised })
    }

    pub fn build_reaction_payload(&self, emoji: String) -> Result<String, NovaCoreError> {
        serialize_client_msg(&ClientMessage::Reaction { emoji })
    }

    pub fn build_lobby_decision_payload(&self, peer_id: String, admit: bool) -> Result<String, NovaCoreError> {
        serialize_client_msg(&ClientMessage::LobbyDecision { peer_id, admit })
    }

    pub fn build_moderate_payload(&self, target_id: String, action: String) -> Result<String, NovaCoreError> {
        let parsed = match action.as_str() {
            "mute_audio" => ModerationAction::MuteAudio,
            "mute_video" => ModerationAction::MuteVideo,
            "kick" => ModerationAction::Kick,
            "grant_moderator" => ModerationAction::GrantModerator,
            "promote_visitor" => ModerationAction::PromoteVisitor,
            "demote_visitor" => ModerationAction::DemoteVisitor,
            other => {
                return Err(NovaCoreError::InvalidPayload {
                    detail: format!("unknown moderation action: {other}"),
                });
            }
        };
        serialize_client_msg(&ClientMessage::Moderate {
            target_id,
            action: parsed,
        })
    }

    pub fn build_breakout_create_payload(&self, name: String) -> Result<String, NovaCoreError> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(NovaCoreError::InvalidPayload {
                detail: "breakout room name must not be empty".into(),
            });
        }
        serialize_client_msg(&ClientMessage::BreakoutCreate {
            name: trimmed.to_string(),
        })
    }

    pub fn build_breakout_move_payload(&self, breakout_id: Option<String>) -> Result<String, NovaCoreError> {
        serialize_client_msg(&ClientMessage::BreakoutMove { breakout_id })
    }

    pub fn build_room_security_payload(
        &self,
        locked: Option<bool>,
        password: Option<String>,
        clear_password: bool,
        lobby_enabled: Option<bool>,
        e2ee_enabled: Option<bool>,
        subject: Option<String>,
    ) -> Result<String, NovaCoreError> {
        serialize_client_msg(&ClientMessage::RoomSecurity {
            locked,
            password,
            clear_password,
            lobby_enabled,
            e2ee_enabled,
            subject,
        })
    }

    pub fn apply_server_json(&self, json: String) -> Result<NovaRoomSnapshot, NovaCoreError> {
        let msg: ServerMessage =
            serde_json::from_str(&json).map_err(|e| NovaCoreError::InvalidPayload { detail: e.to_string() })?;
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        guard.apply_server_event(&msg);
        Ok(NovaRoomSnapshot::from(&*guard))
    }

    pub fn snapshot(&self) -> NovaRoomSnapshot {
        let guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        NovaRoomSnapshot::from(&*guard)
    }

    pub fn hide_dialog(&self) -> NovaRoomSnapshot {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        guard.hide_dialog();
        NovaRoomSnapshot::from(&*guard)
    }

    pub fn set_pip_mode(&self, enabled: bool) -> NovaRoomSnapshot {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        guard.set_pip_mode(enabled);
        NovaRoomSnapshot::from(&*guard)
    }

    pub fn build_visitor_promotion_decision_payload(
        &self,
        peer_id: String,
        approve: bool,
    ) -> Result<String, NovaCoreError> {
        serialize_client_msg(&ClientMessage::VisitorPromotionDecision { peer_id, approve })
    }

    pub fn build_demote_self_to_visitor_payload(&self) -> Result<String, NovaCoreError> {
        serialize_client_msg(&ClientMessage::DemoteSelfToVisitor)
    }

    pub fn reset(&self) -> NovaRoomSnapshot {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        guard.reset();
        NovaRoomSnapshot::from(&*guard)
    }

    pub fn set_native_video_effect(&self, effect_name: Option<String>) -> NovaNativeVideoEffectUpdate {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let change = guard.set_native_video_effect(effect_name).into();
        NovaNativeVideoEffectUpdate {
            change,
            snapshot: NovaRoomSnapshot::from(&*guard),
        }
    }

    pub fn set_virtual_background_disabled(&self, disabled: bool) -> NovaNativeVideoEffectUpdate {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let change = guard.set_virtual_background_disabled(disabled).into();
        NovaNativeVideoEffectUpdate {
            change,
            snapshot: NovaRoomSnapshot::from(&*guard),
        }
    }

    pub fn set_camera_facing(&self, facing: NovaCameraFacing) -> NovaNativeVideoEffectUpdate {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let change = guard.set_camera_facing(facing.into()).into();
        NovaNativeVideoEffectUpdate {
            change,
            snapshot: NovaRoomSnapshot::from(&*guard),
        }
    }

    pub fn set_local_camera_track(&self, track_id: Option<String>) -> NovaNativeVideoEffectUpdate {
        let mut guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let change = guard.set_local_camera_track(track_id).into();
        NovaNativeVideoEffectUpdate {
            change,
            snapshot: NovaRoomSnapshot::from(&*guard),
        }
    }

    pub fn derive_e2ee_key_b64(&self, passphrase: String, generation: u32) -> Result<String, NovaCoreError> {
        let room = {
            let guard = self.state.lock().unwrap_or_else(|e| e.into_inner());
            guard.room.clone()
        };
        e2ee::derive_media_key_b64(&passphrase, &room, generation)
            .map_err(|e| NovaCoreError::Crypto { detail: e.to_string() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_meeting_urls_and_rejects_bad_rooms() {
        let ok = parse_nova_meeting_url("http://127.0.0.1:3000/room/daily-sync?jwt=abc".into()).expect("parse ok");
        assert_eq!(ok.room, "daily-sync");
        assert_eq!(ok.ws_url, "ws://127.0.0.1:3000/ws/daily-sync");
        assert_eq!(ok.http_origin, "http://127.0.0.1:3000");
        assert_eq!(ok.token.as_deref(), Some("abc"));

        let short = parse_nova_meeting_url("meet.nova.dev/standup_01?visitor=true".into()).expect("parse bare host");
        assert_eq!(short.room, "standup_01");
        assert_eq!(short.ws_url, "wss://meet.nova.dev/ws/standup_01");
        assert!(short.visitor);
        assert!(!ok.visitor);
        assert_eq!(short.native_video_effect, None);

        let with_query_effect =
            parse_nova_meeting_url("https://meet.nova.dev/room/standup?nativeVideoEffect=blur".into())
                .expect("query effect");
        assert_eq!(with_query_effect.native_video_effect.as_deref(), Some("blur"));

        let with_frag_effect =
            parse_nova_meeting_url(r#"https://meet.nova.dev/room/standup#config.nativeVideoEffect="studio""#.into())
                .expect("fragment effect");
        assert_eq!(with_frag_effect.native_video_effect.as_deref(), Some("studio"));

        let with_empty_effect = parse_nova_meeting_url("https://meet.nova.dev/room/standup?nativeVideoEffect=".into())
            .expect("empty effect");
        assert_eq!(with_empty_effect.native_video_effect, None);

        assert!(parse_nova_meeting_url("https://meet.nova.dev/room/bad room!".into()).is_err());
        assert!(parse_nova_meeting_url("https://user:pass@meet.nova.dev/room/standup".into()).is_err());

        assert!(is_safe_http_url("https://meet.nova.dev/avatar.png"));
        assert!(!is_safe_http_url("https://user:pass@meet.nova.dev/avatar.png"));
        assert!(!is_safe_http_url("javascript:alert(1)"));

        assert_eq!(
            safe_decode_uri("https://meet.jit.si/my%20meeting".into()),
            "meet.jit.si/my meeting"
        );
        assert_eq!(
            safe_decode_uri("https://meet.jit.si/test%FFroom".into()),
            "meet.jit.si/test%FFroom"
        );
        assert_eq!(
            safe_decode_uri("https://meet.jit.si/meeting%".into()),
            "meet.jit.si/meeting%"
        );
        assert_eq!(
            safe_decode_uri("https://meet.jit.si/room%2".into()),
            "meet.jit.si/room%2"
        );
    }

    #[test]
    fn client_core_builds_and_applies_events() {
        let core = NovaClientCore::new("team".into());
        let join_json = core
            .build_join_payload("Alice".into(), None, None, false, true, false)
            .expect("join json");
        assert!(join_json.contains("Alice"));

        let joined = serde_json::to_string(&ServerMessage::Joined {
            self_id: "p1".into(),
            room: "team".into(),
            is_moderator: true,
            ice_servers: vec![],
            participants: vec![],
            messages: vec![],
            polls: vec![],
            breakouts: vec![],
            strokes: vec![],
            lobby: vec![],
            security: crate::protocol::RoomSecurityState {
                locked: false,
                lobby_enabled: false,
                e2ee_enabled: false,
                has_password: false,
                subject: "Weekly".into(),
                start_audio_muted: false,
                start_video_muted: false,
            },
            shared_video: None,
            follow_me: None,
            files: vec![],
            is_visitor: false,
            visitor_promotion_requests: vec![],
        })
        .expect("serialize joined");
        let snap = core.apply_server_json(joined).expect("apply joined");
        assert_eq!(snap.self_id.as_deref(), Some("p1"));
        assert!(snap.is_moderator);

        let key_b64 = core.derive_e2ee_key_b64("pass123".into(), 1).expect("e2ee key");
        assert!(!key_b64.is_empty());

        let b_create = core
            .build_breakout_create_payload("Group A".into())
            .expect("breakout create");
        assert!(b_create.contains(r#""type":"breakout_create""#));
        let b_move = core.build_breakout_move_payload(None).expect("breakout move");
        assert!(b_move.contains(r#""type":"breakout_move""#));
        let sec = core
            .build_room_security_payload(
                Some(true),
                Some("pw".into()),
                false,
                Some(true),
                None,
                Some("Sync".into()),
            )
            .expect("room security");
        assert!(sec.contains(r#""type":"room_security""#));

        // Visitor JoinMeetingDialog stays hidden across PiP transitions once dismissed.
        let visitor_core = NovaClientCore::new("townhall".into());
        let v_join = visitor_core
            .build_join_payload("Viewer".into(), None, None, true, true, true)
            .expect("visitor join json");
        assert!(v_join.contains(r#""visitor":true"#));

        let v_joined = serde_json::to_string(&ServerMessage::Joined {
            self_id: "v1".into(),
            room: "townhall".into(),
            is_moderator: false,
            ice_servers: vec![],
            participants: vec![],
            messages: vec![],
            polls: vec![],
            breakouts: vec![],
            strokes: vec![],
            lobby: vec![],
            security: crate::protocol::RoomSecurityState {
                locked: false,
                lobby_enabled: false,
                e2ee_enabled: false,
                has_password: false,
                subject: "Townhall".into(),
                start_audio_muted: false,
                start_video_muted: false,
            },
            shared_video: None,
            follow_me: None,
            files: vec![],
            is_visitor: true,
            visitor_promotion_requests: vec![],
        })
        .expect("serialize visitor joined");
        let snap1 = visitor_core.apply_server_json(v_joined).expect("apply visitor joined");
        assert!(snap1.is_visitor);
        assert_eq!(snap1.active_dialog, Some(NovaDialog::VisitorJoinMeeting));
        assert!(snap1.show_visitor_join_dialog);

        let snap_pip = visitor_core.set_pip_mode(true);
        assert!(!snap_pip.show_visitor_join_dialog);
        let snap_unpip = visitor_core.set_pip_mode(false);
        assert!(snap_unpip.show_visitor_join_dialog);

        let snap_hidden = visitor_core.hide_dialog();
        assert_eq!(snap_hidden.active_dialog, None);
        assert!(!snap_hidden.show_visitor_join_dialog);

        let snap_after_pip = visitor_core.set_pip_mode(true);
        assert!(!snap_after_pip.show_visitor_join_dialog);
        let snap_after_exit = visitor_core.set_pip_mode(false);
        assert_eq!(snap_after_exit.active_dialog, None);
        assert!(!snap_after_exit.show_visitor_join_dialog);

        let promo_payload = visitor_core
            .build_visitor_promotion_decision_payload("v1".into(), true)
            .expect("promo decision payload");
        assert!(promo_payload.contains(r#""type":"visitor_promotion_decision""#));
        let demote_payload = visitor_core
            .build_demote_self_to_visitor_payload()
            .expect("demote self payload");
        assert!(demote_payload.contains(r#""type":"demote_self_to_visitor""#));

        let reset_snap = visitor_core.reset();
        assert!(reset_snap.self_id.is_none());
        assert!(!reset_snap.is_visitor);
        assert!(reset_snap.visitor_promotion_requests.is_empty());

        let effect_core = NovaClientCore::new("effects".into());
        let u1 = effect_core.set_native_video_effect(Some("blur".into()));
        assert_eq!(u1.change, NovaNativeVideoEffectChange::NoChange);
        let u2 = effect_core.set_local_camera_track(Some("cam-1".into()));
        assert_eq!(u2.change, NovaNativeVideoEffectChange::Apply { name: "blur".into() });
        assert_eq!(u2.snapshot.active_native_video_effect.as_deref(), Some("blur"));
        let u3 = effect_core.set_camera_facing(NovaCameraFacing::Back);
        assert_eq!(u3.change, NovaNativeVideoEffectChange::Clear);
        let u4 = effect_core.set_camera_facing(NovaCameraFacing::Front);
        assert_eq!(u4.change, NovaNativeVideoEffectChange::Apply { name: "blur".into() });
        let u5 = effect_core.set_virtual_background_disabled(true);
        assert_eq!(u5.change, NovaNativeVideoEffectChange::Clear);
    }
}
