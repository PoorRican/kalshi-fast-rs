//! Incentives, live data feeds, game stats, and milestones.
//!
//! `live_data` endpoints expose real-time feeds tied to sporting-event
//! milestones (scores, play-by-play). `milestones` endpoints enumerate the
//! milestones themselves. `incentive_programs` lists maker-rebate programs.

use crate::KalshiError;
use crate::rest::client::KalshiRestClient;
use crate::rest::events::Milestone;
use crate::rest::pagination::{CursorPager, stream_items};
use crate::types::{FixedPointCount, deserialize_null_as_empty_vec};
use futures::stream::Stream;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetIncentiveProgramsParams {
    /// `all` (default), `active`, `upcoming`, `closed` or `paid_out`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// `all`, `liquidity`, `volume`, `margin_maker_volume` or `margin_taker_volume`.
    #[serde(skip_serializing_if = "Option::is_none", rename = "type")]
    pub incentive_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub incentive_description: Option<String>,
    /// Filter to one series' incentives.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series_ticker: Option<String>,
    /// Filter to one event's incentives; a perpetual's belong to no event.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetIncentiveProgramsResponse {
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub incentive_programs: Vec<IncentiveProgram>,
    #[serde(default)]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IncentiveProgram {
    pub id: String,
    pub market_id: Option<String>,
    pub market_ticker: Option<String>,
    #[serde(default)]
    pub series_ticker: Option<String>,
    /// Empty for a perpetual.
    #[serde(default)]
    pub event_ticker: Option<String>,
    pub incentive_type: String,
    pub incentive_description: String,
    pub start_date: String,
    pub end_date: String,
    pub period_reward: i64,
    pub paid_out: bool,
    #[serde(default)]
    pub discount_factor_bps: Option<i32>,
    #[serde(default)]
    pub target_size_fp: Option<FixedPointCount>,
    #[serde(default)]
    pub max_reward_per_account: Option<i64>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetIncentiveSchedulesResponse {
    pub schedules: Vec<IncentiveSchedule>,
}

/// A recurring incentive schedule that has not ended.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct IncentiveSchedule {
    pub series_ticker: String,
    pub series_title: String,
    pub series_category: String,
    /// Empty when the schedule covers the whole series.
    pub event_ticker: String,
    /// Empty when the schedule covers the whole series.
    pub event_title: String,
    /// `liquidity` or `volume`.
    pub incentive_type: String,
    /// The publishing job; with series, event and type it identifies the schedule.
    pub source: String,
    /// What each market earns per window, in centi-cents.
    pub reward: i64,
    /// Days per window; 0 rewards each market once, up to its close.
    pub window_days: i32,
    #[serde(default)]
    pub discount_factor_bps: Option<i32>,
    #[serde(default)]
    pub target_size_fp: Option<FixedPointCount>,
    /// Exclusive end; `None` when the schedule has no end.
    #[serde(default)]
    pub ends: Option<String>,
    pub description: String,
    /// Whether the terms are promised to every covered market, including
    /// markets listed later, or only anticipated.
    pub all_markets: bool,
    pub posted_ts: String,
    pub updated_ts: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetDlpProgramsResponse {
    /// Programs whose round is taking bids now.
    pub bidding_periods: Vec<DlpBiddingProgram>,
    /// Programs whose DLPs are selected and whose incentive period has not ended.
    pub incentivized_series: Vec<DlpIncentivizedProgram>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DlpBiddingProgram {
    pub id: String,
    pub category: String,
    pub title: String,
    pub series_tickers: Vec<String>,
    pub period_start: String,
    pub period_end: String,
    pub target_dlps: i32,
    pub closes_ts: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DlpIncentivizedProgram {
    pub id: String,
    pub category: String,
    pub title: String,
    pub series_tickers: Vec<String>,
    pub period_start: String,
    pub period_end: String,
    pub selected_dlps: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct GetLiveDatasParams {
    pub milestone_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_player_stats: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetLiveDatasResponse {
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub live_datas: Vec<LiveData>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetLiveDataResponse {
    pub live_data: LiveData,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetLiveDataByMilestoneParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_player_stats: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LiveData {
    #[serde(rename = "type")]
    pub live_data_type: String,
    #[serde(default)]
    pub details: Map<String, Value>,
    pub milestone_id: String,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetEventLiveDataParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetEventLiveDataResponse {
    pub live_data: EventLiveData,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EventLiveData {
    #[serde(rename = "type")]
    pub live_data_type: String,
    pub details: Map<String, Value>,
    #[serde(default)]
    pub is_historical: Option<bool>,
    #[serde(default)]
    pub default_range: Option<String>,
    #[serde(default)]
    pub range_options: Option<Vec<String>>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetWeatherIndexParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_sec: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detailed: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetWeatherIndexResponse {
    pub city: String,
    #[serde(default)]
    pub config_version: Option<String>,
    pub units: String,
    pub timeseries: Vec<WeatherIndexPoint>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WeatherIndexPoint {
    /// Event minute in Unix milliseconds.
    pub t: i64,
    /// Fahrenheit index value; absent for incomplete minutes.
    #[serde(default)]
    pub v: Option<f64>,
    pub status: String,
    #[serde(default)]
    pub contributors: Option<i32>,
    /// Present for historical backfill, which is not settlement-eligible.
    #[serde(default)]
    pub receipt_basis: Option<String>,
    #[serde(default)]
    pub stations: Option<Vec<WeatherIndexStationReading>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WeatherIndexStationReading {
    pub station_id: String,
    pub code: String,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub temp_f: Option<f64>,
    #[serde(default)]
    pub obs_time_ms: Option<i64>,
    #[serde(default)]
    pub received_at_ms: Option<i64>,
    #[serde(default)]
    pub primary_code: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetWeatherIndexCalibrationsResponse {
    pub city: String,
    pub units: String,
    pub calibrations: Vec<WeatherIndexCalibration>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WeatherIndexCalibration {
    pub config_version: String,
    #[serde(default)]
    pub published_at_ms: Option<i64>,
    pub effective_at_ms: i64,
    #[serde(default)]
    pub change_reason: Option<String>,
    #[serde(default)]
    pub calibration_window_start_ms: Option<i64>,
    #[serde(default)]
    pub calibration_window_end_ms: Option<i64>,
    pub city_reference_c: f64,
    pub stations: Vec<WeatherIndexCalibrationStation>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WeatherIndexCalibrationStation {
    pub station_id: String,
    pub weight: f64,
    pub offset_c: f64,
    #[serde(default)]
    pub update_note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetGameStatsResponse {
    #[serde(default)]
    pub pbp: Option<Value>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMilestonesParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_start_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub competition: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "type")]
    pub milestone_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub related_event_ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_updated_ts: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMilestonesResponse {
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub milestones: Vec<Milestone>,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMilestoneResponse {
    pub milestone: Milestone,
}

impl KalshiRestClient {
    pub async fn get_incentive_programs(
        &self,
        params: GetIncentiveProgramsParams,
    ) -> Result<GetIncentiveProgramsResponse, KalshiError> {
        let path = Self::full_path("/incentive_programs");
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    /// List the recurring incentive schedules that have not ended. Public.
    pub async fn get_incentive_schedules(
        &self,
    ) -> Result<GetIncentiveSchedulesResponse, KalshiError> {
        let path = Self::full_path("/incentive_schedules");
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            false,
        )
        .await
    }

    /// List Designated Liquidity Provider programs taking bids or with an
    /// incentive period that has not ended. Public.
    pub async fn get_dlp_programs(&self) -> Result<GetDlpProgramsResponse, KalshiError> {
        let path = Self::full_path("/dlp_programs");
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_live_data_batch(
        &self,
        params: GetLiveDatasParams,
    ) -> Result<GetLiveDatasResponse, KalshiError> {
        let path = Self::full_path("/live_data/batch");
        let mut query = Vec::with_capacity(
            params.milestone_ids.len() + usize::from(params.include_player_stats.is_some()),
        );
        query.extend(
            params
                .milestone_ids
                .iter()
                .map(|id| ("milestone_ids", id.as_str())),
        );
        if let Some(include_player_stats) = params.include_player_stats {
            query.push((
                "include_player_stats",
                if include_player_stats {
                    "true"
                } else {
                    "false"
                },
            ));
        }
        self.send(Method::GET, &path, Some(&query), Option::<&()>::None, false)
            .await
    }

    pub async fn get_live_data(
        &self,
        live_data_type: &str,
        milestone_id: &str,
        params: GetLiveDataByMilestoneParams,
    ) -> Result<GetLiveDataResponse, KalshiError> {
        let path = Self::full_path(&format!(
            "/live_data/{live_data_type}/milestone/{milestone_id}"
        ));
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_live_data_by_milestone(
        &self,
        milestone_id: &str,
        params: GetLiveDataByMilestoneParams,
    ) -> Result<GetLiveDataResponse, KalshiError> {
        let path = Self::full_path(&format!("/live_data/milestone/{milestone_id}"));
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_event_live_data(
        &self,
        event_ticker: &str,
        params: GetEventLiveDataParams,
    ) -> Result<GetEventLiveDataResponse, KalshiError> {
        let path = Self::full_path(&format!("/live_data/events/{event_ticker}"));
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_weather_index(
        &self,
        city: &str,
        params: GetWeatherIndexParams,
    ) -> Result<GetWeatherIndexResponse, KalshiError> {
        let path = Self::full_path(&format!("/live_data/weather/{city}"));
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_weather_index_calibrations(
        &self,
        city: &str,
    ) -> Result<GetWeatherIndexCalibrationsResponse, KalshiError> {
        let path = Self::full_path(&format!("/live_data/weather/{city}/calibrations"));
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_game_stats(
        &self,
        milestone_id: &str,
    ) -> Result<GetGameStatsResponse, KalshiError> {
        let path = Self::full_path(&format!("/live_data/milestone/{milestone_id}/game_stats"));
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_milestones(
        &self,
        params: GetMilestonesParams,
    ) -> Result<GetMilestonesResponse, KalshiError> {
        let path = Self::full_path("/milestones");
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_milestone(
        &self,
        milestone_id: &str,
    ) -> Result<GetMilestoneResponse, KalshiError> {
        let path = Self::full_path(&format!("/milestones/{milestone_id}"));
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            false,
        )
        .await
    }

    /// Create a pager for iterating over milestones page by page.
    pub fn milestones_pager(&self, params: GetMilestonesParams) -> CursorPager<Milestone> {
        let client = self.clone();
        let base_params = params.clone();
        CursorPager::new(params.cursor.clone(), move |cursor| {
            let client = client.clone();
            let mut page_params = base_params.clone();
            page_params.cursor = cursor;
            Box::pin(async move {
                let resp = client.get_milestones(page_params).await?;
                Ok((resp.milestones, resp.cursor))
            })
        })
    }

    /// Stream milestones one by one.
    pub fn stream_milestones(
        &self,
        params: GetMilestonesParams,
        max_items: Option<usize>,
    ) -> impl Stream<Item = Result<Milestone, KalshiError>> + Send {
        stream_items(self.milestones_pager(params), max_items)
    }

    /// Fetch all pages for milestones using cursor pagination.
    pub async fn get_milestones_all(
        &self,
        params: GetMilestonesParams,
    ) -> Result<Vec<Milestone>, KalshiError> {
        self.paginate_cursor(params.cursor.clone(), |cursor| {
            let mut page_params = params.clone();
            page_params.cursor = cursor;
            async move {
                let resp = self.get_milestones(page_params).await?;
                Ok((resp.milestones, resp.cursor))
            }
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weather_index_retains_incomplete_and_historical_points() {
        let response: GetWeatherIndexResponse = serde_json::from_str(
            r#"{
                "city": "miami", "units": "fahrenheit",
                "timeseries": [
                    {"t": 1793577600000, "status": "incomplete", "stations": [
                        {"station_id": "KMIA1M", "code": "pending", "temp_f": 83.12345},
                        {"station_id": "KOPF1M", "code": "missing"}
                    ]},
                    {"t": 1793577540000, "status": "degraded", "v": 83.12,
                     "contributors": 2, "receipt_basis": "synoptic_latency"}
                ]
            }"#,
        )
        .unwrap();

        let incomplete = &response.timeseries[0];
        assert_eq!(incomplete.v, None);
        assert_eq!(incomplete.contributors, None);
        assert_eq!(incomplete.receipt_basis, None);
        let stations = incomplete.stations.as_ref().unwrap();
        assert_eq!(stations[0].temp_f, Some(83.12345));
        assert_eq!(stations[1].temp_f, None);
        assert_eq!(response.timeseries[1].v, Some(83.12));
        assert_eq!(
            response.timeseries[1].receipt_basis.as_deref(),
            Some("synoptic_latency")
        );
    }

    #[test]
    fn weather_calibration_retains_precision_and_optional_window() {
        let response: GetWeatherIndexCalibrationsResponse = serde_json::from_str(
            r#"{
                "city": "miami", "units": "celsius",
                "calibrations": [{
                    "config_version": "miami-temperature-v1.0",
                    "effective_at_ms": 1793577600000,
                    "city_reference_c": -0.123456789,
                    "stations": [{
                        "station_id": "KMIA1M", "weight": 0.333333333,
                        "offset_c": -0.7654321
                    }]
                }]
            }"#,
        )
        .unwrap();

        let calibration = &response.calibrations[0];
        assert_eq!(calibration.calibration_window_start_ms, None);
        assert_eq!(calibration.city_reference_c, -0.123456789);
        assert_eq!(calibration.stations[0].weight, 0.333333333);
        assert_eq!(calibration.stations[0].offset_c, -0.7654321);
    }

    #[test]
    fn margin_incentive_accepts_absent_or_null_market_fields() {
        let program: IncentiveProgram = serde_json::from_str(
            r#"{
                "id": "margin", "market_ticker": null,
                "incentive_type": "margin_maker_volume",
                "incentive_description": "Margin maker",
                "start_date": "2026-08-27T00:00:00Z",
                "end_date": "2026-09-03T00:00:00Z",
                "period_reward": 500000, "paid_out": false,
                "target_size_fp": null, "max_reward_per_account": 12345
            }"#,
        )
        .unwrap();

        assert_eq!(program.market_id, None);
        assert_eq!(program.market_ticker, None);
        assert_eq!(program.target_size_fp, None);
        assert_eq!(program.max_reward_per_account, Some(12345));
    }

    #[test]
    fn incentive_program_filters_and_series_event_fields() {
        let params = GetIncentiveProgramsParams {
            status: Some("upcoming".into()),
            incentive_type: Some("margin_taker_volume".into()),
            series_ticker: Some("SERIES".into()),
            event_ticker: Some("EVENT".into()),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&params).unwrap(),
            serde_json::json!({
                "status": "upcoming", "type": "margin_taker_volume",
                "series_ticker": "SERIES", "event_ticker": "EVENT"
            })
        );
        let program: IncentiveProgram = serde_json::from_str(
            r#"{
                "id": "p", "market_id": "m", "market_ticker": "PERP",
                "series_ticker": "SERIES", "event_ticker": "",
                "incentive_type": "margin_taker_volume",
                "incentive_description": "d",
                "start_date": "2026-11-19T00:00:00Z",
                "end_date": "2026-11-26T00:00:00Z",
                "period_reward": 1, "paid_out": false
            }"#,
        )
        .unwrap();
        assert_eq!(program.series_ticker.as_deref(), Some("SERIES"));
        assert_eq!(program.event_ticker.as_deref(), Some(""));
        assert!(!program.extra.contains_key("series_ticker"));
    }

    #[test]
    fn incentive_schedules_and_dlp_programs_parse_required_shapes() {
        let schedules: GetIncentiveSchedulesResponse = serde_json::from_str(
            r#"{"schedules": [{
                "series_ticker": "SERIES", "series_title": "Series",
                "series_category": "Economics", "event_ticker": "", "event_title": "",
                "incentive_type": "liquidity", "source": "weekly",
                "reward": 500000, "window_days": 0,
                "discount_factor_bps": null, "target_size_fp": "100.00", "ends": null,
                "description": "d", "all_markets": true,
                "posted_ts": "2026-11-19T00:00:00Z", "updated_ts": "2026-11-20T00:00:00Z"
            }]}"#,
        )
        .unwrap();
        let schedule = &schedules.schedules[0];
        assert_eq!(schedule.event_ticker, "");
        assert_eq!(schedule.window_days, 0);
        assert_eq!(schedule.discount_factor_bps, None);
        assert_eq!(schedule.target_size_fp.as_deref(), Some("100.00"));
        assert_eq!(schedule.ends, None);
        assert!(schedule.all_markets);
        assert!(serde_json::from_str::<GetIncentiveSchedulesResponse>("{}").is_err());

        let programs: GetDlpProgramsResponse = serde_json::from_str(
            r#"{
                "bidding_periods": [{
                    "id": "b", "category": "Sports", "title": "Bidding",
                    "series_tickers": ["S1", "S2"],
                    "period_start": "2027-01-01T00:00:00Z",
                    "period_end": "2027-02-01T00:00:00Z",
                    "target_dlps": 3, "closes_ts": "2026-12-20T00:00:00Z"
                }],
                "incentivized_series": [{
                    "id": "i", "category": "Sports", "title": "Running",
                    "series_tickers": ["S3"],
                    "period_start": "2026-12-01T00:00:00Z",
                    "period_end": "2027-01-01T00:00:00Z", "selected_dlps": 2
                }]
            }"#,
        )
        .unwrap();
        assert_eq!(programs.bidding_periods[0].target_dlps, 3);
        assert_eq!(programs.bidding_periods[0].series_tickers.len(), 2);
        assert_eq!(programs.incentivized_series[0].selected_dlps, 2);
        assert!(
            serde_json::from_str::<GetDlpProgramsResponse>(r#"{"bidding_periods": []}"#).is_err()
        );
    }
}
