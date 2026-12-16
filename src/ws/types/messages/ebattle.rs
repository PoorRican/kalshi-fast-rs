use serde::Deserialize;
use std::borrow::Cow;

/// eBattle score update (type: "ebattle_scores").
///
/// `data` is a JSON-encoded string holding the current full score state
/// (`game`, `status`, and whichever score/clock fields are available); the
/// feed has no initial snapshot or replay. A `live_data_delayed: true` inside
/// it means the score source stopped updating and the scores may be stale.
#[derive(Debug, Clone, Deserialize)]
pub struct WsEbattleScores {
    pub event_id: String,
    /// Kalshi milestone ID.
    pub match_id: String,
    /// Publication timestamp in milliseconds; not a vendor timestamp.
    pub received_at: i64,
    pub data: String,
}

impl WsEbattleScores {
    /// Decode the JSON-encoded `data` string. Missing fields mean unavailable data.
    pub fn parse_data(
        &self,
    ) -> Result<serde_json::Map<String, serde_json::Value>, serde_json::Error> {
        serde_json::from_str(&self.data)
    }
}

/// Borrowed version of [`WsEbattleScores`]. `data` is borrowed only when the
/// frame carries it without escapes, which a JSON-encoded string rarely does.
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

/// Reply to the `matchlist` action (type: "ebattle_scores_matchlist"): match
/// IDs seen within the past two hours, not a complete fixture catalog.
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
