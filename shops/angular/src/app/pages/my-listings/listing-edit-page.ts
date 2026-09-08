import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { ActivatedRoute, Router, RouterLink } from '@angular/router';

import { LocorealtApi } from '../../api/locorealt.api';
import {
  City,
  ListingImage,
  ListingWriteBody,
  Lookups,
  Region,
  SubCategoryLookup,
} from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'lr-listing-edit-page',
  imports: [FormsModule, RouterLink],
  template: `
    <p>
      <a routerLink="/my-listings">← {{ i18n.t('listingBackList') }}</a>
    </p>
    <h1 class="h3">{{ isNew() ? i18n.t('listingCreateTitle') : i18n.t('listingEditTitle') }}</h1>

    <form class="row g-3" (ngSubmit)="save()">
      <div class="col-md-8">
        <label class="form-label" for="title">{{ i18n.t('listingTitle') }}</label>
        <input id="title" class="form-control" [(ngModel)]="title" name="title" required />
      </div>
      <div class="col-md-4">
        <label class="form-label" for="price">{{ i18n.t('listingPrice') }}</label>
        <input id="price" class="form-control" [(ngModel)]="price" name="price" required />
      </div>
      <div class="col-md-4">
        <label class="form-label" for="type">{{ i18n.t('listingType') }}</label>
        <select id="type" class="form-select" [(ngModel)]="listingTypeId" name="type" required>
          <option [ngValue]="0">{{ i18n.t('listingSelect') }}</option>
          @for (item of lookups()?.listing_types ?? []; track item.id) {
            <option [ngValue]="item.id">{{ item.title }}</option>
          }
        </select>
      </div>
      <div class="col-md-4">
        <label class="form-label" for="category">{{ i18n.t('listingCategory') }}</label>
        <select
          id="category"
          class="form-select"
          [(ngModel)]="categoryId"
          name="category"
          required
          (ngModelChange)="onCategoryChange()"
        >
          <option [ngValue]="0">{{ i18n.t('listingSelect') }}</option>
          @for (item of lookups()?.categories ?? []; track item.id) {
            <option [ngValue]="item.id">{{ item.title }}</option>
          }
        </select>
      </div>
      <div class="col-md-4">
        <label class="form-label" for="sub">{{ i18n.t('listingSubCategory') }}</label>
        <select id="sub" class="form-select" [(ngModel)]="subCategoryId" name="sub" required>
          <option [ngValue]="0">{{ i18n.t('listingSelect') }}</option>
          @for (item of subCategories(); track item.id) {
            <option [ngValue]="item.id">{{ item.title }}</option>
          }
        </select>
      </div>
      <div class="col-12">
        <label class="form-label" for="desc">{{ i18n.t('listingDescription') }}</label>
        <textarea
          id="desc"
          class="form-control"
          rows="4"
          [(ngModel)]="description"
          name="desc"
        ></textarea>
      </div>
      <div class="col-md-3">
        <div class="form-check">
          <input
            id="sale"
            class="form-check-input"
            type="checkbox"
            [(ngModel)]="isForSale"
            name="sale"
          />
          <label class="form-check-label" for="sale">{{ i18n.t('listingSale') }}</label>
        </div>
      </div>
      <div class="col-md-3">
        <div class="form-check">
          <input
            id="rent"
            class="form-check-input"
            type="checkbox"
            [(ngModel)]="isForRent"
            name="rent"
          />
          <label class="form-check-label" for="rent">{{ i18n.t('listingRent') }}</label>
        </div>
      </div>
      <div class="col-md-3">
        <div class="form-check">
          <input
            id="visible"
            class="form-check-input"
            type="checkbox"
            [(ngModel)]="isVisible"
            name="visible"
          />
          <label class="form-check-label" for="visible">{{ i18n.t('listingVisible') }}</label>
        </div>
      </div>
      <div class="col-md-3">
        <label class="form-label" for="rooms">{{ i18n.t('listingRooms') }}</label>
        <input id="rooms" class="form-control" type="number" [(ngModel)]="rooms" name="rooms" />
      </div>
      <div class="col-md-3">
        <label class="form-label" for="area">{{ i18n.t('listingTotalArea') }}</label>
        <input id="area" class="form-control" [(ngModel)]="totalArea" name="area" />
      </div>
      <div class="col-md-3">
        <label class="form-label" for="country">{{ i18n.t('listingCountry') }}</label>
        <select
          id="country"
          class="form-select"
          [(ngModel)]="countryId"
          name="country"
          (ngModelChange)="onCountryChange()"
        >
          <option [ngValue]="null">{{ i18n.t('listingSelect') }}</option>
          @for (item of lookups()?.countries ?? []; track item.id) {
            <option [ngValue]="item.id">{{ item.title }}</option>
          }
        </select>
      </div>
      <div class="col-md-3">
        <label class="form-label" for="region">{{ i18n.t('listingRegion') }}</label>
        <select
          id="region"
          class="form-select"
          [(ngModel)]="regionId"
          name="region"
          (ngModelChange)="onRegionChange()"
        >
          <option [ngValue]="null">{{ i18n.t('listingSelect') }}</option>
          @for (item of regions(); track item.id) {
            <option [ngValue]="item.id">{{ item.title }}</option>
          }
        </select>
      </div>
      <div class="col-md-3">
        <label class="form-label" for="city">{{ i18n.t('listingCity') }}</label>
        <select id="city" class="form-select" [(ngModel)]="cityId" name="city">
          <option [ngValue]="null">{{ i18n.t('listingSelect') }}</option>
          @for (item of cities(); track item.id) {
            <option [ngValue]="item.id">{{ item.title }}</option>
          }
        </select>
      </div>
      <div class="col-md-6">
        <label class="form-label" for="address">{{ i18n.t('listingAddress') }}</label>
        <input id="address" class="form-control" [(ngModel)]="address" name="address" />
      </div>

      @if (!isNew()) {
        <div class="col-12">
          <h2 class="h5">{{ i18n.t('listingImages') }}</h2>
          <div class="d-flex flex-wrap gap-2 mb-2">
            @for (img of images(); track img.id) {
              <div class="border rounded p-2">
                <img [src]="img.url" alt="" style="max-height: 80px" />
                <button
                  class="btn btn-sm btn-link text-danger"
                  type="button"
                  (click)="removeImage(img.id)"
                >
                  ×
                </button>
              </div>
            }
          </div>
          <div class="input-group">
            <input
              class="form-control"
              [(ngModel)]="imageUrl"
              name="imageUrl"
              [placeholder]="i18n.t('listingImageUrl')"
            />
            <button class="btn btn-outline-secondary" type="button" (click)="addImage()">
              {{ i18n.t('listingAddImage') }}
            </button>
          </div>
        </div>
      }

      @if (error()) {
        <div class="col-12">
          <p class="text-danger">{{ error() }}</p>
        </div>
      }
      <div class="col-12 d-flex gap-2">
        <button class="btn btn-primary" type="submit" [disabled]="busy()">
          {{ i18n.t('listingSave') }}
        </button>
        <a class="btn btn-outline-secondary" routerLink="/my-listings">{{
          i18n.t('listingCancel')
        }}</a>
      </div>
    </form>
  `,
})
export class ListingEditPage implements OnInit {
  private readonly api = inject(LocorealtApi);
  private readonly route = inject(ActivatedRoute);
  private readonly router = inject(Router);
  readonly i18n = inject(LocaleStore);

  readonly lookups = signal<Lookups | null>(null);
  readonly subCategories = signal<SubCategoryLookup[]>([]);
  readonly regions = signal<Region[]>([]);
  readonly cities = signal<City[]>([]);
  readonly images = signal<ListingImage[]>([]);
  readonly isNew = signal(true);
  readonly busy = signal(false);
  readonly error = signal<string | null>(null);

  private listingId: number | null = null;

  title = '';
  description = '';
  price = '';
  listingTypeId = 0;
  categoryId = 0;
  subCategoryId = 0;
  isForSale = true;
  isForRent = false;
  isVisible = true;
  rooms: number | null = null;
  totalArea = '';
  countryId: number | null = null;
  regionId: number | null = null;
  cityId: number | null = null;
  address = '';
  imageUrl = '';

  ngOnInit(): void {
    this.api.lookups().subscribe({
      next: (lookups) => this.lookups.set(lookups),
    });

    const idParam = this.route.snapshot.paramMap.get('id');
    if (!idParam) {
      this.isNew.set(true);
      return;
    }
    const id = Number(idParam);
    this.listingId = id;
    this.isNew.set(false);
    this.api.getMyListing(id).subscribe({
      next: (detail) => {
        this.title = detail.title;
        this.description = detail.description ?? '';
        this.price = detail.price;
        this.listingTypeId = detail.listing_type_id;
        this.categoryId = detail.category_id;
        this.subCategoryId = detail.sub_category_id;
        this.isForSale = detail.deal.is_for_sale;
        this.isForRent = detail.deal.is_for_rent;
        this.rooms = detail.rooms;
        this.totalArea = detail.total_area ?? '';
        this.images.set(detail.images);
        this.onCategoryChange();
        if (detail.geo) {
          this.countryId = detail.geo.country_id;
          this.regionId = detail.geo.region_id;
          this.cityId = detail.geo.city_id;
          this.address = detail.geo.address ?? '';
          if (this.countryId !== null) {
            this.onCountryChange(false);
          }
          if (this.regionId !== null) {
            this.onRegionChange(false);
          }
        }
      },
      error: () => this.error.set(this.i18n.t('loadError')),
    });
  }

  onCategoryChange(): void {
    const cat = this.lookups()?.categories.find((c) => c.id === this.categoryId);
    this.subCategories.set(cat?.sub_categories ?? []);
  }

  onCountryChange(clear = true): void {
    if (clear) {
      this.regionId = null;
      this.cityId = null;
      this.cities.set([]);
    }
    if (this.countryId === null) {
      this.regions.set([]);
      return;
    }
    this.api.regions(this.countryId).subscribe({
      next: (rows) => this.regions.set(rows),
    });
  }

  onRegionChange(clear = true): void {
    if (clear) {
      this.cityId = null;
    }
    if (this.regionId === null) {
      this.cities.set([]);
      return;
    }
    this.api.cities(this.regionId).subscribe({
      next: (rows) => this.cities.set(rows),
    });
  }

  body(): ListingWriteBody {
    return {
      title: this.title,
      description: this.description || null,
      price: this.price,
      listing_type_id: this.listingTypeId,
      category_id: this.categoryId,
      sub_category_id: this.subCategoryId,
      is_for_sale: this.isForSale,
      is_for_rent: this.isForRent,
      is_visible: this.isVisible,
      rooms: this.rooms,
      total_area: this.totalArea || null,
      geo: {
        country_id: this.countryId,
        region_id: this.regionId,
        city_id: this.cityId,
        address: this.address || null,
        show_map: false,
      },
    };
  }

  save(): void {
    this.busy.set(true);
    this.error.set(null);
    const body = this.body();
    if (this.isNew()) {
      this.api.createMyListing(body).subscribe({
        next: (res) => {
          this.busy.set(false);
          void this.router.navigateByUrl(`/my-listings/${res.id}/edit`);
        },
        error: () => {
          this.busy.set(false);
          this.error.set(this.i18n.t('myListingsSaveFailed'));
        },
      });
      return;
    }
    const id = this.listingId!;
    this.api.updateMyListing(id, body).subscribe({
      next: () => {
        this.busy.set(false);
        void this.router.navigateByUrl('/my-listings');
      },
      error: () => {
        this.busy.set(false);
        this.error.set(this.i18n.t('myListingsSaveFailed'));
      },
    });
  }

  addImage(): void {
    if (!this.listingId || !this.imageUrl.trim()) {
      return;
    }
    this.api.addMyListingImage(this.listingId, { url: this.imageUrl.trim() }).subscribe({
      next: () => {
        this.imageUrl = '';
        this.api.getMyListing(this.listingId!).subscribe({
          next: (detail) => this.images.set(detail.images),
        });
      },
      error: () => this.error.set(this.i18n.t('myListingsSaveFailed')),
    });
  }

  removeImage(imageId: number): void {
    if (!this.listingId) {
      return;
    }
    this.api.deleteMyListingImage(this.listingId, imageId).subscribe({
      next: () => this.images.update((rows) => rows.filter((img) => img.id !== imageId)),
      error: () => this.error.set(this.i18n.t('myListingsDeleteFailed')),
    });
  }
}
