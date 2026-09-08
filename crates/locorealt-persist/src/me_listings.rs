//! Owner-scoped listing CRUD (authenticated `/v1/me/listings`).

use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::PersistError;
use crate::catalog::{
    ListingDetail, ListingListFilter, ListingListItem, ListingListPage, ListingListRow,
    SpecCommercialDetail, SpecFlatDetail, SpecHouseDetail, SpecLandDetail, get_listing_detail_any,
};

/// Geo upsert payload.
#[derive(Debug, Clone, Default)]
pub struct GeoWrite {
    /// Country id.
    pub country_id: Option<i64>,
    /// Region id.
    pub region_id: Option<i64>,
    /// City id.
    pub city_id: Option<i64>,
    /// Street address.
    pub address: Option<String>,
    /// Latitude decimal string.
    pub latitude: Option<String>,
    /// Longitude decimal string.
    pub longitude: Option<String>,
    /// Show map flag.
    pub show_map: bool,
}

/// Flat spec upsert payload.
#[derive(Debug, Clone, Default)]
pub struct SpecFlatWrite {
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

/// House spec upsert payload.
#[derive(Debug, Clone, Default)]
pub struct SpecHouseWrite {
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

/// Commercial utility flags for write.
#[derive(Debug, Clone, Default)]
pub struct SpecCommercialUtilitiesWrite {
    /// Heating flag.
    pub has_heating: Option<bool>,
    /// Water flag.
    pub has_water: Option<bool>,
    /// Sewerage flag.
    pub has_sewerage: Option<bool>,
    /// Security flag.
    pub has_security: Option<bool>,
}

/// Commercial spec upsert payload.
#[derive(Debug, Clone, Default)]
pub struct SpecCommercialWrite {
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
    pub utilities: SpecCommercialUtilitiesWrite,
}

/// Land utility flags for write.
#[derive(Debug, Clone, Default)]
pub struct SpecLandUtilitiesWrite {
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

/// Land-plot spec upsert payload.
#[derive(Debug, Clone, Default)]
pub struct SpecLandWrite {
    /// Purpose.
    pub purpose: Option<String>,
    /// Utilities.
    pub utilities: SpecLandUtilitiesWrite,
}

/// Deal flags for write.
#[derive(Debug, Clone, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "mirrors listing deal columns"
)]
pub struct DealWrite {
    /// Sale flag.
    pub is_for_sale: bool,
    /// Rent flag.
    pub is_for_rent: bool,
    /// Bargain flag.
    pub is_bargain: bool,
    /// Long-term rent flag.
    pub is_long_term: bool,
}

/// Amenity flags for write.
#[derive(Debug, Clone, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "mirrors listing amenity columns"
)]
pub struct AmenitiesWrite {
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

/// Header + nested writes for create/update.
#[derive(Debug, Clone)]
pub struct ListingWrite {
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
    /// Deal flags.
    pub deal: DealWrite,
    /// Visibility flag.
    pub is_visible: bool,
    /// Amenities.
    pub amenities: AmenitiesWrite,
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
    /// Optional geo (replace on write).
    pub geo: Option<GeoWrite>,
    /// Optional flat specs.
    pub flat: Option<SpecFlatWrite>,
    /// Optional house specs.
    pub house: Option<SpecHouseWrite>,
    /// Optional commercial specs.
    pub commercial: Option<SpecCommercialWrite>,
    /// Optional land specs.
    pub land: Option<SpecLandWrite>,
}

/// Image insert input.
#[derive(Debug, Clone)]
pub struct ImageWrite {
    /// Public URL/path.
    pub url: String,
    /// Optional caption.
    pub title: Option<String>,
}

/// Lists listings owned by `user_id` (any status).
///
/// # Errors
///
/// Returns [`PersistError::Sqlx`] on query failure.
pub async fn list_my_listings(
    pool: &PgPool,
    user_id: Uuid,
    filter: ListingListFilter,
) -> Result<ListingListPage, PersistError> {
    let filter = filter.normalized();
    let total: (i64,) =
        sqlx::query_as("SELECT COUNT(*)::bigint FROM listing l WHERE l.user_id = $1")
            .bind(user_id)
            .fetch_one(pool)
            .await?;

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
         INNER JOIN category c ON c.id = l.category_id
         INNER JOIN sub_category sc ON sc.id = l.sub_category_id
         INNER JOIN listing_type lt ON lt.id = l.listing_type_id
         LEFT JOIN listing_geo g ON g.listing_id = l.id
         LEFT JOIN city ci ON ci.id = g.city_id
         LEFT JOIN region r ON r.id = g.region_id
         LEFT JOIN country co ON co.id = g.country_id
         WHERE l.user_id = $1
         ORDER BY l.created_at DESC, l.id DESC
         LIMIT $2 OFFSET $3",
    )
    .bind(user_id)
    .bind(filter.page_size)
    .bind(filter.offset())
    .fetch_all(pool)
    .await?;

    Ok(ListingListPage {
        items: rows.into_iter().map(ListingListItem::from).collect(),
        page: filter.page,
        page_size: filter.page_size,
        total_items: total.0,
    })
}

/// Loads owned listing detail (drafts allowed).
///
/// # Errors
///
/// Returns [`PersistError`] on ownership or SQL failure.
pub async fn get_my_listing(
    pool: &PgPool,
    user_id: Uuid,
    id: i64,
) -> Result<Option<ListingDetail>, PersistError> {
    ensure_owner(pool, user_id, id).await?;
    get_listing_detail_any(pool, id).await
}

/// Creates a listing for `user_id` with status `Draft`.
///
/// # Errors
///
/// Returns [`PersistError`] on validation or SQL failure.
pub async fn create_my_listing(
    pool: &PgPool,
    user_id: Uuid,
    input: &ListingWrite,
) -> Result<i64, PersistError> {
    validate_fks(pool, input).await?;
    let draft_status_id = draft_status_id(pool).await?;
    let mut tx = pool.begin().await?;
    let id = insert_listing(&mut tx, user_id, draft_status_id, input).await?;
    write_nested(&mut tx, id, input).await?;
    tx.commit().await?;
    Ok(id)
}

/// Updates owned listing (status unchanged).
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] or SQL errors.
pub async fn update_my_listing(
    pool: &PgPool,
    user_id: Uuid,
    id: i64,
    input: &ListingWrite,
) -> Result<(), PersistError> {
    ensure_owner(pool, user_id, id).await?;
    validate_fks(pool, input).await?;
    let mut tx = pool.begin().await?;
    let result = sqlx::query(
        "UPDATE listing SET
            title = $1, description = $2, seo_description = $3, seo_keywords = $4,
            price = $5::numeric, listing_type_id = $6, category_id = $7, sub_category_id = $8,
            is_for_sale = $9, is_for_rent = $10, is_bargain = $11, is_long_term = $12,
            is_visible = $13,
            has_gas_heating = $14, has_central_water = $15, has_central_heating = $16,
            has_central_canalisation = $17, has_internet = $18, has_parking = $19,
            rooms = $20, floor = $21,
            total_area = $22::numeric, land_area = $23::numeric,
            status_label = $24, updated_at = NOW()
         WHERE id = $25 AND user_id = $26",
    )
    .bind(&input.title)
    .bind(&input.description)
    .bind(&input.seo_description)
    .bind(&input.seo_keywords)
    .bind(&input.price)
    .bind(input.listing_type_id)
    .bind(input.category_id)
    .bind(input.sub_category_id)
    .bind(input.deal.is_for_sale)
    .bind(input.deal.is_for_rent)
    .bind(input.deal.is_bargain)
    .bind(input.deal.is_long_term)
    .bind(input.is_visible)
    .bind(input.amenities.has_gas_heating)
    .bind(input.amenities.has_central_water)
    .bind(input.amenities.has_central_heating)
    .bind(input.amenities.has_central_canalisation)
    .bind(input.amenities.has_internet)
    .bind(input.amenities.has_parking)
    .bind(input.rooms)
    .bind(input.floor)
    .bind(input.total_area.as_deref())
    .bind(input.land_area.as_deref())
    .bind(&input.status_label)
    .bind(id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("listing not found".to_owned()));
    }
    write_nested(&mut tx, id, input).await?;
    tx.commit().await?;
    Ok(())
}

/// Deletes owned listing.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] when missing.
pub async fn delete_my_listing(pool: &PgPool, user_id: Uuid, id: i64) -> Result<(), PersistError> {
    ensure_owner(pool, user_id, id).await?;
    let result = sqlx::query("DELETE FROM listing WHERE id = $1 AND user_id = $2")
        .bind(id)
        .bind(user_id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("listing not found".to_owned()));
    }
    Ok(())
}

/// Duplicates owned listing (geo + specs + images) as a new `Draft`.
///
/// # Errors
///
/// Returns [`PersistError`] on missing source or SQL failure.
pub async fn duplicate_my_listing(
    pool: &PgPool,
    user_id: Uuid,
    id: i64,
) -> Result<i64, PersistError> {
    let Some(source) = get_my_listing(pool, user_id, id).await? else {
        return Err(PersistError::NotFound("listing not found".to_owned()));
    };
    let write = listing_write_from_detail(&source);
    let new_id = create_my_listing(pool, user_id, &write).await?;
    for image in &source.images {
        insert_image(
            pool,
            user_id,
            new_id,
            &ImageWrite {
                url: image.url.clone(),
                title: image.title.clone(),
            },
        )
        .await?;
    }
    Ok(new_id)
}

/// Adds an image to owned listing.
///
/// # Errors
///
/// Returns [`PersistError`] on ownership or SQL failure.
pub async fn insert_image(
    pool: &PgPool,
    user_id: Uuid,
    listing_id: i64,
    image: &ImageWrite,
) -> Result<i64, PersistError> {
    ensure_owner(pool, user_id, listing_id).await?;
    let sort: (i32,) = sqlx::query_as(
        "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM listing_image WHERE listing_id = $1",
    )
    .bind(listing_id)
    .fetch_one(pool)
    .await?;
    let row: (i64,) = sqlx::query_as(
        "INSERT INTO listing_image (listing_id, url, title, sort_order)
         VALUES ($1,$2,$3,$4) RETURNING id",
    )
    .bind(listing_id)
    .bind(&image.url)
    .bind(&image.title)
    .bind(sort.0)
    .fetch_one(pool)
    .await?;
    Ok(row.0)
}

/// Deletes an image on owned listing.
///
/// # Errors
///
/// Returns [`PersistError::NotFound`] when missing.
pub async fn delete_image(
    pool: &PgPool,
    user_id: Uuid,
    listing_id: i64,
    image_id: i64,
) -> Result<(), PersistError> {
    ensure_owner(pool, user_id, listing_id).await?;
    let result = sqlx::query("DELETE FROM listing_image WHERE id = $1 AND listing_id = $2")
        .bind(image_id)
        .bind(listing_id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(PersistError::NotFound("image not found".to_owned()));
    }
    Ok(())
}

async fn ensure_owner(pool: &PgPool, user_id: Uuid, id: i64) -> Result<(), PersistError> {
    let row: Option<(i64,)> =
        sqlx::query_as("SELECT id FROM listing WHERE id = $1 AND user_id = $2")
            .bind(id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    if row.is_none() {
        return Err(PersistError::NotFound("listing not found".to_owned()));
    }
    Ok(())
}

async fn draft_status_id(pool: &PgPool) -> Result<i64, PersistError> {
    let row: Option<(i64,)> =
        sqlx::query_as("SELECT id FROM listing_status WHERE title = 'Draft' LIMIT 1")
            .fetch_optional(pool)
            .await?;
    row.map(|r| r.0)
        .ok_or_else(|| PersistError::Invalid("Draft listing status missing".to_owned()))
}

async fn validate_fks(pool: &PgPool, input: &ListingWrite) -> Result<(), PersistError> {
    let listing_type: Option<(i32,)> = sqlx::query_as("SELECT id FROM listing_type WHERE id = $1")
        .bind(input.listing_type_id)
        .fetch_optional(pool)
        .await?;
    if listing_type.is_none() {
        return Err(PersistError::Invalid("listing_type not found".to_owned()));
    }
    let category: Option<(i64,)> = sqlx::query_as("SELECT id FROM category WHERE id = $1")
        .bind(input.category_id)
        .fetch_optional(pool)
        .await?;
    if category.is_none() {
        return Err(PersistError::Invalid("category not found".to_owned()));
    }
    let sub: Option<(i64,)> =
        sqlx::query_as("SELECT id FROM sub_category WHERE id = $1 AND category_id = $2")
            .bind(input.sub_category_id)
            .bind(input.category_id)
            .fetch_optional(pool)
            .await?;
    if sub.is_none() {
        return Err(PersistError::Invalid(
            "sub_category not found for category".to_owned(),
        ));
    }
    if let Some(geo) = &input.geo {
        validate_geo_fks(pool, geo).await?;
    }
    Ok(())
}

async fn validate_geo_fks(pool: &PgPool, geo: &GeoWrite) -> Result<(), PersistError> {
    if let Some(country_id) = geo.country_id {
        let row: Option<(i64,)> = sqlx::query_as("SELECT id FROM country WHERE id = $1")
            .bind(country_id)
            .fetch_optional(pool)
            .await?;
        if row.is_none() {
            return Err(PersistError::Invalid("country not found".to_owned()));
        }
    }
    if let Some(region_id) = geo.region_id {
        let row: Option<(i64,)> = sqlx::query_as("SELECT id FROM region WHERE id = $1")
            .bind(region_id)
            .fetch_optional(pool)
            .await?;
        if row.is_none() {
            return Err(PersistError::Invalid("region not found".to_owned()));
        }
    }
    if let Some(city_id) = geo.city_id {
        let row: Option<(i64,)> = sqlx::query_as("SELECT id FROM city WHERE id = $1")
            .bind(city_id)
            .fetch_optional(pool)
            .await?;
        if row.is_none() {
            return Err(PersistError::Invalid("city not found".to_owned()));
        }
    }
    Ok(())
}

async fn insert_listing(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    listing_status_id: i64,
    input: &ListingWrite,
) -> Result<i64, PersistError> {
    let id: (i64,) = sqlx::query_as(
        "INSERT INTO listing
            (user_id, listing_type_id, listing_status_id, category_id, sub_category_id,
             title, description, seo_description, seo_keywords, price,
             is_for_sale, is_for_rent, is_bargain, is_long_term, is_visible,
             has_gas_heating, has_central_water, has_central_heating,
             has_central_canalisation, has_internet, has_parking,
             rooms, floor, total_area, land_area, status_label)
         VALUES
            ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10::numeric,
             $11,$12,$13,$14,$15,$16,$17,$18,$19,$20,$21,
             $22,$23,$24::numeric,$25::numeric,$26)
         RETURNING id",
    )
    .bind(user_id)
    .bind(input.listing_type_id)
    .bind(listing_status_id)
    .bind(input.category_id)
    .bind(input.sub_category_id)
    .bind(&input.title)
    .bind(&input.description)
    .bind(&input.seo_description)
    .bind(&input.seo_keywords)
    .bind(&input.price)
    .bind(input.deal.is_for_sale)
    .bind(input.deal.is_for_rent)
    .bind(input.deal.is_bargain)
    .bind(input.deal.is_long_term)
    .bind(input.is_visible)
    .bind(input.amenities.has_gas_heating)
    .bind(input.amenities.has_central_water)
    .bind(input.amenities.has_central_heating)
    .bind(input.amenities.has_central_canalisation)
    .bind(input.amenities.has_internet)
    .bind(input.amenities.has_parking)
    .bind(input.rooms)
    .bind(input.floor)
    .bind(input.total_area.as_deref())
    .bind(input.land_area.as_deref())
    .bind(&input.status_label)
    .fetch_one(&mut **tx)
    .await?;
    Ok(id.0)
}

async fn write_nested(
    tx: &mut Transaction<'_, Postgres>,
    listing_id: i64,
    input: &ListingWrite,
) -> Result<(), PersistError> {
    replace_geo(tx, listing_id, input.geo.as_ref()).await?;
    replace_spec_flat(tx, listing_id, input.flat.as_ref()).await?;
    replace_spec_house(tx, listing_id, input.house.as_ref()).await?;
    replace_spec_commercial(tx, listing_id, input.commercial.as_ref()).await?;
    replace_spec_land(tx, listing_id, input.land.as_ref()).await?;
    Ok(())
}

async fn replace_geo(
    tx: &mut Transaction<'_, Postgres>,
    listing_id: i64,
    geo: Option<&GeoWrite>,
) -> Result<(), PersistError> {
    sqlx::query("DELETE FROM listing_geo WHERE listing_id = $1")
        .bind(listing_id)
        .execute(&mut **tx)
        .await?;
    let Some(geo) = geo else {
        return Ok(());
    };
    sqlx::query(
        "INSERT INTO listing_geo
            (listing_id, country_id, region_id, city_id, address,
             latitude, longitude, show_map, updated_at)
         VALUES ($1,$2,$3,$4,$5,$6::numeric,$7::numeric,$8,NOW())",
    )
    .bind(listing_id)
    .bind(geo.country_id)
    .bind(geo.region_id)
    .bind(geo.city_id)
    .bind(&geo.address)
    .bind(geo.latitude.as_deref())
    .bind(geo.longitude.as_deref())
    .bind(geo.show_map)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn replace_spec_flat(
    tx: &mut Transaction<'_, Postgres>,
    listing_id: i64,
    flat: Option<&SpecFlatWrite>,
) -> Result<(), PersistError> {
    sqlx::query("DELETE FROM spec_flat WHERE listing_id = $1")
        .bind(listing_id)
        .execute(&mut **tx)
        .await?;
    let Some(flat) = flat else {
        return Ok(());
    };
    sqlx::query(
        "INSERT INTO spec_flat
            (listing_id, rooms, is_studio, is_room, kitchen_area, living_area, total_area,
             bathroom_type, balcony, floor_num, total_floors, window_view, heating_type, repair_state)
         VALUES
            ($1,$2,$3,$4,$5::numeric,$6::numeric,$7::numeric,$8,$9,$10,$11,$12,$13,$14)",
    )
    .bind(listing_id)
    .bind(flat.rooms)
    .bind(flat.is_studio)
    .bind(flat.is_room)
    .bind(flat.kitchen_area.as_deref())
    .bind(flat.living_area.as_deref())
    .bind(flat.total_area.as_deref())
    .bind(&flat.bathroom_type)
    .bind(&flat.balcony)
    .bind(flat.floor_num)
    .bind(flat.total_floors)
    .bind(&flat.window_view)
    .bind(&flat.heating_type)
    .bind(&flat.repair_state)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn replace_spec_house(
    tx: &mut Transaction<'_, Postgres>,
    listing_id: i64,
    house: Option<&SpecHouseWrite>,
) -> Result<(), PersistError> {
    sqlx::query("DELETE FROM spec_house WHERE listing_id = $1")
        .bind(listing_id)
        .execute(&mut **tx)
        .await?;
    let Some(house) = house else {
        return Ok(());
    };
    sqlx::query(
        "INSERT INTO spec_house
            (listing_id, floor_count, wall_material, house_area, land_area,
             legal_status, condition, heating, water_supply, sewerage)
         VALUES ($1,$2,$3,$4::numeric,$5::numeric,$6,$7,$8,$9,$10)",
    )
    .bind(listing_id)
    .bind(house.floor_count)
    .bind(&house.wall_material)
    .bind(house.house_area.as_deref())
    .bind(house.land_area.as_deref())
    .bind(&house.legal_status)
    .bind(&house.condition)
    .bind(&house.heating)
    .bind(&house.water_supply)
    .bind(&house.sewerage)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn replace_spec_commercial(
    tx: &mut Transaction<'_, Postgres>,
    listing_id: i64,
    commercial: Option<&SpecCommercialWrite>,
) -> Result<(), PersistError> {
    sqlx::query("DELETE FROM spec_commercial WHERE listing_id = $1")
        .bind(listing_id)
        .execute(&mut **tx)
        .await?;
    let Some(commercial) = commercial else {
        return Ok(());
    };
    sqlx::query(
        "INSERT INTO spec_commercial
            (listing_id, purpose, total_area, floor_num, total_floors, condition,
             has_heating, has_water, has_sewerage, has_security)
         VALUES ($1,$2,$3::numeric,$4,$5,$6,$7,$8,$9,$10)",
    )
    .bind(listing_id)
    .bind(&commercial.purpose)
    .bind(commercial.total_area.as_deref())
    .bind(commercial.floor_num)
    .bind(commercial.total_floors)
    .bind(&commercial.condition)
    .bind(commercial.utilities.has_heating)
    .bind(commercial.utilities.has_water)
    .bind(commercial.utilities.has_sewerage)
    .bind(commercial.utilities.has_security)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn replace_spec_land(
    tx: &mut Transaction<'_, Postgres>,
    listing_id: i64,
    land: Option<&SpecLandWrite>,
) -> Result<(), PersistError> {
    sqlx::query("DELETE FROM spec_land_plot WHERE listing_id = $1")
        .bind(listing_id)
        .execute(&mut **tx)
        .await?;
    let Some(land) = land else {
        return Ok(());
    };
    sqlx::query(
        "INSERT INTO spec_land_plot
            (listing_id, purpose, has_gas, has_electricity, has_water_well,
             has_central_water, has_septic)
         VALUES ($1,$2,$3,$4,$5,$6,$7)",
    )
    .bind(listing_id)
    .bind(&land.purpose)
    .bind(land.utilities.has_gas)
    .bind(land.utilities.has_electricity)
    .bind(land.utilities.has_water_well)
    .bind(land.utilities.has_central_water)
    .bind(land.utilities.has_septic)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

fn listing_write_from_detail(source: &ListingDetail) -> ListingWrite {
    ListingWrite {
        title: format!("{} (copy)", source.title),
        description: source.description.clone(),
        seo_description: None,
        seo_keywords: None,
        price: source.price.clone(),
        listing_type_id: source.listing_type_id,
        category_id: source.category_id,
        sub_category_id: source.sub_category_id,
        deal: DealWrite {
            is_for_sale: source.deal.is_for_sale,
            is_for_rent: source.deal.is_for_rent,
            is_bargain: source.deal.is_bargain,
            is_long_term: source.deal.is_long_term,
        },
        is_visible: false,
        amenities: AmenitiesWrite {
            has_gas_heating: source.amenities.has_gas_heating,
            has_central_water: source.amenities.has_central_water,
            has_central_heating: source.amenities.has_central_heating,
            has_central_canalisation: source.amenities.has_central_canalisation,
            has_internet: source.amenities.has_internet,
            has_parking: source.amenities.has_parking,
        },
        rooms: source.rooms,
        floor: source.floor,
        total_area: source.total_area.clone(),
        land_area: source.land_area.clone(),
        status_label: source.status_label.clone(),
        geo: source.geo.as_ref().map(|g| GeoWrite {
            country_id: g.country_id,
            region_id: g.region_id,
            city_id: g.city_id,
            address: g.address.clone(),
            latitude: g.latitude.clone(),
            longitude: g.longitude.clone(),
            show_map: g.show_map,
        }),
        flat: source.flat.as_ref().map(flat_write_from_detail),
        house: source.house.as_ref().map(house_write_from_detail),
        commercial: source.commercial.as_ref().map(commercial_write_from_detail),
        land: source.land.as_ref().map(land_write_from_detail),
    }
}

fn flat_write_from_detail(flat: &SpecFlatDetail) -> SpecFlatWrite {
    SpecFlatWrite {
        rooms: flat.rooms,
        is_studio: flat.is_studio,
        is_room: flat.is_room,
        kitchen_area: flat.kitchen_area.clone(),
        living_area: flat.living_area.clone(),
        total_area: flat.total_area.clone(),
        bathroom_type: flat.bathroom_type.clone(),
        balcony: flat.balcony.clone(),
        floor_num: flat.floor_num,
        total_floors: flat.total_floors,
        window_view: flat.window_view.clone(),
        heating_type: flat.heating_type.clone(),
        repair_state: flat.repair_state.clone(),
    }
}

fn house_write_from_detail(house: &SpecHouseDetail) -> SpecHouseWrite {
    SpecHouseWrite {
        floor_count: house.floor_count,
        wall_material: house.wall_material.clone(),
        house_area: house.house_area.clone(),
        land_area: house.land_area.clone(),
        legal_status: house.legal_status.clone(),
        condition: house.condition.clone(),
        heating: house.heating.clone(),
        water_supply: house.water_supply.clone(),
        sewerage: house.sewerage.clone(),
    }
}

fn commercial_write_from_detail(commercial: &SpecCommercialDetail) -> SpecCommercialWrite {
    SpecCommercialWrite {
        purpose: commercial.purpose.clone(),
        total_area: commercial.total_area.clone(),
        floor_num: commercial.floor_num,
        total_floors: commercial.total_floors,
        condition: commercial.condition.clone(),
        utilities: SpecCommercialUtilitiesWrite {
            has_heating: commercial.utilities.has_heating,
            has_water: commercial.utilities.has_water,
            has_sewerage: commercial.utilities.has_sewerage,
            has_security: commercial.utilities.has_security,
        },
    }
}

fn land_write_from_detail(land: &SpecLandDetail) -> SpecLandWrite {
    SpecLandWrite {
        purpose: land.purpose.clone(),
        utilities: SpecLandUtilitiesWrite {
            has_gas: land.utilities.has_gas,
            has_electricity: land.utilities.has_electricity,
            has_water_well: land.utilities.has_water_well,
            has_central_water: land.utilities.has_central_water,
            has_septic: land.utilities.has_septic,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listing_write_from_detail_marks_copy() {
        let detail = ListingDetail {
            id: 1,
            title: "Flat".into(),
            description: None,
            price: "100".into(),
            deal: crate::catalog::ListingDealFlags {
                is_for_sale: true,
                is_for_rent: false,
                is_bargain: false,
                is_long_term: false,
            },
            category_id: 1,
            sub_category_id: 1,
            category_title: "Residential".into(),
            sub_category_title: "Flat".into(),
            listing_type_id: 1,
            listing_type_title: "Sale".into(),
            listing_status_id: 1,
            listing_status_title: "Published".into(),
            rooms: Some(2),
            floor: None,
            total_area: Some("50".into()),
            land_area: None,
            status_label: None,
            amenities: crate::catalog::ListingAmenities {
                has_gas_heating: false,
                has_central_water: false,
                has_central_heating: false,
                has_central_canalisation: false,
                has_internet: false,
                has_parking: false,
            },
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            geo: None,
            images: vec![],
            flat: None,
            house: None,
            commercial: None,
            land: None,
        };
        let write = listing_write_from_detail(&detail);
        assert_eq!(write.title, "Flat (copy)");
        assert!(!write.is_visible);
    }
}
