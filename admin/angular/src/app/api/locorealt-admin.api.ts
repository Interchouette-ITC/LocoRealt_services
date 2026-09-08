import { Injectable, inject } from '@angular/core';
import { Observable } from 'rxjs';

import { ApiClient } from './api-client';
import {
  AdminListingItem,
  AdminUser,
  City,
  Country,
  MeResponse,
  NamedLookup,
  NamedLookupWrite,
  PageResponse,
  Region,
  SubCategory,
  TokenResponse,
} from './models';

@Injectable({ providedIn: 'root' })
export class LocorealtAdminApi {
  private readonly api = inject(ApiClient);

  login(body: { email: string; password: string }): Observable<TokenResponse> {
    return this.api.http.post<TokenResponse>(this.api.url('/v1/auth/login'), body);
  }

  logout(): Observable<void> {
    return this.api.http.post<void>(this.api.url('/v1/auth/logout'), {});
  }

  me(): Observable<MeResponse> {
    return this.api.http.get<MeResponse>(this.api.url('/v1/auth/me'));
  }

  listCategories(): Observable<NamedLookup[]> {
    return this.api.http.get<NamedLookup[]>(this.api.url('/v1/admin/categories'));
  }

  createCategory(body: NamedLookupWrite): Observable<{ id: number }> {
    return this.api.http.post<{ id: number }>(this.api.url('/v1/admin/categories'), body);
  }

  updateCategory(id: number, body: NamedLookupWrite): Observable<void> {
    return this.api.http.put<void>(this.api.url(`/v1/admin/categories/${id}`), body);
  }

  deleteCategory(id: number): Observable<void> {
    return this.api.http.delete<void>(this.api.url(`/v1/admin/categories/${id}`));
  }

  listSubCategories(categoryId?: number): Observable<SubCategory[]> {
    const suffix = categoryId !== undefined ? `?category_id=${categoryId}` : '';
    return this.api.http.get<SubCategory[]>(this.api.url(`/v1/admin/sub-categories${suffix}`));
  }

  createSubCategory(body: {
    category_id: number;
    title: string;
    sort_order?: number;
    is_visible?: boolean;
  }): Observable<{ id: number }> {
    return this.api.http.post<{ id: number }>(this.api.url('/v1/admin/sub-categories'), body);
  }

  updateSubCategory(
    id: number,
    body: {
      category_id: number;
      title: string;
      sort_order?: number;
      is_visible?: boolean;
    },
  ): Observable<void> {
    return this.api.http.put<void>(this.api.url(`/v1/admin/sub-categories/${id}`), body);
  }

  deleteSubCategory(id: number): Observable<void> {
    return this.api.http.delete<void>(this.api.url(`/v1/admin/sub-categories/${id}`));
  }

  listListingTypes(): Observable<NamedLookup[]> {
    return this.api.http.get<NamedLookup[]>(this.api.url('/v1/admin/listing-types'));
  }

  createListingType(body: NamedLookupWrite): Observable<{ id: number }> {
    return this.api.http.post<{ id: number }>(this.api.url('/v1/admin/listing-types'), body);
  }

  updateListingType(id: number, body: NamedLookupWrite): Observable<void> {
    return this.api.http.put<void>(this.api.url(`/v1/admin/listing-types/${id}`), body);
  }

  deleteListingType(id: number): Observable<void> {
    return this.api.http.delete<void>(this.api.url(`/v1/admin/listing-types/${id}`));
  }

  listListingStatuses(): Observable<NamedLookup[]> {
    return this.api.http.get<NamedLookup[]>(this.api.url('/v1/admin/listing-statuses'));
  }

  createListingStatus(body: NamedLookupWrite): Observable<{ id: number }> {
    return this.api.http.post<{ id: number }>(this.api.url('/v1/admin/listing-statuses'), body);
  }

  updateListingStatus(id: number, body: NamedLookupWrite): Observable<void> {
    return this.api.http.put<void>(this.api.url(`/v1/admin/listing-statuses/${id}`), body);
  }

  deleteListingStatus(id: number): Observable<void> {
    return this.api.http.delete<void>(this.api.url(`/v1/admin/listing-statuses/${id}`));
  }

  listCountries(): Observable<Country[]> {
    return this.api.http.get<Country[]>(this.api.url('/v1/admin/countries'));
  }

  createCountry(body: NamedLookupWrite): Observable<{ id: number }> {
    return this.api.http.post<{ id: number }>(this.api.url('/v1/admin/countries'), body);
  }

  updateCountry(id: number, body: NamedLookupWrite): Observable<void> {
    return this.api.http.put<void>(this.api.url(`/v1/admin/countries/${id}`), body);
  }

  deleteCountry(id: number): Observable<void> {
    return this.api.http.delete<void>(this.api.url(`/v1/admin/countries/${id}`));
  }

  listRegions(countryId?: number): Observable<Region[]> {
    const suffix = countryId !== undefined ? `?country_id=${countryId}` : '';
    return this.api.http.get<Region[]>(this.api.url(`/v1/admin/regions${suffix}`));
  }

  createRegion(body: {
    country_id: number;
    title: string;
    sort_order?: number;
    is_visible?: boolean;
  }): Observable<{ id: number }> {
    return this.api.http.post<{ id: number }>(this.api.url('/v1/admin/regions'), body);
  }

  updateRegion(
    id: number,
    body: {
      country_id: number;
      title: string;
      sort_order?: number;
      is_visible?: boolean;
    },
  ): Observable<void> {
    return this.api.http.put<void>(this.api.url(`/v1/admin/regions/${id}`), body);
  }

  deleteRegion(id: number): Observable<void> {
    return this.api.http.delete<void>(this.api.url(`/v1/admin/regions/${id}`));
  }

  listCities(regionId?: number): Observable<City[]> {
    const suffix = regionId !== undefined ? `?region_id=${regionId}` : '';
    return this.api.http.get<City[]>(this.api.url(`/v1/admin/cities${suffix}`));
  }

  createCity(body: {
    region_id: number;
    title: string;
    sort_order?: number;
    is_visible?: boolean;
  }): Observable<{ id: number }> {
    return this.api.http.post<{ id: number }>(this.api.url('/v1/admin/cities'), body);
  }

  updateCity(
    id: number,
    body: {
      region_id: number;
      title: string;
      sort_order?: number;
      is_visible?: boolean;
    },
  ): Observable<void> {
    return this.api.http.put<void>(this.api.url(`/v1/admin/cities/${id}`), body);
  }

  deleteCity(id: number): Observable<void> {
    return this.api.http.delete<void>(this.api.url(`/v1/admin/cities/${id}`));
  }

  listUsers(page = 1): Observable<PageResponse<AdminUser>> {
    return this.api.http.get<PageResponse<AdminUser>>(this.api.url(`/v1/admin/users?page=${page}`));
  }

  setUserRoles(id: string, roles: string[]): Observable<void> {
    return this.api.http.patch<void>(this.api.url(`/v1/admin/users/${id}`), { roles });
  }

  listListings(
    params: Record<string, string | number | boolean | undefined> = {},
  ): Observable<PageResponse<AdminListingItem>> {
    const query = new URLSearchParams();
    for (const [key, value] of Object.entries(params)) {
      if (value !== undefined && value !== '') {
        query.set(key, String(value));
      }
    }
    const suffix = query.toString() ? `?${query}` : '';
    return this.api.http.get<PageResponse<AdminListingItem>>(
      this.api.url(`/v1/admin/listings${suffix}`),
    );
  }

  patchListing(
    id: number,
    body: { is_visible?: boolean | null; listing_status_id?: number | null },
  ): Observable<void> {
    return this.api.http.patch<void>(this.api.url(`/v1/admin/listings/${id}`), body);
  }
}
