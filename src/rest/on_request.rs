//! On-request (`KXRFQ…`) market endpoints: weather point and concert cancellation markets.
//!
//! These endpoints return the market for a request, creating it if it does
//! not exist yet; `created` says which. Trade the returned `market_ticker`
//! by sending an RFQ for it. The creation limits return 429 with a
//! `*_market_limit_exceeded` code, which is not request-rate limiting:
//! retrying does not help. Requests that return an existing market never
//! count toward the limit.
//!
//! On-request markets are left out of unscoped market, trade and WebSocket
//! listings; fetch them by ticker. Concert markets are published but not
//! live yet.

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
}

/// How the measured value is compared to the thresholds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherPointStrikeType {
    /// Yes strictly above `floor_value`.
    Greater,
    /// Yes strictly below `cap_value`.
    Less,
    Between,
}

/// `POST /weather_point_markets` body.
///
/// `timezone` only decides which span of time `date`, `end_date` and the
/// hours mean; the market itself is described in its location's own zone.
/// The location is the requested point rounded to three decimal places.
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
    /// Local calendar date the window starts on, `YYYY-MM-DD`.
    pub date: String,
    /// Omit, or repeat `date`, for a window within one day. The day after
    /// `date` runs the window across midnight, for at most 24 hours.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// First local hour of the window, 0-23.
    pub start_hour: u8,
    /// Exclusive local end hour, 1-24. Must be after `start_hour` unless
    /// `end_date` is the day after `date`.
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
        let (floor, cap) = (self.floor_value.is_some(), self.cap_value.is_some());
        let thresholds_ok = match self.strike_type {
            WeatherPointStrikeType::Greater => floor && !cap,
            WeatherPointStrikeType::Less => cap && !floor,
            WeatherPointStrikeType::Between => floor && cap,
        };
        if !thresholds_ok {
            return invalid(
                "greater takes floor_value only, less takes cap_value only, between takes both",
            );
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
    /// 2 where a window may cross midnight, otherwise 1.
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
    /// False when a market for the same request already existed.
    pub created: bool,
}

/// Venue-local date bounds, `YYYY-MM-DD`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetConcertCancellationAvailabilityParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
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
    /// Whether concert markets are listed; not a promise that they can be created.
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
    /// IANA time zone of the venue.
    pub timezone: String,
    pub scheduled_date: String,
    /// Venue-local, no UTC offset. Omitted while only the date is announced.
    #[serde(default)]
    pub start_time: Option<String>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub url: Option<String>,
    /// One entry per offered cover.
    pub markets: Vec<ConcertMarket>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GetConcertsParams {
    pub metro_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
    /// 1-20.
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

#[derive(Debug, Clone, Serialize)]
pub struct SearchConcertsParams {
    /// A name or part of one, 2 to 80 characters.
    pub q: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SearchConcertsResponse {
    pub concerts: Vec<Concert>,
}

impl KalshiRestClient {
    /// Return the weather point market for a location, window and threshold,
    /// creating it if needed. **Requires auth.**
    ///
    /// 409 `weather_point_market_unavailable` means a valid request cannot be
    /// offered; 429 `weather_point_market_limit_exceeded` is a creation limit.
    pub async fn create_weather_point_market(
        &self,
        request: CreateWeatherPointMarketRequest,
    ) -> Result<CreateWeatherPointMarketResponse, KalshiError> {
        request.validate()?;
        let path = Self::full_path("/weather_point_markets");
        self.send(
            Method::POST,
            &path,
            Option::<&()>::None,
            Some(&request),
            true,
        )
        .await
    }

    /// Variables that can be created and where. Public.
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
    /// creating it if needed. **Requires auth.**
    ///
    /// 409 `concert_cancellation_market_unavailable` means a valid request
    /// cannot be offered, including an existing market whose close or show
    /// start is 7 days away or less.
    pub async fn create_concert_cancellation_market(
        &self,
        request: CreateConcertCancellationMarketRequest,
    ) -> Result<CreateConcertCancellationMarketResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets");
        self.send(
            Method::POST,
            &path,
            Option::<&()>::None,
            Some(&request),
            true,
        )
        .await
    }

    /// Covers that can be created and metros whose concerts are listed. Public.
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

    /// Find concerts by name. **Requires auth.**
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

    fn weather_request() -> CreateWeatherPointMarketRequest {
        CreateWeatherPointMarketRequest {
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
        }
    }

    #[test]
    fn weather_request_omits_unset_fields_and_checks_thresholds() {
        let mut request = weather_request();
        assert!(request.validate().is_ok());
        let value = serde_json::to_value(&request).unwrap();
        assert_eq!(value["variable"], "precip_hours");
        assert_eq!(value["strike_type"], "greater");
        assert!(value.get("cap_value").is_none());
        assert!(value.get("end_date").is_none());

        request.end_date = Some("2026-11-24".into());
        assert_eq!(
            serde_json::to_value(&request).unwrap()["end_date"],
            "2026-11-24"
        );
        request.cap_value = Some(5);
        assert!(request.validate().is_err());
        request.strike_type = WeatherPointStrikeType::Between;
        assert!(request.validate().is_ok());
        request.end_hour = 25;
        assert!(request.validate().is_err());
    }

    #[test]
    fn weather_responses_follow_required_sets() {
        let created: CreateWeatherPointMarketResponse = serde_json::from_value(json!({
            "event_ticker": "KXRFQRAINHOURS-E", "market_ticker": "KXRFQRAINHOURS-E-T2",
            "created": false, "latitude": 40.785, "longitude": -73.965
        }))
        .unwrap();
        assert!(!created.created);
        let availability: GetWeatherPointAvailabilityResponse = serde_json::from_value(json!({
            "enabled": true,
            "domains": [{"name": "conus", "north": 55.0, "south": 20.0, "west": -130.0, "east": -60.0}],
            "variables": [{"variable": "max_temp", "domains": ["conus"]}],
            "max_window_days": 2, "max_window_hours": 24
        }))
        .unwrap();
        assert_eq!(
            availability.variables[0].variable,
            WeatherPointVariable::MaxTemp
        );
        assert_eq!(availability.max_window_days, 2);
        assert!(
            serde_json::from_value::<GetWeatherPointAvailabilityResponse>(json!({
                "enabled": true, "domains": [], "variables": []
            }))
            .is_err()
        );
    }

    #[test]
    fn concert_shapes_follow_required_sets() {
        let request = CreateConcertCancellationMarketRequest {
            jambase_event_id: "jambase:1".into(),
            scheduled_date: "2026-12-31".into(),
            cover: ConcertCover::Either,
        };
        assert_eq!(
            serde_json::to_value(&request).unwrap(),
            json!({"jambase_event_id": "jambase:1", "scheduled_date": "2026-12-31", "cover": "either"})
        );
        let availability: GetConcertCancellationAvailabilityResponse =
            serde_json::from_value(json!({
                "enabled": true, "covers": ["postponed", "cancelled"], "max_days_ahead": 90,
                "metros": [{"id": "jambase:1", "name": "NYC", "upcoming_shows": 0}]
            }))
            .unwrap();
        assert_eq!(availability.covers[1], ConcertCover::Cancelled);
        assert_eq!(availability.metros[0].latitude, None);

        let listing: GetConcertsResponse = serde_json::from_value(json!({
            "concerts": [{
                "jambase_event_id": "jambase:9", "name": "Show", "lineup": ["A", "B"],
                "venue_name": "Hall", "timezone": "America/New_York",
                "scheduled_date": "2026-12-31",
                "markets": [{"cover": "either", "event_ticker": "E", "market_ticker": "M"}]
            }],
            "page": 1, "total_pages": 0
        }))
        .unwrap();
        let concert = &listing.concerts[0];
        assert_eq!(concert.start_time, None);
        assert_eq!(concert.markets[0].cover, ConcertCover::Either);

        let params = GetConcertsParams {
            metro_id: "jambase:1".into(),
            date_from: None,
            date_to: None,
            page: Some(21),
        };
        assert!(params.validate().is_err());
    }
}
