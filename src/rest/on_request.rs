//! On-request markets created for RFQs (series starting with `KXRFQ`).
//!
//! Each create endpoint returns the market for a request, creating it when it
//! does not exist yet; trade the returned `market_ticker` through
//! [`KalshiRestClient::create_rfq`]. These markets are left out of unscoped
//! market and trade listings. Kalshi documents concert markets as not live yet.

use crate::KalshiError;
use crate::rest::client::KalshiRestClient;
use reqwest::Method;
use serde::{Deserialize, Serialize};

/// Weather quantity an on-request weather market resolves on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherPointVariable {
    /// Hours with precipitation; whole hours.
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

/// Strike shape of an on-request weather market.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherPointStrikeType {
    Greater,
    Less,
    Between,
}

/// `POST /weather_point_markets` body.
#[derive(Debug, Clone, Serialize)]
pub struct CreateWeatherPointMarketRequest {
    pub latitude: f64,
    pub longitude: f64,
    pub variable: WeatherPointVariable,
    pub strike_type: WeatherPointStrikeType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub floor_value: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cap_value: Option<i32>,
    /// Local start date, `YYYY-MM-DD`, in `timezone`.
    pub date: String,
    /// Omit, or set to `date`, for a one-day window; the day after `date`
    /// for a window that crosses midnight (at most 24 hours).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// 0..=23.
    pub start_hour: i32,
    /// 1..=24.
    pub end_hour: i32,
    /// IANA zone that `date` and the hours are stated in.
    pub timezone: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateWeatherPointMarketResponse {
    pub event_ticker: String,
    pub market_ticker: String,
    /// Whether this request created the market.
    pub created: bool,
    /// The market's point: the request rounded to three decimal places.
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
    /// 2 where a window may cross midnight, otherwise 1.
    pub max_window_days: i32,
    pub max_window_hours: i32,
}

/// What an on-request concert market pays on.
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
    /// `jambase:<id>`, as returned by the concert listing endpoints.
    pub jambase_event_id: String,
    /// `YYYY-MM-DD`.
    pub scheduled_date: String,
    pub cover: ConcertCover,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateConcertCancellationMarketResponse {
    pub cover: ConcertCover,
    pub event_ticker: String,
    pub market_ticker: String,
    /// Whether this request created the market.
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
    pub upcoming_shows: i32,
}

/// `GET /concert_cancellation_markets/availability` query params.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetConcertCancellationAvailabilityParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetConcertCancellationAvailabilityResponse {
    pub enabled: bool,
    pub covers: Vec<ConcertCover>,
    pub max_days_ahead: i32,
    pub metros: Vec<ConcertMetro>,
}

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
    pub timezone: String,
    pub scheduled_date: String,
    /// Local start time without an offset, e.g. `2026-11-20T20:00:00`.
    #[serde(default)]
    pub start_time: Option<String>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub url: Option<String>,
    /// Markets that already exist for this show.
    pub markets: Vec<ConcertMarket>,
}

/// `GET /concert_cancellation_markets/concerts` query params.
#[derive(Debug, Clone, Serialize)]
pub struct GetConcertsParams {
    pub metro_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
    /// 1..=20; defaults to 1.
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
    /// Return the weather market for a location, window and threshold,
    /// creating it if needed. Charged against the write budget; a `429` with
    /// `weather_point_market_limit_exceeded` is a creation limit, not
    /// request-rate limiting.
    pub async fn create_weather_point_market(
        &self,
        body: CreateWeatherPointMarketRequest,
    ) -> Result<CreateWeatherPointMarketResponse, KalshiError> {
        let path = Self::full_path("/weather_point_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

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

    /// Return the market for a show, its scheduled date and a cover, creating
    /// it if needed.
    pub async fn create_concert_cancellation_market(
        &self,
        body: CreateConcertCancellationMarketRequest,
    ) -> Result<CreateConcertCancellationMarketResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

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

    /// List a metro's upcoming concerts (page-numbered, not cursor-based).
    pub async fn get_concerts(
        &self,
        params: GetConcertsParams,
    ) -> Result<GetConcertsResponse, KalshiError> {
        params.validate()?;
        let path = Self::full_path("/concert_cancellation_markets/concerts");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    /// Find concerts by name; `query` must be 2..=80 characters.
    pub async fn search_concerts(
        &self,
        query: &str,
    ) -> Result<SearchConcertsResponse, KalshiError> {
        let len = query.chars().count();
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
            Some(&SearchConcertsQuery { q: query }),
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
    fn weather_request_omits_optional_fields() {
        let mut request = CreateWeatherPointMarketRequest {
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
        let value = serde_json::to_value(&request).unwrap();
        assert_eq!(
            value,
            json!({
                "latitude": 40.785, "longitude": -73.965, "variable": "precip_hours",
                "strike_type": "greater", "floor_value": 2, "date": "2026-11-11",
                "start_hour": 0, "end_hour": 24, "timezone": "America/New_York"
            })
        );
        request.end_date = Some("2026-11-12".into());
        assert_eq!(
            serde_json::to_value(&request).unwrap()["end_date"],
            "2026-11-12"
        );
    }

    #[test]
    fn weather_responses_parse_required_sets() {
        let created: CreateWeatherPointMarketResponse = serde_json::from_value(json!({
            "event_ticker": "KXRFQRAINHOURS-40785N73965W-26NOV1105Z-24H",
            "market_ticker": "KXRFQRAINHOURS-40785N73965W-26NOV1105Z-24H-G2",
            "created": true, "latitude": 40.785, "longitude": -73.965
        }))
        .unwrap();
        assert!(created.created);

        let availability: GetWeatherPointAvailabilityResponse = serde_json::from_value(json!({
            "enabled": true,
            "domains": [{"name": "conus", "north": 55.0, "south": 20.0, "west": -130.0, "east": -60.0}],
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
        assert_eq!(availability.max_window_days, 2);
    }

    #[test]
    fn concert_types_round_trip() {
        let request = CreateConcertCancellationMarketRequest {
            jambase_event_id: "jambase:16543035".into(),
            scheduled_date: "2026-11-20".into(),
            cover: ConcertCover::Postponed,
        };
        assert_eq!(
            serde_json::to_value(request).unwrap(),
            json!({"jambase_event_id": "jambase:16543035", "scheduled_date": "2026-11-20", "cover": "postponed"})
        );

        let created: CreateConcertCancellationMarketResponse = serde_json::from_value(json!({
            "cover": "postponed", "event_ticker": "KXRFQCONCERTP-JB16543035-26NOV20",
            "market_ticker": "KXRFQCONCERTP-JB16543035-26NOV20-PPD", "created": false
        }))
        .unwrap();
        assert_eq!(created.cover, ConcertCover::Postponed);

        let availability: GetConcertCancellationAvailabilityResponse =
            serde_json::from_value(json!({
                "enabled": true, "covers": ["postponed", "cancelled", "either"],
                "max_days_ahead": 180,
                "metros": [{"id": "jambase:1", "name": "New York", "upcoming_shows": 12}]
            }))
            .unwrap();
        assert_eq!(availability.covers.len(), 3);
        assert_eq!(availability.metros[0].latitude, None);

        // Exactly the required set of `Concert`.
        let concerts: GetConcertsResponse = serde_json::from_value(json!({
            "concerts": [{
                "jambase_event_id": "jambase:16543035", "name": "Show", "lineup": ["A"],
                "venue_name": "Venue", "timezone": "America/New_York",
                "scheduled_date": "2026-11-20",
                "markets": [{"cover": "either", "event_ticker": "E", "market_ticker": "M"}]
            }],
            "page": 1, "total_pages": 3
        }))
        .unwrap();
        assert_eq!(concerts.concerts[0].markets[0].cover, ConcertCover::Either);
        assert_eq!(concerts.concerts[0].start_time, None);
        let search: SearchConcertsResponse =
            serde_json::from_value(json!({"concerts": []})).unwrap();
        assert!(search.concerts.is_empty());
    }

    #[test]
    fn concert_params_validate_and_serialize() {
        let mut params = GetConcertsParams {
            metro_id: "jambase:1".into(),
            date_from: None,
            date_to: None,
            page: Some(21),
        };
        assert!(params.validate().is_err());
        params.page = Some(2);
        params.validate().unwrap();
        assert_eq!(
            serde_json::to_value(&params).unwrap(),
            json!({"metro_id": "jambase:1", "page": 2})
        );
    }
}
