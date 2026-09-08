import { Component, OnInit, inject, signal } from '@angular/core';
import { ActivatedRoute, RouterLink } from '@angular/router';

import { LocorealtApi } from '../../api/locorealt.api';
import { ListingDetail } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'lr-listing-detail-page',
  imports: [RouterLink],
  template: `
    <p>
      <a routerLink="/">← {{ i18n.t('backCatalog') }}</a>
    </p>
    @if (error()) {
      <p class="text-danger">{{ error() }}</p>
    }
    @if (listing(); as item) {
      <div class="row g-4">
        <div class="col-md-6">
          @if (item.images.length) {
            <img
              class="img-fluid rounded-4 shadow-sm"
              [src]="item.images[0].url"
              [alt]="item.images[0].title || item.title"
            />
          } @else {
            <img class="img-fluid rounded-4" src="/images/no-image.png" [alt]="item.title" />
          }
        </div>
        <div class="col-md-6">
          <h1 class="h3">{{ item.title }}</h1>
          <p class="fs-4 fw-semibold">{{ item.price }}</p>
          <div class="mb-2">
            @if (item.deal.is_for_sale) {
              <span class="badge text-bg-success me-1">{{ i18n.t('forSale') }}</span>
            }
            @if (item.deal.is_for_rent) {
              <span class="badge text-bg-info">{{ i18n.t('forRent') }}</span>
            }
          </div>
          <p class="text-muted">
            {{ item.category_title }} · {{ item.sub_category_title }} ·
            {{ item.listing_type_title }}
          </p>
          @if (item.geo) {
            <p>
              <strong>{{ i18n.t('location') }}:</strong>
              {{ locationOf(item) }}
              @if (item.geo.address) {
                <span> - {{ item.geo.address }}</span>
              }
            </p>
          }
          @if (item.rooms !== null) {
            <p>
              <strong>{{ i18n.t('rooms') }}:</strong> {{ item.rooms }}
            </p>
          }
          @if (item.total_area) {
            <p>
              <strong>{{ i18n.t('area') }}:</strong> {{ item.total_area }}
            </p>
          }
          <h2 class="h5 mt-4">{{ i18n.t('description') }}</h2>
          <p>{{ item.description || '-' }}</p>
        </div>
      </div>
    }
  `,
})
export class ListingDetailPage implements OnInit {
  private readonly api = inject(LocorealtApi);
  private readonly route = inject(ActivatedRoute);
  readonly i18n = inject(LocaleStore);

  readonly listing = signal<ListingDetail | null>(null);
  readonly error = signal<string | null>(null);

  ngOnInit(): void {
    const id = Number(this.route.snapshot.paramMap.get('id'));
    if (!Number.isFinite(id)) {
      this.error.set(this.i18n.t('notFound'));
      return;
    }
    this.api.getListing(id).subscribe({
      next: (detail) => this.listing.set(detail),
      error: () => this.error.set(this.i18n.t('notFound')),
    });
  }

  locationOf(item: ListingDetail): string {
    const geo = item.geo;
    if (!geo) {
      return '-';
    }
    return [geo.city_title, geo.region_title, geo.country_title]
      .filter((part) => !!part)
      .join(', ');
  }
}
