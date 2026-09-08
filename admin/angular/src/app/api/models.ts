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

export interface NamedLookup {
  id: number;
  title: string;
  sort_order: number;
  is_visible: boolean;
}

export interface SubCategory {
  id: number;
  category_id: number;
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

export interface AdminUser {
  id: string;
  email: string;
  first_name: string;
  last_name: string;
  phone: string;
  roles: string[];
  email_confirmed: boolean;
}

export interface PageResponse<T> {
  items: T[];
  page: number;
  page_size: number;
  total_items: number;
  total_pages: number;
}

export interface AdminListingItem {
  id: number;
  title: string;
  user_id: string | null;
  is_visible: boolean;
  listing_status_id: number;
  listing_status_title: string;
  category_id: number;
  category_title: string;
  price: string;
  created_at: string;
}

export interface NamedLookupWrite {
  title: string;
  sort_order?: number;
  is_visible?: boolean;
}
