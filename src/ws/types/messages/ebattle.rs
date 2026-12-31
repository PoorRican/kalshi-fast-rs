use serde::Deserialize;
use std::borrow::Cow;

/// Live eSoccer/eFootball or eBasketball score state (type: "ebattle_scores").
#[derive(Debug, Clone, Deserialize)]
pub struct WsEbattleScores {
    pub event_id: String,
    /// Kalshi milestone ID.
    pub match_id: String,
    pub received_at: i64,
    /// JSON-encoded full score state; left undecoded.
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
#[derive(Debug, Clone, Deserialize)]
pub struct WsEbattleMatchList {
    pub match_ids: Vec<String>,
}

/// Borrowed version of [`WsEbattleMatchList`].
#[derive(Debug, Clone, Deserialize)]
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
