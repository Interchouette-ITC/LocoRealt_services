import { Injectable, inject } from '@angular/core';
import { Observable } from 'rxjs';

import { ApiClient } from './api-client';
import {
  City,
  IdResponse,
  ListingDetail,
  ListingListResponse,
  ListingWriteBody,
  Lookups,
  MeResponse,
  Region,
  TokenResponse,
} from './models';

@Injectable({ providedIn: 'root' })
export class LocorealtApi {
  private readonly api = inject(ApiClient);

  listListings(
    params: Record<string, string | number | boolean | undefined> = {},
  ): Observable<ListingListResponse> {
    const query = new URLSearchParams();
    for (const [key, value] of Object.entries(params)) {
      if (value !== undefined && value !== '') {
        query.set(key, String(value));
      }
    }
    const suffix = query.toString() ? `?${query}` : '';
    return this.api.http.get<ListingListResponse>(this.api.url(`/v1/listings${suffix}`));
  }

  getListing(id: number): Observable<ListingDetail> {
    return this.api.http.get<ListingDetail>(this.api.url(`/v1/listings/${id}`));
  }

  lookups(): Observable<Lookups> {
    return this.api.http.get<Lookups>(this.api.url('/v1/lookups'));
  }

  regions(countryId?: number): Observable<Region[]> {
    const suffix = countryId !== undefined ? `?country_id=${countryId}` : '';
    return this.api.http.get<Region[]>(this.api.url(`/v1/geo/regions${suffix}`));
  }

  cities(regionId?: number): Observable<City[]> {
    const suffix = regionId !== undefined ? `?region_id=${regionId}` : '';
    return this.api.http.get<City[]>(this.api.url(`/v1/geo/cities${suffix}`));
  }

  register(body: {
    email: string;
    password: string;
    first_name: string;
    last_name: string;
    phone?: string;
  }): Observable<TokenResponse> {
    return this.api.http.post<TokenResponse>(this.api.url('/v1/auth/register'), body);
  }

  login(body: { email: string; password: string }): Observable<TokenResponse> {
    return this.api.http.post<TokenResponse>(this.api.url('/v1/auth/login'), body);
  }

  logout(): Observable<void> {
    return this.api.http.post<void>(this.api.url('/v1/auth/logout'), {});
  }

  me(): Observable<MeResponse> {
    return this.api.http.get<MeResponse>(this.api.url('/v1/auth/me'));
  }

  listMyListings(page = 1, pageSize = 24): Observable<ListingListResponse> {
    return this.api.http.get<ListingListResponse>(
      this.api.url(`/v1/me/listings?page=${page}&page_size=${pageSize}`),
    );
  }

  getMyListing(id: number): Observable<ListingDetail> {
    return this.api.http.get<ListingDetail>(this.api.url(`/v1/me/listings/${id}`));
  }

  createMyListing(body: ListingWriteBody): Observable<IdResponse> {
    return this.api.http.post<IdResponse>(this.api.url('/v1/me/listings'), body);
  }

  updateMyListing(id: number, body: ListingWriteBody): Observable<void> {
    return this.api.http.put<void>(this.api.url(`/v1/me/listings/${id}`), body);
  }

  deleteMyListing(id: number): Observable<void> {
    return this.api.http.delete<void>(this.api.url(`/v1/me/listings/${id}`));
  }

  duplicateMyListing(id: number): Observable<IdResponse> {
    return this.api.http.post<IdResponse>(this.api.url(`/v1/me/listings/${id}/duplicate`), {});
  }

  addMyListingImage(id: number, body: { url: string; title?: string }): Observable<IdResponse> {
    return this.api.http.post<IdResponse>(this.api.url(`/v1/me/listings/${id}/images`), body);
  }

  deleteMyListingImage(id: number, imageId: number): Observable<void> {
    return this.api.http.delete<void>(this.api.url(`/v1/me/listings/${id}/images/${imageId}`));
  }
}
