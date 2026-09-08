import { TestBed } from '@angular/core/testing';
import { provideHttpClient } from '@angular/common/http';

import { ApiClient } from './api-client';

describe('ApiClient', () => {
  let client: ApiClient;

  beforeEach(() => {
    TestBed.configureTestingModule({
      providers: [provideHttpClient(), ApiClient],
    });
    client = TestBed.inject(ApiClient);
  });

  it('builds URLs from the API base', () => {
    expect(client.url('/v1/admin/categories')).toBe('/api/v1/admin/categories');
  });
});
