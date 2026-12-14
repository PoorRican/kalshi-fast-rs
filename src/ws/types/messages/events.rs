//! Event finalization, milestone updates and eBattle score feed messages.

use crate::rest::Milestone;
use serde::Deserialize;
use std::borrow::Cow;

/// Sent on `market_lifecycle_v2` once every market in an event has settled
/// (type: "event_finalized"). Multivariate and cover events are not included.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct WsEventFinalized {
    pub event_ticker: String,
    /// Unix seconds; equal to the last market's `settled_ts`.
    pub finalized_ts: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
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

/// Sent on `market_lifecycle_v2` when a public field of an existing milestone
/// changes (type: "milestone_updated"). Timestamp-only updates are skipped.
#[derive(Debug, Clone, Deserialize)]
pub struct WsMilestoneUpdated {
    pub milestone_id: String,
    /// The milestone's `last_updated_ts` at this update, in Unix microseconds.
    pub last_updated_ts_us: i64,
    /// The complete public milestone, as returned by Get Milestone.
    pub milestone: Milestone,
}

/// Borrowed counterpart of [`WsMilestoneUpdated`]. The nested milestone is
/// owned: it is a low-frequency REST-shaped object.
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

/// eBattle score update (type: "ebattle_scores"). Each update carries the
/// current full score state; there is no snapshot or replay.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct WsEbattleScores {
    pub event_id: String,
    /// Kalshi milestone ID.
    pub match_id: String,
    pub received_at: i64,
    /// JSON-encoded score state (`game`, `status`, scores, clock fields and
    /// `live_data_delayed`). Kept as the raw string; decode on demand.
    pub data: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct WsEbattleScoresRef<'a> {
    #[serde(borrow)]
    pub event_id: Cow<'a, str>,
    #[serde(borrow)]
    pub match_id: Cow<'a, str>,
    pub received_at: i64,
    /// Always owned in practice: the wire string contains JSON escapes.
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

/// Match IDs seen within the past two hours (type: "ebattle_scores_matchlist").
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct WsEbattleScoresMatchlist {
    pub match_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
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
