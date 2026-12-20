//! On-request markets: weather point and concert cancellation covers.
//!
//! These endpoints return the `KXRFQ…` market for a request, creating it if
//! it does not exist yet; `created` says whether it is new. Trade the market
//! by sending an RFQ for the returned `market_ticker`. On-request markets are
//! left out of unscoped market listings, trade listings and WebSocket
//! subscriptions that name no markets.
//!
//! A `429` whose code ends in `_market_limit_exceeded` is a creation limit,
//! not request-rate limiting; retrying does not help.

use crate::KalshiError;
use crate::rest::client::KalshiRestClient;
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
}

/// How the measured value is compared to the thresholds.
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
///
/// `timezone` only says which span of time `date`, `end_date` and the hours
/// mean; the market's title and rules are written in the location's own zone.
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
    /// Local date the window starts on, as `YYYY-MM-DD` in `timezone`.
    pub date: String,
    /// Omit, or repeat `date`, for a window within one day. The day after
    /// `date` makes the window cross midnight; it is then at most 24 hours.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// First local hour of the window (0-23).
    pub start_hour: u8,
    /// Exclusive end hour (1-24). Within one day it must be after `start_hour`.
    pub end_hour: u8,
    /// IANA time zone.
    pub timezone: String,
}

impl CreateWeatherPointMarketRequest {
    pub fn validate(&self) -> Result<(), KalshiError> {
        let invalid = |reason: &str| {
            Err(KalshiError::InvalidParams(format!(
                "POST /weather_point_markets: {reason}"
            )))
        };
        if self.start_hour > 23 {
            return invalid("start_hour must be 0..=23");
        }
        if !(1..=24).contains(&self.end_hour) {
            return invalid("end_hour must be 1..=24");
        }
        let (needs_floor, needs_cap) = match self.strike_type {
            WeatherPointStrikeType::Greater => (true, false),
            WeatherPointStrikeType::Less => (false, true),
            WeatherPointStrikeType::Between => (true, true),
        };
        if self.floor_value.is_some() != needs_floor {
            return invalid("floor_value is required for greater/between and omitted for less");
        }
        if self.cap_value.is_some() != needs_cap {
            return invalid("cap_value is required for less/between and omitted for greater");
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateWeatherPointMarketResponse {
    pub event_ticker: String,
    pub market_ticker: String,
    /// False when a market for the same request already existed.
    pub created: bool,
    /// The requested latitude to three decimal places.
    pub latitude: f64,
    /// The requested longitude to three decimal places.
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
    /// Names of the domains new markets of this variable may be created in.
    pub domains: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetWeatherPointAvailabilityResponse {
    pub enabled: bool,
    pub domains: Vec<WeatherPointDomain>,
    /// A variable left out cannot be created.
    pub variables: Vec<WeatherPointVariableAvailability>,
    /// `2` means a window may cross midnight; less means one local day.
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
}

/// `POST /concert_cancellation_markets` body.
#[derive(Debug, Clone, Serialize)]
pub struct CreateConcertCancellationMarketRequest {
    /// The show, as `jambase:<id>`, from the concert listing or search.
    pub jambase_event_id: String,
    /// Venue-local scheduled date, as `YYYY-MM-DD`.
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
    /// Pass as `metro_id` when listing concerts.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    /// `0` when no count is available.
    pub upcoming_shows: i32,
}

/// Count shows between these venue-local `YYYY-MM-DD` dates.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetConcertCancellationAvailabilityParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetConcertCancellationAvailabilityResponse {
    /// Whether concert markets are listed. It does not promise that they can
    /// be created.
    pub enabled: bool,
    /// A cover left out cannot be created.
    pub covers: Vec<ConcertCover>,
    pub max_days_ahead: i32,
    pub metros: Vec<ConcertMetro>,
}

/// The tickers a show has or would get for one cover. The market may not
/// exist yet: create it before sending an RFQ.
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
    pub lineup: Vec<String>,
    pub venue_name: String,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
    /// IANA time zone of the venue.
    pub timezone: String,
    pub scheduled_date: String,
    /// Venue-local, with no UTC offset. Omitted while only the date is announced.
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

/// `GET /concert_cancellation_markets/concerts` query. Pages hold 50
/// concerts, soonest first, up to 20 pages.
#[derive(Debug, Clone, Serialize)]
pub struct GetConcertsParams {
    pub metro_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
    /// Starts at 1; at most 20.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
}

impl GetConcertsParams {
    pub fn validate(&self) -> Result<(), KalshiError> {
        if let Some(page) = self.page
            && !(1..=20).contains(&page)
        {
            return Err(KalshiError::InvalidParams(
                "GET /concert_cancellation_markets/concerts: page must be 1..=20".to_string(),
            ));
        }
        Ok(())
    }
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

#[derive(Serialize)]
struct SearchConcertsQuery<'a> {
    q: &'a str,
}

impl KalshiRestClient {
    /// Return the weather point market for a location, window and threshold,
    /// creating it if needed. **Requires auth.**
    pub async fn create_weather_point_market(
        &self,
        body: CreateWeatherPointMarketRequest,
    ) -> Result<CreateWeatherPointMarketResponse, KalshiError> {
        body.validate()?;
        let path = Self::full_path("/weather_point_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// Which weather point markets can be created. Public.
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

    /// Return the cover market on whether a concert is called off, creating
    /// it if needed. **Requires auth.**
    pub async fn create_concert_cancellation_market(
        &self,
        body: CreateConcertCancellationMarketRequest,
    ) -> Result<CreateConcertCancellationMarketResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// Which concert cover markets are offered, and in which metros. Public.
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

    /// List a metro's upcoming concerts. **Requires auth.**
    pub async fn get_concerts(
        &self,
        params: GetConcertsParams,
    ) -> Result<GetConcertsResponse, KalshiError> {
        params.validate()?;
        let path = Self::full_path("/concert_cancellation_markets/concerts");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    /// Find upcoming concerts by name (2 to 80 characters). **Requires auth.**
    ///
    /// Searches can be limited across all users; `429
    /// concert_search_limit_exceeded` means browse by metro or retry later.
    pub async fn search_concerts(&self, q: &str) -> Result<SearchConcertsResponse, KalshiError> {
        let len = q.chars().count();
        if !(2..=80).contains(&len) {
            return Err(KalshiError::InvalidParams(
                "GET /concert_cancellation_markets/concerts/search: q must be 2..=80 characters"
                    .to_string(),
            ));
        }
        let path = Self::full_path("/concert_cancellation_markets/concerts/search");
        let query = SearchConcertsQuery { q };
        self.send(Method::GET, &path, Some(&query), Option::<&()>::None, true)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn weather_request(strike_type: WeatherPointStrikeType) -> CreateWeatherPointMarketRequest {
        CreateWeatherPointMarketRequest {
            latitude: 40.785,
            longitude: -73.965,
            variable: WeatherPointVariable::PrecipHours,
            strike_type,
            floor_value: Some(1),
            cap_value: None,
            date: "2026-11-23".to_string(),
            end_date: None,
            start_hour: 23,
            end_hour: 3,
            timezone: "America/New_York".to_string(),
        }
    }

    #[test]
    fn weather_request_serializes_and_validates_thresholds() {
        let mut request = weather_request(WeatherPointStrikeType::Greater);
        request.validate().unwrap();
        let value = serde_json::to_value(&request).unwrap();
        assert_eq!(value["variable"], "precip_hours");
        assert_eq!(value["strike_type"], "greater");
        assert!(value.get("cap_value").is_none());
        assert!(value.get("end_date").is_none());

        request.strike_type = WeatherPointStrikeType::Less;
        assert!(request.validate().is_err());
        request.floor_value = None;
        request.cap_value = Some(2);
        request.validate().unwrap();
        request.end_hour = 0;
        assert!(request.validate().is_err());
    }

    #[test]
    fn on_request_responses_follow_required_sets() {
        let availability: GetWeatherPointAvailabilityResponse = serde_json::from_value(json!({
            "enabled": true,
            "domains": [{"name": "conus", "north": 54.9, "south": 20.0, "west": -130.0, "east": -60.0}],
            "variables": [{"variable": "max_temp", "domains": ["conus"]}],
            "max_window_days": 2,
            "max_window_hours": 24
        }))
        .unwrap();
        assert_eq!(
            availability.variables[0].variable,
            WeatherPointVariable::MaxTemp
        );

        let concerts: GetConcertsResponse = serde_json::from_value(json!({
            "concerts": [{
                "jambase_event_id": "jambase:1",
                "name": "Show",
                "lineup": ["Act"],
                "venue_name": "Venue",
                "timezone": "America/New_York",
                "scheduled_date": "2026-12-31",
                "markets": [{"cover": "either", "event_ticker": "E", "market_ticker": "M"}]
            }],
            "page": 1,
            "total_pages": 0
        }))
        .unwrap();
        assert!(concerts.concerts[0].start_time.is_none());
        assert_eq!(concerts.concerts[0].markets[0].cover, ConcertCover::Either);

        let metros: GetConcertCancellationAvailabilityResponse = serde_json::from_value(json!({
            "enabled": true,
            "covers": ["postponed", "cancelled"],
            "max_days_ahead": 90,
            "metros": [{"id": "jambase:1", "name": "NYC", "upcoming_shows": 0}]
        }))
        .unwrap();
        assert!(metros.metros[0].latitude.is_none());
    }
}
