import { Component, OnInit, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';

import { LocorealtAdminApi } from '../../api/locorealt-admin.api';
import { NamedLookup, SubCategory } from '../../api/models';
import { LocaleStore } from '../../i18n/locale.store';

@Component({
  selector: 'lr-categories-page',
  imports: [FormsModule],
  template: `
    <h1>{{ i18n.t('categoriesTitle') }}</h1>

    <section class="lr-panel">
      <h2>{{ i18n.t('categoriesTitle') }}</h2>
      <form (ngSubmit)="saveCategory()">
        <label class="lr-field"
          ><span>{{ i18n.t('title') }}</span
          ><input [(ngModel)]="catTitle" name="catTitle" required
        /></label>
        <label class="lr-field"
          ><span>{{ i18n.t('sortOrder') }}</span
          ><input type="number" [(ngModel)]="catSort" name="catSort"
        /></label>
        <label class="lr-field"
          ><span
            ><input type="checkbox" [(ngModel)]="catVisible" name="catVisible" />
            {{ i18n.t('visible') }}</span
          ></label
        >
        @if (error()) {
          <p class="lr-error">{{ error() }}</p>
        }
        <div class="lr-actions">
          <button class="lr-btn" type="submit">{{ i18n.t('save') }}</button>
          @if (editingCatId() !== null) {
            <button class="lr-btn secondary" type="button" (click)="resetCat()">
              {{ i18n.t('cancel') }}
            </button>
          }
        </div>
      </form>
      <table class="lr-table">
        <thead>
          <tr>
            <th>{{ i18n.t('title') }}</th>
            <th>{{ i18n.t('colSort') }}</th>
            <th>{{ i18n.t('colVisible') }}</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          @for (item of categories(); track item.id) {
            <tr>
              <td>{{ item.title }}</td>
              <td>{{ item.sort_order }}</td>
              <td>{{ item.is_visible }}</td>
              <td class="lr-actions">
                <button class="lr-btn secondary" type="button" (click)="editCat(item)">
                  {{ i18n.t('edit') }}
                </button>
                <button class="lr-btn danger" type="button" (click)="removeCat(item.id)">
                  {{ i18n.t('delete') }}
                </button>
              </td>
            </tr>
          }
        </tbody>
      </table>
    </section>

    <section class="lr-panel">
      <h2>{{ i18n.t('subCategoriesTitle') }}</h2>
      <form (ngSubmit)="saveSub()">
        <label class="lr-field">
          <span>{{ i18n.t('category') }}</span>
          <select [(ngModel)]="subCategoryId" name="subCat" required>
            @for (item of categories(); track item.id) {
              <option [ngValue]="item.id">{{ item.title }}</option>
            }
          </select>
        </label>
        <label class="lr-field"
          ><span>{{ i18n.t('title') }}</span
          ><input [(ngModel)]="subTitle" name="subTitle" required
        /></label>
        <label class="lr-field"
          ><span>{{ i18n.t('sortOrder') }}</span
          ><input type="number" [(ngModel)]="subSort" name="subSort"
        /></label>
        <div class="lr-actions">
          <button class="lr-btn" type="submit">{{ i18n.t('save') }}</button>
          @if (editingSubId() !== null) {
            <button class="lr-btn secondary" type="button" (click)="resetSub()">
              {{ i18n.t('cancel') }}
            </button>
          }
        </div>
      </form>
      <table class="lr-table">
        <thead>
          <tr>
            <th>{{ i18n.t('title') }}</th>
            <th>{{ i18n.t('category') }}</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          @for (item of subCategories(); track item.id) {
            <tr>
              <td>{{ item.title }}</td>
              <td>{{ categoryTitle(item.category_id) }}</td>
              <td class="lr-actions">
                <button class="lr-btn secondary" type="button" (click)="editSub(item)">
                  {{ i18n.t('edit') }}
                </button>
                <button class="lr-btn danger" type="button" (click)="removeSub(item.id)">
                  {{ i18n.t('delete') }}
                </button>
              </td>
            </tr>
          }
        </tbody>
      </table>
    </section>

    <section class="lr-panel">
      <h2>{{ i18n.t('listingTypesTitle') }}</h2>
      <form (ngSubmit)="saveType()">
        <label class="lr-field"
          ><span>{{ i18n.t('title') }}</span
          ><input [(ngModel)]="typeTitle" name="typeTitle" required
        /></label>
        <div class="lr-actions">
          <button class="lr-btn" type="submit">{{ i18n.t('save') }}</button>
          @if (editingTypeId() !== null) {
            <button class="lr-btn secondary" type="button" (click)="resetType()">
              {{ i18n.t('cancel') }}
            </button>
          }
        </div>
      </form>
      <table class="lr-table">
        <tbody>
          @for (item of listingTypes(); track item.id) {
            <tr>
              <td>{{ item.title }}</td>
              <td class="lr-actions">
                <button class="lr-btn secondary" type="button" (click)="editType(item)">
                  {{ i18n.t('edit') }}
                </button>
                <button class="lr-btn danger" type="button" (click)="removeType(item.id)">
                  {{ i18n.t('delete') }}
                </button>
              </td>
            </tr>
          }
        </tbody>
      </table>
    </section>

    <section class="lr-panel">
      <h2>{{ i18n.t('listingStatusesTitle') }}</h2>
      <form (ngSubmit)="saveStatus()">
        <label class="lr-field"
          ><span>{{ i18n.t('title') }}</span
          ><input [(ngModel)]="statusTitle" name="statusTitle" required
        /></label>
        <div class="lr-actions">
          <button class="lr-btn" type="submit">{{ i18n.t('save') }}</button>
          @if (editingStatusId() !== null) {
            <button class="lr-btn secondary" type="button" (click)="resetStatus()">
              {{ i18n.t('cancel') }}
            </button>
          }
        </div>
      </form>
      <table class="lr-table">
        <tbody>
          @for (item of listingStatuses(); track item.id) {
            <tr>
              <td>{{ item.title }}</td>
              <td class="lr-actions">
                <button class="lr-btn secondary" type="button" (click)="editStatus(item)">
                  {{ i18n.t('edit') }}
                </button>
                <button class="lr-btn danger" type="button" (click)="removeStatus(item.id)">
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
export class CategoriesPage implements OnInit {
  private readonly api = inject(LocorealtAdminApi);
  readonly i18n = inject(LocaleStore);

  readonly categories = signal<NamedLookup[]>([]);
  readonly subCategories = signal<SubCategory[]>([]);
  readonly listingTypes = signal<NamedLookup[]>([]);
  readonly listingStatuses = signal<NamedLookup[]>([]);
  readonly error = signal<string | null>(null);

  readonly editingCatId = signal<number | null>(null);
  readonly editingSubId = signal<number | null>(null);
  readonly editingTypeId = signal<number | null>(null);
  readonly editingStatusId = signal<number | null>(null);

  catTitle = '';
  catSort = 0;
  catVisible = true;
  subCategoryId = 0;
  subTitle = '';
  subSort = 0;
  typeTitle = '';
  statusTitle = '';

  ngOnInit(): void {
    this.reload();
  }

  categoryTitle(id: number): string {
    return this.categories().find((c) => c.id === id)?.title ?? String(id);
  }

  reload(): void {
    this.api.listCategories().subscribe({
      next: (rows) => {
        this.categories.set(rows);
        if (!this.subCategoryId && rows.length) {
          this.subCategoryId = rows[0].id;
        }
      },
      error: () => this.error.set(this.i18n.t('loadFailed')),
    });
    this.api.listSubCategories().subscribe({
      next: (rows) => this.subCategories.set(rows),
    });
    this.api.listListingTypes().subscribe({
      next: (rows) => this.listingTypes.set(rows),
    });
    this.api.listListingStatuses().subscribe({
      next: (rows) => this.listingStatuses.set(rows),
    });
  }

  resetCat(): void {
    this.editingCatId.set(null);
    this.catTitle = '';
    this.catSort = 0;
    this.catVisible = true;
  }

  editCat(item: NamedLookup): void {
    this.editingCatId.set(item.id);
    this.catTitle = item.title;
    this.catSort = item.sort_order;
    this.catVisible = item.is_visible;
  }

  saveCategory(): void {
    const body = { title: this.catTitle, sort_order: this.catSort, is_visible: this.catVisible };
    const id = this.editingCatId();
    const done = {
      next: () => {
        this.resetCat();
        this.reload();
      },
      error: () => this.error.set(this.i18n.t('saveFailed')),
    };
    if (id === null) {
      this.api.createCategory(body).subscribe(done);
    } else {
      this.api.updateCategory(id, body).subscribe(done);
    }
  }

  removeCat(id: number): void {
    this.api.deleteCategory(id).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('deleteFailed')),
    });
  }

  resetSub(): void {
    this.editingSubId.set(null);
    this.subTitle = '';
    this.subSort = 0;
  }

  editSub(item: SubCategory): void {
    this.editingSubId.set(item.id);
    this.subCategoryId = item.category_id;
    this.subTitle = item.title;
    this.subSort = item.sort_order;
  }

  saveSub(): void {
    const body = {
      category_id: this.subCategoryId,
      title: this.subTitle,
      sort_order: this.subSort,
      is_visible: true,
    };
    const id = this.editingSubId();
    const done = {
      next: () => {
        this.resetSub();
        this.reload();
      },
      error: () => this.error.set(this.i18n.t('saveFailed')),
    };
    if (id === null) {
      this.api.createSubCategory(body).subscribe(done);
    } else {
      this.api.updateSubCategory(id, body).subscribe(done);
    }
  }

  removeSub(id: number): void {
    this.api.deleteSubCategory(id).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('deleteFailed')),
    });
  }

  resetType(): void {
    this.editingTypeId.set(null);
    this.typeTitle = '';
  }

  editType(item: NamedLookup): void {
    this.editingTypeId.set(item.id);
    this.typeTitle = item.title;
  }

  saveType(): void {
    const body = { title: this.typeTitle, sort_order: 0, is_visible: true };
    const id = this.editingTypeId();
    const done = {
      next: () => {
        this.resetType();
        this.reload();
      },
      error: () => this.error.set(this.i18n.t('saveFailed')),
    };
    if (id === null) {
      this.api.createListingType(body).subscribe(done);
    } else {
      this.api.updateListingType(id, body).subscribe(done);
    }
  }

  removeType(id: number): void {
    this.api.deleteListingType(id).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('deleteFailed')),
    });
  }

  resetStatus(): void {
    this.editingStatusId.set(null);
    this.statusTitle = '';
  }

  editStatus(item: NamedLookup): void {
    this.editingStatusId.set(item.id);
    this.statusTitle = item.title;
  }

  saveStatus(): void {
    const body = { title: this.statusTitle, sort_order: 0, is_visible: true };
    const id = this.editingStatusId();
    const done = {
      next: () => {
        this.resetStatus();
        this.reload();
      },
      error: () => this.error.set(this.i18n.t('saveFailed')),
    };
    if (id === null) {
      this.api.createListingStatus(body).subscribe(done);
    } else {
      this.api.updateListingStatus(id, body).subscribe(done);
    }
  }

  removeStatus(id: number): void {
    this.api.deleteListingStatus(id).subscribe({
      next: () => this.reload(),
      error: () => this.error.set(this.i18n.t('deleteFailed')),
    });
  }
}
