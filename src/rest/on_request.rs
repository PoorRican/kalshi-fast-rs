//! On-request markets: markets Kalshi creates when a member asks for them.
//!
//! Weather point markets (series starting with `KXRFQ`, such as
//! `KXRFQRAINHOURS`) and concert cancellation markets (series starting with
//! `KXRFQCONCERT`) are returned, and created if they do not exist yet, by a
//! `POST`. Trade the returned `market_ticker` by sending an RFQ for it.
//!
//! Creation limits are returned as `429` with an endpoint-specific code; they
//! are not request-rate limiting, so retrying does not help.

use crate::KalshiError;
use crate::rest::client::KalshiRestClient;
use reqwest::Method;
use serde::{Deserialize, Serialize};

/// The measured quantity of a weather point market.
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
    /// Local calendar date the window starts on, as `YYYY-MM-DD`.
    pub date: String,
    /// Omit, or repeat `date`, for a window within one day. The day after
    /// `date` makes the window cross midnight; `end_hour` is then read on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// First local hour of the window (0-23).
    pub start_hour: u8,
    /// Local hour the window ends at, exclusive (1-24).
    pub end_hour: u8,
    /// IANA time zone.
    pub timezone: String,
}

impl CreateWeatherPointMarketRequest {
    /// Checks the constraints that do not depend on calendar arithmetic.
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
        let crosses_midnight = self
            .end_date
            .as_deref()
            .is_some_and(|end_date| end_date != self.date);
        if crosses_midnight && self.end_hour > self.start_hour {
            return invalid("a window crossing midnight is at most 24 hours long");
        }
        if !crosses_midnight && self.end_hour <= self.start_hour {
            return invalid("end_hour must be after start_hour within one day");
        }
        let (needs_floor, needs_cap) = match self.strike_type {
            WeatherPointStrikeType::Greater => (true, false),
            WeatherPointStrikeType::Less => (false, true),
            WeatherPointStrikeType::Between => (true, true),
        };
        if self.floor_value.is_some() != needs_floor || self.cap_value.is_some() != needs_cap {
            return invalid("greater takes floor_value, less takes cap_value, between takes both");
        }
        if let (Some(floor), Some(cap)) = (self.floor_value, self.cap_value)
            && cap < floor
        {
            return invalid("cap_value must not be below floor_value");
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
    /// The requested latitude rounded to three decimal places.
    pub latitude: f64,
    /// The requested longitude rounded to three decimal places.
    pub longitude: f64,
}

/// A NOAA MRMS domain a location may lie in. Bounds are grid cell centers.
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
    /// 2 means a window may cross midnight; otherwise it must stay on one day.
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
    /// Venue-local date, as `YYYY-MM-DD`; must match the current listing.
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

/// Venue-local date bounds, as `YYYY-MM-DD`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetConcertCancellationAvailabilityParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    /// Inclusive.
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
    /// Whether concerts are listed. It does not promise that markets can be
    /// created: every create request may still return 409.
    pub enabled: bool,
    /// A cover left out cannot be created.
    pub covers: Vec<ConcertCover>,
    pub max_days_ahead: i32,
    pub metros: Vec<ConcertMetro>,
}

/// The tickers a show has, or would get, for one cover. The market may not
/// exist yet.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConcertMarket {
    pub cover: ConcertCover,
    pub event_ticker: String,
    pub market_ticker: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Concert {
    /// The show's ID, as `jambase:<id>`.
    pub jambase_event_id: String,
    pub name: String,
    #[serde(default)]
    pub headliner: Option<String>,
    /// The acts on the bill, in billing order.
    pub lineup: Vec<String>,
    pub venue_name: String,
    #[serde(default)]
    pub city: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub country: Option<String>,
    /// IANA time zone `scheduled_date` and `start_time` are local to.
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
    /// One entry per offered cover.
    pub markets: Vec<ConcertMarket>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GetConcertsParams {
    /// A metro from the availability response, such as `jambase:1`.
    pub metro_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    /// Inclusive; must not be before `date_from`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
    /// Starts at 1.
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

#[derive(Serialize)]
struct SearchConcertsQuery<'a> {
    q: &'a str,
}

impl KalshiRestClient {
    /// Return the weather point market for a location, window and threshold,
    /// creating it if it does not exist yet.
    ///
    /// A valid request that cannot be offered returns 409
    /// `weather_point_market_unavailable`; a creation limit returns 429
    /// `weather_point_market_limit_exceeded`.
    ///
    /// **Requires auth.**
    pub async fn create_weather_point_market(
        &self,
        body: CreateWeatherPointMarketRequest,
    ) -> Result<CreateWeatherPointMarketResponse, KalshiError> {
        body.validate()?;
        let path = Self::full_path("/weather_point_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// The weather variables that can be created and where.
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

    /// Return the concert cancellation market for a show, its scheduled date
    /// and a cover, creating it if it does not exist yet.
    ///
    /// A valid request that cannot be offered returns 409
    /// `concert_cancellation_market_unavailable`; a creation limit returns
    /// 429 `concert_cancellation_market_limit_exceeded`.
    ///
    /// **Requires auth.**
    pub async fn create_concert_cancellation_market(
        &self,
        body: CreateConcertCancellationMarketRequest,
    ) -> Result<CreateConcertCancellationMarketResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// The covers that can be created and the metros whose concerts are listed.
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

    /// List a metro's upcoming concerts. Paginated by page number.
    ///
    /// **Requires auth.**
    pub async fn get_concerts(
        &self,
        params: GetConcertsParams,
    ) -> Result<GetConcertsResponse, KalshiError> {
        if params.page == Some(0) {
            return Err(KalshiError::InvalidParams(
                "GET /concert_cancellation_markets/concerts: page starts at 1".to_string(),
            ));
        }
        let path = Self::full_path("/concert_cancellation_markets/concerts");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    /// Find upcoming concerts by name, or part of one (2 to 80 characters).
    ///
    /// **Requires auth.**
    pub async fn search_concerts(&self, q: &str) -> Result<SearchConcertsResponse, KalshiError> {
        let len = q.chars().count();
        if !(2..=80).contains(&len) {
            return Err(KalshiError::InvalidParams(
                "GET /concert_cancellation_markets/concerts/search: q must be 2..=80 characters"
                    .to_string(),
            ));
        }
        let path = Self::full_path("/concert_cancellation_markets/concerts/search");
        let params = SearchConcertsQuery { q };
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
            floor_value: Some(1),
            cap_value: None,
            date: "2026-11-23".into(),
            end_date: None,
            start_hour: 9,
            end_hour: 17,
            timezone: "America/New_York".into(),
        }
    }

    #[test]
    fn weather_request_serializes_only_applicable_thresholds() {
        let request = weather_request();
        request.validate().unwrap();
        let value = serde_json::to_value(&request).unwrap();
        assert_eq!(value["variable"], "precip_hours");
        assert_eq!(value["strike_type"], "greater");
        assert_eq!(value["floor_value"], 1);
        assert!(value.get("cap_value").is_none());
        assert!(value.get("end_date").is_none());
    }

    #[test]
    fn weather_request_validates_window_and_thresholds() {
        let mut request = weather_request();
        request.end_hour = 9;
        assert!(request.validate().is_err());

        // 11pm to 3am crosses midnight and needs the next day's end_date.
        request.start_hour = 23;
        request.end_hour = 3;
        assert!(request.validate().is_err());
        request.end_date = Some("2026-11-24".into());
        request.validate().unwrap();
        request.end_hour = 24;
        assert!(request.validate().is_err());

        let mut request = weather_request();
        request.cap_value = Some(4);
        assert!(request.validate().is_err());
        request.strike_type = WeatherPointStrikeType::Between;
        request.validate().unwrap();
        request.cap_value = Some(0);
        assert!(request.validate().is_err());
        request.strike_type = WeatherPointStrikeType::Less;
        request.cap_value = Some(4);
        assert!(request.validate().is_err());
        request.floor_value = None;
        request.validate().unwrap();
    }

    #[test]
    fn weather_responses_require_published_fields() {
        let created: CreateWeatherPointMarketResponse = serde_json::from_value(json!({
            "event_ticker": "E", "market_ticker": "M", "created": false,
            "latitude": 40.785, "longitude": -73.965
        }))
        .unwrap();
        assert!(!created.created);
        assert_eq!(created.longitude, -73.965);

        let availability = json!({
            "enabled": true,
            "domains": [{"name": "conus", "north": 54.995, "south": 20.005,
                         "west": -129.995, "east": -60.005}],
            "variables": [{"variable": "max_temp", "domains": ["conus"]}],
            "max_window_days": 2, "max_window_hours": 24
        });
        let parsed: GetWeatherPointAvailabilityResponse =
            serde_json::from_value(availability.clone()).unwrap();
        assert_eq!(parsed.variables[0].variable, WeatherPointVariable::MaxTemp);
        assert_eq!(parsed.max_window_days, 2);
        let mut missing = availability;
        missing.as_object_mut().unwrap().remove("max_window_hours");
        assert!(serde_json::from_value::<GetWeatherPointAvailabilityResponse>(missing).is_err());
    }

    #[test]
    fn concert_shapes_follow_required_and_optional_fields() {
        let request = CreateConcertCancellationMarketRequest {
            jambase_event_id: "jambase:1".into(),
            scheduled_date: "2026-12-31".into(),
            cover: ConcertCover::Either,
        };
        assert_eq!(serde_json::to_value(&request).unwrap()["cover"], "either");

        let response: GetConcertsResponse = serde_json::from_value(json!({
            "concerts": [{
                "jambase_event_id": "jambase:1", "name": "Show",
                "lineup": ["Act"], "venue_name": "Venue",
                "timezone": "America/New_York", "scheduled_date": "2026-12-31",
                "markets": [{"cover": "cancelled", "event_ticker": "E",
                             "market_ticker": "M"}]
            }],
            "page": 1, "total_pages": 3
        }))
        .unwrap();
        let concert = &response.concerts[0];
        assert_eq!(concert.markets[0].cover, ConcertCover::Cancelled);
        assert!(concert.headliner.is_none() && concert.start_time.is_none());
        assert_eq!(response.total_pages, 3);

        let availability: GetConcertCancellationAvailabilityResponse =
            serde_json::from_value(json!({
                "enabled": true, "covers": ["postponed"], "max_days_ahead": 90,
                "metros": [{"id": "jambase:1", "name": "NYC", "upcoming_shows": 0}]
            }))
            .unwrap();
        assert_eq!(availability.covers, [ConcertCover::Postponed]);
        assert!(availability.metros[0].latitude.is_none());

        let params = GetConcertCancellationAvailabilityParams::default();
        assert_eq!(serde_json::to_value(&params).unwrap(), json!({}));
    }
}
