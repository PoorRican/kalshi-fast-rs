use serde::Deserialize;
use std::borrow::Cow;

/// eBattle score update (type: "ebattle_scores").
///
/// Each update carries the current full score state; there is no initial
/// snapshot or replay.
#[derive(Debug, Clone, Deserialize)]
pub struct WsEbattleScores {
    pub event_id: String,
    /// Kalshi milestone ID of the match.
    pub match_id: String,
    /// Kalshi publication timestamp in Unix milliseconds; not a vendor timestamp.
    pub received_at: i64,
    /// JSON-encoded score state (`game`, `status` and the available score and
    /// clock fields). Kept as the raw string; missing keys mean unavailable data.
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
    /// JSON-encoded score state. The embedded JSON is escaped on the wire, so
    /// this is normally an owned `Cow`.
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

/// Match IDs seen within the past two hours (type: "ebattle_scores_matchlist"),
/// sent in response to the `matchlist` action. Not a complete fixture catalog.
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
