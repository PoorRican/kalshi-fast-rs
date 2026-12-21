//! On-request markets: weather point markets and concert cancellation markets.
//!
//! These endpoints return the market for a request, creating it if it does not
//! exist yet (`created` says which). The markets live in series starting with
//! `KXRFQ` and are traded by sending an RFQ for the returned `market_ticker`
//! with [`KalshiRestClient::create_rfq`]. They are left out of unscoped market
//! and trade listings and of WebSocket subscriptions that do not name them.
//!
//! Creation limits return `429` with an endpoint-specific code
//! (`weather_point_market_limit_exceeded`,
//! `concert_cancellation_market_limit_exceeded`); that is not request-rate
//! limiting, so retrying does not help. Kalshi documents concert cancellation
//! markets as not live yet.

use crate::KalshiError;
use crate::rest::client::KalshiRestClient;
use reqwest::Method;
use serde::{Deserialize, Serialize};

/// The measured quantity of a weather point market.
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
    /// Yes between `floor_value` and `cap_value`.
    Between,
}

/// POST /weather_point_markets body.
///
/// The location is the requested point rounded to three decimal places.
/// `timezone` only says which span of time `date`, `end_date` and the hours
/// mean; the market is described in the time zone of its location.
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
    /// Omit, or repeat `date`, for a window within one day; the day after
    /// `date` for a window of at most 24 hours that crosses midnight.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// First local hour of the window (0-23).
    pub start_hour: i32,
    /// Local hour the window ends at, exclusive (1-24).
    pub end_hour: i32,
    /// IANA time zone the dates and hours are read in.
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
    /// Local calendar days a new window may touch; 2 allows crossing midnight.
    pub max_window_days: i32,
    /// The longest window that crosses midnight, in hours.
    pub max_window_hours: i32,
}

/// What a concert cancellation market pays on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConcertCover {
    Postponed,
    Cancelled,
    Either,
}

/// POST /concert_cancellation_markets body.
#[derive(Debug, Clone, Serialize)]
pub struct CreateConcertCancellationMarketRequest {
    /// The show, as `jambase:<id>`, from the concert listing or search.
    pub jambase_event_id: String,
    /// Venue-local scheduled date, as `YYYY-MM-DD`; must match the listing.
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

/// GET /concert_cancellation_markets/availability query params.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetConcertCancellationAvailabilityParams {
    /// Count shows from this venue-local date (`YYYY-MM-DD`); today if omitted.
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
    /// Whether the markets are listed; not a promise that they can be created.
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
    /// IANA time zone `scheduled_date` and `start_time` are local to.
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

/// GET /concert_cancellation_markets/concerts query params.
#[derive(Debug, Clone, Serialize)]
pub struct GetConcertsParams {
    /// A metro from the availability response.
    pub metro_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    /// Inclusive; must not be before `date_from`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
    /// 1..=20, starting at 1.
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
    /// creating it if it does not exist yet.
    ///
    /// **Requires auth.** A valid request that cannot be offered returns 409
    /// `weather_point_market_unavailable`.
    pub async fn create_weather_point_market(
        &self,
        body: CreateWeatherPointMarketRequest,
    ) -> Result<CreateWeatherPointMarketResponse, KalshiError> {
        let path = Self::full_path("/weather_point_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// The weather variables that can be created and where. Public.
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

    /// Return the cancellation market for a show, scheduled date and cover,
    /// creating it if it does not exist yet.
    ///
    /// **Requires auth.** A valid request that cannot be offered returns 409
    /// `concert_cancellation_market_unavailable`.
    pub async fn create_concert_cancellation_market(
        &self,
        body: CreateConcertCancellationMarketRequest,
    ) -> Result<CreateConcertCancellationMarketResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// The covers that can be created and the metros whose concerts are
    /// listed. Public.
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

    /// List a metro's upcoming concerts, one page at a time.
    ///
    /// **Requires auth.**
    pub async fn get_concerts(
        &self,
        params: GetConcertsParams,
    ) -> Result<GetConcertsResponse, KalshiError> {
        params.validate()?;
        let path = Self::full_path("/concert_cancellation_markets/concerts");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    /// Find upcoming concerts by name, or part of one (2 to 80 characters).
    ///
    /// **Requires auth.**
    pub async fn search_concerts(&self, q: &str) -> Result<SearchConcertsResponse, KalshiError> {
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

    #[test]
    fn weather_point_request_omits_unset_thresholds_and_end_date() {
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
        assert_eq!(
            serde_json::to_value(&request).unwrap(),
            json!({
                "latitude": 40.785, "longitude": -73.965,
                "variable": "precip_hours", "strike_type": "greater",
                "floor_value": 2, "date": "2026-11-23",
                "start_hour": 23, "end_hour": 24,
                "timezone": "America/New_York"
            })
        );
        let crossing = CreateWeatherPointMarketRequest {
            end_date: Some("2026-11-24".into()),
            end_hour: 3,
            ..request
        };
        let value = serde_json::to_value(&crossing).unwrap();
        assert_eq!(value["end_date"], "2026-11-24");
        assert_eq!(value["end_hour"], 3);
    }

    #[test]
    fn weather_point_responses_require_published_fields() {
        let value = json!({
            "event_ticker": "KXRFQRAINHOURS-E", "market_ticker": "KXRFQRAINHOURS-M",
            "created": false, "latitude": 40.785, "longitude": -73.965
        });
        let response: CreateWeatherPointMarketResponse =
            serde_json::from_value(value.clone()).unwrap();
        assert!(!response.created);
        assert_eq!(response.latitude, 40.785);
        let mut missing = value;
        missing.as_object_mut().unwrap().remove("created");
        assert!(serde_json::from_value::<CreateWeatherPointMarketResponse>(missing).is_err());

        let availability: GetWeatherPointAvailabilityResponse = serde_json::from_value(json!({
            "enabled": true,
            "domains": [{"name": "conus", "north": 54.995, "south": 20.005,
                         "west": -129.995, "east": -60.005}],
            "variables": [{"variable": "max_temp", "domains": ["conus"]}],
            "max_window_days": 2, "max_window_hours": 24
        }))
        .unwrap();
        assert_eq!(availability.domains[0].name, "conus");
        assert_eq!(
            availability.variables[0].variable,
            WeatherPointVariable::MaxTemp
        );
        assert_eq!(availability.max_window_days, 2);
        assert_eq!(availability.max_window_hours, 24);
    }

    #[test]
    fn concert_market_request_and_response_round_trip_cover() {
        let request = CreateConcertCancellationMarketRequest {
            jambase_event_id: "jambase:123".into(),
            scheduled_date: "2026-12-31".into(),
            cover: ConcertCover::Either,
        };
        assert_eq!(
            serde_json::to_value(request).unwrap(),
            json!({
                "jambase_event_id": "jambase:123",
                "scheduled_date": "2026-12-31", "cover": "either"
            })
        );
        let response: CreateConcertCancellationMarketResponse = serde_json::from_value(json!({
            "cover": "postponed", "event_ticker": "KXRFQCONCERT-E",
            "market_ticker": "KXRFQCONCERT-M", "created": true
        }))
        .unwrap();
        assert_eq!(response.cover, ConcertCover::Postponed);
        assert!(response.created);
    }

    #[test]
    fn concert_listing_tolerates_omitted_optional_fields() {
        let availability: GetConcertCancellationAvailabilityResponse =
            serde_json::from_value(json!({
                "enabled": true, "covers": ["cancelled", "either"],
                "max_days_ahead": 180,
                "metros": [{"id": "jambase:1", "name": "New York", "upcoming_shows": 0}]
            }))
            .unwrap();
        assert_eq!(
            availability.covers,
            vec![ConcertCover::Cancelled, ConcertCover::Either]
        );
        assert_eq!(availability.metros[0].latitude, None);

        let listing: GetConcertsResponse = serde_json::from_value(json!({
            "concerts": [{
                "jambase_event_id": "jambase:123", "name": "Show",
                "lineup": ["A", "B"], "venue_name": "Venue",
                "timezone": "America/New_York", "scheduled_date": "2026-12-31",
                "markets": [{"cover": "cancelled", "event_ticker": "E",
                             "market_ticker": "M"}]
            }],
            "page": 1, "total_pages": 3
        }))
        .unwrap();
        let concert = &listing.concerts[0];
        assert_eq!(concert.headliner, None);
        assert_eq!(concert.start_time, None);
        assert_eq!(concert.markets[0].cover, ConcertCover::Cancelled);
        assert_eq!(listing.total_pages, 3);

        let search: SearchConcertsResponse =
            serde_json::from_value(json!({"concerts": []})).unwrap();
        assert!(search.concerts.is_empty());
        assert!(serde_json::from_value::<SearchConcertsResponse>(json!({})).is_err());
    }

    #[test]
    fn concert_queries_encode_filters_and_validate_page() {
        let mut params = GetConcertsParams {
            metro_id: "jambase:1".into(),
            date_from: None,
            date_to: Some("2026-12-31".into()),
            page: Some(20),
        };
        assert!(params.validate().is_ok());
        assert_eq!(
            serde_json::to_value(&params).unwrap(),
            json!({"metro_id": "jambase:1", "date_to": "2026-12-31", "page": 20})
        );
        params.page = Some(21);
        assert!(params.validate().is_err());
        params.page = Some(0);
        assert!(params.validate().is_err());
        assert_eq!(
            serde_json::to_value(SearchConcertsQuery { q: "phish" }).unwrap(),
            json!({"q": "phish"})
        );
        assert_eq!(
            serde_json::to_value(GetConcertCancellationAvailabilityParams::default()).unwrap(),
            json!({})
        );
    }
}
