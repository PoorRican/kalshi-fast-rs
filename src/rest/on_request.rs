//! On-request ("cover") markets: weather point and concert cancellation.
//!
//! These markets live in series starting with `KXRFQ` and are created when a
//! user asks for them. A create call returns the market for the request,
//! creating it if needed; trade it by sending an RFQ for the returned
//! `market_ticker`. Unscoped market and trade listings leave these markets out.
//!
//! Creation limits answer `429` with a market-specific code
//! (`weather_point_market_limit_exceeded`,
//! `concert_cancellation_market_limit_exceeded`); that is not request-rate
//! limiting, and retrying does not help. A valid request that cannot be offered
//! answers `409` (`*_market_unavailable`).

use crate::error::KalshiError;
use crate::rest::client::KalshiRestClient;
use crate::types::deserialize_null_as_empty_vec;
use reqwest::Method;
use serde::{Deserialize, Serialize};

/// What a weather point market measures over its window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherPointVariable {
    /// Whole hours with at least 0.01 inch of precipitation.
    PrecipHours,
    /// Total precipitation, in hundredths of an inch.
    PrecipTotal,
    MaxTemp,
    MinTemp,
    #[serde(other)]
    Unknown,
}

/// How a weather point market compares the measured value to its thresholds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherPointStrikeType {
    /// Yes strictly above `floor_value`.
    Greater,
    /// Yes strictly below `cap_value`.
    Less,
    /// Yes from `floor_value` to `cap_value` inclusive.
    Between,
}

/// `POST /weather_point_markets` body.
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
    /// Local calendar date the window starts on, `YYYY-MM-DD` in `timezone`.
    pub date: String,
    /// Omit (or repeat `date`) for a one-day window; the day after `date` for
    /// a window that crosses midnight, which is at most 24 hours long.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// First local hour of the window (0-23).
    pub start_hour: i32,
    /// Local hour the window ends at, exclusive (1-24).
    pub end_hour: i32,
    /// IANA zone the dates and hours are read in. The market's title and rules
    /// are written in the location's own zone regardless.
    pub timezone: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateWeatherPointMarketResponse {
    pub event_ticker: String,
    pub market_ticker: String,
    /// `false` when a market for the same request already existed.
    pub created: bool,
    /// The requested latitude rounded to three decimal places.
    pub latitude: f64,
    /// The requested longitude rounded to three decimal places.
    pub longitude: f64,
}

/// A NOAA MRMS domain a location may lie in.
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
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub domains: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetWeatherPointAvailabilityResponse {
    pub enabled: bool,
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub domains: Vec<WeatherPointDomain>,
    /// A variable left out cannot be created.
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub variables: Vec<WeatherPointVariableAvailability>,
    /// 2 means a window may cross midnight (`end_date`); otherwise 1.
    pub max_window_days: i32,
    /// The longest window that crosses midnight, in hours.
    pub max_window_hours: i32,
}

/// What a concert cancellation market pays on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConcertCover {
    Postponed,
    Cancelled,
    Either,
    #[serde(other)]
    Unknown,
}

/// `POST /concert_cancellation_markets` body.
#[derive(Debug, Clone, Serialize)]
pub struct CreateConcertCancellationMarketRequest {
    /// The show, as `jambase:<id>`, from the concert listing or search.
    pub jambase_event_id: String,
    /// Venue-local scheduled date, `YYYY-MM-DD`; must match the current listing.
    pub scheduled_date: String,
    pub cover: ConcertCover,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateConcertCancellationMarketResponse {
    pub cover: ConcertCover,
    pub event_ticker: String,
    pub market_ticker: String,
    /// `false` when a market for the same request already existed.
    pub created: bool,
}

/// `GET /concert_cancellation_markets/availability` query params.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetConcertCancellationAvailabilityParams {
    /// Count shows from this venue-local date (`YYYY-MM-DD`); omitted counts from today.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    /// Count shows up to this venue-local date, inclusive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConcertMetro {
    /// Pass as `metro_id` when listing concerts.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    /// 0 when no count is available.
    pub upcoming_shows: i32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetConcertCancellationAvailabilityResponse {
    /// Whether concerts are listed. It does not promise markets can be
    /// created: every create request may still return `409`.
    pub enabled: bool,
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub covers: Vec<ConcertCover>,
    pub max_days_ahead: i32,
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub metros: Vec<ConcertMetro>,
}

/// The tickers a show has or would get for one cover; the market may not exist yet.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConcertMarket {
    pub cover: ConcertCover,
    pub event_ticker: String,
    pub market_ticker: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Concert {
    pub jambase_event_id: String,
    pub name: String,
    #[serde(default)]
    pub headliner: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub lineup: Vec<String>,
    pub venue_name: String,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
    /// IANA zone `scheduled_date` and `start_time` are local to.
    pub timezone: String,
    pub scheduled_date: String,
    /// Venue-local `YYYY-MM-DDTHH:MM:SS` with no UTC offset; omitted while
    /// only the date is announced.
    #[serde(default)]
    pub start_time: Option<String>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub markets: Vec<ConcertMarket>,
}

/// `GET /concert_cancellation_markets/concerts` query params.
#[derive(Debug, Clone, Serialize)]
pub struct GetConcertsParams {
    /// A metro from the availability response, such as `jambase:1`.
    pub metro_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
    /// Page to return, 1 through 20.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetConcertsResponse {
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub concerts: Vec<Concert>,
    pub page: i32,
    pub total_pages: i32,
}

/// `GET /concert_cancellation_markets/concerts/search` query params.
#[derive(Debug, Clone, Serialize)]
pub struct SearchConcertsParams {
    /// The name to search for, or part of one; 2 to 80 characters.
    pub q: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SearchConcertsResponse {
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub concerts: Vec<Concert>,
}

impl KalshiRestClient {
    /// Return the weather point market for a location, window and threshold,
    /// creating it if it does not exist yet.
    pub async fn create_weather_point_market(
        &self,
        body: CreateWeatherPointMarketRequest,
    ) -> Result<CreateWeatherPointMarketResponse, KalshiError> {
        let path = Self::full_path("/weather_point_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// Variables that can be created and the regions each is offered in. Public.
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

    /// Return the concert cancellation market for a show, date and cover,
    /// creating it if it does not exist yet.
    pub async fn create_concert_cancellation_market(
        &self,
        body: CreateConcertCancellationMarketRequest,
    ) -> Result<CreateConcertCancellationMarketResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// Covers that can be created and the metros whose concerts are listed. Public.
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

    /// List a metro's upcoming concerts.
    pub async fn get_concerts(
        &self,
        params: GetConcertsParams,
    ) -> Result<GetConcertsResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets/concerts");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    /// Find upcoming concerts by name.
    pub async fn search_concerts(
        &self,
        params: SearchConcertsParams,
    ) -> Result<SearchConcertsResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets/concerts/search");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn weather_request_omits_unset_thresholds_and_end_date() {
        let mut request = CreateWeatherPointMarketRequest {
            latitude: 40.785,
            longitude: -73.965,
            variable: WeatherPointVariable::PrecipHours,
            strike_type: WeatherPointStrikeType::Greater,
            floor_value: Some(2),
            cap_value: None,
            date: "2026-11-23".into(),
            end_date: None,
            start_hour: 23,
            end_hour: 3,
            timezone: "America/New_York".into(),
        };
        let value = serde_json::to_value(&request).unwrap();
        assert_eq!(value["variable"], "precip_hours");
        assert_eq!(value["strike_type"], "greater");
        assert_eq!(value["floor_value"], 2);
        assert!(value.get("cap_value").is_none());
        assert!(value.get("end_date").is_none());
        request.end_date = Some("2026-11-24".into());
        assert_eq!(
            serde_json::to_value(&request).unwrap()["end_date"],
            "2026-11-24"
        );
    }

    #[test]
    fn weather_responses_decode_required_fields() {
        let created: CreateWeatherPointMarketResponse = serde_json::from_value(json!({
            "event_ticker": "KXRFQRAINHOURS-40785N73965W-26NOV2404Z-4H",
            "market_ticker": "KXRFQRAINHOURS-40785N73965W-26NOV2404Z-4H-G2",
            "created": true, "latitude": 40.785, "longitude": -73.965
        }))
        .unwrap();
        assert!(created.created);
        assert_eq!(created.latitude, 40.785);

        let availability: GetWeatherPointAvailabilityResponse = serde_json::from_value(json!({
            "enabled": true,
            "domains": [{"name": "conus", "north": 54.9, "south": 20.0,
                         "west": -130.0, "east": -60.0}],
            "variables": [
                {"variable": "precip_hours", "domains": ["conus"]},
                {"variable": "wind_gust", "domains": []}
            ],
            "max_window_days": 2, "max_window_hours": 24
        }))
        .unwrap();
        assert_eq!(availability.domains[0].name, "conus");
        assert_eq!(
            availability.variables[0].variable,
            WeatherPointVariable::PrecipHours
        );
        assert_eq!(
            availability.variables[1].variable,
            WeatherPointVariable::Unknown
        );
        assert_eq!(availability.max_window_days, 2);

        assert!(
            serde_json::from_value::<GetWeatherPointAvailabilityResponse>(json!({
                "enabled": true, "domains": [], "variables": [], "max_window_hours": 24
            }))
            .is_err()
        );
    }

    #[test]
    fn concert_types_decode_sparse_listings() {
        let request = CreateConcertCancellationMarketRequest {
            jambase_event_id: "jambase:123".into(),
            scheduled_date: "2026-12-20".into(),
            cover: ConcertCover::Either,
        };
        assert_eq!(serde_json::to_value(&request).unwrap()["cover"], "either");

        let response: GetConcertsResponse = serde_json::from_value(json!({
            "concerts": [{
                "jambase_event_id": "jambase:123", "name": "Show",
                "lineup": ["Act"], "venue_name": "Venue",
                "timezone": "America/Chicago", "scheduled_date": "2026-12-20",
                "markets": [{"cover": "cancelled", "event_ticker": "KXRFQCONCERT-E",
                             "market_ticker": "KXRFQCONCERT-E-C"}]
            }],
            "page": 1, "total_pages": 3
        }))
        .unwrap();
        let concert = &response.concerts[0];
        assert_eq!(concert.headliner, None);
        assert_eq!(concert.start_time, None);
        assert_eq!(concert.markets[0].cover, ConcertCover::Cancelled);
        assert_eq!(response.total_pages, 3);

        let availability: GetConcertCancellationAvailabilityResponse =
            serde_json::from_value(json!({
                "enabled": true, "covers": ["postponed", "cancelled", "either"],
                "max_days_ahead": 365,
                "metros": [{"id": "jambase:1", "name": "NYC", "upcoming_shows": 0}]
            }))
            .unwrap();
        assert_eq!(availability.covers.len(), 3);
        assert_eq!(availability.metros[0].latitude, None);

        let created: CreateConcertCancellationMarketResponse = serde_json::from_value(json!({
            "cover": "postponed", "event_ticker": "E", "market_ticker": "M", "created": false
        }))
        .unwrap();
        assert!(!created.created);
        let params = GetConcertsParams {
            metro_id: "jambase:1".into(),
            date_from: None,
            date_to: None,
            page: Some(2),
        };
        let query = serde_json::to_value(&params).unwrap();
        assert_eq!(query["metro_id"], "jambase:1");
        assert!(query.get("date_from").is_none());
    }
}
