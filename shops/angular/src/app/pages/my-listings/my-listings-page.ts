import { Component, OnInit, inject, signal } from '@angular/core';
import { RouterLink } from '@angular/router';

import { LocorealtApi } from '../../api/locorealt.api';
import { ListingListItem } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'lr-my-listings-page',
  imports: [RouterLink],
  template: `
    <div class="d-flex justify-content-between align-items-center mb-3 flex-wrap gap-2">
      <div>
        <h1 class="h3 mb-1">{{ i18n.t('myListingsTitle') }}</h1>
        <p class="text-muted mb-0">{{ i18n.t('myListingsLead') }}</p>
      </div>
      <a class="btn btn-primary" routerLink="/my-listings/new">{{ i18n.t('myListingsAdd') }}</a>
    </div>

    @if (error()) {
      <p class="text-danger">{{ error() }}</p>
    }

    @if (!items().length && !error()) {
      <p>{{ i18n.t('myListingsEmpty') }}</p>
      <a class="btn btn-outline-primary" routerLink="/my-listings/new">{{
        i18n.t('myListingsCreateFirst')
      }}</a>
    }

    <div class="list-group">
      @for (item of items(); track item.id) {
        <div
          class="list-group-item d-flex justify-content-between align-items-center flex-wrap gap-2"
        >
          <div>
            <div class="fw-semibold">{{ item.title }}</div>
            <div class="small text-muted">
              {{ item.price }} · {{ item.category_title }} · {{ item.listing_type_title }}
            </div>
          </div>
          <div class="d-flex gap-2">
            <a class="btn btn-sm btn-outline-secondary" [routerLink]="['/listings', item.id]">{{
              i18n.t('viewPublic')
            }}</a>
            <a
              class="btn btn-sm btn-outline-primary"
              [routerLink]="['/my-listings', item.id, 'edit']"
              >{{ i18n.t('myListingsEdit') }}</a
            >
            <button
              class="btn btn-sm btn-outline-secondary"
              type="button"
              (click)="duplicate(item)"
            >
              ⎘
            </button>
            <button class="btn btn-sm btn-outline-danger" type="button" (click)="remove(item)">
              ×
            </button>
          </div>
        </div>
      }
    </div>
  `,
})
export class MyListingsPage implements OnInit {
  private readonly api = inject(LocorealtApi);
  readonly i18n = inject(LocaleStore);

  readonly items = signal<ListingListItem[]>([]);
  readonly error = signal<string | null>(null);

  ngOnInit(): void {
    this.reload();
  }

  reload(): void {
    this.api.listMyListings().subscribe({
      next: (res) => this.items.set(res.items),
      error: () => this.error.set(this.i18n.t('loadError')),
    });
  }

  duplicate(item: ListingListItem): void {
    if (!confirm(this.i18n.t('myListingsDuplicateConfirm', { name: item.title }))) {
      return;
    }
    this.api.duplicateMyListing(item.id).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('myListingsDupFailed')),
    });
  }

  remove(item: ListingListItem): void {
    if (!confirm(this.i18n.t('myListingsDeleteConfirm', { name: item.title }))) {
      return;
    }
    this.api.deleteMyListing(item.id).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('myListingsDeleteFailed')),
    });
  }
}
