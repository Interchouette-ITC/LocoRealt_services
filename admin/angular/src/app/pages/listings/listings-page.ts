import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';

import { LocorealtAdminApi } from '../../api/locorealt-admin.api';
import { AdminListingItem, NamedLookup } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'lr-listings-page',
  imports: [FormsModule],
  template: `
    <h1>{{ i18n.t('listingsTitle') }}</h1>

    <form class="lr-panel lr-actions" (ngSubmit)="reload()">
      <label class="lr-field" style="margin: 0">
        <span>{{ i18n.t('filterVisible') }}</span>
        <select [(ngModel)]="visibleFilter" name="visible">
          <option value="">{{ i18n.t('filterAll') }}</option>
          <option value="true">{{ i18n.t('filterVisibleYes') }}</option>
          <option value="false">{{ i18n.t('filterVisibleNo') }}</option>
        </select>
      </label>
      <label class="lr-field" style="margin: 0">
        <span>{{ i18n.t('colStatus') }}</span>
        <select [(ngModel)]="statusId" name="status">
          <option [ngValue]="undefined">{{ i18n.t('filterAll') }}</option>
          @for (item of statuses(); track item.id) {
            <option [ngValue]="item.id">{{ item.title }}</option>
          }
        </select>
      </label>
      <button class="lr-btn" type="submit">{{ i18n.t('apply') }}</button>
    </form>

    @if (error()) {
      <p class="lr-error">{{ error() }}</p>
    }

    <table class="lr-table">
      <thead>
        <tr>
          <th>{{ i18n.t('title') }}</th>
          <th>{{ i18n.t('colCategory') }}</th>
          <th>{{ i18n.t('colPrice') }}</th>
          <th>{{ i18n.t('colStatus') }}</th>
          <th>{{ i18n.t('colVisible') }}</th>
          <th>{{ i18n.t('colWhen') }}</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        @for (item of items(); track item.id) {
          <tr>
            <td>{{ item.title }}</td>
            <td>{{ item.category_title }}</td>
            <td>{{ item.price }}</td>
            <td>
              <select
                [ngModel]="item.listing_status_id"
                (ngModelChange)="setStatus(item, $event)"
                [name]="'st' + item.id"
              >
                @for (status of statuses(); track status.id) {
                  <option [ngValue]="status.id">{{ status.title }}</option>
                }
              </select>
            </td>
            <td>{{ item.is_visible }}</td>
            <td>{{ item.created_at }}</td>
            <td class="lr-actions">
              <button class="lr-btn secondary" type="button" (click)="toggleVisible(item)">
                {{ item.is_visible ? i18n.t('hide') : i18n.t('show') }}
              </button>
            </td>
          </tr>
        }
      </tbody>
    </table>
  `,
})
export class ListingsPage implements OnInit {
  private readonly api = inject(LocorealtAdminApi);
  readonly i18n = inject(LocaleStore);

  readonly items = signal<AdminListingItem[]>([]);
  readonly statuses = signal<NamedLookup[]>([]);
  readonly error = signal<string | null>(null);

  visibleFilter = '';
  statusId: number | undefined;

  ngOnInit(): void {
    this.api.listListingStatuses().subscribe({
      next: (rows) => this.statuses.set(rows),
    });
    this.reload();
  }

  reload(): void {
    this.api
      .listListings({
        page: 1,
        page_size: 50,
        is_visible:
          this.visibleFilter === '' ? undefined : this.visibleFilter === 'true' ? true : false,
        listing_status_id: this.statusId,
      })
      .subscribe({
        next: (page) => this.items.set(page.items),
        error: () => this.error.set(this.i18n.t('loadFailed')),
      });
  }

  toggleVisible(item: AdminListingItem): void {
    this.api.patchListing(item.id, { is_visible: !item.is_visible }).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('saveFailed')),
    });
  }

  setStatus(item: AdminListingItem, listingStatusId: number): void {
    this.api.patchListing(item.id, { listing_status_id: listingStatusId }).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('saveFailed')),
    });
  }
}
