//! On-request markets: weather point and concert cancellation markets.
//!
//! These endpoints return the market for a request, creating it when it does
//! not exist yet (`created` says which). Send an RFQ for the returned
//! `market_ticker` to trade it. Their series start with `KXRFQ`, and such
//! markets are left out of unscoped market, trade and WebSocket listings.
//! Creation limits return `429` with an endpoint-specific code that is not
//! request-rate limiting, so retrying does not help.
//!
//! Concert cancellation markets are published but not live yet.

use crate::KalshiError;
use crate::rest::client::KalshiRestClient;
use crate::types::deserialize_null_as_empty_vec;
use reqwest::Method;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherPointVariable {
    PrecipHours,
    PrecipTotal,
    MaxTemp,
    MinTemp,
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

/// A location, time window and threshold. `timezone` decides which span of
/// time `date` and the hours mean; the market itself is described in the
/// time zone of its location.
#[derive(Debug, Clone, Serialize)]
pub struct CreateWeatherPointMarketRequest {
    /// Degrees; the market's location is the request rounded to three decimals.
    pub latitude: f64,
    pub longitude: f64,
    pub variable: WeatherPointVariable,
    pub strike_type: WeatherPointStrikeType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub floor_value: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cap_value: Option<i32>,
    /// Local calendar date the window starts on, `YYYY-MM-DD` in `timezone`.
    pub date: String,
    /// Omit, or repeat `date`, for a one-day window. The day after `date`
    /// runs the window across midnight; it is then at most 24 hours long.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// First local hour of the window (0-23).
    pub start_hour: i32,
    /// Local hour the window ends at (1-24).
    pub end_hour: i32,
    /// IANA time zone name.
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

/// A NOAA MRMS domain, bounded by its outermost grid cell centers in degrees.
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
    /// 2 where a window may cross midnight, otherwise 1.
    pub max_window_days: i32,
    /// The longest window that crosses midnight, in hours.
    pub max_window_hours: i32,
}

/// What a concert market pays on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ConcertCover {
    Postponed,
    Cancelled,
    Either,
    #[serde(other)]
    Unknown,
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

/// Venue-local `YYYY-MM-DD` bounds for counting upcoming shows.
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
    pub enabled: bool,
    /// A cover left out cannot be created.
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub covers: Vec<ConcertCover>,
    /// How many days ahead a show may be scheduled for a new market.
    pub max_days_ahead: i32,
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub metros: Vec<ConcertMetro>,
}

/// The tickers a show has or would get for a cover; the market may not exist yet.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConcertMarket {
    pub cover: ConcertCover,
    pub event_ticker: String,
    pub market_ticker: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Concert {
    /// The show's id, as `jambase:<id>`.
    pub jambase_event_id: String,
    pub name: String,
    #[serde(default)]
    pub headliner: Option<String>,
    /// The acts on the bill, in billing order.
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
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
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub markets: Vec<ConcertMarket>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GetConcertsParams {
    /// A metro from the availability response, such as `jambase:1`.
    pub metro_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
    /// 1 to 20; defaults to 1.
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

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SearchConcertsResponse {
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub concerts: Vec<Concert>,
}

impl KalshiRestClient {
    /// Return the weather point market for a request, creating it if needed.
    /// A valid request that cannot be offered returns `409`
    /// `weather_point_market_unavailable`.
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

    /// The variables that can be created and the regions each is offered in. Public.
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

    /// Return the concert market for a show, date and cover, creating it if
    /// needed. A valid request that cannot be offered returns `409`
    /// `concert_cancellation_market_unavailable`.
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

    /// The covers that can be created and the metros whose concerts are listed. Public.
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

    /// A metro's upcoming concerts. **Requires auth.**
    pub async fn get_concerts(
        &self,
        params: GetConcertsParams,
    ) -> Result<GetConcertsResponse, KalshiError> {
        if matches!(params.page, Some(page) if page == 0 || page > 20) {
            return Err(KalshiError::InvalidParams(
                "GET /concert_cancellation_markets/concerts: page must be 1..=20".to_string(),
            ));
        }
        let path = Self::full_path("/concert_cancellation_markets/concerts");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    /// Find concerts by name, or part of one (2 to 80 characters). **Requires auth.**
    pub async fn search_concerts(&self, q: &str) -> Result<SearchConcertsResponse, KalshiError> {
        let len = q.chars().count();
        if !(2..=80).contains(&len) {
            return Err(KalshiError::InvalidParams(
                "GET /concert_cancellation_markets/concerts/search: q must be 2..=80 characters"
                    .to_string(),
            ));
        }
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
    fn weather_point_request_omits_unset_optionals() {
        let body = CreateWeatherPointMarketRequest {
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
        assert_eq!(
            serde_json::to_value(&body).unwrap(),
            json!({
                "latitude": 40.785, "longitude": -73.965, "variable": "precip_hours",
                "strike_type": "greater", "floor_value": 2, "date": "2026-11-23",
                "start_hour": 23, "end_hour": 3, "timezone": "America/New_York"
            })
        );
    }

    #[test]
    fn weather_point_responses_parse_required_fields() {
        let created: CreateWeatherPointMarketResponse = serde_json::from_value(json!({
            "event_ticker": "KXRFQRAINHOURS-E", "market_ticker": "KXRFQRAINHOURS-E-M",
            "created": false, "latitude": 40.785, "longitude": -73.965
        }))
        .unwrap();
        assert!(!created.created);

        let availability: GetWeatherPointAvailabilityResponse = serde_json::from_value(json!({
            "enabled": true,
            "domains": [{"name":"conus","north":54.995,"south":20.005,"west":-129.995,"east":-60.005}],
            "variables": [{"variable":"precip_hours","domains":["conus"]},
                          {"variable":"wind_gust","domains":[]}],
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
    }

    #[test]
    fn concert_listing_parses_required_fields_and_optional_gaps() {
        let listing: GetConcertsResponse = serde_json::from_value(json!({
            "concerts": [{
                "jambase_event_id": "jambase:1", "name": "Show", "lineup": ["A", "B"],
                "venue_name": "Venue", "timezone": "America/Chicago",
                "scheduled_date": "2027-01-15",
                "markets": [{"cover":"either","event_ticker":"KXRFQCONCERT-E","market_ticker":"KXRFQCONCERT-E-M"}]
            }],
            "page": 1, "total_pages": 0
        }))
        .unwrap();
        let concert = &listing.concerts[0];
        assert!(concert.headliner.is_none() && concert.start_time.is_none());
        assert_eq!(concert.markets[0].cover, ConcertCover::Either);

        let availability: GetConcertCancellationAvailabilityResponse =
            serde_json::from_value(json!({
                "enabled": false, "covers": ["postponed", "cancelled"], "max_days_ahead": 90,
                "metros": [{"id":"jambase:1","name":"Chicago","upcoming_shows":0}]
            }))
            .unwrap();
        assert_eq!(availability.covers.len(), 2);
        assert!(availability.metros[0].latitude.is_none());

        let request = CreateConcertCancellationMarketRequest {
            jambase_event_id: "jambase:1".into(),
            scheduled_date: "2027-01-15".into(),
            cover: ConcertCover::Cancelled,
        };
        assert_eq!(
            serde_json::to_value(&request).unwrap()["cover"],
            "cancelled"
        );
    }
}
