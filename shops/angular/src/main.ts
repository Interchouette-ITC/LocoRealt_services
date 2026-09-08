import 'bootstrap/dist/js/bootstrap.bundle.min.js';

import { bootstrapApplication } from '@angular/platform-browser';

import { App } from './app/app';
import { appConfig } from './app/app.config';
import { LocaleStore } from './app/i18n/locale.store';

bootstrapApplication(App, appConfig)
  .then((ref) => {
    const locale = ref.injector.get(LocaleStore);
    document.documentElement.lang = locale.locale();
  })
  .catch((error: unknown) => {
    console.error(error);
  });
