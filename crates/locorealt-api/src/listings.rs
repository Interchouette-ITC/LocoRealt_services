//! Public listing list and detail handlers.

use locorealt_persist::PersistError;
use locorealt_persist::catalog::{
    DEFAULT_PAGE_SIZE, ListingListFilter, ListingListItem, ListingListPage, get_listing_by_id,
    list_listings,
};
use serde::Serialize;
use serenade_http::{Request, Response};
use sqlx::PgPool;

use crate::listen::QUERY_STRING_HEADER;
use crate::response::{json_error, json_ok};

/// List item JSON.
#[derive(Debug, Serialize)]
pub struct ListingListItemDto {
    /// Id.
    pub id: i64,
    /// Title.
    pub title: String,
    /// Description.
    pub description: Option<String>,
    /// Price.
    pub price: String,
    /// Sale flag.
    pub is_for_sale: bool,
    /// Rent flag.
    pub is_for_rent: bool,
    /// Category id.
    pub category_id: i64,
    /// Sub-category id.
    pub sub_category_id: i64,
    /// Category title.
    pub category_title: String,
    /// Sub-category title.
    pub sub_category_title: String,
    /// Listing type id.
    pub listing_type_id: i32,
    /// Listing type title.
    pub listing_type_title: String,
    /// Rooms.
    pub rooms: Option<i32>,
    /// Total area.
    pub total_area: Option<String>,
    /// City id.
    pub city_id: Option<i64>,
    /// City title.
    pub city_title: Option<String>,
    /// Region id.
    pub region_id: Option<i64>,
    /// Region title.
    pub region_title: Option<String>,
    /// Country id.
    pub country_id: Option<i64>,
    /// Country title.
    pub country_title: Option<String>,
    /// Primary image URL.
    pub image_url: String,
    /// Created at (RFC3339).
    pub created_at: String,
}

/// Paginated list JSON.
#[derive(Debug, Serialize)]
pub struct ListingListResponse {
    /// Items.
    pub items: Vec<ListingListItemDto>,
    /// Page.
    pub page: i64,
    /// Page size.
    pub page_size: i64,
    /// Total items.
    pub total_items: i64,
    /// Total pages.
    pub total_pages: i64,
}

/// `GET /v1/listings`
pub async fn handle_listings_list(pool: &PgPool, request: &Request) -> Response {
    let filter = match parse_list_filter(request) {
        Ok(filter) => filter,
        Err(message) => return json_error(400, message),
    };
    match list_listings(pool, filter).await {
        Ok(page) => json_ok(200, &to_list_response(&page)),
        Err(error) => persist_error(&error),
    }
}

/// `GET /v1/listings/{id}`
pub async fn handle_listing_detail(pool: &PgPool, id: i64) -> Response {
    match get_listing_by_id(pool, id).await {
        Ok(Some(detail)) => json_ok(200, &detail),
        Ok(None) => json_error(404, "listing not found"),
        Err(error) => persist_error(&error),
    }
}

fn parse_list_filter(request: &Request) -> Result<ListingListFilter, &'static str> {
    let query = request.headers().get(QUERY_STRING_HEADER).unwrap_or("");
    let mut category_id = None;
    let mut sub_category_id = None;
    let mut city_id = None;
    let mut region_id = None;
    let mut country_id = None;
    let mut is_for_sale = None;
    let mut is_for_rent = None;
    let mut q = None;
    let mut page = 1_i64;
    let mut page_size = DEFAULT_PAGE_SIZE;
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let mut parts = pair.splitn(2, '=');
        let key = parts.next().unwrap_or("");
        let value = percent_decode(parts.next().unwrap_or(""));
        match key {
            "category_id" => category_id = Some(parse_i64(&value)?),
            "sub_category_id" => sub_category_id = Some(parse_i64(&value)?),
            "city_id" => city_id = Some(parse_i64(&value)?),
            "region_id" => region_id = Some(parse_i64(&value)?),
            "country_id" => country_id = Some(parse_i64(&value)?),
            "is_for_sale" => is_for_sale = Some(parse_bool(&value)?),
            "is_for_rent" => is_for_rent = Some(parse_bool(&value)?),
            "q" if !value.is_empty() => q = Some(value),
            "page" => page = parse_i64(&value)?,
            "page_size" => page_size = parse_i64(&value)?,
            _ => {}
        }
    }
    Ok(ListingListFilter {
        category_id,
        sub_category_id,
        city_id,
        region_id,
        country_id,
        is_for_sale,
        is_for_rent,
        q,
        page,
        page_size,
    })
}

fn to_list_response(page: &ListingListPage) -> ListingListResponse {
    ListingListResponse {
        items: page.items.iter().map(to_item_dto).collect(),
        page: page.page,
        page_size: page.page_size,
        total_items: page.total_items,
        total_pages: page.total_pages(),
    }
}

fn to_item_dto(item: &ListingListItem) -> ListingListItemDto {
    ListingListItemDto {
        id: item.id,
        title: item.title.clone(),
        description: item.description.clone(),
        price: item.price.clone(),
        is_for_sale: item.is_for_sale,
        is_for_rent: item.is_for_rent,
        category_id: item.category_id,
        sub_category_id: item.sub_category_id,
        category_title: item.category_title.clone(),
        sub_category_title: item.sub_category_title.clone(),
        listing_type_id: item.listing_type_id,
        listing_type_title: item.listing_type_title.clone(),
        rooms: item.rooms,
        total_area: item.total_area.clone(),
        city_id: item.city_id,
        city_title: item.city_title.clone(),
        region_id: item.region_id,
        region_title: item.region_title.clone(),
        country_id: item.country_id,
        country_title: item.country_title.clone(),
        image_url: item.image_url.clone(),
        created_at: item.created_at.to_rfc3339(),
    }
}

fn parse_i64(value: &str) -> Result<i64, &'static str> {
    value.parse().map_err(|_| "invalid integer query parameter")
}

fn parse_bool(value: &str) -> Result<bool, &'static str> {
    match value.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" => Ok(true),
        "false" | "0" | "no" => Ok(false),
        _ => Err("invalid boolean query parameter"),
    }
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = &input[i + 1..i + 3];
                if let Ok(byte) = u8::from_str_radix(hex, 16) {
                    out.push(byte);
                    i += 3;
                } else {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
            other => {
                out.push(other);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn persist_error(error: &PersistError) -> Response {
    tracing::error!("persist error: {error}");
    json_error(500, "internal error")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serenade_http::Method;

    #[test]
    fn parse_list_filter_reads_query_header() {
        let request = Request::new(Method::Get, "/v1/listings").with_header(
            QUERY_STRING_HEADER,
            "page=2&page_size=5&is_for_sale=true&q=flat",
        );
        let filter = parse_list_filter(&request).expect("ok");
        assert_eq!(filter.page, 2);
        assert_eq!(filter.page_size, 5);
        assert_eq!(filter.is_for_sale, Some(true));
        assert_eq!(filter.q.as_deref(), Some("flat"));
    }
}
