//! Admin route name constants and registration.

use serenade_http::{Method, Route, RouteCollection};

/// Categories list.
pub const CATEGORIES_LIST: &str = "admin_categories_list";
/// Categories create.
pub const CATEGORIES_CREATE: &str = "admin_categories_create";
/// Category get.
pub const CATEGORY_GET: &str = "admin_category_get";
/// Category update.
pub const CATEGORY_UPDATE: &str = "admin_category_update";
/// Category delete.
pub const CATEGORY_DELETE: &str = "admin_category_delete";

/// Sub-categories list.
pub const SUB_CATEGORIES_LIST: &str = "admin_sub_categories_list";
/// Sub-categories create.
pub const SUB_CATEGORIES_CREATE: &str = "admin_sub_categories_create";
/// Sub-category get.
pub const SUB_CATEGORY_GET: &str = "admin_sub_category_get";
/// Sub-category update.
pub const SUB_CATEGORY_UPDATE: &str = "admin_sub_category_update";
/// Sub-category delete.
pub const SUB_CATEGORY_DELETE: &str = "admin_sub_category_delete";

/// Countries list.
pub const COUNTRIES_LIST: &str = "admin_countries_list";
/// Countries create.
pub const COUNTRIES_CREATE: &str = "admin_countries_create";
/// Country get.
pub const COUNTRY_GET: &str = "admin_country_get";
/// Country update.
pub const COUNTRY_UPDATE: &str = "admin_country_update";
/// Country delete.
pub const COUNTRY_DELETE: &str = "admin_country_delete";

/// Regions list.
pub const REGIONS_LIST: &str = "admin_regions_list";
/// Regions create.
pub const REGIONS_CREATE: &str = "admin_regions_create";
/// Region get.
pub const REGION_GET: &str = "admin_region_get";
/// Region update.
pub const REGION_UPDATE: &str = "admin_region_update";
/// Region delete.
pub const REGION_DELETE: &str = "admin_region_delete";

/// Cities list.
pub const CITIES_LIST: &str = "admin_cities_list";
/// Cities create.
pub const CITIES_CREATE: &str = "admin_cities_create";
/// City get.
pub const CITY_GET: &str = "admin_city_get";
/// City update.
pub const CITY_UPDATE: &str = "admin_city_update";
/// City delete.
pub const CITY_DELETE: &str = "admin_city_delete";

/// Listing types list.
pub const LISTING_TYPES_LIST: &str = "admin_listing_types_list";
/// Listing types create.
pub const LISTING_TYPES_CREATE: &str = "admin_listing_types_create";
/// Listing type get.
pub const LISTING_TYPE_GET: &str = "admin_listing_type_get";
/// Listing type update.
pub const LISTING_TYPE_UPDATE: &str = "admin_listing_type_update";
/// Listing type delete.
pub const LISTING_TYPE_DELETE: &str = "admin_listing_type_delete";

/// Listing statuses list.
pub const LISTING_STATUSES_LIST: &str = "admin_listing_statuses_list";
/// Listing statuses create.
pub const LISTING_STATUSES_CREATE: &str = "admin_listing_statuses_create";
/// Listing status get.
pub const LISTING_STATUS_GET: &str = "admin_listing_status_get";
/// Listing status update.
pub const LISTING_STATUS_UPDATE: &str = "admin_listing_status_update";
/// Listing status delete.
pub const LISTING_STATUS_DELETE: &str = "admin_listing_status_delete";

/// Users list.
pub const USERS_LIST: &str = "admin_users_list";
/// User get.
pub const USER_GET: &str = "admin_user_get";
/// User patch (roles).
pub const USER_PATCH: &str = "admin_user_patch";

/// Listings moderation list.
pub const LISTINGS_LIST: &str = "admin_listings_list";
/// Listing moderation patch.
pub const LISTING_PATCH: &str = "admin_listing_patch";

const ROUTES: &[(&str, &str, Method)] = &[
    (CATEGORIES_LIST, "/v1/admin/categories", Method::Get),
    (CATEGORIES_CREATE, "/v1/admin/categories", Method::Post),
    (CATEGORY_GET, "/v1/admin/categories/{id}", Method::Get),
    (CATEGORY_UPDATE, "/v1/admin/categories/{id}", Method::Put),
    (CATEGORY_DELETE, "/v1/admin/categories/{id}", Method::Delete),
    (SUB_CATEGORIES_LIST, "/v1/admin/sub-categories", Method::Get),
    (
        SUB_CATEGORIES_CREATE,
        "/v1/admin/sub-categories",
        Method::Post,
    ),
    (
        SUB_CATEGORY_GET,
        "/v1/admin/sub-categories/{id}",
        Method::Get,
    ),
    (
        SUB_CATEGORY_UPDATE,
        "/v1/admin/sub-categories/{id}",
        Method::Put,
    ),
    (
        SUB_CATEGORY_DELETE,
        "/v1/admin/sub-categories/{id}",
        Method::Delete,
    ),
    (COUNTRIES_LIST, "/v1/admin/countries", Method::Get),
    (COUNTRIES_CREATE, "/v1/admin/countries", Method::Post),
    (COUNTRY_GET, "/v1/admin/countries/{id}", Method::Get),
    (COUNTRY_UPDATE, "/v1/admin/countries/{id}", Method::Put),
    (COUNTRY_DELETE, "/v1/admin/countries/{id}", Method::Delete),
    (REGIONS_LIST, "/v1/admin/regions", Method::Get),
    (REGIONS_CREATE, "/v1/admin/regions", Method::Post),
    (REGION_GET, "/v1/admin/regions/{id}", Method::Get),
    (REGION_UPDATE, "/v1/admin/regions/{id}", Method::Put),
    (REGION_DELETE, "/v1/admin/regions/{id}", Method::Delete),
    (CITIES_LIST, "/v1/admin/cities", Method::Get),
    (CITIES_CREATE, "/v1/admin/cities", Method::Post),
    (CITY_GET, "/v1/admin/cities/{id}", Method::Get),
    (CITY_UPDATE, "/v1/admin/cities/{id}", Method::Put),
    (CITY_DELETE, "/v1/admin/cities/{id}", Method::Delete),
    (LISTING_TYPES_LIST, "/v1/admin/listing-types", Method::Get),
    (
        LISTING_TYPES_CREATE,
        "/v1/admin/listing-types",
        Method::Post,
    ),
    (
        LISTING_TYPE_GET,
        "/v1/admin/listing-types/{id}",
        Method::Get,
    ),
    (
        LISTING_TYPE_UPDATE,
        "/v1/admin/listing-types/{id}",
        Method::Put,
    ),
    (
        LISTING_TYPE_DELETE,
        "/v1/admin/listing-types/{id}",
        Method::Delete,
    ),
    (
        LISTING_STATUSES_LIST,
        "/v1/admin/listing-statuses",
        Method::Get,
    ),
    (
        LISTING_STATUSES_CREATE,
        "/v1/admin/listing-statuses",
        Method::Post,
    ),
    (
        LISTING_STATUS_GET,
        "/v1/admin/listing-statuses/{id}",
        Method::Get,
    ),
    (
        LISTING_STATUS_UPDATE,
        "/v1/admin/listing-statuses/{id}",
        Method::Put,
    ),
    (
        LISTING_STATUS_DELETE,
        "/v1/admin/listing-statuses/{id}",
        Method::Delete,
    ),
    (USERS_LIST, "/v1/admin/users", Method::Get),
    (USER_GET, "/v1/admin/users/{id}", Method::Get),
    (USER_PATCH, "/v1/admin/users/{id}", Method::Patch),
    (LISTINGS_LIST, "/v1/admin/listings", Method::Get),
    (LISTING_PATCH, "/v1/admin/listings/{id}", Method::Patch),
];

/// Registers all `/v1/admin/*` routes.
pub fn register_routes(collection: &mut RouteCollection) {
    for &(name, path, method) in ROUTES {
        collection
            .add(Route::with_method(name, path, method))
            .unwrap_or_else(|error| panic!("failed to register route {name}: {error}"));
    }
}
