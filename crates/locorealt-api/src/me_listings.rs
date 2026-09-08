//! Authenticated `/v1/me/listings` handlers.

use locorealt_persist::PersistError;
use locorealt_persist::catalog::{DEFAULT_PAGE_SIZE, ListingListFilter};
use locorealt_persist::me_listings::{
    AmenitiesWrite, DealWrite, GeoWrite, ImageWrite, ListingWrite, SpecCommercialUtilitiesWrite,
    SpecCommercialWrite, SpecFlatWrite, SpecHouseWrite, SpecLandUtilitiesWrite, SpecLandWrite,
    create_my_listing, delete_image, delete_my_listing, duplicate_my_listing, get_my_listing,
    insert_image, list_my_listings, update_my_listing,
};
use serde::{Deserialize, Serialize};
use serenade_http::{Request, Response};
use serenade_security::{TokenInterface, UserInterface, request_token};
use sqlx::PgPool;
use uuid::Uuid;

use crate::listen::QUERY_STRING_HEADER;
use crate::listings::{ListingListItemDto, ListingListResponse};
use crate::response::{json_error, json_ok};

/// Write body for create/update.
#[derive(Debug, Deserialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "mirrors listing deal and amenity columns"
)]
pub struct ListingWriteBody {
    /// Title.
    pub title: String,
    /// Description.
    pub description: Option<String>,
    /// SEO description.
    pub seo_description: Option<String>,
    /// SEO keywords.
    pub seo_keywords: Option<String>,
    /// Price decimal string.
    pub price: String,
    /// Listing type id.
    pub listing_type_id: i32,
    /// Category id.
    pub category_id: i64,
    /// Sub-category id.
    pub sub_category_id: i64,
    /// Sale flag.
    #[serde(default)]
    pub is_for_sale: bool,
    /// Rent flag.
    #[serde(default)]
    pub is_for_rent: bool,
    /// Bargain flag.
    #[serde(default)]
    pub is_bargain: bool,
    /// Long-term rent flag.
    #[serde(default)]
    pub is_long_term: bool,
    /// Visibility flag.
    #[serde(default = "default_true")]
    pub is_visible: bool,
    /// Gas heating.
    #[serde(default)]
    pub has_gas_heating: bool,
    /// Central water.
    #[serde(default)]
    pub has_central_water: bool,
    /// Central heating.
    #[serde(default)]
    pub has_central_heating: bool,
    /// Central canalisation.
    #[serde(default)]
    pub has_central_canalisation: bool,
    /// Internet.
    #[serde(default)]
    pub has_internet: bool,
    /// Parking.
    #[serde(default)]
    pub has_parking: bool,
    /// Rooms.
    pub rooms: Option<i32>,
    /// Floor.
    pub floor: Option<i32>,
    /// Total area.
    pub total_area: Option<String>,
    /// Land area.
    pub land_area: Option<String>,
    /// Status label.
    pub status_label: Option<String>,
    /// Geo.
    pub geo: Option<GeoWriteBody>,
    /// Flat specs.
    pub flat: Option<SpecFlatWriteBody>,
    /// House specs.
    pub house: Option<SpecHouseWriteBody>,
    /// Commercial specs.
    pub commercial: Option<SpecCommercialWriteBody>,
    /// Land specs.
    pub land: Option<SpecLandWriteBody>,
}

const fn default_true() -> bool {
    true
}

/// Geo write JSON.
#[derive(Debug, Deserialize)]
pub struct GeoWriteBody {
    /// Country id.
    pub country_id: Option<i64>,
    /// Region id.
    pub region_id: Option<i64>,
    /// City id.
    pub city_id: Option<i64>,
    /// Address.
    pub address: Option<String>,
    /// Latitude.
    pub latitude: Option<String>,
    /// Longitude.
    pub longitude: Option<String>,
    /// Show map.
    #[serde(default)]
    pub show_map: bool,
}

/// Flat spec write JSON.
#[derive(Debug, Deserialize)]
pub struct SpecFlatWriteBody {
    /// Rooms.
    pub rooms: Option<i32>,
    /// Studio.
    pub is_studio: Option<bool>,
    /// Room-only.
    pub is_room: Option<bool>,
    /// Kitchen area.
    pub kitchen_area: Option<String>,
    /// Living area.
    pub living_area: Option<String>,
    /// Total area.
    pub total_area: Option<String>,
    /// Bathroom type.
    pub bathroom_type: Option<String>,
    /// Balcony.
    pub balcony: Option<String>,
    /// Floor number.
    pub floor_num: Option<i32>,
    /// Total floors.
    pub total_floors: Option<i32>,
    /// Window view.
    pub window_view: Option<String>,
    /// Heating type.
    pub heating_type: Option<String>,
    /// Repair state.
    pub repair_state: Option<String>,
}

/// House spec write JSON.
#[derive(Debug, Deserialize)]
pub struct SpecHouseWriteBody {
    /// Floor count.
    pub floor_count: Option<i32>,
    /// Wall material.
    pub wall_material: Option<String>,
    /// House area.
    pub house_area: Option<String>,
    /// Land area.
    pub land_area: Option<String>,
    /// Legal status.
    pub legal_status: Option<String>,
    /// Condition.
    pub condition: Option<String>,
    /// Heating.
    pub heating: Option<String>,
    /// Water supply.
    pub water_supply: Option<String>,
    /// Sewerage.
    pub sewerage: Option<String>,
}

/// Commercial utilities write JSON.
#[derive(Debug, Deserialize, Default)]
#[expect(
    clippy::struct_field_names,
    reason = "mirrors persisted commercial utility columns"
)]
pub struct SpecCommercialUtilitiesBody {
    /// Heating.
    pub has_heating: Option<bool>,
    /// Water.
    pub has_water: Option<bool>,
    /// Sewerage.
    pub has_sewerage: Option<bool>,
    /// Security.
    pub has_security: Option<bool>,
}

/// Commercial spec write JSON.
#[derive(Debug, Deserialize)]
pub struct SpecCommercialWriteBody {
    /// Purpose.
    pub purpose: Option<String>,
    /// Total area.
    pub total_area: Option<String>,
    /// Floor number.
    pub floor_num: Option<i32>,
    /// Total floors.
    pub total_floors: Option<i32>,
    /// Condition.
    pub condition: Option<String>,
    /// Utilities.
    #[serde(default)]
    pub utilities: SpecCommercialUtilitiesBody,
}

/// Land utilities write JSON.
#[derive(Debug, Deserialize, Default)]
#[expect(
    clippy::struct_field_names,
    reason = "mirrors persisted land utility columns"
)]
pub struct SpecLandUtilitiesBody {
    /// Gas.
    pub has_gas: Option<bool>,
    /// Electricity.
    pub has_electricity: Option<bool>,
    /// Water well.
    pub has_water_well: Option<bool>,
    /// Central water.
    pub has_central_water: Option<bool>,
    /// Septic.
    pub has_septic: Option<bool>,
}

/// Land spec write JSON.
#[derive(Debug, Deserialize)]
pub struct SpecLandWriteBody {
    /// Purpose.
    pub purpose: Option<String>,
    /// Utilities.
    #[serde(default)]
    pub utilities: SpecLandUtilitiesBody,
}

/// Image create body (URL reference).
#[derive(Debug, Deserialize)]
pub struct ImageWriteBody {
    /// URL or path.
    pub url: String,
    /// Caption.
    pub title: Option<String>,
}

/// Created id response.
#[derive(Debug, Serialize)]
pub struct IdResponse {
    /// Id.
    pub id: i64,
}

/// Requires an authenticated user id.
///
/// # Errors
///
/// Returns an HTTP response when unauthenticated.
pub fn require_user_id(request: &Request) -> Result<Uuid, Response> {
    let Some(token) = request_token(request) else {
        return Err(json_error(401, "authentication required"));
    };
    if !token.is_authenticated() {
        return Err(json_error(401, "authentication required"));
    }
    let Some(user) = token.user() else {
        return Err(json_error(401, "authentication required"));
    };
    Uuid::parse_str(UserInterface::user_identifier(user))
        .map_err(|_| json_error(401, "authentication required"))
}

/// `GET /v1/me/listings`
pub async fn handle_me_listings_list(pool: &PgPool, request: &Request) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    let filter = parse_page_filter(request);
    match list_my_listings(pool, user_id, filter).await {
        Ok(page) => json_ok(
            200,
            &ListingListResponse {
                items: page
                    .items
                    .iter()
                    .map(|item| ListingListItemDto {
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
                    })
                    .collect(),
                page: page.page,
                page_size: page.page_size,
                total_items: page.total_items,
                total_pages: page.total_pages(),
            },
        ),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/me/listings`
pub async fn handle_me_listings_create(pool: &PgPool, request: &Request) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    let body: ListingWriteBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let write = match validate_write(&body) {
        Ok(write) => write,
        Err(message) => return json_error(400, message),
    };
    match create_my_listing(pool, user_id, &write).await {
        Ok(id) => json_ok(201, &IdResponse { id }),
        Err(error) => map_persist(error),
    }
}

/// `GET /v1/me/listings/{id}`
pub async fn handle_me_listings_get(pool: &PgPool, request: &Request, id: i64) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    match get_my_listing(pool, user_id, id).await {
        Ok(Some(detail)) => json_ok(200, &detail),
        Ok(None) | Err(PersistError::NotFound(_)) => json_error(404, "listing not found"),
        Err(error) => map_persist(error),
    }
}

/// `PUT /v1/me/listings/{id}`
pub async fn handle_me_listings_update(pool: &PgPool, request: &Request, id: i64) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    let body: ListingWriteBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let write = match validate_write(&body) {
        Ok(write) => write,
        Err(message) => return json_error(400, message),
    };
    match update_my_listing(pool, user_id, id, &write).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

/// `DELETE /v1/me/listings/{id}`
pub async fn handle_me_listings_delete(pool: &PgPool, request: &Request, id: i64) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    match delete_my_listing(pool, user_id, id).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/me/listings/{id}/duplicate`
pub async fn handle_me_listings_duplicate(pool: &PgPool, request: &Request, id: i64) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    match duplicate_my_listing(pool, user_id, id).await {
        Ok(new_id) => json_ok(201, &IdResponse { id: new_id }),
        Err(error) => map_persist(error),
    }
}

/// `POST /v1/me/listings/{id}/images`
pub async fn handle_me_listings_image_add(pool: &PgPool, request: &Request, id: i64) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    let body: ImageWriteBody = match serde_json::from_slice(request.body()) {
        Ok(value) => value,
        Err(_) => return json_error(400, "invalid JSON body"),
    };
    let url = body.url.trim();
    if url.is_empty() || url.len() > 600 {
        return json_error(400, "url is required");
    }
    let image = ImageWrite {
        url: url.to_owned(),
        title: trim_opt(body.title.as_deref()),
    };
    match insert_image(pool, user_id, id, &image).await {
        Ok(image_id) => json_ok(201, &IdResponse { id: image_id }),
        Err(error) => map_persist(error),
    }
}

/// `DELETE /v1/me/listings/{id}/images/{image_id}`
pub async fn handle_me_listings_image_delete(
    pool: &PgPool,
    request: &Request,
    id: i64,
    image_id: i64,
) -> Response {
    let user_id = match require_user_id(request) {
        Ok(id) => id,
        Err(resp) => return resp,
    };
    match delete_image(pool, user_id, id, image_id).await {
        Ok(()) => Response::new(204),
        Err(error) => map_persist(error),
    }
}

fn validate_write(body: &ListingWriteBody) -> Result<ListingWrite, &'static str> {
    let title = body.title.trim();
    if title.is_empty() {
        return Err("title is required");
    }
    if title.len() > 400 {
        return Err("title is too long");
    }
    let price = body.price.trim();
    if price.is_empty() || !is_decimal(price) {
        return Err("price must be a decimal number");
    }
    if let Some(area) = body.total_area.as_deref() {
        let area = area.trim();
        if !area.is_empty() && !is_decimal(area) {
            return Err("total_area must be a decimal number");
        }
    }
    if let Some(area) = body.land_area.as_deref() {
        let area = area.trim();
        if !area.is_empty() && !is_decimal(area) {
            return Err("land_area must be a decimal number");
        }
    }
    Ok(ListingWrite {
        title: title.to_owned(),
        description: trim_opt(body.description.as_deref()),
        seo_description: trim_opt(body.seo_description.as_deref()),
        seo_keywords: trim_opt(body.seo_keywords.as_deref()),
        price: price.to_owned(),
        listing_type_id: body.listing_type_id,
        category_id: body.category_id,
        sub_category_id: body.sub_category_id,
        deal: DealWrite {
            is_for_sale: body.is_for_sale,
            is_for_rent: body.is_for_rent,
            is_bargain: body.is_bargain,
            is_long_term: body.is_long_term,
        },
        is_visible: body.is_visible,
        amenities: AmenitiesWrite {
            has_gas_heating: body.has_gas_heating,
            has_central_water: body.has_central_water,
            has_central_heating: body.has_central_heating,
            has_central_canalisation: body.has_central_canalisation,
            has_internet: body.has_internet,
            has_parking: body.has_parking,
        },
        rooms: body.rooms,
        floor: body.floor,
        total_area: trim_opt(body.total_area.as_deref()),
        land_area: trim_opt(body.land_area.as_deref()),
        status_label: trim_opt(body.status_label.as_deref()),
        geo: body.geo.as_ref().map(geo_from_body),
        flat: body.flat.as_ref().map(flat_from_body),
        house: body.house.as_ref().map(house_from_body),
        commercial: body.commercial.as_ref().map(commercial_from_body),
        land: body.land.as_ref().map(land_from_body),
    })
}

fn geo_from_body(body: &GeoWriteBody) -> GeoWrite {
    GeoWrite {
        country_id: body.country_id,
        region_id: body.region_id,
        city_id: body.city_id,
        address: trim_opt(body.address.as_deref()),
        latitude: trim_opt(body.latitude.as_deref()),
        longitude: trim_opt(body.longitude.as_deref()),
        show_map: body.show_map,
    }
}

fn flat_from_body(body: &SpecFlatWriteBody) -> SpecFlatWrite {
    SpecFlatWrite {
        rooms: body.rooms,
        is_studio: body.is_studio,
        is_room: body.is_room,
        kitchen_area: trim_opt(body.kitchen_area.as_deref()),
        living_area: trim_opt(body.living_area.as_deref()),
        total_area: trim_opt(body.total_area.as_deref()),
        bathroom_type: trim_opt(body.bathroom_type.as_deref()),
        balcony: trim_opt(body.balcony.as_deref()),
        floor_num: body.floor_num,
        total_floors: body.total_floors,
        window_view: trim_opt(body.window_view.as_deref()),
        heating_type: trim_opt(body.heating_type.as_deref()),
        repair_state: trim_opt(body.repair_state.as_deref()),
    }
}

fn house_from_body(body: &SpecHouseWriteBody) -> SpecHouseWrite {
    SpecHouseWrite {
        floor_count: body.floor_count,
        wall_material: trim_opt(body.wall_material.as_deref()),
        house_area: trim_opt(body.house_area.as_deref()),
        land_area: trim_opt(body.land_area.as_deref()),
        legal_status: trim_opt(body.legal_status.as_deref()),
        condition: trim_opt(body.condition.as_deref()),
        heating: trim_opt(body.heating.as_deref()),
        water_supply: trim_opt(body.water_supply.as_deref()),
        sewerage: trim_opt(body.sewerage.as_deref()),
    }
}

fn commercial_from_body(body: &SpecCommercialWriteBody) -> SpecCommercialWrite {
    SpecCommercialWrite {
        purpose: trim_opt(body.purpose.as_deref()),
        total_area: trim_opt(body.total_area.as_deref()),
        floor_num: body.floor_num,
        total_floors: body.total_floors,
        condition: trim_opt(body.condition.as_deref()),
        utilities: SpecCommercialUtilitiesWrite {
            has_heating: body.utilities.has_heating,
            has_water: body.utilities.has_water,
            has_sewerage: body.utilities.has_sewerage,
            has_security: body.utilities.has_security,
        },
    }
}

fn land_from_body(body: &SpecLandWriteBody) -> SpecLandWrite {
    SpecLandWrite {
        purpose: trim_opt(body.purpose.as_deref()),
        utilities: SpecLandUtilitiesWrite {
            has_gas: body.utilities.has_gas,
            has_electricity: body.utilities.has_electricity,
            has_water_well: body.utilities.has_water_well,
            has_central_water: body.utilities.has_central_water,
            has_septic: body.utilities.has_septic,
        },
    }
}

fn is_decimal(value: &str) -> bool {
    let mut seen_dot = false;
    let mut digits = 0;
    for (idx, ch) in value.chars().enumerate() {
        match ch {
            '-' if idx == 0 => {}
            '.' if !seen_dot => seen_dot = true,
            '0'..='9' => digits += 1,
            _ => return false,
        }
    }
    digits > 0
}

fn trim_opt(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn parse_page_filter(request: &Request) -> ListingListFilter {
    let query = request.headers().get(QUERY_STRING_HEADER).unwrap_or("");
    let mut page = 1_i64;
    let mut page_size = DEFAULT_PAGE_SIZE;
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let mut parts = pair.splitn(2, '=');
        let key = parts.next().unwrap_or("");
        let value = parts.next().unwrap_or("");
        match key {
            "page" => {
                if let Ok(parsed) = value.parse() {
                    page = parsed;
                }
            }
            "page_size" => {
                if let Ok(parsed) = value.parse() {
                    page_size = parsed;
                }
            }
            _ => {}
        }
    }
    ListingListFilter {
        page,
        page_size,
        ..ListingListFilter::default()
    }
}

fn map_persist(error: PersistError) -> Response {
    match error {
        PersistError::NotFound(message) => json_error(404, &message),
        PersistError::Invalid(message) => json_error(400, &message),
        other => {
            tracing::error!("persist error: {other}");
            json_error(500, "internal error")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_write_requires_title() {
        let body = ListingWriteBody {
            title: "  ".into(),
            description: None,
            seo_description: None,
            seo_keywords: None,
            price: "10".into(),
            listing_type_id: 1,
            category_id: 1,
            sub_category_id: 1,
            is_for_sale: true,
            is_for_rent: false,
            is_bargain: false,
            is_long_term: false,
            is_visible: true,
            has_gas_heating: false,
            has_central_water: false,
            has_central_heating: false,
            has_central_canalisation: false,
            has_internet: false,
            has_parking: false,
            rooms: None,
            floor: None,
            total_area: None,
            land_area: None,
            status_label: None,
            geo: None,
            flat: None,
            house: None,
            commercial: None,
            land: None,
        };
        assert!(validate_write(&body).is_err());
    }

    #[test]
    fn is_decimal_accepts_simple_numbers() {
        assert!(is_decimal("12.50"));
        assert!(is_decimal("0"));
        assert!(!is_decimal(""));
        assert!(!is_decimal("12.5.0"));
    }
}
