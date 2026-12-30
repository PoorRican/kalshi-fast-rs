use serde::Deserialize;
use std::borrow::Cow;

/// eBattle score update (type: "ebattle_scores").
///
/// `data` is a JSON-encoded string carrying the current full score state
/// (`game`, `status` and whichever score/clock fields are available). It is
/// kept verbatim so the hot path does not parse a second document; decode it
/// on demand. `received_at` is Kalshi's publication time in milliseconds, not
/// a vendor timestamp.
#[derive(Debug, Clone, Deserialize)]
pub struct WsEbattleScores {
    pub event_id: String,
    /// Kalshi milestone ID of the match.
    pub match_id: String,
    pub received_at: i64,
    pub data: String,
}

/// Borrowed version of [`WsEbattleScores`].
#[derive(Debug, Clone, Deserialize)]
pub struct WsEbattleScoresRef<'a> {
    #[serde(borrow)]
    pub event_id: Cow<'a, str>,
    #[serde(borrow)]
    pub match_id: Cow<'a, str>,
    pub received_at: i64,
    /// Borrowed only when the wire string has no escapes; a JSON-encoded
    /// document normally does, so this is usually owned.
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

/// Reply to the `matchlist` action (type: "ebattle_scores_matchlist").
///
/// Lists match IDs seen within the past two hours; it is not a complete
/// fixture catalog.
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
