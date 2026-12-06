use serde::Deserialize;
use std::borrow::Cow;

/// Message payload for the `ebattle_scores` WebSocket channel.
///
/// Each update carries the current full score state; there is no snapshot or
/// replay.
#[derive(Debug, Clone, Deserialize)]
pub struct WsEbattleScores {
    pub event_id: String,
    /// Kalshi milestone ID of the match.
    pub match_id: String,
    /// Publication timestamp (unix ms); not a vendor timestamp.
    pub received_at: i64,
    /// JSON-encoded full score state, kept as the raw string. It holds `game`,
    /// `status` and whichever score/clock fields are available; missing fields
    /// mean unavailable data.
    pub data: String,
}

/// Borrowed version of [`WsEbattleScores`].
///
/// `data` is a JSON string containing escaped JSON, so serde has to unescape
/// it into an owned `Cow`; the identifiers borrow from the frame.
#[derive(Debug, Clone, Deserialize)]
pub struct WsEbattleScoresRef<'a> {
    #[serde(borrow)]
    pub event_id: Cow<'a, str>,
    #[serde(borrow)]
    pub match_id: Cow<'a, str>,
    pub received_at: i64,
    #[serde(borrow)]
    pub data: Cow<'a, str>,
}

impl<'a> WsEbattleScoresRef<'a> {
    pub fn into_owned(self) -> WsEbattleScores {
        WsEbattleScores {
            event_id: self.event_id.into_owned(),
            match_id: self.match_id.into_owned(),
            received_at: self.received_at,
            data: self.data.into_owned(),
        }
    }
}

/// Response to the `matchlist` action on an `ebattle_scores` subscription.
///
/// Lists match IDs seen within the past two hours; it is not a complete
/// fixture catalog and does not change the subscription.
#[derive(Debug, Clone, Deserialize)]
pub struct WsEbattleScoresMatchlist {
    pub match_ids: Vec<String>,
}

/// Borrowed version of [`WsEbattleScoresMatchlist`].
#[derive(Debug, Clone, Deserialize)]
pub struct WsEbattleScoresMatchlistRef<'a> {
    #[serde(borrow, deserialize_with = "super::deserialize_borrowed_strings")]
    pub match_ids: Vec<Cow<'a, str>>,
}

impl<'a> WsEbattleScoresMatchlistRef<'a> {
    pub fn into_owned(self) -> WsEbattleScoresMatchlist {
        WsEbattleScoresMatchlist {
            match_ids: self.match_ids.into_iter().map(Cow::into_owned).collect(),
        }
    }
}
