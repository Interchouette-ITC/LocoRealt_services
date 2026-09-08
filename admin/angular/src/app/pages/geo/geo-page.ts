import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';

import { LocorealtAdminApi } from '../../api/locorealt-admin.api';
import { City, Country, Region } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'lr-geo-page',
  imports: [FormsModule],
  template: `
    <h1>{{ i18n.t('geoTitle') }}</h1>

    <section class="lr-panel">
      <h2>{{ i18n.t('countriesTitle') }}</h2>
      <form (ngSubmit)="saveCountry()">
        <label class="lr-field"
          ><span>{{ i18n.t('title') }}</span
          ><input [(ngModel)]="countryTitle" name="countryTitle" required
        /></label>
        <div class="lr-actions">
          <button class="lr-btn" type="submit">{{ i18n.t('save') }}</button>
          @if (editingCountryId() !== null) {
            <button class="lr-btn secondary" type="button" (click)="resetCountry()">
              {{ i18n.t('cancel') }}
            </button>
          }
        </div>
      </form>
      @if (error()) {
        <p class="lr-error">{{ error() }}</p>
      }
      <table class="lr-table">
        <tbody>
          @for (item of countries(); track item.id) {
            <tr>
              <td>{{ item.title }}</td>
              <td class="lr-actions">
                <button class="lr-btn secondary" type="button" (click)="editCountry(item)">
                  {{ i18n.t('edit') }}
                </button>
                <button class="lr-btn danger" type="button" (click)="removeCountry(item.id)">
                  {{ i18n.t('delete') }}
                </button>
              </td>
            </tr>
          }
        </tbody>
      </table>
    </section>

    <section class="lr-panel">
      <h2>{{ i18n.t('regionsTitle') }}</h2>
      <form (ngSubmit)="saveRegion()">
        <label class="lr-field">
          <span>{{ i18n.t('countriesTitle') }}</span>
          <select [(ngModel)]="regionCountryId" name="regionCountry" required>
            @for (item of countries(); track item.id) {
              <option [ngValue]="item.id">{{ item.title }}</option>
            }
          </select>
        </label>
        <label class="lr-field"
          ><span>{{ i18n.t('title') }}</span
          ><input [(ngModel)]="regionTitle" name="regionTitle" required
        /></label>
        <div class="lr-actions">
          <button class="lr-btn" type="submit">{{ i18n.t('save') }}</button>
          @if (editingRegionId() !== null) {
            <button class="lr-btn secondary" type="button" (click)="resetRegion()">
              {{ i18n.t('cancel') }}
            </button>
          }
        </div>
      </form>
      <table class="lr-table">
        <tbody>
          @for (item of regions(); track item.id) {
            <tr>
              <td>{{ item.title }}</td>
              <td>{{ countryName(item.country_id) }}</td>
              <td class="lr-actions">
                <button class="lr-btn secondary" type="button" (click)="editRegion(item)">
                  {{ i18n.t('edit') }}
                </button>
                <button class="lr-btn danger" type="button" (click)="removeRegion(item.id)">
                  {{ i18n.t('delete') }}
                </button>
              </td>
            </tr>
          }
        </tbody>
      </table>
    </section>

    <section class="lr-panel">
      <h2>{{ i18n.t('citiesTitle') }}</h2>
      <form (ngSubmit)="saveCity()">
        <label class="lr-field">
          <span>{{ i18n.t('regionsTitle') }}</span>
          <select [(ngModel)]="cityRegionId" name="cityRegion" required>
            @for (item of regions(); track item.id) {
              <option [ngValue]="item.id">{{ item.title }}</option>
            }
          </select>
        </label>
        <label class="lr-field"
          ><span>{{ i18n.t('title') }}</span
          ><input [(ngModel)]="cityTitle" name="cityTitle" required
        /></label>
        <div class="lr-actions">
          <button class="lr-btn" type="submit">{{ i18n.t('save') }}</button>
          @if (editingCityId() !== null) {
            <button class="lr-btn secondary" type="button" (click)="resetCity()">
              {{ i18n.t('cancel') }}
            </button>
          }
        </div>
      </form>
      <table class="lr-table">
        <tbody>
          @for (item of cities(); track item.id) {
            <tr>
              <td>{{ item.title }}</td>
              <td>{{ regionName(item.region_id) }}</td>
              <td class="lr-actions">
                <button class="lr-btn secondary" type="button" (click)="editCity(item)">
                  {{ i18n.t('edit') }}
                </button>
                <button class="lr-btn danger" type="button" (click)="removeCity(item.id)">
                  {{ i18n.t('delete') }}
                </button>
              </td>
            </tr>
          }
        </tbody>
      </table>
    </section>
  `,
})
export class GeoPage implements OnInit {
  private readonly api = inject(LocorealtAdminApi);
  readonly i18n = inject(LocaleStore);

  readonly countries = signal<Country[]>([]);
  readonly regions = signal<Region[]>([]);
  readonly cities = signal<City[]>([]);
  readonly error = signal<string | null>(null);

  readonly editingCountryId = signal<number | null>(null);
  readonly editingRegionId = signal<number | null>(null);
  readonly editingCityId = signal<number | null>(null);

  countryTitle = '';
  regionCountryId = 0;
  regionTitle = '';
  cityRegionId = 0;
  cityTitle = '';

  ngOnInit(): void {
    this.reload();
  }

  countryName(id: number): string {
    return this.countries().find((c) => c.id === id)?.title ?? String(id);
  }

  regionName(id: number): string {
    return this.regions().find((r) => r.id === id)?.title ?? String(id);
  }

  reload(): void {
    this.api.listCountries().subscribe({
      next: (rows) => {
        this.countries.set(rows);
        if (!this.regionCountryId && rows.length) {
          this.regionCountryId = rows[0].id;
        }
      },
      error: () => this.error.set(this.i18n.t('loadFailed')),
    });
    this.api.listRegions().subscribe({
      next: (rows) => {
        this.regions.set(rows);
        if (!this.cityRegionId && rows.length) {
          this.cityRegionId = rows[0].id;
        }
      },
    });
    this.api.listCities().subscribe({
      next: (rows) => this.cities.set(rows),
    });
  }

  resetCountry(): void {
    this.editingCountryId.set(null);
    this.countryTitle = '';
  }

  editCountry(item: Country): void {
    this.editingCountryId.set(item.id);
    this.countryTitle = item.title;
  }

  saveCountry(): void {
    const body = { title: this.countryTitle, sort_order: 0, is_visible: true };
    const id = this.editingCountryId();
    const done = {
      next: () => {
        this.resetCountry();
        this.reload();
      },
      error: () => this.error.set(this.i18n.t('saveFailed')),
    };
    if (id === null) {
      this.api.createCountry(body).subscribe(done);
    } else {
      this.api.updateCountry(id, body).subscribe(done);
    }
  }

  removeCountry(id: number): void {
    this.api.deleteCountry(id).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('deleteFailed')),
    });
  }

  resetRegion(): void {
    this.editingRegionId.set(null);
    this.regionTitle = '';
  }

  editRegion(item: Region): void {
    this.editingRegionId.set(item.id);
    this.regionCountryId = item.country_id;
    this.regionTitle = item.title;
  }

  saveRegion(): void {
    const body = {
      country_id: this.regionCountryId,
      title: this.regionTitle,
      sort_order: 0,
      is_visible: true,
    };
    const id = this.editingRegionId();
    const done = {
      next: () => {
        this.resetRegion();
        this.reload();
      },
      error: () => this.error.set(this.i18n.t('saveFailed')),
    };
    if (id === null) {
      this.api.createRegion(body).subscribe(done);
    } else {
      this.api.updateRegion(id, body).subscribe(done);
    }
  }

  removeRegion(id: number): void {
    this.api.deleteRegion(id).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('deleteFailed')),
    });
  }

  resetCity(): void {
    this.editingCityId.set(null);
    this.cityTitle = '';
  }

  editCity(item: City): void {
    this.editingCityId.set(item.id);
    this.cityRegionId = item.region_id;
    this.cityTitle = item.title;
  }

  saveCity(): void {
    const body = {
      region_id: this.cityRegionId,
      title: this.cityTitle,
      sort_order: 0,
      is_visible: true,
    };
    const id = this.editingCityId();
    const done = {
      next: () => {
        this.resetCity();
        this.reload();
      },
      error: () => this.error.set(this.i18n.t('saveFailed')),
    };
    if (id === null) {
      this.api.createCity(body).subscribe(done);
    } else {
      this.api.updateCity(id, body).subscribe(done);
    }
  }

  removeCity(id: number): void {
    this.api.deleteCity(id).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('deleteFailed')),
    });
  }
}
