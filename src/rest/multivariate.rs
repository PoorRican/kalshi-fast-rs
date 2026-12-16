//! Multivariate event collection endpoints.
//!
//! Collections group together related events into a single multi-leg market.
//! This module exposes collection retrieval and market creation.

use crate::KalshiError;
use crate::rest::client::KalshiRestClient;
use crate::rest::markets::{Market, PriceRange};
use crate::rest::pagination::{CursorPager, stream_items};
use crate::types::{YesNo, deserialize_null_as_empty_vec};
use futures::stream::Stream;
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, Default, Serialize)]
pub struct GetMultivariateEventCollectionsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub associated_event_ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series_ticker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMultivariateEventCollectionsResponse {
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub multivariate_contracts: Vec<MultivariateEventCollection>,
    #[serde(default)]
    pub cursor: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetMultivariateEventCollectionResponse {
    pub multivariate_contract: MultivariateEventCollection,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AssociatedEvent {
    pub ticker: String,
    pub is_yes_only: bool,
    #[serde(default)]
    pub size_max: Option<i32>,
    #[serde(default)]
    pub size_min: Option<i32>,
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub active_quoters: Vec<String>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MultivariateEventCollection {
    pub collection_ticker: String,
    pub series_ticker: String,
    #[serde(default)]
    pub exchange_index: Option<i32>,
    pub title: String,
    pub description: String,
    pub open_date: String,
    pub close_date: String,
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub associated_events: Vec<AssociatedEvent>,
    /// Still returned; absent or null decodes as empty.
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    #[deprecated(note = "use associated_events")]
    pub associated_event_tickers: Vec<String>,
    /// Always false; combo legs can be submitted in any order.
    #[serde(default)]
    #[deprecated(note = "legacy field, always false")]
    pub is_ordered: Option<bool>,
    #[serde(default)]
    #[deprecated(note = "always false; read size_min/size_max in associated_events")]
    pub is_single_market_per_event: Option<bool>,
    #[serde(default)]
    #[deprecated(note = "always false; read is_yes_only in associated_events")]
    pub is_all_yes: Option<bool>,
    pub size_min: i32,
    pub size_max: i32,
    pub functional_description: String,
    pub price_level_structure: String,
    #[serde(default, deserialize_with = "deserialize_null_as_empty_vec")]
    pub price_ranges: Vec<PriceRange>,
    /// How many selected legs may lose while a combo from this collection
    /// still pays Yes; `0` is a standard collection. Omitted only when the
    /// rule cannot be read, so `None` must not be read as standard.
    #[serde(default)]
    pub allowed_leg_misses: Option<u32>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TickerPair {
    pub market_ticker: String,
    pub event_ticker: String,
    pub side: YesNo,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateMarketInMultivariateEventCollectionRequest {
    pub selected_markets: Vec<TickerPair>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub with_market_payload: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CreateMarketInMultivariateEventCollectionResponse {
    pub event_ticker: String,
    pub market_ticker: String,
    #[serde(default)]
    pub market: Option<Market>,
    #[serde(default, flatten)]
    pub extra: Map<String, Value>,
}

impl KalshiRestClient {
    pub async fn get_multivariate_event_collections(
        &self,
        params: GetMultivariateEventCollectionsParams,
    ) -> Result<GetMultivariateEventCollectionsResponse, KalshiError> {
        let path = Self::full_path("/multivariate_event_collections");
        self.send(
            Method::GET,
            &path,
            Some(&params),
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn get_multivariate_event_collection(
        &self,
        collection_ticker: &str,
    ) -> Result<GetMultivariateEventCollectionResponse, KalshiError> {
        let path = Self::full_path(&format!(
            "/multivariate_event_collections/{collection_ticker}"
        ));
        self.send(
            Method::GET,
            &path,
            Option::<&()>::None,
            Option::<&()>::None,
            false,
        )
        .await
    }

    pub async fn create_market_in_multivariate_event_collection(
        &self,
        collection_ticker: &str,
        body: CreateMarketInMultivariateEventCollectionRequest,
    ) -> Result<CreateMarketInMultivariateEventCollectionResponse, KalshiError> {
        let path = Self::full_path(&format!(
            "/multivariate_event_collections/{collection_ticker}"
        ));
        self.send(Method::POST, &path, Option::<&()>::None, Some(&body), true)
            .await
    }

    /// Create a pager for iterating over multivariate event collections page by page.
    pub fn multivariate_event_collections_pager(
        &self,
        params: GetMultivariateEventCollectionsParams,
    ) -> CursorPager<MultivariateEventCollection> {
        let client = self.clone();
        let base_params = params.clone();
        CursorPager::new(params.cursor.clone(), move |cursor| {
            let client = client.clone();
            let mut page_params = base_params.clone();
            page_params.cursor = cursor;
            Box::pin(async move {
                let resp = client
                    .get_multivariate_event_collections(page_params)
                    .await?;
                Ok((resp.multivariate_contracts, resp.cursor))
            })
        })
    }

    /// Stream multivariate event collections one by one.
    pub fn stream_multivariate_event_collections(
        &self,
        params: GetMultivariateEventCollectionsParams,
        max_items: Option<usize>,
    ) -> impl Stream<Item = Result<MultivariateEventCollection, KalshiError>> + Send {
        stream_items(self.multivariate_event_collections_pager(params), max_items)
    }

    /// Fetch all pages for multivariate collections using cursor pagination.
    pub async fn get_multivariate_event_collections_all(
        &self,
        params: GetMultivariateEventCollectionsParams,
    ) -> Result<Vec<MultivariateEventCollection>, KalshiError> {
        self.paginate_cursor(params.cursor.clone(), |cursor| {
            let mut page_params = params.clone();
            page_params.cursor = cursor;
            async move {
                let resp = self.get_multivariate_event_collections(page_params).await?;
                Ok((resp.multivariate_contracts, resp.cursor))
            }
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    #[allow(deprecated)]
    fn collection_tolerates_removal_of_deprecated_legacy_flags() {
        let mut body = json!({
            "collection_ticker": "KXMVE", "series_ticker": "KXMVE", "title": "t",
            "description": "d", "open_date": "2026-01-01T00:00:00Z",
            "close_date": "2027-01-01T00:00:00Z",
            "associated_events": [{"ticker": "E", "is_yes_only": true}],
            "associated_event_tickers": ["E"], "is_ordered": false,
            "is_single_market_per_event": false, "is_all_yes": false,
            "size_min": 2, "size_max": 0, "functional_description": "f",
            "price_level_structure": "linear_cent", "price_ranges": [],
            "allowed_leg_misses": 1
        });
        let current: MultivariateEventCollection = serde_json::from_value(body.clone()).unwrap();
        assert_eq!(current.is_ordered, Some(false));
        assert_eq!(current.associated_event_tickers, ["E"]);
        assert_eq!(current.allowed_leg_misses, Some(1));
        assert!(current.extra.is_empty());

        let object = body.as_object_mut().unwrap();
        for field in [
            "associated_event_tickers",
            "is_ordered",
            "is_single_market_per_event",
            "is_all_yes",
            "allowed_leg_misses",
        ] {
            object.remove(field);
        }
        let future: MultivariateEventCollection = serde_json::from_value(body).unwrap();
        assert_eq!(future.is_all_yes, None);
        assert!(future.associated_event_tickers.is_empty());
        // An unreadable rule is not a standard collection.
        assert_eq!(future.allowed_leg_misses, None);
    }
}
