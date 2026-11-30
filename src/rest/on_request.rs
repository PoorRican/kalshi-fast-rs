//! On-request markets (series starting with `KXRFQ`): weather point markets
//! and concert cancellation markets.
//!
//! The create endpoints return the market for a request, creating it if it
//! does not exist yet; trade it by sending an RFQ for the returned
//! `market_ticker`. A `429` from a create endpoint with a
//! `*_market_limit_exceeded` code is a creation limit, not request-rate
//! limiting, and retrying does not help.

use crate::KalshiError;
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
    /// Total precipitation in hundredths of an inch.
    PrecipTotal,
    /// Highest temperature in whole °F.
    MaxTemp,
    /// Lowest temperature in whole °F.
    MinTemp,
    #[serde(other)]
    Unknown,
}

/// How the measured value is compared to the thresholds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherPointStrikeType {
    /// Yes strictly above `floor_value`.
    Greater,
    /// Yes strictly below `cap_value`.
    Less,
    /// Yes from `floor_value` to `cap_value` inclusive.
    Between,
}

/// Body for `POST /weather_point_markets`.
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
    /// Local date the window starts on, `YYYY-MM-DD` in `timezone`.
    pub date: String,
    /// Set to the day after `date` for a window that crosses midnight.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// First local hour of the window (0-23).
    pub start_hour: i32,
    /// Local hour the window ends at, exclusive (1-24).
    pub end_hour: i32,
    /// IANA time zone `date`, `end_date` and the hours are read in.
    pub timezone: String,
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

/// A NOAA MRMS domain a weather point market's location may lie in.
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
    /// The variables on offer and where. A variable left out can't be created.
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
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
    #[serde(other)]
    Unknown,
}

/// Body for `POST /concert_cancellation_markets`.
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

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ConcertMetro {
    /// Metro id to pass as `metro_id` when listing concerts.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    /// 0 when no count is available.
    pub upcoming_shows: i32,
}

/// Query for `GET /concert_cancellation_markets/availability`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetConcertCancellationAvailabilityParams {
    /// Count shows from this venue-local date (`YYYY-MM-DD`); default today.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    /// Count shows up to this venue-local date, inclusive.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetConcertCancellationAvailabilityResponse {
    /// Whether concert markets are listed. It does not promise that they can
    /// be created.
    pub enabled: bool,
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub covers: Vec<ConcertCover>,
    pub max_days_ahead: i32,
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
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
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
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
    /// Venue-local scheduled date, `YYYY-MM-DD`.
    pub scheduled_date: String,
    /// Venue-local start time with no UTC offset; absent while only the date
    /// is announced.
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

/// Query for `GET /concert_cancellation_markets/concerts`.
#[derive(Debug, Clone, Serialize)]
pub struct GetConcertsParams {
    /// One of the metros from the availability response, such as `jambase:1`.
    pub metro_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
    /// Page to return, 1 through 20; defaults to 1.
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
    /// Return the weather point market for a location, window and threshold,
    /// creating it if needed. Requires auth.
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
    /// creating it if needed. Requires auth.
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

    /// List a metro's upcoming concerts. Requires auth.
    pub async fn get_concerts(
        &self,
        params: GetConcertsParams,
    ) -> Result<GetConcertsResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets/concerts");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    /// Find concerts by name (2 to 80 characters). Requires auth.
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

    #[test]
    fn weather_request_omits_unset_thresholds_and_end_date() {
        let body = CreateWeatherPointMarketRequest {
            latitude: 40.785,
            longitude: -73.965,
            variable: WeatherPointVariable::PrecipHours,
            strike_type: WeatherPointStrikeType::Greater,
            floor_value: Some(2),
            cap_value: None,
            date: "2026-11-11".into(),
            end_date: None,
            start_hour: 0,
            end_hour: 24,
            timezone: "America/New_York".into(),
        };
        let json = serde_json::to_value(&body).unwrap();
        assert_eq!(json["variable"], "precip_hours");
        assert_eq!(json["strike_type"], "greater");
        assert_eq!(json["floor_value"], 2);
        assert!(json.get("cap_value").is_none());
        assert!(json.get("end_date").is_none());
    }

    #[test]
    fn weather_availability_parses_published_shape() {
        let r: GetWeatherPointAvailabilityResponse = serde_json::from_str(
            r#"{"domains":[{"east":-60.005,"name":"conus","north":54.995,"south":20.005,"west":-129.995}],
                "enabled":true,"max_window_days":2,"max_window_hours":24,
                "variables":[{"domains":["conus"],"variable":"precip_total"},{"domains":[],"variable":"snow"}]}"#,
        )
        .unwrap();
        assert_eq!(r.max_window_days, 2);
        assert_eq!(r.domains[0].name, "conus");
        assert_eq!(r.variables[0].variable, WeatherPointVariable::PrecipTotal);
        assert_eq!(r.variables[1].variable, WeatherPointVariable::Unknown);
    }

    #[test]
    fn concert_shapes_tolerate_omitted_optional_fields() {
        let a: GetConcertCancellationAvailabilityResponse = serde_json::from_str(
            r#"{"covers":["postponed","cancelled","either"],"enabled":true,"max_days_ahead":180,
                "metros":[{"id":"jambase:1","latitude":40.6943,"longitude":-73.9249,"name":"New York","upcoming_shows":79},
                          {"id":"jambase:9","name":"Nowhere","upcoming_shows":0}]}"#,
        )
        .unwrap();
        assert_eq!(a.covers[1], ConcertCover::Cancelled);
        assert!(a.metros[1].latitude.is_none());

        let c: GetConcertsResponse = serde_json::from_str(
            r#"{"concerts":[{"jambase_event_id":"jambase:16543035","name":"Show","lineup":["A","B"],
                "venue_name":"Hall","timezone":"America/New_York","scheduled_date":"2026-11-20",
                "markets":[{"cover":"postponed","event_ticker":"KXRFQCONCERTP-JB16543035-26NOV20",
                            "market_ticker":"KXRFQCONCERTP-JB16543035-26NOV20-PPD"}]}],
                "page":1,"total_pages":0}"#,
        )
        .unwrap();
        let concert = &c.concerts[0];
        assert!(concert.headliner.is_none() && concert.start_time.is_none());
        assert_eq!(concert.markets[0].cover, ConcertCover::Postponed);

        let body = CreateConcertCancellationMarketRequest {
            jambase_event_id: "jambase:16543035".into(),
            scheduled_date: "2026-11-20".into(),
            cover: ConcertCover::Either,
        };
        assert_eq!(serde_json::to_value(&body).unwrap()["cover"], "either");
    }
}
