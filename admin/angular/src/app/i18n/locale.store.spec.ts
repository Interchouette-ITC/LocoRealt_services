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
});
