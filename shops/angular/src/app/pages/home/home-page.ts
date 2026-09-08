import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { RouterLink } from '@angular/router';

import { LocorealtApi } from '../../api/locorealt.api';
import { City, ListingListItem, Lookups, Region, SubCategoryLookup } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'lr-home-page',
  imports: [FormsModule, RouterLink],
  template: `
    <div class="d-flex justify-content-between align-items-center mb-4 flex-wrap gap-2">
      <h1 class="h3 mb-0">{{ i18n.t('catalogTitle') }}</h1>
      <div class="text-muted">{{ i18n.t('catalogFound', { n: totalItems() }) }}</div>
    </div>

    <div class="row g-4">
      <div class="col-lg-3 col-md-4">
        <div class="p-3 bg-white border rounded-4 shadow-sm">
          <form class="listing-filters sticky" (ngSubmit)="load(1)">
            <div class="mb-3">
              <label class="form-label" for="query">{{ i18n.t('filterSearch') }}</label>
              <input id="query" class="form-control" [(ngModel)]="q" name="q" />
            </div>
            <div class="mb-3">
              <label class="form-label" for="category">{{ i18n.t('filterCategory') }}</label>
              <select
                id="category"
                class="form-select"
                [(ngModel)]="categoryId"
                name="category"
                (ngModelChange)="onCategoryChange()"
              >
                <option [ngValue]="undefined">{{ i18n.t('filterAllCategories') }}</option>
                @for (item of lookups()?.categories ?? []; track item.id) {
                  <option [ngValue]="item.id">{{ item.title }}</option>
                }
              </select>
            </div>
            <div class="mb-3">
              <label class="form-label" for="sub">{{ i18n.t('filterSubCategory') }}</label>
              <select id="sub" class="form-select" [(ngModel)]="subCategoryId" name="sub">
                <option [ngValue]="undefined">{{ i18n.t('filterAllSubCategories') }}</option>
                @for (item of subCategories(); track item.id) {
                  <option [ngValue]="item.id">{{ item.title }}</option>
                }
              </select>
            </div>
            <div class="mb-3">
              <label class="form-label" for="deal">{{ i18n.t('filterDeal') }}</label>
              <select id="deal" class="form-select" [(ngModel)]="deal" name="deal">
                <option value="">{{ i18n.t('filterDealAny') }}</option>
                <option value="sale">{{ i18n.t('filterDealSale') }}</option>
                <option value="rent">{{ i18n.t('filterDealRent') }}</option>
              </select>
            </div>
            <div class="mb-3">
              <label class="form-label" for="country">{{ i18n.t('filterCountry') }}</label>
              <select
                id="country"
                class="form-select"
                [(ngModel)]="countryId"
                name="country"
                (ngModelChange)="onCountryChange()"
              >
                <option [ngValue]="undefined">{{ i18n.t('filterAllCountries') }}</option>
                @for (item of lookups()?.countries ?? []; track item.id) {
                  <option [ngValue]="item.id">{{ item.title }}</option>
                }
              </select>
            </div>
            <div class="mb-3">
              <label class="form-label" for="region">{{ i18n.t('filterRegion') }}</label>
              <select
                id="region"
                class="form-select"
                [(ngModel)]="regionId"
                name="region"
                (ngModelChange)="onRegionChange()"
              >
                <option [ngValue]="undefined">{{ i18n.t('filterAllRegions') }}</option>
                @for (item of regions(); track item.id) {
                  <option [ngValue]="item.id">{{ item.title }}</option>
                }
              </select>
            </div>
            <div class="mb-3">
              <label class="form-label" for="city">{{ i18n.t('filterCity') }}</label>
              <select id="city" class="form-select" [(ngModel)]="cityId" name="city">
                <option [ngValue]="undefined">{{ i18n.t('filterAllCities') }}</option>
                @for (item of cities(); track item.id) {
                  <option [ngValue]="item.id">{{ item.title }}</option>
                }
              </select>
            </div>
            <div class="d-grid gap-2">
              <button class="btn btn-primary" type="submit">{{ i18n.t('filterApply') }}</button>
              <button class="btn btn-outline-secondary" type="button" (click)="reset()">
                {{ i18n.t('filterReset') }}
              </button>
            </div>
          </form>
        </div>
      </div>

      <div class="col-lg-9 col-md-8">
        <div
          class="d-flex justify-content-between align-items-center mb-3 flex-wrap gap-3 py-2 px-3 bg-white border rounded-4 shadow-sm"
        >
          <div class="text-muted small fw-medium">
            {{ i18n.t('catalogPage', { current: page(), total: totalPages() }) }}
          </div>
          <div class="d-flex align-items-center gap-3 flex-wrap">
            <div class="d-flex align-items-center gap-2">
              <span class="text-muted small">{{ i18n.t('catalogPageSize') }}</span>
              <select
                class="form-select form-select-sm"
                style="width: 80px"
                [(ngModel)]="pageSize"
                name="pageSize"
                (ngModelChange)="load(1)"
              >
                <option [ngValue]="12">12</option>
                <option [ngValue]="24">24</option>
                <option [ngValue]="48">48</option>
              </select>
            </div>
            <div class="btn-group" role="group">
              <button
                type="button"
                class="btn btn-sm"
                [class.btn-primary]="viewMode() === 'cards'"
                [class.btn-outline-primary]="viewMode() !== 'cards'"
                (click)="viewMode.set('cards')"
              >
                {{ i18n.t('catalogViewCards') }}
              </button>
              <button
                type="button"
                class="btn btn-sm"
                [class.btn-primary]="viewMode() === 'list'"
                [class.btn-outline-primary]="viewMode() !== 'list'"
                (click)="viewMode.set('list')"
              >
                {{ i18n.t('catalogViewList') }}
              </button>
            </div>
          </div>
        </div>

        @if (error()) {
          <p class="text-danger">{{ error() }}</p>
        }

        @if (viewMode() === 'cards') {
          <div class="row row-cols-1 row-cols-md-2 row-cols-lg-3 g-4">
            @for (item of items(); track item.id) {
              <div class="col">
                <div class="card h-100 shadow-sm border-0 rounded-4 overflow-hidden">
                  <a [routerLink]="['/listings', item.id]">
                    <img [src]="imageOf(item)" class="card-img-top" [alt]="item.title" />
                  </a>
                  <div class="card-body">
                    <h5 class="card-title text-truncate">
                      <a [routerLink]="['/listings', item.id]" class="text-decoration-none">{{
                        item.title
                      }}</a>
                    </h5>
                    <p class="card-text text-muted small mb-1">
                      {{ item.category_title }} · {{ item.listing_type_title }}
                    </p>
                    <p class="fw-semibold mb-0">{{ item.price }}</p>
                    <div class="small text-muted mt-1">
                      @if (item.is_for_sale) {
                        <span class="badge text-bg-success me-1">{{ i18n.t('forSale') }}</span>
                      }
                      @if (item.is_for_rent) {
                        <span class="badge text-bg-info">{{ i18n.t('forRent') }}</span>
                      }
                    </div>
                  </div>
                  <div class="card-footer bg-white border-0">
                    <a class="btn btn-primary btn-sm" [routerLink]="['/listings', item.id]">{{
                      i18n.t('viewDetails')
                    }}</a>
                  </div>
                </div>
              </div>
            } @empty {
              <p>{{ i18n.t('emptyCatalog') }}</p>
            }
          </div>
        } @else {
          @for (item of items(); track item.id) {
            <div class="card mb-3 shadow-sm border-0 rounded-4">
              <div class="row g-0 align-items-center">
                <div class="col-md-3">
                  <a [routerLink]="['/listings', item.id]">
                    <img [src]="imageOf(item)" class="img-fluid rounded-start" [alt]="item.title" />
                  </a>
                </div>
                <div class="col-md-9">
                  <div class="card-body">
                    <h5 class="card-title">
                      <a [routerLink]="['/listings', item.id]" class="text-decoration-none">{{
                        item.title
                      }}</a>
                    </h5>
                    <p class="text-muted small mb-1">
                      {{ item.city_title || item.region_title || '-' }} · {{ item.category_title }}
                    </p>
                    <p class="fw-semibold">{{ item.price }}</p>
                    <a
                      class="btn btn-outline-primary btn-sm"
                      [routerLink]="['/listings', item.id]"
                      >{{ i18n.t('viewDetails') }}</a
                    >
                  </div>
                </div>
              </div>
            </div>
          } @empty {
            <p>{{ i18n.t('emptyCatalog') }}</p>
          }
        }

        @if (totalPages() > 1) {
          <div class="d-flex justify-content-center gap-2 mt-4">
            <button
              class="btn btn-outline-secondary btn-sm"
              type="button"
              [disabled]="page() <= 1"
              (click)="load(page() - 1)"
            >
              ‹
            </button>
            <button
              class="btn btn-outline-secondary btn-sm"
              type="button"
              [disabled]="page() >= totalPages()"
              (click)="load(page() + 1)"
            >
              ›
            </button>
          </div>
        }
      </div>
    </div>
  `,
})
export class HomePage implements OnInit {
  private readonly api = inject(LocorealtApi);
  readonly i18n = inject(LocaleStore);

  readonly lookups = signal<Lookups | null>(null);
  readonly regions = signal<Region[]>([]);
  readonly cities = signal<City[]>([]);
  readonly items = signal<ListingListItem[]>([]);
  readonly page = signal(1);
  readonly totalPages = signal(1);
  readonly totalItems = signal(0);
  readonly viewMode = signal<'cards' | 'list'>('cards');
  readonly error = signal<string | null>(null);
  readonly subCategories = signal<SubCategoryLookup[]>([]);

  q = '';
  categoryId: number | undefined;
  subCategoryId: number | undefined;
  countryId: number | undefined;
  regionId: number | undefined;
  cityId: number | undefined;
  deal = '';
  pageSize = 12;

  ngOnInit(): void {
    this.api.lookups().subscribe({
      next: (lookups) => this.lookups.set(lookups),
      error: () => this.error.set(this.i18n.t('loadError')),
    });
    this.load(1);
  }

  onCategoryChange(): void {
    this.subCategoryId = undefined;
    const cat = this.lookups()?.categories.find((c) => c.id === this.categoryId);
    this.subCategories.set(cat?.sub_categories ?? []);
  }

  onCountryChange(): void {
    this.regionId = undefined;
    this.cityId = undefined;
    this.cities.set([]);
    if (this.countryId === undefined) {
      this.regions.set([]);
      return;
    }
    this.api.regions(this.countryId).subscribe({
      next: (rows) => this.regions.set(rows),
      error: () => this.regions.set([]),
    });
  }

  onRegionChange(): void {
    this.cityId = undefined;
    if (this.regionId === undefined) {
      this.cities.set([]);
      return;
    }
    this.api.cities(this.regionId).subscribe({
      next: (rows) => this.cities.set(rows),
      error: () => this.cities.set([]),
    });
  }

  reset(): void {
    this.q = '';
    this.categoryId = undefined;
    this.subCategoryId = undefined;
    this.countryId = undefined;
    this.regionId = undefined;
    this.cityId = undefined;
    this.deal = '';
    this.subCategories.set([]);
    this.regions.set([]);
    this.cities.set([]);
    this.load(1);
  }

  imageOf(item: ListingListItem): string {
    return item.image_url || '/images/no-image.svg';
  }

  load(page: number): void {
    this.error.set(null);
    this.api
      .listListings({
        q: this.q || undefined,
        category_id: this.categoryId,
        sub_category_id: this.subCategoryId,
        country_id: this.countryId,
        region_id: this.regionId,
        city_id: this.cityId,
        is_for_sale: this.deal === 'sale' ? true : undefined,
        is_for_rent: this.deal === 'rent' ? true : undefined,
        page,
        page_size: this.pageSize,
      })
      .subscribe({
        next: (res) => {
          this.items.set(res.items);
          this.page.set(res.page);
          this.totalPages.set(res.total_pages);
          this.totalItems.set(res.total_items);
        },
        error: () => this.error.set(this.i18n.t('loadError')),
      });
  }
}
