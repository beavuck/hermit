use std::collections::HashMap;
use std::hash::BuildHasher;

use serde_json::{Value, json};

use crate::constants::{DEFAULT_PAGE_PARAMS, DEFAULT_PAGE_SIZE_PARAMS};
use crate::resource_store::build_collection_response;

#[derive(Clone, Debug, PartialEq)]
pub struct PagingNames {
    pub page: Vec<String>,
    pub size: Vec<String>,
}

impl Default for PagingNames {
    fn default() -> Self {
        Self {
            page: to_strings(DEFAULT_PAGE_PARAMS),
            size: to_strings(DEFAULT_PAGE_SIZE_PARAMS),
        }
    }
}

pub(crate) fn to_strings(names: &[&str]) -> Vec<String> {
    names.iter().map(ToString::to_string).collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct PageParam {
    pub name: String,
    pub first_page: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SizeParam {
    pub name: String,
    pub default_size: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PagingSpec {
    pub page: Option<PageParam>,
    pub size: Option<SizeParam>,
}

pub const ZERO_BASED_FIRST_PAGE: usize = 0;
pub const ONE_BASED_FIRST_PAGE: usize = 1;

const TOTAL_ITEMS_FIELDS: &[&str] = &["total", "totalItems", "totalElements", "totalCount"];
const TOTAL_PAGES_FIELD: &str = "totalPages";
const HAS_NEXT_PAGE_FIELD: &str = "hasNextPage";
const HAS_PREVIOUS_PAGE_FIELD: &str = "hasPreviousPage";

struct PageWindow {
    number: usize,
    position: usize,
    size: usize,
}

impl PageWindow {
    fn first_item(&self) -> usize {
        self.position.saturating_mul(self.size)
    }

    fn has_next(&self, total: usize) -> bool {
        self.first_item().saturating_add(self.size) < total
    }

    fn has_previous(&self) -> bool {
        self.position > 0
    }
}

pub fn paged_response(
    mock_body: &Option<Value>,
    items: Vec<&Value>,
    query: &HashMap<String, String, impl BuildHasher>,
    paging: &PagingSpec,
) -> Value {
    let total = items.len();
    let window = requested_window(query, paging, total);
    let body = build_collection_response(mock_body, page_items(items, &window));
    with_page_metadata(body, &window, total, paging)
}

fn page_items<'a>(items: Vec<&'a Value>, window: &PageWindow) -> Vec<&'a Value> {
    items
        .into_iter()
        .skip(window.first_item())
        .take(window.size)
        .collect()
}

fn requested_window(
    query: &HashMap<String, String, impl BuildHasher>,
    paging: &PagingSpec,
    total: usize,
) -> PageWindow {
    let first_page = paging
        .page
        .as_ref()
        .map_or(ZERO_BASED_FIRST_PAGE, |p| p.first_page);
    let number = query_number(query, paging.page.as_ref().map(|p| p.name.as_str()))
        .map_or(first_page, |n| n.max(first_page));
    let size = query_number(query, paging.size.as_ref().map(|s| s.name.as_str()))
        .or_else(|| paging.size.as_ref().and_then(|s| s.default_size))
        .unwrap_or(total);
    PageWindow {
        number,
        position: number - first_page,
        size,
    }
}

fn query_number(
    query: &HashMap<String, String, impl BuildHasher>,
    name: Option<&str>,
) -> Option<usize> {
    query.get(name?)?.parse().ok()
}

fn with_page_metadata(
    mut body: Value,
    window: &PageWindow,
    total: usize,
    paging: &PagingSpec,
) -> Value {
    let Some(envelope) = body.as_object_mut() else {
        return body;
    };
    for (field, value) in page_metadata(window, total, paging) {
        if let Some(slot) = envelope.get_mut(&field) {
            *slot = value;
        }
    }
    body
}

fn page_metadata(window: &PageWindow, total: usize, paging: &PagingSpec) -> Vec<(String, Value)> {
    let total_pages = if window.size == 0 {
        0
    } else {
        total.div_ceil(window.size)
    };
    let totals = TOTAL_ITEMS_FIELDS
        .iter()
        .map(|field| (field.to_string(), json!(total)));
    let echoes = paging
        .page
        .iter()
        .map(|p| (p.name.clone(), json!(window.number)))
        .chain(
            paging
                .size
                .iter()
                .map(|s| (s.name.clone(), json!(window.size))),
        );
    totals
        .chain(echoes)
        .chain([
            (TOTAL_PAGES_FIELD.to_string(), json!(total_pages)),
            (
                HAS_NEXT_PAGE_FIELD.to_string(),
                json!(window.has_next(total)),
            ),
            (
                HAS_PREVIOUS_PAGE_FIELD.to_string(),
                json!(window.has_previous()),
            ),
        ])
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn numbered_items(count: usize) -> Vec<Value> {
        (1..=count).map(|n| json!({ "id": n })).collect()
    }

    fn query(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    fn paging(page: (&str, usize), size: (&str, Option<usize>)) -> PagingSpec {
        PagingSpec {
            page: Some(PageParam {
                name: page.0.to_string(),
                first_page: page.1,
            }),
            size: Some(SizeParam {
                name: size.0.to_string(),
                default_size: size.1,
            }),
        }
    }

    fn taskflow_paging() -> PagingSpec {
        paging(("page", 1), ("limit", None))
    }

    fn orchard_paging() -> PagingSpec {
        paging(("page", 0), ("itemsPerPage", None))
    }

    fn lighthouse_paging() -> PagingSpec {
        paging(("pageOffset", 0), ("pageSize", None))
    }

    fn page_of(
        mock_body: Value,
        item_count: usize,
        pairs: &[(&str, &str)],
        paging: &PagingSpec,
    ) -> Value {
        let items = numbered_items(item_count);
        paged_response(
            &Some(mock_body),
            items.iter().collect(),
            &query(pairs),
            paging,
        )
    }

    fn bare_array() -> Value {
        json!([])
    }

    fn orchard_envelope() -> Value {
        json!({
            "items": [],
            "totalItems": 0,
            "hasNextPage": false,
            "hasPreviousPage": false
        })
    }

    fn lighthouse_envelope() -> Value {
        json!({ "items": [], "totalPages": 0, "totalElements": 0 })
    }

    fn taskflow_envelope() -> Value {
        json!({ "data": [], "total": 0, "page": 0, "limit": 0 })
    }

    // --- slicing ---

    #[test]
    fn one_based_page_and_limit_return_the_requested_slice() {
        let body = page_of(
            bare_array(),
            5,
            &[("page", "2"), ("limit", "2")],
            &taskflow_paging(),
        );
        assert_eq!(
            body,
            json!([{ "id": 3 }, { "id": 4 }]),
            "second 1-based page of 2 should hold items 3 and 4"
        );
    }

    #[test]
    fn zero_based_page_offset_and_page_size_return_the_requested_slice() {
        let body = page_of(
            bare_array(),
            5,
            &[("pageOffset", "1"), ("pageSize", "2")],
            &lighthouse_paging(),
        );
        assert_eq!(
            body,
            json!([{ "id": 3 }, { "id": 4 }]),
            "second 0-based page of 2 should hold items 3 and 4"
        );
    }

    #[test]
    fn items_per_page_sets_the_page_size_when_declared() {
        let body = page_of(
            bare_array(),
            5,
            &[("page", "0"), ("itemsPerPage", "3")],
            &orchard_paging(),
        );
        assert_eq!(
            body,
            json!([{ "id": 1 }, { "id": 2 }, { "id": 3 }]),
            "itemsPerPage should set the page size"
        );
    }

    #[test]
    fn last_page_holds_the_remainder() {
        let body = page_of(
            bare_array(),
            5,
            &[("page", "3"), ("limit", "2")],
            &taskflow_paging(),
        );
        assert_eq!(
            body,
            json!([{ "id": 5 }]),
            "last page should hold the remainder"
        );
    }

    #[test]
    fn missing_page_index_returns_the_first_page() {
        let body = page_of(bare_array(), 5, &[("limit", "2")], &taskflow_paging());
        assert_eq!(
            body,
            json!([{ "id": 1 }, { "id": 2 }]),
            "missing page index should default to the first page"
        );
    }

    #[test]
    fn page_index_below_first_page_returns_the_first_page() {
        let body = page_of(
            bare_array(),
            5,
            &[("page", "0"), ("limit", "2")],
            &taskflow_paging(),
        );
        assert_eq!(
            body,
            json!([{ "id": 1 }, { "id": 2 }]),
            "page 0 on a 1-based route should be read as the first page"
        );
    }

    #[test]
    fn page_beyond_the_last_returns_no_items() {
        let body = page_of(
            bare_array(),
            5,
            &[("page", "9"), ("limit", "2")],
            &taskflow_paging(),
        );
        assert_eq!(body, json!([]), "page past the end should be empty");
    }

    #[test]
    fn missing_page_size_without_spec_default_returns_all_items() {
        let body = page_of(bare_array(), 5, &[("page", "1")], &taskflow_paging());
        assert_eq!(
            body.as_array().map(Vec::len),
            Some(5),
            "no page size and no spec default should return every item"
        );
    }

    #[test]
    fn missing_page_size_falls_back_to_spec_default() {
        let body = page_of(
            bare_array(),
            5,
            &[],
            &paging(("page", 1), ("limit", Some(2))),
        );
        assert_eq!(
            body,
            json!([{ "id": 1 }, { "id": 2 }]),
            "spec default size should apply when the request has none"
        );
    }

    #[test]
    fn non_numeric_params_are_ignored() {
        let body = page_of(
            bare_array(),
            5,
            &[("page", "two"), ("limit", "lots")],
            &taskflow_paging(),
        );
        assert_eq!(
            body.as_array().map(Vec::len),
            Some(5),
            "unparseable params should fall back to returning every item"
        );
    }

    #[test]
    fn zero_page_size_returns_no_items() {
        let body = page_of(bare_array(), 5, &[("limit", "0")], &taskflow_paging());
        assert_eq!(body, json!([]), "page size 0 should return no items");
    }

    #[test]
    fn route_without_paging_params_ignores_paging_query() {
        let body = page_of(
            bare_array(),
            5,
            &[("page", "2"), ("limit", "2")],
            &PagingSpec::default(),
        );
        assert_eq!(
            body.as_array().map(Vec::len),
            Some(5),
            "a route that declares no paging params should return every item"
        );
    }

    #[test]
    fn paging_names_the_route_does_not_declare_are_ignored() {
        let body = page_of(bare_array(), 5, &[("pageSize", "2")], &taskflow_paging());
        assert_eq!(
            body.as_array().map(Vec::len),
            Some(5),
            "only the size param the route declares should set the page size"
        );
    }

    // --- envelope metadata ---

    #[test]
    fn orchard_style_envelope_reports_totals_and_neighbours() {
        let body = page_of(
            orchard_envelope(),
            5,
            &[("page", "1"), ("itemsPerPage", "2")],
            &orchard_paging(),
        );
        assert_eq!(
            body,
            json!({
                "items": [{ "id": 3 }, { "id": 4 }],
                "totalItems": 5,
                "hasNextPage": true,
                "hasPreviousPage": true
            }),
            "middle page should report total and both neighbours"
        );
    }

    #[test]
    fn last_page_has_no_next_page() {
        let body = page_of(
            orchard_envelope(),
            5,
            &[("page", "2"), ("itemsPerPage", "2")],
            &orchard_paging(),
        );
        assert_eq!(
            body["hasNextPage"],
            json!(false),
            "last page should have no next page"
        );
    }

    #[test]
    fn full_last_page_has_no_next_page() {
        let body = page_of(
            orchard_envelope(),
            4,
            &[("page", "1"), ("itemsPerPage", "2")],
            &orchard_paging(),
        );
        assert_eq!(
            body["hasNextPage"],
            json!(false),
            "a last page filled exactly to its size should have no next page"
        );
    }

    #[test]
    fn first_page_has_no_previous_page() {
        let body = page_of(
            orchard_envelope(),
            5,
            &[("page", "0"), ("itemsPerPage", "2")],
            &orchard_paging(),
        );
        assert_eq!(
            body["hasPreviousPage"],
            json!(false),
            "first page should have no previous page"
        );
    }

    #[test]
    fn lighthouse_style_envelope_reports_total_pages_and_elements() {
        let body = page_of(
            lighthouse_envelope(),
            5,
            &[("pageOffset", "0"), ("pageSize", "2")],
            &lighthouse_paging(),
        );
        assert_eq!(
            body,
            json!({
                "items": [{ "id": 1 }, { "id": 2 }],
                "totalPages": 3,
                "totalElements": 5
            }),
            "envelope should report 3 pages of 2 for 5 elements"
        );
    }

    #[test]
    fn taskflow_style_envelope_echoes_page_and_limit() {
        let body = page_of(
            taskflow_envelope(),
            5,
            &[("page", "2"), ("limit", "2")],
            &taskflow_paging(),
        );
        assert_eq!(
            body,
            json!({
                "data": [{ "id": 3 }, { "id": 4 }],
                "total": 5,
                "page": 2,
                "limit": 2
            }),
            "envelope should echo the page and limit that were served"
        );
    }

    #[test]
    fn unpaged_envelope_reports_a_single_page() {
        let body = page_of(lighthouse_envelope(), 5, &[], &lighthouse_paging());
        assert_eq!(
            body["totalPages"],
            json!(1),
            "unpaged collection should report a single page"
        );
    }

    #[test]
    fn empty_collection_reports_zero_pages() {
        let body = page_of(lighthouse_envelope(), 0, &[], &lighthouse_paging());
        assert_eq!(
            body["totalPages"],
            json!(0),
            "empty collection should have no pages"
        );
    }

    #[test]
    fn metadata_fields_absent_from_the_envelope_are_not_added() {
        let body = page_of(
            json!({ "items": [] }),
            5,
            &[("page", "1"), ("limit", "2")],
            &taskflow_paging(),
        );
        assert_eq!(
            body,
            json!({ "items": [{ "id": 1 }, { "id": 2 }] }),
            "only fields the spec declares should appear"
        );
    }
}
