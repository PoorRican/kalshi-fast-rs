use serde::Deserialize;
use std::borrow::Cow;

/// eBattle score update (type: "ebattle_scores").
///
/// `data` is a JSON-encoded string carrying the full current score state
/// (`game`, `status`, scores, periods, clock and `live_data_delayed`). It is
/// kept verbatim so the hot path does not parse a second document; decode it
/// on demand.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct WsEbattleScores {
    pub event_id: String,
    /// Kalshi milestone ID.
    pub match_id: String,
    pub received_at: i64,
    pub data: String,
}

/// Borrowed version of [`WsEbattleScores`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct WsEbattleScoresRef<'a> {
    #[serde(borrow)]
    pub event_id: Cow<'a, str>,
    #[serde(borrow)]
    pub match_id: Cow<'a, str>,
    pub received_at: i64,
    /// Borrowed only when the encoded document contains no JSON escapes,
    /// which is rare for a nested JSON string.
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

/// Reply to the `matchlist` action (type: "ebattle_scores_matchlist"): match
/// IDs seen within the past two hours, not a complete fixture catalog.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct WsEbattleMatchList {
    pub match_ids: Vec<String>,
}

/// Borrowed version of [`WsEbattleMatchList`].
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct WsEbattleMatchListRef<'a> {
    #[serde(borrow, deserialize_with = "super::deserialize_borrowed_strings")]
    pub match_ids: Vec<Cow<'a, str>>,
}

impl<'a> WsEbattleMatchListRef<'a> {
    pub fn into_owned(self) -> WsEbattleMatchList {
        WsEbattleMatchList {
            match_ids: self.match_ids.into_iter().map(Cow::into_owned).collect(),
        }
    }
}
