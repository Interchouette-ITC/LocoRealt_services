export interface ListingListItem {
  id: number;
  title: string;
  description: string | null;
  price: string;
  is_for_sale: boolean;
  is_for_rent: boolean;
  category_id: number;
  sub_category_id: number;
  category_title: string;
  sub_category_title: string;
  listing_type_id: number;
  listing_type_title: string;
  rooms: number | null;
  total_area: string | null;
  city_id: number | null;
  city_title: string | null;
  region_id: number | null;
  region_title: string | null;
  country_id: number | null;
  country_title: string | null;
  image_url: string;
  created_at: string;
}

export interface ListingListResponse {
  items: ListingListItem[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

export interface ListingDealFlags {
  is_for_sale: boolean;
  is_for_rent: boolean;
  is_bargain: boolean;
  is_long_term: boolean;
}

export interface ListingAmenities {
  has_gas_heating: boolean;
  has_central_water: boolean;
  has_central_heating: boolean;
  has_central_canalisation: boolean;
  has_internet: boolean;
  has_parking: boolean;
}

export interface ListingImage {
  id: number;
  url: string;
  title: string | null;
}

export interface ListingGeoDetail {
  country_id: number | null;
  region_id: number | null;
  city_id: number | null;
  country_title: string | null;
  region_title: string | null;
  city_title: string | null;
  address: string | null;
  latitude: string | null;
  longitude: string | null;
  show_map: boolean;
}

export interface ListingDetail {
  id: number;
  title: string;
  description: string | null;
  price: string;
  deal: ListingDealFlags;
  category_id: number;
  sub_category_id: number;
  category_title: string;
  sub_category_title: string;
  listing_type_id: number;
  listing_type_title: string;
  listing_status_id: number;
  listing_status_title: string;
  rooms: number | null;
  floor: number | null;
  total_area: string | null;
  land_area: string | null;
  status_label: string | null;
  amenities: ListingAmenities;
  created_at: string;
  updated_at: string;
  geo: ListingGeoDetail | null;
  images: ListingImage[];
  flat: Record<string, unknown> | null;
  house: Record<string, unknown> | null;
  commercial: Record<string, unknown> | null;
  land: Record<string, unknown> | null;
}

export interface SubCategoryLookup {
  id: number;
  category_id: number;
  title: string;
  sort_order: number;
  is_visible: boolean;
}

export interface CategoryLookup {
  id: number;
  title: string;
  sort_order: number;
  sub_categories: SubCategoryLookup[];
}

export interface NamedLookup {
  id: number;
  title: string;
  sort_order: number;
  is_visible: boolean;
}

export interface Country {
  id: number;
  title: string;
  sort_order: number;
  is_visible: boolean;
}

export interface Region {
  id: number;
  country_id: number;
  title: string;
  sort_order: number;
  is_visible: boolean;
}

export interface City {
  id: number;
  region_id: number;
  title: string;
  sort_order: number;
  is_visible: boolean;
}

export interface Lookups {
  categories: CategoryLookup[];
  listing_types: NamedLookup[];
  listing_statuses: NamedLookup[];
  countries: Country[];
}

export interface TokenResponse {
  token: string;
  token_type: string;
  expires_at: string;
}

export interface MeResponse {
  id: string;
  email: string;
  first_name: string;
  last_name: string;
  phone: string;
  roles: string[];
}

export interface GeoWriteBody {
  country_id?: number | null;
  region_id?: number | null;
  city_id?: number | null;
  address?: string | null;
  latitude?: string | null;
  longitude?: string | null;
  show_map?: boolean;
}

export interface ListingWriteBody {
  title: string;
  description?: string | null;
  seo_description?: string | null;
  seo_keywords?: string | null;
  price: string;
  listing_type_id: number;
  category_id: number;
  sub_category_id: number;
  is_for_sale?: boolean;
  is_for_rent?: boolean;
  is_bargain?: boolean;
  is_long_term?: boolean;
  is_visible?: boolean;
  has_gas_heating?: boolean;
  has_central_water?: boolean;
  has_central_heating?: boolean;
  has_central_canalisation?: boolean;
  has_internet?: boolean;
  has_parking?: boolean;
  rooms?: number | null;
  floor?: number | null;
  total_area?: string | null;
  land_area?: string | null;
  status_label?: string | null;
  geo?: GeoWriteBody | null;
}

export interface IdResponse {
  id: number;
}
