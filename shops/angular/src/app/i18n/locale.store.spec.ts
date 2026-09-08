import { TestBed } from '@angular/core/testing';

import { LocaleStore } from './locale.store';

describe('LocaleStore', () => {
  beforeEach(() => {
    localStorage.clear();
    TestBed.configureTestingModule({});
  });

  it('defaults to Russian', () => {
    const store = TestBed.inject(LocaleStore);
    expect(store.locale()).toBe('ru');
    expect(store.t('brand')).toContain('LocoRealt');
  });

  it('switches to French and persists', () => {
    const store = TestBed.inject(LocaleStore);
    store.setLocale('fr');
    expect(store.locale()).toBe('fr');
    expect(localStorage.getItem('locorealt.locale')).toBe('fr');
    expect(store.t('navCatalog')).toBe('Catalogue');
  });

  it('interpolates params', () => {
    const store = TestBed.inject(LocaleStore);
    expect(store.t('catalogFound', { n: 3 })).toContain('3');
  });
});
