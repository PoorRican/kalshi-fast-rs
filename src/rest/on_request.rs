//! On-request markets: weather point and concert cancellation markets.
//!
//! These endpoints return (creating if needed) a market in a `KXRFQ*` series
//! that is then traded by RFQ. Creation limits answer `429` with a
//! market-limit code that is not request-rate limiting. Concert markets are
//! published in the spec but were not live as of the 2026-12-14 snapshot.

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

#[derive(Debug, Clone, PartialEq, Serialize)]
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
    /// Omit (or repeat `date`) for a one-day window; the day after `date`
    /// for a window that crosses midnight (at most 24 hours).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// First local hour of the window (0-23).
    pub start_hour: u8,
    /// Exclusive local end hour (1-24).
    pub end_hour: u8,
    /// IANA zone the dates and hours are read in; it need not be the
    /// location's, and the market is described in the location's own zone.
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
        match self.strike_type {
            WeatherPointStrikeType::Greater
                if self.floor_value.is_none() || self.cap_value.is_some() =>
            {
                invalid("greater requires floor_value and no cap_value")
            }
            WeatherPointStrikeType::Less
                if self.cap_value.is_none() || self.floor_value.is_some() =>
            {
                invalid("less requires cap_value and no floor_value")
            }
            WeatherPointStrikeType::Between
                if self.floor_value.is_none() || self.cap_value.is_none() =>
            {
                invalid("between requires floor_value and cap_value")
            }
            _ => Ok(()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct CreateWeatherPointMarketResponse {
    pub event_ticker: String,
    pub market_ticker: String,
    /// False when a market for the same request already existed.
    pub created: bool,
    /// The requested coordinates rounded to three decimal places.
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct WeatherPointDomain {
    pub name: String,
    pub north: f64,
    pub south: f64,
    pub west: f64,
    pub east: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct WeatherPointVariableAvailability {
    pub variable: WeatherPointVariable,
    pub domains: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct GetWeatherPointAvailabilityResponse {
    pub enabled: bool,
    pub domains: Vec<WeatherPointDomain>,
    pub variables: Vec<WeatherPointVariableAvailability>,
    /// 2 where a window may cross midnight, otherwise 1.
    pub max_window_days: i32,
    /// Longest window that crosses midnight, in hours.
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CreateConcertCancellationMarketRequest {
    /// The show, as `jambase:<id>`.
    pub jambase_event_id: String,
    /// Venue-local scheduled date, `YYYY-MM-DD`; must match the listing.
    pub scheduled_date: String,
    pub cover: ConcertCover,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct CreateConcertCancellationMarketResponse {
    pub cover: ConcertCover,
    pub event_ticker: String,
    pub market_ticker: String,
    /// False when a market for the same request already existed.
    pub created: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct ConcertMetro {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    /// 0 when no count is available.
    pub upcoming_shows: i32,
}

/// Venue-local `YYYY-MM-DD` bounds; `date_to` is inclusive.
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetConcertCancellationAvailabilityParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct GetConcertCancellationAvailabilityResponse {
    /// Whether concerts are listed; not a promise that markets can be created.
    pub enabled: bool,
    pub covers: Vec<ConcertCover>,
    pub max_days_ahead: i32,
    pub metros: Vec<ConcertMetro>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct ConcertMarket {
    pub cover: ConcertCover,
    pub event_ticker: String,
    /// The market may not exist yet.
    pub market_ticker: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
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
    /// A metro from the availability response, such as `jambase:1`.
    pub metro_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_to: Option<String>,
    /// 1..=20.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
}

impl GetConcertsParams {
    pub fn validate(&self) -> Result<(), KalshiError> {
        if self.page.is_some_and(|page| !(1..=20).contains(&page)) {
            return Err(KalshiError::InvalidParams(
                "GET /concert_cancellation_markets/concerts: page must be 1..=20".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct GetConcertsResponse {
    pub concerts: Vec<Concert>,
    pub page: i32,
    pub total_pages: i32,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct SearchConcertsResponse {
    pub concerts: Vec<Concert>,
}

#[derive(Serialize)]
struct SearchConcertsQuery<'a> {
    q: &'a str,
}

impl KalshiRestClient {
    /// Return the weather point market for a location, window and threshold,
    /// creating it if needed. Requires auth.
    pub async fn create_weather_point_market(
        &self,
        body: CreateWeatherPointMarketRequest,
    ) -> Result<CreateWeatherPointMarketResponse, KalshiError> {
        body.validate()?;
        let path = Self::full_path("/weather_point_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// Variables on offer and the regions each is offered in. Public.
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

    /// Return the market for a show, date and cover, creating it if needed.
    /// Requires auth.
    pub async fn create_concert_cancellation_market(
        &self,
        body: CreateConcertCancellationMarketRequest,
    ) -> Result<CreateConcertCancellationMarketResponse, KalshiError> {
        let path = Self::full_path("/concert_cancellation_markets");
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// Covers on offer and the metros whose concerts are listed. Public.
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
        params.validate()?;
        let path = Self::full_path("/concert_cancellation_markets/concerts");
        self.send(Method::GET, &path, Some(&params), Option::<&()>::None, true)
            .await
    }

    /// Find concerts by name (2 to 80 characters). Requires auth.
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
            start_hour: 23,
            end_hour: 24,
            timezone: "America/New_York".into(),
        }
    }

    #[test]
    fn weather_request_encodes_required_fields_and_validates_thresholds() {
        let mut request = weather_request();
        assert!(request.validate().is_ok());
        assert_eq!(
            serde_json::to_value(&request).unwrap(),
            json!({
                "latitude": 40.785, "longitude": -73.965,
                "variable": "precip_hours", "strike_type": "greater",
                "floor_value": 1, "date": "2026-11-23",
                "start_hour": 23, "end_hour": 24,
                "timezone": "America/New_York"
            })
        );
        request.cap_value = Some(3);
        assert!(request.validate().is_err());
        request.strike_type = WeatherPointStrikeType::Between;
        assert!(request.validate().is_ok());
        // A window into the next day may end at or before its start hour.
        request.end_date = Some("2026-11-24".into());
        request.end_hour = 3;
        assert!(request.validate().is_ok());
        assert_eq!(
            serde_json::to_value(&request).unwrap()["end_date"],
            "2026-11-24"
        );
        request.end_hour = 0;
        assert!(request.validate().is_err());
    }

    #[test]
    fn weather_responses_decode_required_fields() {
        let created: CreateWeatherPointMarketResponse = serde_json::from_value(json!({
            "event_ticker": "KXRFQRAINHOURS-E", "market_ticker": "KXRFQRAINHOURS-E-M",
            "created": false, "latitude": 40.785, "longitude": -73.965
        }))
        .unwrap();
        assert!(!created.created);
        let value = json!({
            "enabled": true,
            "domains": [{"name": "conus", "north": 54.9, "south": 20.0,
                         "west": -130.0, "east": -60.0}],
            "variables": [{"variable": "max_temp", "domains": ["conus"]}],
            "max_window_days": 2, "max_window_hours": 24
        });
        let availability: GetWeatherPointAvailabilityResponse =
            serde_json::from_value(value.clone()).unwrap();
        assert_eq!(
            availability.variables[0].variable,
            WeatherPointVariable::MaxTemp
        );
        assert_eq!(availability.max_window_days, 2);
        let mut missing = value;
        missing.as_object_mut().unwrap().remove("max_window_hours");
        assert!(serde_json::from_value::<GetWeatherPointAvailabilityResponse>(missing).is_err());
    }

    #[test]
    fn concert_types_round_trip_published_shapes() {
        assert_eq!(
            serde_json::to_value(CreateConcertCancellationMarketRequest {
                jambase_event_id: "jambase:1".into(),
                scheduled_date: "2026-12-31".into(),
                cover: ConcertCover::Either,
            })
            .unwrap(),
            json!({"jambase_event_id": "jambase:1", "scheduled_date": "2026-12-31",
                   "cover": "either"})
        );
        let availability: GetConcertCancellationAvailabilityResponse =
            serde_json::from_value(json!({
                "enabled": true, "covers": ["postponed", "cancelled", "either"],
                "max_days_ahead": 90,
                "metros": [{"id": "jambase:1", "name": "New York", "upcoming_shows": 0}]
            }))
            .unwrap();
        assert_eq!(availability.covers.len(), 3);
        assert_eq!(availability.metros[0].latitude, None);
        let concerts: GetConcertsResponse = serde_json::from_value(json!({
            "concerts": [{
                "jambase_event_id": "jambase:2", "name": "Show", "lineup": ["Act"],
                "venue_name": "Hall", "timezone": "America/New_York",
                "scheduled_date": "2026-12-31",
                "markets": [{"cover": "cancelled", "event_ticker": "KXRFQCONCERT-E",
                             "market_ticker": "KXRFQCONCERT-E-C"}]
            }],
            "page": 1, "total_pages": 0
        }))
        .unwrap();
        assert_eq!(concerts.concerts[0].start_time, None);
        assert_eq!(
            concerts.concerts[0].markets[0].cover,
            ConcertCover::Cancelled
        );
        let params = GetConcertsParams {
            metro_id: "jambase:1".into(),
            date_from: None,
            date_to: None,
            page: Some(21),
        };
        assert!(params.validate().is_err());
    }
}
