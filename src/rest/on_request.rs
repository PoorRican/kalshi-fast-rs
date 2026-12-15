//! On-request (`KXRFQ`) market endpoints: weather point and concert
//! cancellation covers.
//!
//! A create call returns the market for a request, creating it if needed;
//! trade it by sending an RFQ for the returned `market_ticker`. Published
//! schemas are not evidence of rollout: Kalshi documents concert markets as
//! not live yet.

use crate::KalshiError;
use crate::rest::client::KalshiRestClient;
use reqwest::Method;
use serde::{Deserialize, Serialize};

/// What a weather point market measures over its window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherPointVariable {
    PrecipHours,
    PrecipTotal,
    MaxTemp,
    MinTemp,
    /// A variable published after this crate version.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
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
    /// Set to the day after `date` for a window that crosses midnight.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// First local hour of the window (0-23).
    pub start_hour: u8,
    /// Exclusive local end hour (1-24).
    pub end_hour: u8,
    /// IANA zone the dates and hours are read in; need not be the location's.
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
    /// `2` means a window may cross midnight; otherwise it must fit one day.
    pub max_window_days: i32,
    pub max_window_hours: i32,
}

/// What a concert cancellation market pays on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConcertCover {
    Postponed,
    Cancelled,
    Either,
    /// A cover published after this crate version.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateConcertCancellationMarketRequest {
    /// The show, as `jambase:<id>`.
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

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetConcertCancellationAvailabilityParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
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

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetConcertCancellationAvailabilityResponse {
    /// Whether markets are listed; it does not promise they can be created.
    pub enabled: bool,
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
    /// Venue-local, no UTC offset; omitted while only the date is announced.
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

#[derive(Debug, Clone, Serialize)]
pub struct GetConcertsParams {
    /// A metro from the availability listing, such as `jambase:1`.
    pub metro_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
    /// Starts at 1; 50 concerts per page, at most 20 pages.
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
    /// Returns the weather cover market for a request, creating it if needed.
    /// A 429 here can be a creation limit rather than request-rate limiting.
    ///
    /// **Requires auth.**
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

    /// Returns the concert cover market for a show, creating it if needed.
    ///
    /// **Requires auth.**
    pub async fn create_concert_cancellation_market(
        &self,
        body: &CreateConcertCancellationMarketRequest,
    ) -> Result<CreateConcertCancellationMarketResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(body), true)
            .await
    }

    /// Which concert covers are offered and for which metros. Public.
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

    /// Lists a metro's upcoming concerts, soonest first.
    ///
    /// **Requires auth.**
    pub async fn get_concerts(
        &self,
        params: GetConcertsParams,
    ) -> Result<GetConcertsResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets/concerts");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    /// Finds up to 50 upcoming concerts by name (2 to 80 characters).
    ///
    /// **Requires auth.**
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
    fn weather_request_omits_unused_thresholds_and_end_date() {
        let request = CreateWeatherPointMarketRequest {
            latitude: 40.785,
            longitude: -73.965,
            variable: WeatherPointVariable::PrecipHours,
            strike_type: WeatherPointStrikeType::Greater,
            floor_value: Some(2),
            cap_value: None,
            date: "2026-11-23".to_string(),
            end_date: None,
            start_hour: 9,
            end_hour: 17,
            timezone: "America/New_York".to_string(),
        };
        let value = serde_json::to_value(&request).unwrap();
        assert_eq!(value["variable"], "precip_hours");
        assert_eq!(value["strike_type"], "greater");
        assert_eq!(value["floor_value"], 2);
        assert!(value.get("cap_value").is_none());
        assert!(value.get("end_date").is_none());
    }

    #[test]
    fn weather_responses_decode_required_fields() {
        let created: CreateWeatherPointMarketResponse = serde_json::from_value(json!({
            "event_ticker": "KXRFQRAINHOURS-E",
            "market_ticker": "KXRFQRAINHOURS-E-M",
            "created": true,
            "latitude": 40.785,
            "longitude": -73.965
        }))
        .unwrap();
        assert!(created.created);

        let availability: GetWeatherPointAvailabilityResponse = serde_json::from_value(json!({
            "enabled": true,
            "domains": [{"name": "conus", "north": 54.9, "south": 20.0, "west": -130.0, "east": -60.0}],
            "variables": [
                {"variable": "max_temp", "domains": ["conus"]},
                {"variable": "wind_gust", "domains": []}
            ],
            "max_window_days": 2,
            "max_window_hours": 24
        }))
        .unwrap();
        assert_eq!(
            availability.variables[0].variable,
            WeatherPointVariable::MaxTemp
        );
        assert_eq!(
            availability.variables[1].variable,
            WeatherPointVariable::Unknown
        );
        assert_eq!(availability.max_window_days, 2);
    }

    #[test]
    fn concert_shapes_tolerate_omitted_optional_fields() {
        let response: GetConcertsResponse = serde_json::from_value(json!({
            "concerts": [{
                "jambase_event_id": "jambase:123",
                "name": "Example Show",
                "lineup": ["Example Act"],
                "venue_name": "Example Hall",
                "timezone": "America/New_York",
                "scheduled_date": "2026-12-31",
                "markets": [{
                    "cover": "cancelled",
                    "event_ticker": "KXRFQCONCERT-E",
                    "market_ticker": "KXRFQCONCERT-E-M"
                }]
            }],
            "page": 1,
            "total_pages": 3
        }))
        .unwrap();
        let concert = &response.concerts[0];
        assert_eq!(concert.headliner, None);
        assert_eq!(concert.start_time, None);
        assert_eq!(concert.markets[0].cover, ConcertCover::Cancelled);

        let availability: GetConcertCancellationAvailabilityResponse =
            serde_json::from_value(json!({
                "enabled": true,
                "covers": ["postponed", "either"],
                "max_days_ahead": 180,
                "metros": [{"id": "jambase:1", "name": "New York", "upcoming_shows": 0}]
            }))
            .unwrap();
        assert_eq!(availability.metros[0].latitude, None);

        let request = serde_json::to_value(CreateConcertCancellationMarketRequest {
            jambase_event_id: "jambase:123".to_string(),
            scheduled_date: "2026-12-31".to_string(),
            cover: ConcertCover::Either,
        })
        .unwrap();
        assert_eq!(request["cover"], "either");
    }
}
