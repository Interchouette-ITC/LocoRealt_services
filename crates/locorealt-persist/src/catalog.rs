//! Public listings catalog: list and detail.

use chrono::{DateTime, Utc};
use locorealt_domain::ListingImage;
use serde::Serialize;
use sqlx::PgPool;

use crate::PersistError;

/// Default list page size.
pub const DEFAULT_PAGE_SIZE: i64 = 12;
/// Max list page size.
pub const MAX_PAGE_SIZE: i64 = 50;

/// Filters for visible published listings.
#[derive(Debug, Clone, Default)]
pub struct ListingListFilter {
    /// Category id.
    pub category_id: Option<i64>,
    /// Sub-category id.
    pub sub_category_id: Option<i64>,
    /// City id.
    pub city_id: Option<i64>,
    /// Region id.
    pub region_id: Option<i64>,
    /// Country id.
    pub country_id: Option<i64>,
    /// Sale deal filter.
    pub is_for_sale: Option<bool>,
    /// Rent deal filter.
    pub is_for_rent: Option<bool>,
    /// Title / description search (`ILIKE`).
    pub q: Option<String>,
    /// 1-based page.
    pub page: i64,
    /// Page size.
    pub page_size: i64,
}

impl ListingListFilter {
    /// Clamps `page` / `page_size` to safe bounds.
    #[must_use]
    pub const fn normalized(mut self) -> Self {
        if self.page < 1 {
            self.page = 1;
        }
        if self.page_size < 1 {
            self.page_size = DEFAULT_PAGE_SIZE;
        }
        if self.page_size > MAX_PAGE_SIZE {
            self.page_size = MAX_PAGE_SIZE;
        }
        self
    }

    /// SQL `OFFSET`.
    #[must_use]
    pub const fn offset(&self) -> i64 {
        (self.page - 1) * self.page_size
    }
}

/// Card row for listing list.
#[derive(Debug, Clone)]
pub struct ListingListItem {
    /// Listing id.
    pub id: i64,
    /// Title.
    pub title: String,
    /// Description excerpt.
    pub description: Option<String>,
    /// Price as decimal string.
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
    /// Rooms (when set on listing).
    pub rooms: Option<i32>,
    /// Total area as decimal string.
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
    /// Created timestamp.
    pub created_at: DateTime<Utc>,
}

/// Paginated list result.
#[derive(Debug, Clone)]
pub struct ListingListPage {
    /// Items on this page.
    pub items: Vec<ListingListItem>,
    /// Current page.
    pub page: i64,
    /// Page size.
    pub page_size: i64,
    /// Total matching rows.
    pub total_items: i64,
}

impl ListingListPage {
    /// Total pages (at least 1 when empty).
    #[must_use]
    pub const fn total_pages(&self) -> i64 {
        if self.total_items == 0 {
            return 1;
        }
        (self.total_items + self.page_size - 1) / self.page_size
    }
}

/// Listing geo payload.
#[derive(Debug, Clone, Serialize)]
pub struct ListingGeoDetail {
    /// Country id.
    pub country_id: Option<i64>,
    /// Region id.
    pub region_id: Option<i64>,
    /// City id.
    pub city_id: Option<i64>,
    /// Country title.
    pub country_title: Option<String>,
    /// Region title.
    pub region_title: Option<String>,
    /// City title.
    pub city_title: Option<String>,
    /// Street address.
    pub address: Option<String>,
    /// Latitude as decimal string.
    pub latitude: Option<String>,
    /// Longitude as decimal string.
    pub longitude: Option<String>,
    /// Whether the map should be shown.
    pub show_map: bool,
}

/// Flat-specific specs.
#[derive(Debug, Clone, Serialize)]
pub struct SpecFlatDetail {
    /// Rooms.
    pub rooms: Option<i32>,
    /// Studio flag.
    pub is_studio: Option<bool>,
    /// Room-only flag.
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

/// House-specific specs.
#[derive(Debug, Clone, Serialize)]
pub struct SpecHouseDetail {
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

/// Commercial utility flags.
#[derive(Debug, Clone, Serialize)]
pub struct SpecCommercialUtilities {
    /// Heating flag.
    pub has_heating: Option<bool>,
    /// Water flag.
    pub has_water: Option<bool>,
    /// Sewerage flag.
    pub has_sewerage: Option<bool>,
    /// Security flag.
    pub has_security: Option<bool>,
}

/// Commercial-specific specs.
#[derive(Debug, Clone, Serialize)]
pub struct SpecCommercialDetail {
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
    pub utilities: SpecCommercialUtilities,
}

/// Land utility flags.
#[derive(Debug, Clone, Serialize)]
pub struct SpecLandUtilities {
    /// Gas flag.
    pub has_gas: Option<bool>,
    /// Electricity flag.
    pub has_electricity: Option<bool>,
    /// Water well flag.
    pub has_water_well: Option<bool>,
    /// Central water flag.
    pub has_central_water: Option<bool>,
    /// Septic flag.
    pub has_septic: Option<bool>,
}

/// Land-plot-specific specs.
#[derive(Debug, Clone, Serialize)]
pub struct SpecLandDetail {
    /// Purpose.
    pub purpose: Option<String>,
    /// Utilities.
    pub utilities: SpecLandUtilities,
}

/// Sale / rent deal flags on a listing.
#[derive(Debug, Clone, Serialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "mirrors listing deal columns"
)]
pub struct ListingDealFlags {
    /// Sale flag.
    pub is_for_sale: bool,
    /// Rent flag.
    pub is_for_rent: bool,
    /// Bargain flag.
    pub is_bargain: bool,
    /// Long-term rent flag.
    pub is_long_term: bool,
}

/// Shared amenity flags on a listing.
#[derive(Debug, Clone, Serialize)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "mirrors listing amenity columns"
)]
pub struct ListingAmenities {
    /// Gas heating.
    pub has_gas_heating: bool,
    /// Central water.
    pub has_central_water: bool,
    /// Central heating.
    pub has_central_heating: bool,
    /// Central canalisation.
    pub has_central_canalisation: bool,
    /// Internet.
    pub has_internet: bool,
    /// Parking.
    pub has_parking: bool,
}

/// Full visible published listing detail.
#[derive(Debug, Clone, Serialize)]
pub struct ListingDetail {
    /// Listing id.
    pub id: i64,
    /// Title.
    pub title: String,
    /// Description.
    pub description: Option<String>,
    /// Price as decimal string.
    pub price: String,
    /// Deal flags.
    pub deal: ListingDealFlags,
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
    /// Listing status id.
    pub listing_status_id: i64,
    /// Listing status title.
    pub listing_status_title: String,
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
    /// Amenities.
    pub amenities: ListingAmenities,
    /// Created timestamp.
    pub created_at: DateTime<Utc>,
    /// Updated timestamp.
    pub updated_at: DateTime<Utc>,
    /// Geo (when present).
    pub geo: Option<ListingGeoDetail>,
    /// Images.
    pub images: Vec<ListingImage>,
    /// Flat specs when present.
    pub flat: Option<SpecFlatDetail>,
    /// House specs when present.
    pub house: Option<SpecHouseDetail>,
    /// Commercial specs when present.
    pub commercial: Option<SpecCommercialDetail>,
    /// Land specs when present.
    pub land: Option<SpecLandDetail>,
}

/// Lists visible published listings with filters and pagination.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_listings(
    pool: &PgPool,
    filter: ListingListFilter,
) -> Result<ListingListPage, PersistError> {
    let filter = filter.normalized();
    let total_items = count_listings(pool, &filter).await?;
    let items = fetch_listing_page(pool, &filter).await?;
    Ok(ListingListPage {
        items,
        page: filter.page,
        page_size: filter.page_size,
        total_items,
    })
}

/// Loads a visible published listing by id.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_listing_by_id(
    pool: &PgPool,
    id: i64,
) -> Result<Option<ListingDetail>, PersistError> {
    load_listing_detail(pool, id, true).await
}

/// Loads listing detail by id without visibility or status filters.
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn get_listing_detail_any(
    pool: &PgPool,
    id: i64,
) -> Result<Option<ListingDetail>, PersistError> {
    load_listing_detail(pool, id, false).await
}

async fn load_listing_detail(
    pool: &PgPool,
    id: i64,
    published_only: bool,
) -> Result<Option<ListingDetail>, PersistError> {
    let Some(header) = fetch_listing_header(pool, id, published_only).await? else {
        return Ok(None);
    };
    let geo = load_geo(pool, id).await?;
    let images = load_images(pool, id).await?;
    let flat = load_spec_flat(pool, id).await?;
    let house = load_spec_house(pool, id).await?;
    let commercial = load_spec_commercial(pool, id).await?;
    let land = load_spec_land(pool, id).await?;
    Ok(Some(
        header.into_detail(geo, images, flat, house, commercial, land),
    ))
}

async fn count_listings(pool: &PgPool, filter: &ListingListFilter) -> Result<i64, PersistError> {
    let total_items: (i64,) = sqlx::query_as(
        "SELECT COUNT(*)::bigint
         FROM listing l
         INNER JOIN listing_status ls ON ls.id = l.listing_status_id
         LEFT JOIN listing_geo g ON g.listing_id = l.id
         WHERE l.is_visible = TRUE
           AND ls.title = 'Published'
           AND ($1::bigint IS NULL OR l.category_id = $1)
           AND ($2::bigint IS NULL OR l.sub_category_id = $2)
           AND ($3::bigint IS NULL OR g.city_id = $3)
           AND ($4::bigint IS NULL OR g.region_id = $4)
           AND ($5::bigint IS NULL OR g.country_id = $5)
           AND ($6::boolean IS NULL OR l.is_for_sale = $6)
           AND ($7::boolean IS NULL OR l.is_for_rent = $7)
           AND (
             $8::text IS NULL
             OR l.title ILIKE '%' || $8 || '%'
             OR COALESCE(l.description, '') ILIKE '%' || $8 || '%'
           )",
    )
    .bind(filter.category_id)
    .bind(filter.sub_category_id)
    .bind(filter.city_id)
    .bind(filter.region_id)
    .bind(filter.country_id)
    .bind(filter.is_for_sale)
    .bind(filter.is_for_rent)
    .bind(filter.q.as_deref())
    .fetch_one(pool)
    .await?;
    Ok(total_items.0)
}

#[derive(sqlx::FromRow)]
pub(crate) struct ListingListRow {
    id: i64,
    title: String,
    description: Option<String>,
    price: String,
    is_for_sale: bool,
    is_for_rent: bool,
    category_id: i64,
    sub_category_id: i64,
    category_title: String,
    sub_category_title: String,
    listing_type_id: i32,
    listing_type_title: String,
    rooms: Option<i32>,
    total_area: Option<String>,
    city_id: Option<i64>,
    city_title: Option<String>,
    region_id: Option<i64>,
    region_title: Option<String>,
    country_id: Option<i64>,
    country_title: Option<String>,
    image_url: Option<String>,
    created_at: DateTime<Utc>,
}

async fn fetch_listing_page(
    pool: &PgPool,
    filter: &ListingListFilter,
) -> Result<Vec<ListingListItem>, PersistError> {
    let rows: Vec<ListingListRow> = sqlx::query_as(
        "SELECT l.id, l.title, l.description, l.price::text AS price,
                l.is_for_sale, l.is_for_rent,
                l.category_id, l.sub_category_id,
                c.title AS category_title, sc.title AS sub_category_title,
                l.listing_type_id, lt.title AS listing_type_title,
                l.rooms, l.total_area::text AS total_area,
                g.city_id, ci.title AS city_title,
                g.region_id, r.title AS region_title,
                g.country_id, co.title AS country_title,
                (
                    SELECT img.url FROM listing_image img
                    WHERE img.listing_id = l.id
                    ORDER BY img.sort_order ASC, img.id ASC
                    LIMIT 1
                ) AS image_url,
                l.created_at
         FROM listing l
         INNER JOIN listing_status ls ON ls.id = l.listing_status_id
         INNER JOIN category c ON c.id = l.category_id
         INNER JOIN sub_category sc ON sc.id = l.sub_category_id
         INNER JOIN listing_type lt ON lt.id = l.listing_type_id
         LEFT JOIN listing_geo g ON g.listing_id = l.id
         LEFT JOIN city ci ON ci.id = g.city_id
         LEFT JOIN region r ON r.id = g.region_id
         LEFT JOIN country co ON co.id = g.country_id
         WHERE l.is_visible = TRUE
           AND ls.title = 'Published'
           AND ($1::bigint IS NULL OR l.category_id = $1)
           AND ($2::bigint IS NULL OR l.sub_category_id = $2)
           AND ($3::bigint IS NULL OR g.city_id = $3)
           AND ($4::bigint IS NULL OR g.region_id = $4)
           AND ($5::bigint IS NULL OR g.country_id = $5)
           AND ($6::boolean IS NULL OR l.is_for_sale = $6)
           AND ($7::boolean IS NULL OR l.is_for_rent = $7)
           AND (
             $8::text IS NULL
             OR l.title ILIKE '%' || $8 || '%'
             OR COALESCE(l.description, '') ILIKE '%' || $8 || '%'
           )
         ORDER BY l.created_at DESC, l.id DESC
         LIMIT $9 OFFSET $10",
    )
    .bind(filter.category_id)
    .bind(filter.sub_category_id)
    .bind(filter.city_id)
    .bind(filter.region_id)
    .bind(filter.country_id)
    .bind(filter.is_for_sale)
    .bind(filter.is_for_rent)
    .bind(filter.q.as_deref())
    .bind(filter.page_size)
    .bind(filter.offset())
    .fetch_all(pool)
    .await?;

    Ok(rows.into_iter().map(ListingListItem::from).collect())
}

impl From<ListingListRow> for ListingListItem {
    fn from(row: ListingListRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            description: row.description,
            price: row.price,
            is_for_sale: row.is_for_sale,
            is_for_rent: row.is_for_rent,
            category_id: row.category_id,
            sub_category_id: row.sub_category_id,
            category_title: row.category_title,
            sub_category_title: row.sub_category_title,
            listing_type_id: row.listing_type_id,
            listing_type_title: row.listing_type_title,
            rooms: row.rooms,
            total_area: row.total_area,
            city_id: row.city_id,
            city_title: row.city_title,
            region_id: row.region_id,
            region_title: row.region_title,
            country_id: row.country_id,
            country_title: row.country_title,
            image_url: row
                .image_url
                .unwrap_or_else(|| "/images/no-image.png".to_owned()),
            created_at: row.created_at,
        }
    }
}

#[derive(sqlx::FromRow)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "SQL row mirrors listing boolean columns"
)]
struct ListingHeaderRow {
    id: i64,
    title: String,
    description: Option<String>,
    price: String,
    is_for_sale: bool,
    is_for_rent: bool,
    is_bargain: bool,
    is_long_term: bool,
    category_id: i64,
    sub_category_id: i64,
    category_title: String,
    sub_category_title: String,
    listing_type_id: i32,
    listing_type_title: String,
    listing_status_id: i64,
    listing_status_title: String,
    rooms: Option<i32>,
    floor: Option<i32>,
    total_area: Option<String>,
    land_area: Option<String>,
    status_label: Option<String>,
    has_gas_heating: bool,
    has_central_water: bool,
    has_central_heating: bool,
    has_central_canalisation: bool,
    has_internet: bool,
    has_parking: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl ListingHeaderRow {
    fn into_detail(
        self,
        geo: Option<ListingGeoDetail>,
        images: Vec<ListingImage>,
        flat: Option<SpecFlatDetail>,
        house: Option<SpecHouseDetail>,
        commercial: Option<SpecCommercialDetail>,
        land: Option<SpecLandDetail>,
    ) -> ListingDetail {
        ListingDetail {
            id: self.id,
            title: self.title,
            description: self.description,
            price: self.price,
            deal: ListingDealFlags {
                is_for_sale: self.is_for_sale,
                is_for_rent: self.is_for_rent,
                is_bargain: self.is_bargain,
                is_long_term: self.is_long_term,
            },
            category_id: self.category_id,
            sub_category_id: self.sub_category_id,
            category_title: self.category_title,
            sub_category_title: self.sub_category_title,
            listing_type_id: self.listing_type_id,
            listing_type_title: self.listing_type_title,
            listing_status_id: self.listing_status_id,
            listing_status_title: self.listing_status_title,
            rooms: self.rooms,
            floor: self.floor,
            total_area: self.total_area,
            land_area: self.land_area,
            status_label: self.status_label,
            amenities: ListingAmenities {
                has_gas_heating: self.has_gas_heating,
                has_central_water: self.has_central_water,
                has_central_heating: self.has_central_heating,
                has_central_canalisation: self.has_central_canalisation,
                has_internet: self.has_internet,
                has_parking: self.has_parking,
            },
            created_at: self.created_at,
            updated_at: self.updated_at,
            geo,
            images,
            flat,
            house,
            commercial,
            land,
        }
    }
}

async fn fetch_listing_header(
    pool: &PgPool,
    id: i64,
    published_only: bool,
) -> Result<Option<ListingHeaderRow>, PersistError> {
    Ok(sqlx::query_as(
        "SELECT l.id, l.title, l.description, l.price::text AS price,
                l.is_for_sale, l.is_for_rent, l.is_bargain, l.is_long_term,
                l.category_id, l.sub_category_id,
                c.title AS category_title, sc.title AS sub_category_title,
                l.listing_type_id, lt.title AS listing_type_title,
                l.listing_status_id, ls.title AS listing_status_title,
                l.rooms, l.floor,
                l.total_area::text AS total_area, l.land_area::text AS land_area,
                l.status_label,
                l.has_gas_heating, l.has_central_water, l.has_central_heating,
                l.has_central_canalisation, l.has_internet, l.has_parking,
                l.created_at, l.updated_at
         FROM listing l
         INNER JOIN listing_status ls ON ls.id = l.listing_status_id
         INNER JOIN category c ON c.id = l.category_id
         INNER JOIN sub_category sc ON sc.id = l.sub_category_id
         INNER JOIN listing_type lt ON lt.id = l.listing_type_id
         WHERE l.id = $1
           AND (
             NOT $2
             OR (l.is_visible = TRUE AND ls.title = 'Published')
           )",
    )
    .bind(id)
    .bind(published_only)
    .fetch_optional(pool)
    .await?)
}

#[derive(sqlx::FromRow)]
struct GeoRow {
    country_id: Option<i64>,
    region_id: Option<i64>,
    city_id: Option<i64>,
    country_title: Option<String>,
    region_title: Option<String>,
    city_title: Option<String>,
    address: Option<String>,
    latitude: Option<String>,
    longitude: Option<String>,
    show_map: bool,
}

async fn load_geo(
    pool: &PgPool,
    listing_id: i64,
) -> Result<Option<ListingGeoDetail>, PersistError> {
    let row: Option<GeoRow> = sqlx::query_as(
        "SELECT g.country_id, g.region_id, g.city_id,
                co.title AS country_title, r.title AS region_title, ci.title AS city_title,
                g.address, g.latitude::text AS latitude, g.longitude::text AS longitude,
                g.show_map
         FROM listing_geo g
         LEFT JOIN country co ON co.id = g.country_id
         LEFT JOIN region r ON r.id = g.region_id
         LEFT JOIN city ci ON ci.id = g.city_id
         WHERE g.listing_id = $1",
    )
    .bind(listing_id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|row| ListingGeoDetail {
        country_id: row.country_id,
        region_id: row.region_id,
        city_id: row.city_id,
        country_title: row.country_title,
        region_title: row.region_title,
        city_title: row.city_title,
        address: row.address,
        latitude: row.latitude,
        longitude: row.longitude,
        show_map: row.show_map,
    }))
}

async fn load_images(pool: &PgPool, listing_id: i64) -> Result<Vec<ListingImage>, PersistError> {
    let rows: Vec<(i64, i64, String, Option<String>, i32)> = sqlx::query_as(
        "SELECT id, listing_id, url, title, sort_order
         FROM listing_image
         WHERE listing_id = $1
         ORDER BY sort_order, id",
    )
    .bind(listing_id)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(id, listing_id, url, title, sort_order)| ListingImage {
            id,
            listing_id,
            url,
            title,
            sort_order,
        })
        .collect())
}

#[derive(sqlx::FromRow)]
struct SpecFlatRow {
    rooms: Option<i32>,
    is_studio: Option<bool>,
    is_room: Option<bool>,
    kitchen_area: Option<String>,
    living_area: Option<String>,
    total_area: Option<String>,
    bathroom_type: Option<String>,
    balcony: Option<String>,
    floor_num: Option<i32>,
    total_floors: Option<i32>,
    window_view: Option<String>,
    heating_type: Option<String>,
    repair_state: Option<String>,
}

async fn load_spec_flat(
    pool: &PgPool,
    listing_id: i64,
) -> Result<Option<SpecFlatDetail>, PersistError> {
    let row: Option<SpecFlatRow> = sqlx::query_as(
        "SELECT rooms, is_studio, is_room,
                kitchen_area::text AS kitchen_area,
                living_area::text AS living_area,
                total_area::text AS total_area,
                bathroom_type, balcony, floor_num, total_floors,
                window_view, heating_type, repair_state
         FROM spec_flat WHERE listing_id = $1",
    )
    .bind(listing_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|row| SpecFlatDetail {
        rooms: row.rooms,
        is_studio: row.is_studio,
        is_room: row.is_room,
        kitchen_area: row.kitchen_area,
        living_area: row.living_area,
        total_area: row.total_area,
        bathroom_type: row.bathroom_type,
        balcony: row.balcony,
        floor_num: row.floor_num,
        total_floors: row.total_floors,
        window_view: row.window_view,
        heating_type: row.heating_type,
        repair_state: row.repair_state,
    }))
}

#[derive(sqlx::FromRow)]
struct SpecHouseRow {
    floor_count: Option<i32>,
    wall_material: Option<String>,
    house_area: Option<String>,
    land_area: Option<String>,
    legal_status: Option<String>,
    condition: Option<String>,
    heating: Option<String>,
    water_supply: Option<String>,
    sewerage: Option<String>,
}

async fn load_spec_house(
    pool: &PgPool,
    listing_id: i64,
) -> Result<Option<SpecHouseDetail>, PersistError> {
    let row: Option<SpecHouseRow> = sqlx::query_as(
        "SELECT floor_count, wall_material,
                house_area::text AS house_area, land_area::text AS land_area,
                legal_status, condition, heating, water_supply, sewerage
         FROM spec_house WHERE listing_id = $1",
    )
    .bind(listing_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|row| SpecHouseDetail {
        floor_count: row.floor_count,
        wall_material: row.wall_material,
        house_area: row.house_area,
        land_area: row.land_area,
        legal_status: row.legal_status,
        condition: row.condition,
        heating: row.heating,
        water_supply: row.water_supply,
        sewerage: row.sewerage,
    }))
}

#[derive(sqlx::FromRow)]
struct SpecCommercialRow {
    purpose: Option<String>,
    total_area: Option<String>,
    floor_num: Option<i32>,
    total_floors: Option<i32>,
    condition: Option<String>,
    has_heating: Option<bool>,
    has_water: Option<bool>,
    has_sewerage: Option<bool>,
    has_security: Option<bool>,
}

async fn load_spec_commercial(
    pool: &PgPool,
    listing_id: i64,
) -> Result<Option<SpecCommercialDetail>, PersistError> {
    let row: Option<SpecCommercialRow> = sqlx::query_as(
        "SELECT purpose, total_area::text AS total_area, floor_num, total_floors, condition,
                has_heating, has_water, has_sewerage, has_security
         FROM spec_commercial WHERE listing_id = $1",
    )
    .bind(listing_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|row| SpecCommercialDetail {
        purpose: row.purpose,
        total_area: row.total_area,
        floor_num: row.floor_num,
        total_floors: row.total_floors,
        condition: row.condition,
        utilities: SpecCommercialUtilities {
            has_heating: row.has_heating,
            has_water: row.has_water,
            has_sewerage: row.has_sewerage,
            has_security: row.has_security,
        },
    }))
}

#[derive(sqlx::FromRow)]
struct SpecLandRow {
    purpose: Option<String>,
    has_gas: Option<bool>,
    has_electricity: Option<bool>,
    has_water_well: Option<bool>,
    has_central_water: Option<bool>,
    has_septic: Option<bool>,
}

async fn load_spec_land(
    pool: &PgPool,
    listing_id: i64,
) -> Result<Option<SpecLandDetail>, PersistError> {
    let row: Option<SpecLandRow> = sqlx::query_as(
        "SELECT purpose, has_gas, has_electricity, has_water_well,
                has_central_water, has_septic
         FROM spec_land_plot WHERE listing_id = $1",
    )
    .bind(listing_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|row| SpecLandDetail {
        purpose: row.purpose,
        utilities: SpecLandUtilities {
            has_gas: row.has_gas,
            has_electricity: row.has_electricity,
            has_water_well: row.has_water_well,
            has_central_water: row.has_central_water,
            has_septic: row.has_septic,
        },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_normalized_clamps() {
        let filter = ListingListFilter {
            page: 0,
            page_size: 999,
            ..ListingListFilter::default()
        }
        .normalized();
        assert_eq!(filter.page, 1);
        assert_eq!(filter.page_size, MAX_PAGE_SIZE);
    }

    #[test]
    fn total_pages_math() {
        let page = ListingListPage {
            items: vec![],
            page: 1,
            page_size: 12,
            total_items: 25,
        };
        assert_eq!(page.total_pages(), 3);
    }
}
