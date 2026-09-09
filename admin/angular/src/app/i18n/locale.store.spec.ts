import { TestBed } from '@angular/core/testing';
import { provideHttpClient } from '@angular/common/http';
import { HttpTestingController, provideHttpClientTesting } from '@angular/common/http/testing';

import { LocaleStore } from './locale.store';

describe('LocaleStore', () => {
  let httpMock: HttpTestingController;

  beforeEach(() => {
    localStorage.clear();
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), provideHttpClientTesting()],
    });
    httpMock = TestBed.inject(HttpTestingController);
  });

  afterEach(() => {
    httpMock.verify();
  });

  it('defaults to Russian and loads catalogue', () => {
    const store = TestBed.inject(LocaleStore);
    expect(store.locale()).toBe('ru');
    const sub = store.reload().subscribe();
    const req = httpMock.expectOne(
      (r) => r.url.includes('/v1/i18n/ru') && r.params.get('domain') === 'admin',
    );
    req.flush({
      locale: 'ru',
      domain: 'admin',
      messages: { brand: 'LocoRealt Admin', signedInAs: 'Вы вошли как {email} ({roles})' },
    });
    sub.unsubscribe();
    expect(store.t('brand')).toContain('LocoRealt');
  });

  it('switches to French and persists', () => {
    const store = TestBed.inject(LocaleStore);
    store.setLocale('fr');
    expect(store.locale()).toBe('fr');
    expect(localStorage.getItem('locorealt.locale')).toBe('fr');
    const getReq = httpMock.expectOne((r) => r.url.includes('/v1/i18n/fr'));
    getReq.flush({
      locale: 'fr',
      domain: 'admin',
      messages: { navCategories: 'Référentiels' },
    });
    const putReq = httpMock.expectOne(
      (r) => r.url.includes('/v1/i18n/locale') && r.method === 'PUT',
    );
    putReq.flush({ locale: 'fr' });
    expect(store.t('navCategories')).toBe('Référentiels');
  });

  it('interpolates params', () => {
    const store = TestBed.inject(LocaleStore);
    const sub = store.reload().subscribe();
    httpMock
      .expectOne((r) => r.url.includes('/v1/i18n/ru'))
      .flush({
        locale: 'ru',
        domain: 'admin',
        messages: { signedInAs: 'Вы вошли как {email} ({roles})' },
      });
    sub.unsubscribe();
    expect(store.t('signedInAs', { email: 'a@b.c', roles: 'Admin' })).toContain('a@b.c');
  });
});
