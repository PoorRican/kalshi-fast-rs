//! On-request markets: weather point markets (`KXRFQ…` series) and concert
//! cancellation markets (`KXRFQCONCERT…`).
//!
//! Each create call returns the market for a request, creating it if needed;
//! trade it by sending an RFQ for the returned `market_ticker`. A `429` with
//! a `*_market_limit_exceeded` code is a creation limit, not request-rate
//! limiting. Kalshi's changelog states concert markets are not live yet.

use crate::error::KalshiError;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherPointStrikeType {
    Greater,
    Less,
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
    /// `YYYY-MM-DD` in `timezone`.
    pub date: String,
    /// The day after `date` for a window that crosses midnight; omit otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    pub start_hour: i32,
    pub end_hour: i32,
    /// IANA zone the dates and hours are read in.
    pub timezone: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateWeatherPointMarketResponse {
    pub event_ticker: String,
    pub market_ticker: String,
    /// False when a market for the same request already existed.
    pub created: bool,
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
    pub variables: Vec<WeatherPointVariableAvailability>,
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
    pub upcoming_shows: i32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetConcertCancellationAvailabilityResponse {
    /// Whether concert markets are listed; not a promise they can be created.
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
    /// A metro id from the availability endpoint, such as `jambase:1`.
    pub metro_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
    /// 1-based; at most 20.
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
    /// POST /weather_point_markets
    pub async fn create_weather_point_market(
        &self,
        body: CreateWeatherPointMarketRequest,
    ) -> Result<CreateWeatherPointMarketResponse, KalshiError> {
        let path = Self::full_path("/weather_point_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// GET /weather_point_markets/availability (public)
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

    /// POST /concert_cancellation_markets
    pub async fn create_concert_cancellation_market(
        &self,
        body: CreateConcertCancellationMarketRequest,
    ) -> Result<CreateConcertCancellationMarketResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// GET /concert_cancellation_markets/availability (public)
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

    /// GET /concert_cancellation_markets/concerts
    pub async fn get_concerts(
        &self,
        params: GetConcertsParams,
    ) -> Result<GetConcertsResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets/concerts");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    /// GET /concert_cancellation_markets/concerts/search
    ///
    /// `q` is 2 to 80 characters.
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
    fn weather_point_request_omits_unused_bounds_and_end_date() {
        let request = CreateWeatherPointMarketRequest {
            latitude: 40.785,
            longitude: -73.965,
            variable: WeatherPointVariable::PrecipHours,
            strike_type: WeatherPointStrikeType::Greater,
            floor_value: Some(2),
            cap_value: None,
            date: "2026-11-23".into(),
            end_date: None,
            start_hour: 23,
            end_hour: 24,
            timezone: "America/New_York".into(),
        };
        let value = serde_json::to_value(&request).unwrap();
        assert_eq!(value["variable"], "precip_hours");
        assert_eq!(value["strike_type"], "greater");
        assert!(value.get("cap_value").is_none());
        assert!(value.get("end_date").is_none());

        let availability: GetWeatherPointAvailabilityResponse = serde_json::from_value(json!({
            "enabled": true,
            "domains": [{"name": "conus", "north": 54.9, "south": 20.0, "west": -130.0, "east": -60.0}],
            "variables": [
                {"variable": "max_temp", "domains": ["conus"]},
                {"variable": "wind_gust", "domains": []}
            ],
            "max_window_days": 2, "max_window_hours": 24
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
    }

    #[test]
    fn concert_listing_tolerates_omitted_optional_fields() {
        let response: GetConcertsResponse = serde_json::from_value(json!({
            "concerts": [{
                "jambase_event_id": "jambase:1", "name": "Show", "lineup": ["Act"],
                "venue_name": "Venue", "timezone": "America/Chicago",
                "scheduled_date": "2027-01-10",
                "markets": [{"cover": "either", "event_ticker": "E", "market_ticker": "M"}]
            }],
            "page": 1, "total_pages": 3
        }))
        .unwrap();
        let concert = &response.concerts[0];
        assert_eq!(concert.start_time, None);
        assert_eq!(concert.markets[0].cover, ConcertCover::Either);
        assert_eq!(
            serde_json::to_value(CreateConcertCancellationMarketRequest {
                jambase_event_id: "jambase:1".into(),
                scheduled_date: "2027-01-10".into(),
                cover: ConcertCover::Cancelled,
            })
            .unwrap()["cover"],
            "cancelled"
        );
    }
}
