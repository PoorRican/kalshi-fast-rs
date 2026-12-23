//! `market_lifecycle_v2` messages that are not market lifecycle events.

use crate::rest::Milestone;
use serde::Deserialize;
use std::borrow::Cow;

/// Sent once every market in an event has settled (type: "event_finalized").
/// Multivariate (`KXMVE`) and cover (`KXRFQ`) events are not included.
#[derive(Debug, Clone, Deserialize)]
pub struct WsEventFinalized {
    pub event_ticker: String,
    /// Unix seconds; equal to the `settled_ts` of the event's last market.
    pub finalized_ts: i64,
}

/// Borrowed version of [`WsEventFinalized`].
#[derive(Debug, Clone, Deserialize)]
pub struct WsEventFinalizedRef<'a> {
    #[serde(borrow)]
    pub event_ticker: Cow<'a, str>,
    pub finalized_ts: i64,
}

impl<'a> WsEventFinalizedRef<'a> {
    pub fn into_owned(self) -> WsEventFinalized {
        WsEventFinalized {
            event_ticker: self.event_ticker.into_owned(),
            finalized_ts: self.finalized_ts,
        }
    }
}

/// Sent when a public field on an existing milestone changes
/// (type: "milestone_updated"). Timestamp-only updates are skipped.
#[derive(Debug, Clone, Deserialize)]
pub struct WsMilestoneUpdated {
    /// ID used by Get Milestone.
    pub milestone_id: String,
    /// The milestone's `last_updated_ts` at this update, in Unix microseconds.
    pub last_updated_ts_us: i64,
    /// The complete public milestone at this revision.
    pub milestone: Milestone,
}

/// Borrowed version of [`WsMilestoneUpdated`]; the nested milestone is owned.
#[derive(Debug, Clone, Deserialize)]
pub struct WsMilestoneUpdatedRef<'a> {
    #[serde(borrow)]
    pub milestone_id: Cow<'a, str>,
    pub last_updated_ts_us: i64,
    pub milestone: Milestone,
}

impl<'a> WsMilestoneUpdatedRef<'a> {
    pub fn into_owned(self) -> WsMilestoneUpdated {
        WsMilestoneUpdated {
            milestone_id: self.milestone_id.into_owned(),
            last_updated_ts_us: self.last_updated_ts_us,
            milestone: self.milestone,
        }
    }
}

/// Live eSoccer/eFootball or eBasketball score state (type: "ebattle_scores").
#[derive(Debug, Clone, Deserialize)]
pub struct WsEbattleScores {
    pub event_id: String,
    /// Kalshi milestone ID.
    pub match_id: String,
    /// Publication timestamp in milliseconds; not a vendor timestamp.
    pub received_at: i64,
    /// JSON-encoded full score state; missing fields mean unavailable data.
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

/// Match IDs seen within the past two hours (type: "ebattle_scores_matchlist");
/// not a complete fixture catalog.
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
