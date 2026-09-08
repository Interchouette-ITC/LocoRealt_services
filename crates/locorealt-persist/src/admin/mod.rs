//! Admin persistence: lookup CRUD, users, listing moderation.

mod geo;
mod listings;
mod lookups;
mod users;

pub use geo::{
    CityWrite, RegionWrite, create_city, create_country, create_region, delete_city,
    delete_country, delete_region, get_city, get_country, get_region, list_cities, list_countries,
    list_regions, update_city, update_country, update_region,
};
pub use listings::{
    AdminListingFilter, AdminListingItem, AdminListingPage, AdminListingPatch, list_admin_listings,
    patch_admin_listing,
};
pub use lookups::{
    NamedLookupWrite, SubCategoryWrite, create_category, create_listing_status,
    create_listing_type, create_sub_category, delete_category, delete_listing_status,
    delete_listing_type, delete_sub_category, get_category, get_listing_status, get_listing_type,
    get_sub_category, list_categories, list_listing_statuses, list_listing_types,
    list_sub_categories, update_category, update_listing_status, update_listing_type,
    update_sub_category,
};
pub use users::{AdminUser, AdminUserPage, get_user, list_users, replace_user_roles};

use crate::PersistError;

fn map_unique(error: sqlx::Error) -> PersistError {
    if matches!(
        &error,
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505")
    ) {
        PersistError::Invalid("unique constraint violated".to_owned())
    } else if matches!(
        &error,
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23503")
    ) {
        PersistError::Invalid("foreign key constraint violated".to_owned())
    } else {
        PersistError::Sqlx(error)
    }
}

fn map_fk_delete(error: sqlx::Error, message: &str) -> PersistError {
    if matches!(
        &error,
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23503")
    ) {
        PersistError::Invalid(message.to_owned())
    } else {
        PersistError::Sqlx(error)
    }
}
