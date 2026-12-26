//! On-request markets: weather point and concert cancellation cover markets
//! (series starting with `KXRFQ`). The create endpoints are idempotent
//! lookups: the same request always returns the same market, and `created`
//! says whether it is new. Trade the returned `market_ticker` by sending an
//! RFQ. A valid request that cannot be offered returns 409
//! (`*_market_unavailable`); a creation limit returns 429
//! (`*_market_limit_exceeded`), which is not request-rate limiting.
//!
//! Concert markets are published but not live yet.

use crate::KalshiError;
use crate::rest::client::KalshiRestClient;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherPointVariable {
    PrecipHours,
    PrecipTotal,
    MaxTemp,
    MinTemp,
}

/// How the measured value is compared to the thresholds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherPointStrikeType {
    /// Yes strictly above `floor_value`.
    Greater,
    /// Yes strictly below `cap_value`.
    Less,
    /// Yes from `floor_value` to `cap_value` inclusive.
    Between,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateWeatherPointMarketRequest {
    pub latitude: f64,
    pub longitude: f64,
    pub variable: WeatherPointVariable,
    pub strike_type: WeatherPointStrikeType,
    /// Required for `greater` and `between`; must be omitted for `less`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub floor_value: Option<i32>,
    /// Required for `less` and `between`; must be omitted for `greater`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cap_value: Option<i32>,
    /// Local start date, `YYYY-MM-DD` in `timezone`.
    pub date: String,
    /// Omit (or repeat `date`) for a one-day window; the day after `date`
    /// for a window crossing midnight, which is at most 24 hours long.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// First local hour of the window (0-23).
    pub start_hour: i32,
    /// Exclusive end hour (1-24).
    pub end_hour: i32,
    /// IANA zone the dates and hours are read in; the market itself is
    /// described in its location's own zone.
    pub timezone: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateWeatherPointMarketResponse {
    pub event_ticker: String,
    pub market_ticker: String,
    /// False when a market for the same request already existed.
    pub created: bool,
    /// The requested coordinates rounded to three decimal places.
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WeatherPointDomain {
    pub name: String,
    pub north: f64,
    pub south: f64,
    pub west: f64,
    pub east: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WeatherPointVariableAvailability {
    pub variable: WeatherPointVariable,
    pub domains: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetWeatherPointAvailabilityResponse {
    pub enabled: bool,
    pub domains: Vec<WeatherPointDomain>,
    /// A variable left out cannot be created.
    pub variables: Vec<WeatherPointVariableAvailability>,
    /// `2` where a window may cross midnight, otherwise `1`.
    pub max_window_days: i32,
    pub max_window_hours: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConcertCover {
    Postponed,
    Cancelled,
    Either,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateConcertCancellationMarketRequest {
    /// The show, as `jambase:<id>`, from the concert listing or search.
    pub jambase_event_id: String,
    /// Venue-local `YYYY-MM-DD`; must match the show's current listing.
    pub scheduled_date: String,
    pub cover: ConcertCover,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateConcertCancellationMarketResponse {
    pub cover: ConcertCover,
    pub event_ticker: String,
    pub market_ticker: String,
    /// False when a market for the same request already existed.
    pub created: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConcertMetro {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    /// `0` when no count is available.
    pub upcoming_shows: i32,
}

/// Date window (venue-local `YYYY-MM-DD`) for counting each metro's shows.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetConcertCancellationAvailabilityParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetConcertCancellationAvailabilityResponse {
    /// Whether the markets are listed; it does not promise they can be created.
    pub enabled: bool,
    /// A cover left out cannot be created.
    pub covers: Vec<ConcertCover>,
    pub max_days_ahead: i32,
    pub metros: Vec<ConcertMetro>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConcertMarket {
    pub cover: ConcertCover,
    pub event_ticker: String,
    /// The market may not exist yet.
    pub market_ticker: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Concert {
    pub jambase_event_id: String,
    pub name: String,
    #[serde(default)]
    pub headliner: Option<String>,
    pub lineup: Vec<String>,
    pub venue_name: String,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
    pub timezone: String,
    pub scheduled_date: String,
    /// Venue-local `YYYY-MM-DDTHH:MM:SS` with no UTC offset.
    #[serde(default)]
    pub start_time: Option<String>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub url: Option<String>,
    pub markets: Vec<ConcertMarket>,
}

/// `metro_id` comes from the availability listing; pages hold 50 shows, at most 20 pages.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetConcertsParams {
    pub metro_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetConcertsResponse {
    pub concerts: Vec<Concert>,
    pub page: i32,
    pub total_pages: i32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SearchConcertsResponse {
    pub concerts: Vec<Concert>,
}

impl KalshiRestClient {
    /// Returns the weather cover market for a location, window and threshold,
    /// creating it if needed. **Requires auth.**
    pub async fn create_weather_point_market(
        &self,
        body: &CreateWeatherPointMarketRequest,
    ) -> Result<CreateWeatherPointMarketResponse, KalshiError> {
        let path = Self::full_path("/weather_point_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(body), true)
            .await
    }

    /// Which weather cover markets can be created. Public.
    pub async fn get_weather_point_availability(
        &self,
    ) -> Result<GetWeatherPointAvailabilityResponse, KalshiError> {
        let path = Self::full_path("/weather_point_markets/availability");
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            false,
        )
        .await
    }

    /// Returns the cover market on whether a concert is called off, creating
    /// it if needed. **Requires auth.**
    pub async fn create_concert_cancellation_market(
        &self,
        body: &CreateConcertCancellationMarketRequest,
    ) -> Result<CreateConcertCancellationMarketResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(body), true)
            .await
    }

    /// Offered covers and the metros whose concerts are listed. Public.
    pub async fn get_concert_cancellation_availability(
        &self,
        params: GetConcertCancellationAvailabilityParams,
    ) -> Result<GetConcertCancellationAvailabilityResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets/availability");
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    /// A metro's upcoming concerts, soonest first. **Requires auth.**
    pub async fn get_concerts(
        &self,
        params: GetConcertsParams,
    ) -> Result<GetConcertsResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets/concerts");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    /// Up to 50 upcoming concerts matching a name (2 to 80 characters).
    /// A shared search limit returns 429. **Requires auth.**
    pub async fn search_concerts(&self, q: &str) -> Result<SearchConcertsResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets/concerts/search");
        self.send(
            Method::GET,
            &path,
            Some(&[("q", q)]),
            Option::<&()>::None,
            true,
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn weather_request_omits_unused_threshold_and_end_date() {
        let request = CreateWeatherPointMarketRequest {
            latitude: 40.785,
            longitude: -73.965,
            variable: WeatherPointVariable::PrecipHours,
            strike_type: WeatherPointStrikeType::Greater,
            floor_value: Some(2),
            cap_value: None,
            date: "2026-11-23".into(),
            end_date: None,
            start_hour: 9,
            end_hour: 17,
            timezone: "America/New_York".into(),
        };
        let value = serde_json::to_value(request).unwrap();
        assert_eq!(value["variable"], "precip_hours");
        assert_eq!(value["strike_type"], "greater");
        assert_eq!(value["floor_value"], 2);
        assert!(value.get("cap_value").is_none());
        assert!(value.get("end_date").is_none());
    }

    #[test]
    fn weather_availability_requires_window_limits() {
        let fixture = json!({
            "enabled": true,
            "domains": [{"name":"conus","north":54.9,"south":20.0,"west":-130.0,"east":-60.0}],
            "variables": [{"variable":"max_temp","domains":["conus"]}],
            "max_window_days": 2,
            "max_window_hours": 24
        });
        let parsed: GetWeatherPointAvailabilityResponse =
            serde_json::from_value(fixture.clone()).unwrap();
        assert_eq!(parsed.max_window_days, 2);
        assert_eq!(parsed.variables[0].variable, WeatherPointVariable::MaxTemp);
        let mut missing = fixture;
        missing.as_object_mut().unwrap().remove("max_window_hours");
        assert!(serde_json::from_value::<GetWeatherPointAvailabilityResponse>(missing).is_err());
    }

    #[test]
    fn concert_listing_tolerates_omitted_optional_fields() {
        let parsed: GetConcertsResponse = serde_json::from_value(json!({
            "concerts": [{
                "jambase_event_id": "jambase:1",
                "name": "Show",
                "lineup": ["Act"],
                "venue_name": "Venue",
                "timezone": "America/Chicago",
                "scheduled_date": "2027-01-10",
                "markets": [{"cover":"either","event_ticker":"E","market_ticker":"M"}]
            }],
            "page": 1,
            "total_pages": 3
        }))
        .unwrap();
        let concert = &parsed.concerts[0];
        assert_eq!(concert.headliner, None);
        assert_eq!(concert.start_time, None);
        assert_eq!(concert.markets[0].cover, ConcertCover::Either);
        assert_eq!(parsed.total_pages, 3);
    }
}
